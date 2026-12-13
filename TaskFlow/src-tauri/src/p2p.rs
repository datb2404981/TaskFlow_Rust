use std::fs;
use std::path::Path;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use iroh::endpoint::{Connection, presets};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, SecretKey};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::error::CommandError;
use crate::models::{TeamFolder, TeamMember};
use crate::services::TaskService;

const SYNC_ALPN: &[u8] = b"taskflow/sync/1";
const TICKET_PREFIX: &str = "tf1:";
const MAX_SYNC_MSG_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FolderTicket {
    folder_id: String,
    folder_name: String,
    peer_addr: EndpointAddr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SyncRequest {
    folder_id: String,
    sender_member: TeamMember,
    sender_addr: EndpointAddr,
    yrs_update: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SyncResponse {
    ok: bool,
    yrs_update: Vec<u8>,
    error: Option<String>,
}

#[derive(Clone)]
struct SyncHandler {
    service: Arc<TaskService>,
    app_handle: AppHandle,
}

impl std::fmt::Debug for SyncHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncHandler").finish()
    }
}

impl ProtocolHandler for SyncHandler {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        let (mut send, mut recv) = connection.accept_bi().await?;
        let raw = recv
            .read_to_end(MAX_SYNC_MSG_BYTES)
            .await
            .map_err(AcceptError::from_err)?;
        let req: SyncRequest = serde_json::from_slice(&raw).map_err(AcceptError::from_err)?;

        let response = match self.service.apply_remote_sync(
            &req.folder_id,
            Some(req.sender_member),
            Some(req.sender_addr),
            &req.yrs_update,
        ) {
            Ok(local_update) => {
                let _ = self.app_handle.emit("tasks-updated", &req.folder_id);
                SyncResponse {
                    ok: true,
                    yrs_update: local_update,
                    error: None,
                }
            }
            Err(err) => SyncResponse {
                ok: false,
                yrs_update: Vec::new(),
                error: Some(err.to_string()),
            },
        };

        let bytes = serde_json::to_vec(&response).map_err(AcceptError::from_err)?;
        send.write_all(&bytes)
            .await
            .map_err(AcceptError::from_err)?;
        send.finish().map_err(AcceptError::from_err)?;
        connection.closed().await;
        Ok(())
    }
}

pub struct P2pService {
    endpoint: Endpoint,
    _router: Router,
    service: Arc<TaskService>,
    app_handle: AppHandle,
}

impl P2pService {
    pub async fn start(
        data_dir: &Path,
        service: Arc<TaskService>,
        app_handle: AppHandle,
    ) -> Result<Self, CommandError> {
        let key_path = data_dir.join("iroh_key.bin");
        let mut builder = Endpoint::builder(presets::N0).alpns(vec![SYNC_ALPN.to_vec()]);
        if let Some(secret_key) = load_secret_key(&key_path) {
            builder = builder.secret_key(secret_key);
        }

        let endpoint = builder
            .bind()
            .await
            .map_err(|err| CommandError::Io(format!("Không thể khởi tạo P2P endpoint: {err}")))?;

        if !key_path.exists() {
            let _ = fs::write(&key_path, endpoint.secret_key().to_bytes());
        }

        let handler = SyncHandler {
            service: Arc::clone(&service),
            app_handle: app_handle.clone(),
        };
        let router = Router::builder(endpoint.clone())
            .accept(SYNC_ALPN, handler)
            .spawn();

        Ok(Self {
            endpoint,
            _router: router,
            service,
            app_handle,
        })
    }

    pub async fn create_invite_ticket(&self, folder_id: &str) -> Result<String, CommandError> {
        let (folder, _, _) = self.service.get_folder_sync_payload(folder_id)?;
        if folder.is_personal {
            return Err(CommandError::Validation(
                "Không thể chia sẻ folder cá nhân".into(),
            ));
        }

        self.endpoint.online().await;
        let ticket = FolderTicket {
            folder_id: folder.id,
            folder_name: folder.name,
            peer_addr: self.endpoint.addr(),
        };
        let json =
            serde_json::to_vec(&ticket).map_err(|err| CommandError::Io(err.to_string()))?;
        Ok(format!("{TICKET_PREFIX}{}", URL_SAFE_NO_PAD.encode(json)))
    }

