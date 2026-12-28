use crate::db::{self, DbState, DbStorageState};
use crate::models::*;
use serde::Serialize;
use std::path::Path;
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorklogMutationResult {
    pub worklog: Option<Worklog>,
    pub issue_id: String,
    pub total_logged_hours: f64,
}

#[tauri::command]
pub fn bootstrap_workspace(state: State<'_, DbState>) -> Result<WorkspaceBootstrap, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_bootstrap(&conn)
}

#[tauri::command]
pub fn create_member_cmd(
    state: State<'_, DbState>,
    input: CreateMemberInput,
) -> Result<Member, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_member(&conn, input)
}

#[tauri::command]
pub fn update_member_cmd(
    state: State<'_, DbState>,
    input: UpdateMemberInput,
) -> Result<Member, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::update_member(&conn, input)
}

#[tauri::command]
pub fn delete_member_cmd(state: State<'_, DbState>, member_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_member(&conn, &member_id)
}

#[tauri::command]
pub fn create_project_cmd(
    state: State<'_, DbState>,
    input: CreateProjectInput,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_project(&conn, input)
}

#[tauri::command]
pub fn update_project_cmd(
    state: State<'_, DbState>,
    input: UpdateProjectInput,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::update_project(&conn, input)
}

#[tauri::command]
pub fn create_board_column_cmd(
    state: State<'_, DbState>,
    project_id: String,
    name: String,
) -> Result<BoardColumn, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_board_column(&conn, &project_id, &name)
}

#[tauri::command]
pub fn set_board_column_color_cmd(
    state: State<'_, DbState>,
    project_id: String,
    status: String,
    color: Option<String>,
) -> Result<BoardColumn, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::set_board_column_color(&conn, &project_id, &status, color.as_deref())
}

#[tauri::command]
pub fn set_board_column_visibility_cmd(
    state: State<'_, DbState>,
    project_id: String,
    status: String,
    is_visible: bool,
) -> Result<BoardColumn, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::set_board_column_visibility(&conn, &project_id, &status, is_visible)
}

#[tauri::command]
pub fn reorder_board_columns_cmd(
    state: State<'_, DbState>,
    project_id: String,
    ordered_statuses: Vec<String>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::reorder_board_columns(&conn, &project_id, &ordered_statuses)
}

#[tauri::command]
pub fn rename_board_column_cmd(
    state: State<'_, DbState>,
    project_id: String,
    status: String,
    name: String,
) -> Result<BoardColumn, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::rename_board_column(&conn, &project_id, &status, &name)
}

#[tauri::command]
pub fn delete_board_column_cmd(
    state: State<'_, DbState>,
    project_id: String,
    status: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_board_column(&conn, &project_id, &status)
}

#[tauri::command]
pub fn add_project_member_cmd(
    state: State<'_, DbState>,
    project_id: String,
    member_id: String,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::add_project_member(&conn, &project_id, &member_id)
}

#[tauri::command]
pub fn remove_project_member_cmd(
    state: State<'_, DbState>,
    project_id: String,
    member_id: String,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::remove_project_member(&conn, &project_id, &member_id)
}

#[tauri::command]
pub fn delete_project_cmd(state: State<'_, DbState>, project_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_project(&conn, &project_id)
}

#[tauri::command]
pub fn create_sprint_cmd(
    state: State<'_, DbState>,
    input: CreateSprintInput,
) -> Result<Sprint, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_sprint(&conn, input)
}

#[tauri::command]
pub fn update_sprint_cmd(
    state: State<'_, DbState>,
    input: UpdateSprintInput,
) -> Result<Sprint, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::update_sprint(&conn, input)
}

#[tauri::command]
pub fn delete_sprint_cmd(state: State<'_, DbState>, sprint_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_sprint(&conn, &sprint_id)
}

#[tauri::command]
pub fn create_project_document_cmd(
    state: State<'_, DbState>,
    input: CreateProjectDocumentInput,
) -> Result<ProjectDocument, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_project_document(&conn, input)
}

#[tauri::command]
pub fn update_project_document_cmd(
    state: State<'_, DbState>,
    input: UpdateProjectDocumentInput,
) -> Result<ProjectDocument, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::update_project_document(&conn, input)
}

#[tauri::command]
pub fn delete_project_document_cmd(
    state: State<'_, DbState>,
    document_id: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_project_document(&conn, &document_id)
}

#[tauri::command]
pub fn create_issue_cmd(
    state: State<'_, DbState>,
    input: CreateIssueInput,
) -> Result<Issue, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_issue(&conn, input)
}

#[tauri::command]
pub fn update_issue_cmd(
    state: State<'_, DbState>,
    input: UpdateIssueInput,
) -> Result<Issue, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::update_issue(&conn, input)
}

#[tauri::command]
pub fn move_issue_cmd(
    state: State<'_, DbState>,
    issue_id: String,
    target_status: String,
    ordered_issue_ids: Vec<String>,
    actor_id: Option<String>,
) -> Result<Issue, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::move_and_reorder_issue(
        &conn,
        &issue_id,
        &target_status,
        &ordered_issue_ids,
        actor_id,
    )
}

#[tauri::command]
pub fn archive_issue_cmd(
    state: State<'_, DbState>,
    issue_id: String,
    actor_id: Option<String>,
) -> Result<Issue, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::archive_issue(&conn, &issue_id, actor_id)
}

