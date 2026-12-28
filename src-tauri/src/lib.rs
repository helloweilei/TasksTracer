pub mod commands;
pub mod db;
pub mod models;

use db::{DbState, DbStorageState, DATABASE_FILENAME};
use std::sync::Mutex;
use tauri::Manager;
#[cfg(desktop)]
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Emitter,
};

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
            let config_dir = app
                .path()
                .app_config_dir()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            std::fs::create_dir_all(&config_dir)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            let default_db_path = app_data_dir.join(DATABASE_FILENAME);
            let config_path = config_dir.join("database-location.txt");
            let db_path = db::resolve_database_path(&default_db_path, &config_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            let conn = db::init_connection(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(DbState(Mutex::new(conn)));
            app.manage(DbStorageState {
                current_path: Mutex::new(db_path),
                config_path,
            });

            #[cfg(desktop)]
            {
                let settings = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
                let file = Submenu::with_items(app, "文件", true, &[&settings])?;
                let refresh = MenuItem::with_id(app, "refresh", "刷新", true, Some("CmdOrCtrl+R"))?;
                let save_as =
                    MenuItem::with_id(app, "save-as", "另存为", true, Some("CmdOrCtrl+S"))?;
                let separator = PredefinedMenuItem::separator(app)?;
                let print = MenuItem::with_id(app, "print", "打印", true, Some("CmdOrCtrl+P"))?;
                let edit = Submenu::with_items(
                    app,
                    "编辑",
                    true,
                    &[&refresh, &separator, &save_as, &print],
                )?;

                #[cfg(debug_assertions)]
                {
                    let inspect = MenuItem::with_id(app, "inspect", "检查", true, None::<&str>)?;
                    edit.append(&inspect)?;
                }

                let menu = Menu::with_items(app, &[&file, &edit])?;
                app.set_menu(menu)?;
                app.on_menu_event(|app, event| {
                    let action = event.id().as_ref();
                    match action {
                        "settings" | "refresh" | "save-as" | "print" => {
                            if let Err(error) = app.emit("app-menu-action", action) {
                                eprintln!("Failed to dispatch menu action '{action}': {error}");
                            }
                        }
                        #[cfg(debug_assertions)]
                        "inspect" => {
                            if let Some(window) = app.get_webview_window("main") {
                                window.open_devtools();
                            }
                        }
                        _ => {}
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap_workspace,
            commands::create_member_cmd,
            commands::update_member_cmd,
            commands::delete_member_cmd,
            commands::create_project_cmd,
            commands::update_project_cmd,
            commands::create_board_column_cmd,
            commands::set_board_column_color_cmd,
            commands::set_board_column_visibility_cmd,
            commands::reorder_board_columns_cmd,
            commands::rename_board_column_cmd,
            commands::delete_board_column_cmd,
            commands::add_project_member_cmd,
            commands::remove_project_member_cmd,
            commands::delete_project_cmd,
            commands::create_sprint_cmd,
            commands::update_sprint_cmd,
            commands::delete_sprint_cmd,
            commands::create_project_document_cmd,
            commands::update_project_document_cmd,
            commands::delete_project_document_cmd,
            commands::create_issue_cmd,
            commands::update_issue_cmd,
            commands::move_issue_cmd,
            commands::archive_issue_cmd,
            commands::get_issue_detail_cmd,
            commands::add_comment_cmd,
            commands::delete_comment_cmd,
            commands::add_worklog_cmd,
            commands::delete_worklog_cmd,
            commands::list_activities_cmd,
            commands::export_backup_cmd,
            commands::import_backup_cmd,
            commands::get_database_location_cmd,
            commands::migrate_database_storage_cmd,
            commands::open_external_url_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TasksTracer Tauri application");
}
