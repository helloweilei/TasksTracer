pub mod commands;
pub mod db;
pub mod models;

use db::DbState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default());
            let db_path = app_data_dir.join("taskstracer.sqlite3");
            let conn = db::init_connection(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(DbState(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap_workspace,
            commands::create_member_cmd,
            commands::create_project_cmd,
            commands::update_project_cmd,
            commands::delete_project_cmd,
            commands::create_sprint_cmd,
            commands::update_sprint_cmd,
            commands::delete_sprint_cmd,
            commands::create_issue_cmd,
            commands::update_issue_cmd,
            commands::move_issue_cmd,
            commands::delete_issue_cmd,
            commands::get_issue_detail_cmd,
            commands::add_comment_cmd,
            commands::delete_comment_cmd,
            commands::add_worklog_cmd,
            commands::delete_worklog_cmd,
            commands::list_activities_cmd,
            commands::export_backup_cmd,
            commands::import_backup_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TasksTracer Tauri application");
}