#[tauri::command]
pub fn get_issue_detail_cmd(
    state: State<'_, DbState>,
    issue_id: String,
) -> Result<IssueDetailPayload, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_issue_detail(&conn, &issue_id)
}

#[tauri::command]
pub fn add_comment_cmd(
    state: State<'_, DbState>,
    input: CreateCommentInput,
) -> Result<Comment, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::add_comment(&conn, input)
}

#[tauri::command]
pub fn delete_comment_cmd(state: State<'_, DbState>, comment_id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_comment(&conn, &comment_id)
}

#[tauri::command]
pub fn add_worklog_cmd(
    state: State<'_, DbState>,
    input: CreateWorklogInput,
) -> Result<WorklogMutationResult, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let issue_id = input.issue_id.clone();
    let (wl, total) = db::add_worklog(&conn, input)?;
    Ok(WorklogMutationResult {
        worklog: Some(wl),
        issue_id,
        total_logged_hours: total,
    })
}

#[tauri::command]
pub fn delete_worklog_cmd(
    state: State<'_, DbState>,
    worklog_id: String,
) -> Result<Option<WorklogMutationResult>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let res = db::delete_worklog(&conn, &worklog_id)?;
    Ok(res.map(|(issue_id, total)| WorklogMutationResult {
        worklog: None,
        issue_id,
        total_logged_hours: total,
    }))
}

#[tauri::command]
pub fn list_activities_cmd(
    state: State<'_, DbState>,
    project_id: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<ActivityLog>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::list_recent_activities(&conn, project_id.as_deref(), limit.unwrap_or(80))
}

#[tauri::command]
pub fn export_backup_cmd(state: State<'_, DbState>) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let bundle = db::export_backup(&conn)?;
    serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_backup_cmd(
    state: State<'_, DbState>,
    json_content: String,
) -> Result<WorkspaceBootstrap, String> {
    let bundle: BackupBundle = serde_json::from_str(&json_content)
        .map_err(|e| format!("Invalid backup JSON format: {e}"))?;
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::import_backup(&conn, bundle)
}

#[tauri::command]
pub fn get_database_location_cmd(storage: State<'_, DbStorageState>) -> Result<String, String> {
    let path = storage
        .current_path
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn migrate_database_storage_cmd(
    state: State<'_, DbState>,
    storage: State<'_, DbStorageState>,
    directory_path: String,
) -> Result<String, String> {
    let directory_path = Path::new(directory_path.trim());
    if directory_path.as_os_str().is_empty() {
        return Err("Target directory path is empty.".into());
    }

    let mut connection = state.0.lock().map_err(|error| error.to_string())?;
    let mut current_path = storage
        .current_path
        .lock()
        .map_err(|error| error.to_string())?;
    let target_directory = directory_path
        .canonicalize()
        .map_err(|error| format!("Cannot access target directory: {error}"))?;
    if !target_directory.is_dir() {
        return Err("Target location must be an existing directory.".into());
    }
    let current_directory = current_path
        .parent()
        .ok_or_else(|| "Current database path has no parent directory.".to_string())?
        .canonicalize()
        .map_err(|error| format!("Cannot access current database directory: {error}"))?;
    if target_directory == current_directory {
        return Ok(current_path.to_string_lossy().into_owned());
    }

    let (new_connection, new_path) = db::migrate_database_file(&connection, &target_directory)?;
    if let Err(error) = db::persist_database_path(&storage.config_path, &new_path) {
        drop(new_connection);
        return match db::remove_database_files(&new_path) {
            Ok(()) => Err(error),
            Err(cleanup_error) => Err(format!("{error}; target cleanup failed: {cleanup_error}")),
        };
    }

    *connection = new_connection;
    *current_path = new_path.clone();
    Ok(new_path.to_string_lossy().into_owned())
}

fn validate_external_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Link URL is empty.".into());
    }
    if trimmed.len() > 4096 || trimmed.chars().any(|c| c.is_control()) {
        return Err("Invalid link URL.".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://")
        && !lower.starts_with("https://")
        && !lower.starts_with("mailto:")
    {
        return Err("Only http(s) and mailto links can be opened.".into());
    }
    Ok(trimmed.to_string())
}

#[cfg(target_os = "windows")]
fn open_url_with_system(url: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide: Vec<u16> = std::ffi::OsStr::new(url)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let operation: Vec<u16> = "open\0".encode_utf16().collect();
    // SAFETY: `wide` and `operation` are NUL-terminated UTF-16 buffers valid for the duration of the call.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (result as isize) <= 32 {
        return Err(format!("System failed to open link (code {}).", result as isize));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn open_url_with_system(url: &str) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("Failed to open link: {e}"))?;
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn open_url_with_system(url: &str) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("Failed to open link: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn open_external_url_cmd(url: String) -> Result<(), String> {
    let safe_url = validate_external_url(&url)?;
    open_url_with_system(&safe_url)
}

#[cfg(test)]
mod external_url_tests {
    use super::validate_external_url;

    #[test]
    fn accepts_http_https_and_mailto() {
        assert!(validate_external_url("https://juejin.cn/post/123").is_ok());
        assert!(validate_external_url("http://localhost:1420/docs").is_ok());
        assert!(validate_external_url("mailto:team@example.com").is_ok());
    }

    #[test]
    fn rejects_unsafe_or_malformed_schemes() {
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("file:///C:/Windows/System32/calc.exe").is_err());
        assert!(validate_external_url("https://example.com\nscript").is_err());
        assert!(validate_external_url("").is_err());
    }
}
