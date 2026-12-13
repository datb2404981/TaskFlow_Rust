use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use yrs::Doc;

use crate::error::CommandError;
use crate::models::{DeviceProfile, Task, TaskWeight, TeamFolder, TeamMember};
use crate::storage;
use crate::sync::{self, Command};

pub const PERSONAL_FOLDER_ID: &str = "personal";
static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

struct ServiceState {
    profile: DeviceProfile,
    folders: Vec<TeamFolder>,
    docs: HashMap<String, Doc>,
    peers: HashMap<String, Vec<iroh::EndpointAddr>>,
}

pub struct TaskService {
    data_dir: PathBuf,
    state: Mutex<ServiceState>,
}

impl TaskService {
    pub fn new(data_dir: &Path) -> Result<Self, CommandError> {
        fs::create_dir_all(data_dir).map_err(|err| CommandError::Io(err.to_string()))?;

        let profile = load_or_create_profile(&data_dir.join("profile.json"))?;
        let folders = load_or_create_folders(&data_dir.join("folders.json"))?;
        let peers = load_peers(&data_dir.join("peers.json"));

        let mut docs = HashMap::new();
        for folder in &folders {
            let path = folder_doc_path(data_dir, &folder.id);
            docs.insert(folder.id.clone(), storage::load_doc(&path)?);
        }

        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            state: Mutex::new(ServiceState {
                profile,
                folders,
                docs,
                peers,
            }),
        })
    }

    pub fn get_profile(&self) -> Result<DeviceProfile, CommandError> {
        let guard = self.lock_state()?;
        Ok(guard.profile.clone())
    }

    pub fn update_profile_name(&self, name: String) -> Result<DeviceProfile, CommandError> {
        let clean_name = validate_non_empty(&name, "tên hiển thị không được để trống")?;
        let mut guard = self.lock_state()?;
        guard.profile.name = clean_name.clone();
        save_json(&self.data_dir.join("profile.json"), &guard.profile)?;

        let profile_id = guard.profile.id.clone();
        let now = now_epoch_secs();
        let team_ids: Vec<String> = guard
            .folders
            .iter()
            .filter(|f| !f.is_personal)
            .map(|f| f.id.clone())
            .collect();

        for folder_id in team_ids {
            if let Some(doc) = guard.docs.get(&folder_id) {
                let existing = sync::list_members(doc)
                    .into_iter()
                    .find(|m| m.id == profile_id);
                let member = TeamMember {
                    id: profile_id.clone(),
                    name: clean_name.clone(),
                    joined_at: existing.map(|m| m.joined_at).unwrap_or_else(|| now.clone()),
                };
                sync::apply_command(doc, Command::UpsertMember { member });
                storage::save_doc(doc, &folder_doc_path(&self.data_dir, &folder_id))?;
            }
        }

        Ok(guard.profile.clone())
    }

    pub fn list_folders(&self) -> Result<Vec<TeamFolder>, CommandError> {
        let guard = self.lock_state()?;
        Ok(guard.folders.clone())
    }

    pub fn create_folder(&self, name: String, created_at: String) -> Result<TeamFolder, CommandError> {
        let clean_name = validate_non_empty(&name, "tên folder không được để trống")?;
        let mut guard = self.lock_state()?;

        let folder = TeamFolder {
            id: format!("team-{}", next_id()),
            name: clean_name,
            is_personal: false,
            created_at: created_at.clone(),
        };

        let doc = Doc::new();
        let owner = TeamMember {
            id: guard.profile.id.clone(),
            name: guard.profile.name.clone(),
            joined_at: created_at,
        };
        sync::apply_command(&doc, Command::UpsertMember { member: owner });
        storage::save_doc(&doc, &folder_doc_path(&self.data_dir, &folder.id))?;

        guard.docs.insert(folder.id.clone(), doc);
        guard.folders.push(folder.clone());
        save_json(&self.data_dir.join("folders.json"), &guard.folders)?;

        Ok(folder)
    }

    pub fn list_folder_members(&self, folder_id: Option<String>) -> Result<Vec<TeamMember>, CommandError> {
        let fid = resolve_folder_id(folder_id);
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;
        Ok(sync::list_members(doc))
    }

    pub fn add_folder_member(
        &self,
        folder_id: String,
        name: String,
        joined_at: String,
    ) -> Result<TeamMember, CommandError> {
        let clean_name = validate_non_empty(&name, "tên thành viên không được để trống")?;
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &folder_id)?;

        let member = TeamMember {
            id: format!("member-{}", next_id()),
            name: clean_name,
            joined_at,
        };
        sync::apply_command(doc, Command::UpsertMember { member: member.clone() });
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, &folder_id))?;
        Ok(member)
    }

    pub fn list(&self, folder_id: Option<String>) -> Result<Vec<Task>, CommandError> {
        let fid = resolve_folder_id(folder_id);
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;
        Ok(sync::list_tasks(doc))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &self,
        folder_id: Option<String>,
        title: String,
        description: String,
        created_at: String,
        weight: Option<TaskWeight>,
        due_date: Option<String>,
        assignee_id: Option<String>,
    ) -> Result<Task, CommandError> {
        let fid = resolve_folder_id(folder_id);
        let clean_title = validate_non_empty(&title, "title không được để trống")?;
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;

        let (resolved_id, resolved_name) = resolve_assignee(doc, assignee_id);
        let task = Task::new(
            next_id(),
            fid.clone(),
            clean_title,
            description,
            created_at,
            weight.unwrap_or_default(),
            due_date,
            resolved_id,
            resolved_name,
        );

        sync::apply_command(doc, Command::Add { task: task.clone() });
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, &fid))?;
        Ok(task)
    }

    pub fn toggle(
        &self,
        folder_id: Option<String>,
        id: String,
        updated_at: String,
    ) -> Result<Task, CommandError> {
        let fid = resolve_folder_id(folder_id);
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;

        let found = sync::apply_command(
            doc,
            Command::Toggle {
                id: id.clone(),
                updated_at,
            },
        );
        if !found {
            return Err(CommandError::NotFound(id));
        }
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, &fid))?;
        find_task(doc, &id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &self,
        folder_id: Option<String>,
        id: String,
        title: String,
        description: String,
        weight: Option<TaskWeight>,
        due_date: Option<String>,
        assignee_id: Option<String>,
        updated_at: String,
    ) -> Result<Task, CommandError> {
        let fid = resolve_folder_id(folder_id);
        let clean_title = validate_non_empty(&title, "title không được để trống")?;
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;

        let (resolved_id, resolved_name) = resolve_assignee(doc, assignee_id);
        let found = sync::apply_command(
            doc,
            Command::UpdateDetails {
                id: id.clone(),
                title: clean_title,
                description,
                weight,
                due_date,
                assignee_id: resolved_id,
                assignee_name: resolved_name,
                updated_at,
            },
        );
        if !found {
            return Err(CommandError::NotFound(id));
        }
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, &fid))?;
        find_task(doc, &id)
    }

    pub fn delete(&self, folder_id: Option<String>, id: String) -> Result<(), CommandError> {
        let fid = resolve_folder_id(folder_id);
        let guard = self.lock_state()?;
        let doc = get_folder_doc(&guard, &fid)?;

        let found = sync::apply_command(doc, Command::Delete { id: id.clone() });
        if !found {
            return Err(CommandError::NotFound(id));
        }
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, &fid))?;
        Ok(())
    }

    pub fn get_folder_sync_payload(
        &self,
        folder_id: &str,
    ) -> Result<(TeamFolder, TeamMember, Vec<u8>), CommandError> {
        let guard = self.lock_state()?;
        let folder = guard
            .folders
            .iter()
            .find(|f| f.id == folder_id)
            .cloned()
            .ok_or_else(|| CommandError::NotFound(folder_id.to_string()))?;
        let doc = get_folder_doc(&guard, folder_id)?;
        let member = TeamMember {
            id: guard.profile.id.clone(),
            name: guard.profile.name.clone(),
            joined_at: now_epoch_secs(),
        };
        let update = sync::encode_update(doc);
        Ok((folder, member, update))
    }

    pub fn ensure_joined_folder(
        &self,
        folder_id: &str,
        folder_name: &str,
        peer_addr: iroh::EndpointAddr,
    ) -> Result<TeamFolder, CommandError> {
        let mut guard = self.lock_state()?;
        let folder = if let Some(existing) = guard.folders.iter().find(|f| f.id == folder_id) {
            existing.clone()
        } else {
            let created = TeamFolder {
                id: folder_id.to_string(),
                name: folder_name.to_string(),
                is_personal: false,
                created_at: now_epoch_secs(),
            };
            let doc = Doc::new();
            let me = TeamMember {
                id: guard.profile.id.clone(),
                name: guard.profile.name.clone(),
                joined_at: now_epoch_secs(),
            };
            sync::apply_command(&doc, Command::UpsertMember { member: me });
            storage::save_doc(&doc, &folder_doc_path(&self.data_dir, folder_id))?;
            guard.docs.insert(folder_id.to_string(), doc);
            guard.folders.push(created.clone());
            save_json(&self.data_dir.join("folders.json"), &guard.folders)?;
            created
        };

        register_peer_in_state(&mut guard, &self.data_dir, folder_id, peer_addr)?;
        Ok(folder)
    }

    pub fn apply_remote_sync(
        &self,
        folder_id: &str,
        remote_member: Option<TeamMember>,
        remote_peer: Option<iroh::EndpointAddr>,
        remote_update: &[u8],
    ) -> Result<Vec<u8>, CommandError> {
        let mut guard = self.lock_state()?;
        if !guard.docs.contains_key(folder_id) {
            return Err(CommandError::NotFound(folder_id.to_string()));
        }

        if let Some(peer_addr) = remote_peer {
            register_peer_in_state(&mut guard, &self.data_dir, folder_id, peer_addr)?;
        }

        let doc = get_folder_doc(&guard, folder_id)?;
        if !remote_update.is_empty() {
            sync::merge_update(doc, remote_update)
                .map_err(|err| CommandError::Io(err.to_string()))?;
        }
        if let Some(member) = remote_member {
            sync::apply_command(doc, Command::UpsertMember { member });
        }
        storage::save_doc(doc, &folder_doc_path(&self.data_dir, folder_id))?;
        Ok(sync::encode_update(doc))
    }

    pub fn list_folder_peers(
        &self,
        folder_id: &str,
    ) -> Result<Vec<iroh::EndpointAddr>, CommandError> {
        let guard = self.lock_state()?;
        Ok(guard.peers.get(folder_id).cloned().unwrap_or_default())
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, ServiceState>, CommandError> {
        self.state
            .lock()
            .map_err(|_| CommandError::Io("service mutex poisoned".into()))
    }
}

