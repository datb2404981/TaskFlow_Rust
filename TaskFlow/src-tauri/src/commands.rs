use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{State, command};

use crate::error::CommandError;
use crate::models::{DeviceProfile, Task, TaskWeight, TeamFolder, TeamMember};
use crate::p2p::P2pService;
use crate::services::{PERSONAL_FOLDER_ID, TaskService};

#[cfg(target_os = "macos")]
fn os_name() -> &'static str {
    "macOS"
}

#[cfg(target_os = "windows")]
fn os_name() -> &'static str {
    "Windows"
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn os_name() -> &'static str {
    "Unknown"
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub os: String,
}

#[command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        os: os_name().to_string(),
    }
}

#[command]
pub fn get_profile(state: State<'_, Arc<TaskService>>) -> Result<DeviceProfile, CommandError> {
    state.get_profile()
}

#[command]
pub fn update_profile_name(
    state: State<'_, Arc<TaskService>>,
    name: String,
) -> Result<DeviceProfile, CommandError> {
    state.update_profile_name(name)
}

#[command]
pub fn list_folders(state: State<'_, Arc<TaskService>>) -> Result<Vec<TeamFolder>, CommandError> {
    state.list_folders()
}

#[command]
pub fn create_folder(
    state: State<'_, Arc<TaskService>>,
    name: String,
) -> Result<TeamFolder, CommandError> {
    state.create_folder(name, now_epoch_secs())
}

#[command]
pub fn list_folder_members(
    state: State<'_, Arc<TaskService>>,
    folder_id: Option<String>,
) -> Result<Vec<TeamMember>, CommandError> {
    state.list_folder_members(folder_id)
}

#[command]
pub fn add_folder_member(
    state: State<'_, Arc<TaskService>>,
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: String,
    name: String,
) -> Result<TeamMember, CommandError> {
    let member = state.add_folder_member(folder_id.clone(), name, now_epoch_secs())?;
    if let Some(p2p) = p2p.inner() {
        p2p.spawn_push_folder(folder_id);
    }
    Ok(member)
}

#[command]
pub fn list_tasks(
    state: State<'_, Arc<TaskService>>,
    folder_id: Option<String>,
) -> Result<Vec<Task>, CommandError> {
    state.list(folder_id)
}

#[command]
pub fn add_task(
    state: State<'_, Arc<TaskService>>,
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: Option<String>,
    title: String,
    description: String,
    weight: Option<TaskWeight>,
    due_date: Option<String>,
    assignee_id: Option<String>,
) -> Result<Task, CommandError> {
    let fid = folder_id.clone().unwrap_or_else(|| PERSONAL_FOLDER_ID.into());
    let task = state.add(
        folder_id,
        title,
        description,
        now_epoch_secs(),
        weight,
        due_date,
        assignee_id,
    )?;
    if let Some(p2p) = p2p.inner() {
        p2p.spawn_push_folder(fid);
    }
    Ok(task)
}

#[command]
pub fn toggle_task(
    state: State<'_, Arc<TaskService>>,
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: Option<String>,
    id: String,
) -> Result<Task, CommandError> {
    let fid = folder_id.clone().unwrap_or_else(|| PERSONAL_FOLDER_ID.into());
    let task = state.toggle(folder_id, id, now_epoch_secs())?;
    if let Some(p2p) = p2p.inner() {
        p2p.spawn_push_folder(fid);
    }
    Ok(task)
}

#[allow(clippy::too_many_arguments)]
#[command]
pub fn update_task(
    state: State<'_, Arc<TaskService>>,
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: Option<String>,
    id: String,
    title: String,
    description: String,
    weight: Option<TaskWeight>,
    due_date: Option<String>,
    assignee_id: Option<String>,
) -> Result<Task, CommandError> {
    let fid = folder_id.clone().unwrap_or_else(|| PERSONAL_FOLDER_ID.into());
    let task = state.update(
        folder_id,
        id,
        title,
        description,
        weight,
        due_date,
        assignee_id,
        now_epoch_secs(),
    )?;
    if let Some(p2p) = p2p.inner() {
        p2p.spawn_push_folder(fid);
    }
    Ok(task)
}

#[command]
pub fn delete_task(
    state: State<'_, Arc<TaskService>>,
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: Option<String>,
    id: String,
) -> Result<(), CommandError> {
    let fid = folder_id.clone().unwrap_or_else(|| PERSONAL_FOLDER_ID.into());
    state.delete(folder_id, id)?;
    if let Some(p2p) = p2p.inner() {
        p2p.spawn_push_folder(fid);
    }
    Ok(())
}

#[command]
pub async fn create_invite_ticket(
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: String,
) -> Result<String, CommandError> {
    let p2p = p2p
        .inner()
        .as_ref()
        .ok_or_else(|| CommandError::Io("Dịch vụ P2P chưa sẵn sàng trên thiết bị này".into()))?;
    p2p.create_invite_ticket(&folder_id).await
}

#[command]
pub async fn join_folder_by_ticket(
    p2p: State<'_, Option<Arc<P2pService>>>,
    ticket: String,
) -> Result<TeamFolder, CommandError> {
    let p2p = p2p
        .inner()
        .as_ref()
        .ok_or_else(|| CommandError::Io("Dịch vụ P2P chưa sẵn sàng trên thiết bị này".into()))?;
    p2p.join_folder_by_ticket(&ticket).await
}

#[command]
pub async fn sync_folder(
    p2p: State<'_, Option<Arc<P2pService>>>,
    folder_id: String,
) -> Result<usize, CommandError> {
    let p2p = p2p
        .inner()
        .as_ref()
        .ok_or_else(|| CommandError::Io("Dịch vụ P2P chưa sẵn sàng trên thiết bị này".into()))?;
    p2p.sync_folder(&folder_id).await
}

fn now_epoch_secs() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}
