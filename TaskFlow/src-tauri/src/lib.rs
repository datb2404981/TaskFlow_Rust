mod commands;
mod entity;
mod error;
mod models;
mod p2p;
mod services;
mod storage;
mod sync;

use std::fs;
use std::sync::Arc;

use tauri::Manager;

use crate::p2p::P2pService;
use crate::services::TaskService;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(|err| err.to_string())?;
            fs::create_dir_all(&data_dir).map_err(|err| err.to_string())?;

            let db_path = data_dir.join("tasks.sqlite");
            let db = tauri::async_runtime::block_on(storage::connect_and_init(&db_path))
                .map_err(|err| err.to_string())?;
            app.manage(db);

            let service = Arc::new(TaskService::new(&data_dir).map_err(|err| err.to_string())?);
            let p2p = tauri::async_runtime::block_on(P2pService::start(
                &data_dir,
                Arc::clone(&service),
                app.handle().clone(),
            ))
            .map_err(|err| err.to_string())?;

            app.manage(service);
            app.manage(Arc::new(p2p));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::get_profile,
            commands::update_profile_name,
            commands::list_folders,
            commands::create_folder,
            commands::list_folder_members,
            commands::add_folder_member,
            commands::list_tasks,
            commands::add_task,
            commands::toggle_task,
            commands::update_task,
            commands::delete_task,
            commands::create_invite_ticket,
            commands::join_folder_by_ticket,
            commands::sync_folder,
        ])
        .run(tauri::generate_context!())
        .expect("không thể khởi động TaskFlow");
}