fn resolve_folder_id(folder_id: Option<String>) -> String {
    folder_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| PERSONAL_FOLDER_ID.to_string())
}

fn get_folder_doc<'a>(state: &'a ServiceState, folder_id: &str) -> Result<&'a Doc, CommandError> {
    state
        .docs
        .get(folder_id)
        .ok_or_else(|| CommandError::NotFound(folder_id.to_string()))
}

fn resolve_assignee(doc: &Doc, assignee_id: Option<String>) -> (Option<String>, Option<String>) {
    let Some(clean_id) = assignee_id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else {
        return (None, None);
    };
    let name = sync::list_members(doc)
        .into_iter()
        .find(|m| m.id == clean_id)
        .map(|m| m.name);
    (Some(clean_id), name)
}

fn folder_doc_path(data_dir: &Path, folder_id: &str) -> PathBuf {
    if folder_id == PERSONAL_FOLDER_ID {
        data_dir.join("tasks.bin")
    } else {
        data_dir.join("folders").join(format!("{folder_id}.bin"))
    }
}

fn load_or_create_profile(path: &Path) -> Result<DeviceProfile, CommandError> {
    if path.exists() {
        let raw = fs::read_to_string(path).map_err(|err| CommandError::Io(err.to_string()))?;
        if let Ok(profile) = serde_json::from_str::<DeviceProfile>(&raw) {
            return Ok(profile);
        }
    }
    let profile = DeviceProfile {
        id: format!("dev-{}", next_id()),
        name: "Tôi".to_string(),
    };
    save_json(path, &profile)?;
    Ok(profile)
}