    pub async fn join_folder_by_ticket(&self, raw_ticket: &str) -> Result<TeamFolder, CommandError> {
        let encoded = raw_ticket
            .trim()
            .strip_prefix(TICKET_PREFIX)
            .ok_or_else(|| CommandError::Validation("Mã mời không đúng định dạng tf1:...".into()))?;

        let bytes = URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|_| CommandError::Validation("Mã mời bị lỗi hoặc không hợp lệ".into()))?;
        let ticket: FolderTicket = serde_json::from_slice(&bytes)
            .map_err(|_| CommandError::Validation("Không thể đọc thông tin folder từ mã mời".into()))?;

        if ticket.peer_addr.id == self.endpoint.id() {
            return Err(CommandError::Validation(
                "Đây là mã mời của chính thiết bị này".into(),
            ));
        }

        let folder = self.service.ensure_joined_folder(
            &ticket.folder_id,
            &ticket.folder_name,
            ticket.peer_addr.clone(),
        )?;

        self.sync_with_peer(&folder.id, ticket.peer_addr).await?;
        Ok(folder)
    }

    pub async fn sync_folder(&self, folder_id: &str) -> Result<usize, CommandError> {
        let peers = self.service.list_folder_peers(folder_id)?;
        let mut synced_count = 0;
        for peer_addr in peers {
            if peer_addr.id == self.endpoint.id() {
                continue;
            }
            if self.sync_with_peer(folder_id, peer_addr).await.is_ok() {
                synced_count += 1;
            }
        }
        Ok(synced_count)
    }

    pub fn spawn_push_folder(self: &Arc<Self>, folder_id: String) {
        if folder_id == crate::services::PERSONAL_FOLDER_ID {
            return;
        }
        let p2p = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let _ = p2p.sync_folder(&folder_id).await;
        });
    }

    async fn sync_with_peer(
        &self,
        folder_id: &str,
        peer_addr: EndpointAddr,
    ) -> Result<(), CommandError> {
        let (_, sender_member, yrs_update) = self.service.get_folder_sync_payload(folder_id)?;
        let req = SyncRequest {
            folder_id: folder_id.to_string(),
            sender_member,
            sender_addr: self.endpoint.addr(),
            yrs_update,
        };

        let conn = self
            .endpoint
            .connect(peer_addr, SYNC_ALPN)
            .await
            .map_err(|err| CommandError::Io(format!("Không thể kết nối peer P2P: {err}")))?;
        let (mut send, mut recv) = conn
            .open_bi()
            .await
            .map_err(|err| CommandError::Io(format!("Lỗi mở kênh P2P: {err}")))?;

        let req_bytes = serde_json::to_vec(&req).map_err(|err| CommandError::Io(err.to_string()))?;
        send.write_all(&req_bytes)
            .await
            .map_err(|err| CommandError::Io(err.to_string()))?;
        send.finish()
            .map_err(|err| CommandError::Io(err.to_string()))?;

        let resp_bytes = recv
            .read_to_end(MAX_SYNC_MSG_BYTES)
            .await
            .map_err(|err| CommandError::Io(err.to_string()))?;
        let resp: SyncResponse =
            serde_json::from_slice(&resp_bytes).map_err(|err| CommandError::Io(err.to_string()))?;

        conn.close(0u32.into(), b"done");

        if !resp.ok {
            return Err(CommandError::Io(
                resp.error.unwrap_or_else(|| "Peer từ chối đồng bộ".into()),
            ));
        }

        self.service
            .apply_remote_sync(folder_id, None, None, &resp.yrs_update)?;
        let _ = self.app_handle.emit("tasks-updated", folder_id);
        Ok(())
    }
}

fn load_secret_key(path: &Path) -> Option<SecretKey> {
    let bytes = fs::read(path).ok()?;
    let arr: [u8; 32] = bytes.try_into().ok()?;
    Some(SecretKey::from_bytes(&arr))
}