fn load_or_create_folders(path: &Path) -> Result<Vec<TeamFolder>, CommandError> {
    if path.exists() {
        let raw = fs::read_to_string(path).map_err(|err| CommandError::Io(err.to_string()))?;
        if let Ok(mut folders) = serde_json::from_str::<Vec<TeamFolder>>(&raw)
            && !folders.is_empty()
        {
            if !folders.iter().any(|f| f.id == PERSONAL_FOLDER_ID) {
                folders.insert(0, default_personal_folder());
            }
            return Ok(folders);
        }
    }
    let folders = vec![default_personal_folder()];
    save_json(path, &folders)?;
    Ok(folders)
}

fn default_personal_folder() -> TeamFolder {
    TeamFolder {
        id: PERSONAL_FOLDER_ID.to_string(),
        name: "Cá nhân".to_string(),
        is_personal: true,
        created_at: now_epoch_secs(),
    }
}

fn save_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), CommandError> {
    let serialized = serde_json::to_string_pretty(value)
        .map_err(|err| CommandError::Io(err.to_string()))?;
    fs::write(path, serialized).map_err(|err| CommandError::Io(err.to_string()))
}

fn load_peers(path: &Path) -> HashMap<String, Vec<iroh::EndpointAddr>> {
    if !path.exists() {
        return HashMap::new();
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn register_peer_in_state(
    state: &mut ServiceState,
    data_dir: &Path,
    folder_id: &str,
    peer_addr: iroh::EndpointAddr,
) -> Result<(), CommandError> {
    let list = state.peers.entry(folder_id.to_string()).or_default();
    if let Some(existing) = list.iter_mut().find(|addr| addr.id == peer_addr.id) {
        *existing = peer_addr;
    } else {
        list.push(peer_addr);
    }
    save_json(&data_dir.join("peers.json"), &state.peers)
}

fn validate_non_empty(value: &str, message: &str) -> Result<String, CommandError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CommandError::Validation(message.into()));
    }
    Ok(trimmed.to_string())
}

fn find_task(doc: &Doc, id: &str) -> Result<Task, CommandError> {
    sync::list_tasks(doc)
        .into_iter()
        .find(|task| task.id == id)
        .ok_or_else(|| CommandError::NotFound(id.to_string()))
}

fn now_epoch_secs() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}

fn next_id() -> String {
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}-{seq:x}")
}
