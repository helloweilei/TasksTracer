use crate::models::*;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

pub const DATABASE_FILENAME: &str = "taskstracer.sqlite3";

pub struct DbState(pub Mutex<Connection>);

pub struct DbStorageState {
    pub current_path: Mutex<PathBuf>,
    pub config_path: PathBuf,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn opt_str_patch(current: Option<String>, patch: &Option<String>) -> Option<String> {
    match patch {
        None => current,
        Some(s) if s.trim().is_empty() => None,
        Some(s) => Some(s.clone()),
    }
}

pub fn init_connection(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create DB dir: {e}"))?;
    }
    let conn = Connection::open(db_path).map_err(|e| format!("Failed to open SQLite DB: {e}"))?;
    init_schema_and_seed(&conn)?;
    Ok(conn)
}

pub fn resolve_database_path(default_path: &Path, config_path: &Path) -> Result<PathBuf, String> {
    let configured_path = match std::fs::read_to_string(config_path) {
        Ok(path) => path,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(default_path.to_path_buf());
        }
        Err(error) => return Err(format!("Failed to read database location: {error}")),
    };

    let configured_path = PathBuf::from(configured_path.trim());
    if configured_path.as_os_str().is_empty() {
        return Err("Configured database location is empty.".into());
    }
    if !configured_path.is_file() {
        return Err(format!(
            "Configured database file was not found: {}",
            configured_path.display()
        ));
    }
    Ok(configured_path)
}

pub fn persist_database_path(config_path: &Path, database_path: &Path) -> Result<(), String> {
    let parent = config_path
        .parent()
        .ok_or_else(|| "Database location config has no parent directory.".to_string())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("Failed to create database config directory: {error}"))?;

    let temporary_path = config_path.with_extension(format!("tmp-{}", Uuid::new_v4()));
    let write_result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
            .map_err(|error| format!("Failed to create database location config: {error}"))?;
        file.write_all(database_path.to_string_lossy().as_bytes())
            .map_err(|error| format!("Failed to write database location config: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("Failed to flush database location config: {error}"))?;
        std::fs::rename(&temporary_path, config_path)
            .map_err(|error| format!("Failed to save database location config: {error}"))?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = std::fs::remove_file(&temporary_path);
    }
    write_result
}

pub fn migrate_database_file(
    source: &Connection,
    target_directory: &Path,
) -> Result<(Connection, PathBuf), String> {
    let target_directory = target_directory
        .canonicalize()
        .map_err(|error| format!("Cannot access target directory: {error}"))?;
    if !target_directory.is_dir() {
        return Err("Target location must be an existing directory.".into());
    }

    let target_path = target_directory.join(DATABASE_FILENAME);
    if target_path.exists() {
        return Err(format!(
            "A database already exists in the selected directory: {}",
            target_path.display()
        ));
    }

    let temporary_path = target_directory.join(format!(
        ".{DATABASE_FILENAME}.migration-{}.tmp",
        Uuid::new_v4()
    ));
    let temporary_path_string = temporary_path.to_string_lossy().into_owned();
    if let Err(error) = source.execute("VACUUM INTO ?1", [&temporary_path_string]) {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(format!("Failed to copy the active database: {error}"));
    }

    let validation_result = (|| {
        let validation_connection = Connection::open(&temporary_path)
            .map_err(|error| format!("Failed to open migrated database copy: {error}"))?;
        let integrity: String = validation_connection
            .query_row("PRAGMA quick_check", [], |row| row.get(0))
            .map_err(|error| format!("Failed to validate migrated database: {error}"))?;
        if integrity != "ok" {
            return Err(format!(
                "Migrated database integrity check failed: {integrity}"
            ));
        }
        get_bootstrap(&validation_connection)
            .map_err(|error| format!("Migrated database validation failed: {error}"))?;
        validation_connection
            .close()
            .map_err(|(_, error)| format!("Failed to close migrated database copy: {error}"))?;
        Ok(())
    })();
    if let Err(error) = validation_result {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(error);
    }

    if let Err(error) = std::fs::rename(&temporary_path, &target_path) {
        let cleanup_error = std::fs::remove_file(&temporary_path).err();
        return Err(match cleanup_error {
            Some(cleanup_error) => format!(
                "Failed to finalize migrated database file: {error}; temporary file cleanup failed: {cleanup_error}"
            ),
            None => format!("Failed to finalize migrated database file: {error}"),
        });
    }

    let migrated_connection = match init_connection(&target_path) {
        Ok(connection) => connection,
        Err(error) => {
            let cleanup_error = remove_database_files(&target_path).err();
            return Err(match cleanup_error {
                Some(cleanup_error) => {
                    format!("{error}; failed to remove incomplete target: {cleanup_error}")
                }
                None => error,
            });
        }
    };
    if let Err(error) = get_bootstrap(&migrated_connection) {
        drop(migrated_connection);
        let cleanup_error = remove_database_files(&target_path).err();
        return Err(match cleanup_error {
            Some(cleanup_error) => {
                format!("Migrated database could not be loaded: {error}; cleanup failed: {cleanup_error}")
            }
            None => format!("Migrated database could not be loaded: {error}"),
        });
    }

    Ok((migrated_connection, target_path))
}

pub fn remove_database_files(database_path: &Path) -> Result<(), String> {
    let mut paths = vec![database_path.to_path_buf()];
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = database_path.as_os_str().to_os_string();
        sidecar.push(suffix);
        paths.push(PathBuf::from(sidecar));
    }

    for path in paths {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("Failed to remove {}: {error}", path.display()));
            }
        }
    }
    Ok(())
}

pub fn init_schema_and_seed(conn: &Connection) -> Result<(), String> {
    let project_members_table_exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'project_members')",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS members (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            role TEXT NOT NULL,
            avatar_color TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            key TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            category TEXT NOT NULL,
            lead_id TEXT,
            next_issue_num INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS project_members (
            project_id TEXT NOT NULL,
            member_id TEXT NOT NULL,
            added_at TEXT NOT NULL,
            PRIMARY KEY (project_id, member_id),
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
            FOREIGN KEY(member_id) REFERENCES members(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS project_board_columns (
            project_id TEXT NOT NULL,
            status TEXT NOT NULL,
            name TEXT,
            color TEXT,
            is_visible INTEGER NOT NULL DEFAULT 1,
            position INTEGER NOT NULL,
            PRIMARY KEY (project_id, status),
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_project_members_member ON project_members(member_id);
        CREATE INDEX IF NOT EXISTS idx_board_columns_project_order
            ON project_board_columns(project_id, position);

        CREATE TABLE IF NOT EXISTS sprints (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            name TEXT NOT NULL,
            goal TEXT NOT NULL,
            status TEXT NOT NULL,
            start_date TEXT,
            end_date TEXT,
            completed_at TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS project_documents (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            title TEXT NOT NULL,
            category TEXT NOT NULL,
            content TEXT NOT NULL DEFAULT '',
            author_id TEXT,
            epic_id TEXT,
            sprint_id TEXT,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_project_documents_project_updated
            ON project_documents(project_id, updated_at DESC);

        CREATE TABLE IF NOT EXISTS issues (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            key TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            issue_type TEXT NOT NULL,
            status TEXT NOT NULL,
            priority TEXT NOT NULL,
            assignee_id TEXT,
            reporter_id TEXT,
            sprint_id TEXT,
            parent_id TEXT,
            story_points INTEGER,
            estimated_hours REAL NOT NULL DEFAULT 0,
            logged_hours REAL NOT NULL DEFAULT 0,
            labels_json TEXT NOT NULL DEFAULT '[]',
            component TEXT NOT NULL DEFAULT '',
            due_date TEXT,
            position INTEGER NOT NULL DEFAULT 0,
            resolution TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            archived_at TEXT,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_issues_project ON issues(project_id);
        CREATE INDEX IF NOT EXISTS idx_issues_sprint ON issues(sprint_id);
        CREATE INDEX IF NOT EXISTS idx_issues_parent ON issues(parent_id);

        CREATE TABLE IF NOT EXISTS comments (
            id TEXT PRIMARY KEY,
            issue_id TEXT NOT NULL,
            author_id TEXT NOT NULL,
            body TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(issue_id) REFERENCES issues(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_comments_issue ON comments(issue_id);

        CREATE TABLE IF NOT EXISTS worklogs (
            id TEXT PRIMARY KEY,
            issue_id TEXT NOT NULL,
            author_id TEXT NOT NULL,
            hours REAL NOT NULL,
            work_date TEXT NOT NULL,
            description TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY(issue_id) REFERENCES issues(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_worklogs_issue ON worklogs(issue_id);

        CREATE TABLE IF NOT EXISTS activities (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            issue_id TEXT,
            issue_key TEXT,
            actor_id TEXT NOT NULL,
            action TEXT NOT NULL,
            field_name TEXT,
            old_value TEXT,
            new_value TEXT,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_activities_project ON activities(project_id);
        CREATE INDEX IF NOT EXISTS idx_activities_issue ON activities(issue_id);
        ",
    )
    .map_err(|e| format!("Schema initialization failed: {e}"))?;

    ensure_board_column_color_column(conn)?;
    ensure_board_column_visibility_column(conn)?;
    ensure_project_document_columns(conn)?;
    ensure_issue_archived_column(conn)?;

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;

    if count == 0 {
        seed_demo_data(conn)?;
    }

    if !project_members_table_exists {
        conn.execute(
            "INSERT OR IGNORE INTO project_members (project_id, member_id, added_at)
             SELECT p.id, m.id, p.created_at FROM projects p CROSS JOIN members m",
            [],
        )
        .map_err(|e| format!("Failed to migrate project memberships: {e}"))?;
    }

    ensure_default_board_columns(conn)?;

    Ok(())
}

fn ensure_board_column_color_column(conn: &Connection) -> Result<(), String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(project_board_columns)")
        .map_err(|e| e.to_string())?;
    let column_names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    if !column_names.iter().any(|name| name == "color") {
        conn.execute(
            "ALTER TABLE project_board_columns ADD COLUMN color TEXT",
            [],
        )
        .map_err(|e| format!("Failed to add board column color: {e}"))?;
    }
    Ok(())
}

fn ensure_board_column_visibility_column(conn: &Connection) -> Result<(), String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(project_board_columns)")
        .map_err(|e| e.to_string())?;
    let column_names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    if !column_names.iter().any(|name| name == "is_visible") {
        conn.execute(
            "ALTER TABLE project_board_columns ADD COLUMN is_visible INTEGER NOT NULL DEFAULT 1",
            [],
        )
        .map_err(|e| format!("Failed to add board column visibility: {e}"))?;
    }
    Ok(())
}

fn ensure_project_document_columns(conn: &Connection) -> Result<(), String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(project_documents)")
        .map_err(|e| e.to_string())?;
    let column_names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    if !column_names.iter().any(|name| name == "epic_id") {
        conn.execute("ALTER TABLE project_documents ADD COLUMN epic_id TEXT", [])
            .map_err(|e| format!("Failed to add project_documents.epic_id: {e}"))?;
    }
    if !column_names.iter().any(|name| name == "sprint_id") {
        conn.execute("ALTER TABLE project_documents ADD COLUMN sprint_id TEXT", [])
            .map_err(|e| format!("Failed to add project_documents.sprint_id: {e}"))?;
    }
    if !column_names.iter().any(|name| name == "is_pinned") {
        conn.execute(
            "ALTER TABLE project_documents ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(|e| format!("Failed to add project_documents.is_pinned: {e}"))?;
    }
    Ok(())
}

fn ensure_issue_archived_column(conn: &Connection) -> Result<(), String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(issues)")
        .map_err(|e| e.to_string())?;
    let column_names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    if !column_names.iter().any(|name| name == "archived_at") {
        conn.execute("ALTER TABLE issues ADD COLUMN archived_at TEXT", [])
            .map_err(|e| format!("Failed to add issues.archived_at: {e}"))?;
    }
    Ok(())
}

fn insert_default_board_columns(conn: &Connection, project_id: &str) -> Result<(), String> {
    for (position, status) in ["todo", "in_progress", "in_review", "done"]
        .iter()
        .enumerate()
    {
        conn.execute(
            "INSERT OR IGNORE INTO project_board_columns (project_id, status, name, position)
             VALUES (?1, ?2, NULL, ?3)",
            params![project_id, status, position as i64],
        )
        .map_err(|e| format!("Failed to create default board columns: {e}"))?;
    }
    Ok(())
}

fn ensure_default_board_columns(conn: &Connection) -> Result<(), String> {
    let project_ids = {
        let mut stmt = conn
            .prepare("SELECT id FROM projects")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        rows
    };

    for project_id in project_ids {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM project_board_columns WHERE project_id = ?1",
                params![project_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if count == 0 {
            insert_default_board_columns(conn, &project_id)?;
        }
    }
    Ok(())
}

fn seed_demo_data(conn: &Connection) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    let members = vec![
        (
            "u-1",
            "林知远 (Alex Lin)",
            "alex.lin@taskstracer.dev",
            "Product Owner",
            "#2563EB",
        ),
        (
            "u-2",
            "陈思琪 (Siqi Chen)",
            "siqi.chen@taskstracer.dev",
            "Tech Lead",
            "#7C3AED",
        ),
        (
            "u-3",
            "周明轩 (Ming Zhou)",
            "ming.zhou@taskstracer.dev",
            "Rust Engineer",
            "#0D9488",
        ),
        (
            "u-4",
            "苏婉清 (Wanqing Su)",
            "wanqing.su@taskstracer.dev",
            "Frontend Lead",
            "#D97706",
        ),
        (
            "u-5",
            "赵嘉豪 (Jiahao Zhao)",
            "jiahao.zhao@taskstracer.dev",
            "QA & DevOps",
            "#E11D48",
        ),
    ];

    for (id, name, email, role, color) in members {
        tx.execute(
            "INSERT INTO members (id, name, email, role, avatar_color, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, name, email, role, color, "2026-12-01T09:00:00Z"],
        )
        .map_err(|e| e.to_string())?;
    }

    // Two realistic projects
    tx.execute(
        "INSERT INTO projects (id, key, name, description, category, lead_id, next_issue_num, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            "p-tt",
            "TT",
            "TasksTracer Desktop Core",
            "基于 Tauri v2 + Rust + Vue 3 构建的本地优先敏捷研发项目管理与缺陷追踪平台",
            "Software",
            "u-2",
            14,
            "2026-12-01T09:05:00Z",
            "2026-12-20T08:30:00Z"
        ],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO projects (id, key, name, description, category, lead_id, next_issue_num, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            "p-ops",
            "OPS",
            "CI/CD & Release Pipeline",
            "跨平台自动化构建流水线、签名分发与性能监控基础设施",
            "Infrastructure",
            "u-5",
            4,
            "2026-12-03T10:00:00Z",
            "2026-12-19T17:00:00Z"
        ],
    )
    .map_err(|e| e.to_string())?;

    // Sprints for TT
    let sprints = vec![
        (
            "sp-1",
            "p-tt",
            "Sprint 1 — 核心存储与模型架构",
            "完成 SQLite 持久化层、多项目隔离与基础 Issue CRUD 接口",
            "completed",
            Some("2026-12-01"),
            Some("2026-12-10"),
            Some("2026-12-10T18:00:00Z"),
            "2026-12-01T09:10:00Z",
        ),
        (
            "sp-2",
            "p-tt",
            "Sprint 2 — 敏捷看板与工时审计引擎",
            "交付拖拽看板、Sprint 规划、燃尽图报表与工作日志审计追踪",
            "active",
            Some("2026-12-11"),
            Some("2026-12-25"),
            None,
            "2026-12-11T09:00:00Z",
        ),
        (
            "sp-3",
            "p-tt",
            "Sprint 3 — 快捷键体系与自动化规则",
            "支持自定义状态流转校验、批量操作与通知提醒",
            "planned",
            Some("2026-12-26"),
            Some("2027-01-08"),
            None,
            "2026-12-15T11:00:00Z",
        ),
        (
            "sp-ops-1",
            "p-ops",
            "OPS Sprint 1 — Windows & macOS 签名打包",
            "实现 GitHub Actions 多端自动编译构建与安装包校验",
            "active",
            Some("2026-12-12"),
            Some("2026-12-26"),
            None,
            "2026-12-12T09:00:00Z",
        ),
    ];

    for (id, pid, name, goal, status, start, end, comp, created) in sprints {
        tx.execute(
            "INSERT INTO sprints (id, project_id, name, goal, status, start_date, end_date, completed_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![id, pid, name, goal, status, start, end, comp, created],
        )
        .map_err(|e| e.to_string())?;
    }

    // Seed Issues for TT & OPS
    #[allow(clippy::type_complexity)]
    let seed_issues: Vec<(
        &str, &str, &str, &str, &str, &str, &str, &str,
        Option<&str>, Option<&str>, Option<&str>, Option<&str>,
        Option<i64>, f64, f64, &str, &str, Option<&str>, i64, Option<&str>, &str, &str,
    )> = vec![
        (
            "iss-1", "p-tt", "TT-1",
            "敏捷研发核心引擎与看板工作流 (Agile Core Epic)",
            "构建支持 Epic -> Story/Task/Bug -> Subtask 多层级关联的敏捷追踪体系，覆盖看板流转与迭代规划。",
            "epic", "in_progress", "highest",
            Some("u-1"), Some("u-1"), None, None,
            Some(21), 40.0, 18.5, r#"["epic","architecture"]"#, "Product", Some("2026-12-30"), 1, None,
            "2026-12-01T10:00:00Z", "2026-12-18T14:00:00Z",
        ),
        (
            "iss-2", "p-tt", "TT-2",
            "数据可视化报表与效能洞察 (Analytics Epic)",
            "提供燃尽图、状态分布、成员负载与工时消耗对比，帮助团队识别研发瓶颈。",
            "epic", "in_progress", "high",
            Some("u-2"), Some("u-1"), None, None,
            Some(13), 24.0, 9.0, r#"["epic","analytics"]"#, "UI/UX", Some("2027-01-05"), 2, None,
            "2026-12-02T10:00:00Z", "2026-12-19T11:00:00Z",
        ),
        (
            "iss-3", "p-tt", "TT-3",
            "设计并实现 SQLite WAL 高并发本地存储层",
            "使用 rusqlite bundled 模式管理项目、迭代、问题、评论、工时与审计流水，支持外键级联删除与事务导入导出。",
            "story", "done", "highest",
            Some("u-3"), Some("u-2"), Some("sp-2"), Some("iss-1"),
            Some(8), 12.0, 11.5, r#"["rust","sqlite","storage"]"#, "Rust Core", Some("2026-12-14"), 1, Some("done"),
            "2026-12-11T09:30:00Z", "2026-12-14T17:20:00Z",
        ),
        (
            "iss-4", "p-tt", "TT-4",
            "实现看板列拖拽流转与键盘无障碍状态切换",
            "支持在 Todo / In Progress / In Review / Done 列间顺滑拖拽排序，同时提供快捷状态选择器满足无障碍规范。",
            "story", "done", "high",
            Some("u-4"), Some("u-1"), Some("sp-2"), Some("iss-1"),
            Some(5), 10.0, 9.5, r#"["kanban","ux","a11y"]"#, "Frontend", Some("2026-12-16"), 2, Some("done"),
            "2026-12-12T10:15:00Z", "2026-12-16T18:10:00Z",
        ),
        (
            "iss-5", "p-tt", "TT-5",
            "构建问题详情侧边抽屉：子任务拆解、评论与工时记录",
            "在右侧滑出抽屉中聚合展示描述、属性编辑、子任务进度条、预估/已耗工时对比、讨论评论与完整字段变更历史。",
            "story", "in_progress", "highest",
            Some("u-4"), Some("u-1"), Some("sp-2"), Some("iss-1"),
            Some(8), 14.0, 8.5, r#"["drawer","worklog","subtasks"]"#, "Frontend", Some("2026-12-22"), 1, None,
            "2026-12-14T09:00:00Z", "2026-12-20T08:00:00Z",
        ),
        (
            "iss-6", "p-tt", "TT-6",
            "修复快速连续拖拽卡片时列内 position 排序偶发重复的问题",
            "当同一列在 200ms 内连续触发两次状态重排时，需要按目标索引重新归一化列内顺序并持久化到 SQLite。",
            "bug", "in_review", "high",
            Some("u-3"), Some("u-5"), Some("sp-2"), Some("iss-1"),
            Some(3), 4.0, 3.5, r#"["bug","kanban","concurrency"]"#, "Rust Core", Some("2026-12-21"), 1, None,
            "2026-12-17T14:20:00Z", "2026-12-19T19:40:00Z",
        ),
        (
            "iss-7", "p-tt", "TT-7",
            "实现 Sprint 迭代燃尽图与成员工作量分布报表",
            "基于当前活跃 Sprint 的起始日期、总故事点与每日完成进度绘制 SVG 理想燃尽线与实际剩余曲线。",
            "story", "in_progress", "high",
            Some("u-2"), Some("u-1"), Some("sp-2"), Some("iss-2"),
            Some(5), 10.0, 6.0, r#"["charts","burndown","reports"]"#, "UI/UX", Some("2026-12-23"), 2, None,
            "2026-12-15T11:30:00Z", "2026-12-20T09:10:00Z",
        ),
        (
            "iss-8", "p-tt", "TT-8",
            "支持 Ctrl+K 全局命令搜索面板与多维组合过滤器",
            "允许按关键字、问题 Key、经办人、优先级、类型和标签毫秒级检索任意项目中的任务。",
            "task", "todo", "medium",
            Some("u-4"), Some("u-2"), Some("sp-2"), Some("iss-2"),
            Some(3), 6.0, 0.0, r#"["search","shortcut"]"#, "Frontend", Some("2026-12-24"), 1, None,
            "2026-12-16T15:00:00Z", "2026-12-18T10:00:00Z",
        ),
        (
            "iss-9", "p-tt", "TT-9",
            "深色/浅色主题无闪烁切换与中英文双语实时切换",
            "基于语义化 CSS Token 构建高对比度深浅色主题，覆盖所有图表、徽章和弹窗。",
            "task", "in_review", "medium",
            Some("u-4"), Some("u-1"), Some("sp-2"), Some("iss-1"),
            Some(3), 5.0, 4.5, r#"["theme","i18n"]"#, "UI/UX", Some("2026-12-21"), 2, None,
            "2026-12-16T16:00:00Z", "2026-12-19T16:30:00Z",
        ),
        (
            "iss-10", "p-tt", "TT-10",
            "工作空间 JSON 全量备份导出与一键恢复校验",
            "支持将本地 SQLite 数据库完整导出为结构化 JSON 快照文件，并在导入时执行事务级回滚保护。",
            "task", "todo", "high",
            Some("u-3"), Some("u-2"), Some("sp-2"), Some("iss-1"),
            Some(5), 6.0, 1.0, r#"["backup","json","security"]"#, "Rust Core", Some("2026-12-25"), 2, None,
            "2026-12-18T09:20:00Z", "2026-12-19T11:00:00Z",
        ),
        // Subtasks under TT-5
        (
            "iss-11", "p-tt", "TT-11",
            "实现子任务快速创建、勾选完成与进度百分比计算",
            "在父问题详情页直接回车添加子任务并实时联动父任务完成率。",
            "subtask", "done", "medium",
            Some("u-4"), Some("u-4"), Some("sp-2"), Some("iss-5"),
            Some(2), 3.0, 3.0, r#"["subtask"]"#, "Frontend", Some("2026-12-19"), 1, Some("done"),
            "2026-12-15T10:00:00Z", "2026-12-18T17:00:00Z",
        ),
        (
            "iss-12", "p-tt", "TT-12",
            "实现工时进度条超支预警（超出预估工时高亮提示）",
            "当已登记工时超过 Original Estimate 时切换琥珀色/红色视觉提示。",
            "subtask", "in_progress", "medium",
            Some("u-4"), Some("u-2"), Some("sp-2"), Some("iss-5"),
            Some(1), 2.5, 1.5, r#"["worklog","ui"]"#, "UI/UX", Some("2026-12-21"), 2, None,
            "2026-12-18T10:30:00Z", "2026-12-20T08:15:00Z",
        ),
        // Backlog / Planned sprint items
        (
            "iss-13", "p-tt", "TT-13",
            "支持自定义工作流状态流转拦截规则与必填字段检查",
            "当问题流转到 Done 时可配置自动设置解决结果（Resolution）并校验剩余子任务。",
            "story", "backlog", "low",
            Some("u-2"), Some("u-1"), Some("sp-3"), Some("iss-1"),
            Some(5), 8.0, 0.0, r#"["workflow","rules"]"#, "Rust Core", None, 1, None,
            "2026-12-18T15:00:00Z", "2026-12-18T15:00:00Z",
        ),
        // Second project OPS issues
        (
            "iss-ops-1", "p-ops", "OPS-1",
            "配置 Windows MSI / NSIS 安装包构建流水线",
            "集成 cargo tauri build 自动化缓存优化，缩短 CI 构建耗时至 4 分钟以内。",
            "task", "done", "highest",
            Some("u-5"), Some("u-5"), Some("sp-ops-1"), None,
            Some(5), 8.0, 7.5, r#"["ci","windows","installer"]"#, "QA", Some("2026-12-18"), 1, Some("done"),
            "2026-12-12T10:00:00Z", "2026-12-17T18:00:00Z",
        ),
        (
            "iss-ops-2", "p-ops", "OPS-2",
            "增加 Rust SQLite 迁移回归测试套件",
            "针对每次 Schema 升级自动在内存 SQLite 上运行 CRUD 与备份恢复验证。",
            "story", "in_progress", "high",
            Some("u-3"), Some("u-5"), Some("sp-ops-1"), None,
            Some(5), 6.0, 3.0, r#"["testing","sqlite"]"#, "QA", Some("2026-12-23"), 2, None,
            "2026-12-15T14:00:00Z", "2026-12-19T16:00:00Z",
        ),
        (
            "iss-ops-3", "p-ops", "OPS-3",
            "排查高分屏 150% DPI 缩放下图表坐标轴文字对齐偏差",
            "在 Windows 2K 150% 缩放环境下验证 SVG viewBox 与字体渲染清晰度。",
            "bug", "todo", "medium",
            Some("u-4"), Some("u-5"), None, None,
            Some(2), 3.0, 0.0, r#"["dpi","ui"]"#, "Frontend", Some("2026-12-27"), 1, None,
            "2026-12-19T11:00:00Z", "2026-12-19T11:00:00Z",
        ),
    ];

    for row in seed_issues {
        tx.execute(
            "INSERT INTO issues (
                id, project_id, key, title, description, issue_type, status, priority,
                assignee_id, reporter_id, sprint_id, parent_id, story_points,
                estimated_hours, logged_hours, labels_json, component, due_date,
                position, resolution, created_at, updated_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18,
                ?19, ?20, ?21, ?22
            )",
            params![
                row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10,
                row.11, row.12, row.13, row.14, row.15, row.16, row.17, row.18, row.19, row.20,
                row.21
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    // Seed comments
    let comments = vec![
        (
            "cmt-1",
            "iss-5",
            "u-2",
            "子任务进度条与工时统计建议放在详情抽屉右上方概览卡片里，方便一眼看出风险。",
            "2026-12-16T11:20:00Z",
        ),
        (
            "cmt-2",
            "iss-5",
            "u-4",
            "已完成子任务折叠列表与实时完成率联动，正在补充工时超支的视觉高亮状态。",
            "2026-12-19T15:45:00Z",
        ),
        (
            "cmt-3",
            "iss-6",
            "u-3",
            "已定位根因：批量移动列时采用事务批量更新 position 即可彻底消除竞态，PR 已提交待评审。",
            "2026-12-19T19:35:00Z",
        ),
    ];

    for (id, issue_id, author_id, body, ts) in comments {
        tx.execute(
            "INSERT INTO comments (id, issue_id, author_id, body, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![id, issue_id, author_id, body, ts],
        )
        .map_err(|e| e.to_string())?;
    }

    // Seed worklogs
    let worklogs = vec![
        (
            "wl-1",
            "iss-3",
            "u-3",
            6.5,
            "2026-12-12",
            "完成 SQLite 表结构设计与外键级联测试",
            "2026-12-12T18:00:00Z",
        ),
        (
            "wl-2",
            "iss-3",
            "u-3",
            5.0,
            "2026-12-14",
            "封装 Rust Tauri IPC 指令与错误处理",
            "2026-12-14T17:15:00Z",
        ),
        (
            "wl-3",
            "iss-4",
            "u-4",
            9.5,
            "2026-12-16",
            "实现 HTML5 看板拖拽与无障碍状态菜单",
            "2026-12-16T18:00:00Z",
        ),
        (
            "wl-4",
            "iss-5",
            "u-4",
            5.0,
            "2026-12-17",
            "构建问题详情抽屉主体布局与属性即时编辑",
            "2026-12-17T18:30:00Z",
        ),
        (
            "wl-5",
            "iss-5",
            "u-4",
            3.5,
            "2026-12-19",
            "联调评论流、活动历史时间线与工时录入表单",
            "2026-12-19T17:40:00Z",
        ),
        (
            "wl-6",
            "iss-6",
            "u-3",
            3.5,
            "2026-12-19",
            "重现并修复列排序 position 更新问题",
            "2026-12-19T19:30:00Z",
        ),
        (
            "wl-7",
            "iss-7",
            "u-2",
            6.0,
            "2026-12-19",
            "实现 SVG 燃尽图、状态环形统计与负载条形图",
            "2026-12-19T20:00:00Z",
        ),
    ];

    for (id, issue_id, author_id, hours, work_date, desc, ts) in worklogs {
        tx.execute(
            "INSERT INTO worklogs (id, issue_id, author_id, hours, work_date, description, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, issue_id, author_id, hours, work_date, desc, ts],
        )
        .map_err(|e| e.to_string())?;
    }

    // Seed activities
    let activities = vec![
        (
            "act-1",
            "p-tt",
            Some("iss-3"),
            Some("TT-3"),
            "u-3",
            "status_changed",
            Some("status"),
            Some("in_progress"),
            Some("done"),
            "2026-12-14T17:20:00Z",
        ),
        (
            "act-2",
            "p-tt",
            Some("iss-4"),
            Some("TT-4"),
            "u-4",
            "status_changed",
            Some("status"),
            Some("in_review"),
            Some("done"),
            "2026-12-16T18:10:00Z",
        ),
        (
            "act-3",
            "p-tt",
            Some("iss-5"),
            Some("TT-5"),
            "u-4",
            "logged_work",
            Some("logged_hours"),
            Some("5.0h"),
            Some("8.5h"),
            "2026-12-19T17:40:00Z",
        ),
        (
            "act-4",
            "p-tt",
            Some("iss-6"),
            Some("TT-6"),
            "u-3",
            "status_changed",
            Some("status"),
            Some("in_progress"),
            Some("in_review"),
            "2026-12-19T19:40:00Z",
        ),
        (
            "act-5",
            "p-tt",
            Some("iss-9"),
            Some("TT-9"),
            "u-4",
            "status_changed",
            Some("status"),
            Some("in_progress"),
            Some("in_review"),
            "2026-12-19T16:30:00Z",
        ),
        (
            "act-6",
            "p-tt",
            Some("iss-7"),
            Some("TT-7"),
            "u-2",
            "logged_work",
            Some("logged_hours"),
            Some("0.0h"),
            Some("6.0h"),
            "2026-12-19T20:00:00Z",
        ),
    ];

    for (id, pid, iid, ikey, actor, action, field, old_v, new_v, ts) in activities {
        tx.execute(
            "INSERT INTO activities (id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![id, pid, iid, ikey, actor, action, field, old_v, new_v, ts],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

fn map_issue_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Issue> {
    let labels_raw: String = row.get(15)?;
    let labels: Vec<String> = serde_json::from_str(&labels_raw).unwrap_or_default();
    Ok(Issue {
        id: row.get(0)?,
        project_id: row.get(1)?,
        key: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        issue_type: row.get(5)?,
        status: row.get(6)?,
        priority: row.get(7)?,
        assignee_id: row.get(8)?,
        reporter_id: row.get(9)?,
        sprint_id: row.get(10)?,
        parent_id: row.get(11)?,
        story_points: row.get(12)?,
        estimated_hours: row.get(13)?,
        logged_hours: row.get(14)?,
        labels,
        component: row.get(16)?,
        due_date: row.get(17)?,
        position: row.get(18)?,
        resolution: row.get(19)?,
        created_at: row.get(20)?,
        updated_at: row.get(21)?,
        archived_at: row.get(22)?,
    })
}

fn record_activity(
    conn: &Connection,
    project_id: &str,
    issue_id: Option<&str>,
    issue_key: Option<&str>,
    actor_id: &str,
    action: &str,
    field_name: Option<&str>,
    old_value: Option<&str>,
    new_value: Option<&str>,
) -> Result<(), String> {
    let id = format!("act-{}", Uuid::new_v4());
    let ts = now_iso();
    conn.execute(
        "INSERT INTO activities (id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, ts],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_members(conn: &Connection) -> Result<Vec<Member>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, email, role, avatar_color, created_at FROM members ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Member {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                role: r.get(3)?,
                avatar_color: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn create_member(conn: &Connection, input: CreateMemberInput) -> Result<Member, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Member name cannot be empty".into());
    }
    let id = format!("u-{}", Uuid::new_v4());
    let ts = now_iso();
    let color = input.avatar_color.unwrap_or_else(|| "#2563EB".to_string());
    conn.execute(
        "INSERT INTO members (id, name, email, role, avatar_color, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, name, input.email.trim(), input.role.trim(), color, ts],
    )
    .map_err(|e| e.to_string())?;
    Ok(Member {
        id,
        name,
        email: input.email.trim().to_string(),
        role: input.role.trim().to_string(),
        avatar_color: color,
        created_at: ts,
    })
}

pub fn update_member(conn: &Connection, input: UpdateMemberInput) -> Result<Member, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Member name cannot be empty".into());
    }

    let changed = conn
        .execute(
            "UPDATE members SET name = ?1, email = ?2, role = ?3, avatar_color = ?4 WHERE id = ?5",
            params![
                name,
                input.email.trim(),
                input.role.trim(),
                input.avatar_color,
                input.id
            ],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("Member not found".into());
    }

    conn.query_row(
        "SELECT id, name, email, role, avatar_color, created_at FROM members WHERE id = ?1",
        params![input.id],
        |r| {
            Ok(Member {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                role: r.get(3)?,
                avatar_color: r.get(4)?,
                created_at: r.get(5)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn delete_member(conn: &Connection, member_id: &str) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let count: i64 = tx
        .query_row("SELECT COUNT(*) FROM members", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count <= 1 {
        return Err("At least one member must remain".into());
    }

    let updated_at = now_iso();
    tx.execute(
        "UPDATE projects SET lead_id = NULL, updated_at = ?1 WHERE lead_id = ?2",
        params![updated_at, member_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE project_documents SET author_id = NULL WHERE author_id = ?1",
        params![member_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE issues
         SET assignee_id = CASE WHEN assignee_id = ?1 THEN NULL ELSE assignee_id END,
             reporter_id = CASE WHEN reporter_id = ?1 THEN NULL ELSE reporter_id END,
             updated_at = ?2
         WHERE assignee_id = ?1 OR reporter_id = ?1",
        params![member_id, updated_at],
    )
    .map_err(|e| e.to_string())?;

    let changed = tx
        .execute("DELETE FROM members WHERE id = ?1", params![member_id])
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("Member not found".into());
    }

    tx.commit().map_err(|e| e.to_string())
}

fn list_project_member_ids(conn: &Connection, project_id: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT member_id FROM project_members WHERE project_id = ?1 ORDER BY added_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![project_id], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string());
    rows
}

fn get_project(conn: &Connection, project_id: &str) -> Result<Project, String> {
    list_projects(conn)?
        .into_iter()
        .find(|project| project.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))
}

pub fn list_projects(conn: &Connection) -> Result<Vec<Project>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, key, name, description, category, lead_id, next_issue_num, created_at, updated_at
             FROM projects ORDER BY created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Project {
                id: r.get(0)?,
                key: r.get(1)?,
                name: r.get(2)?,
                description: r.get(3)?,
                category: r.get(4)?,
                lead_id: r.get(5)?,
                member_ids: Vec::new(),
                next_issue_num: r.get(6)?,
                created_at: r.get(7)?,
                updated_at: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut projects = rows
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    for project in &mut projects {
        project.member_ids = list_project_member_ids(conn, &project.id)?;
    }

    Ok(projects)
}

pub fn list_project_board_columns(
    conn: &Connection,
    project_id: &str,
) -> Result<Vec<BoardColumn>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT project_id, status, name, color, is_visible, position
             FROM project_board_columns
             WHERE project_id = ?1
             ORDER BY position ASC, status ASC",
        )
        .map_err(|e| e.to_string())?;
    let columns = stmt
        .query_map(params![project_id], |row| {
            Ok(BoardColumn {
                project_id: row.get(0)?,
                status: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                is_visible: row.get(4)?,
                position: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(columns)
}

pub fn list_board_columns(conn: &Connection) -> Result<Vec<BoardColumn>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT project_id, status, name, color, is_visible, position
             FROM project_board_columns
             ORDER BY project_id ASC, position ASC, status ASC",
        )
        .map_err(|e| e.to_string())?;
    let columns = stmt
        .query_map([], |row| {
            Ok(BoardColumn {
                project_id: row.get(0)?,
                status: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                is_visible: row.get(4)?,
                position: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(columns)
}

pub fn create_project(conn: &Connection, input: CreateProjectInput) -> Result<Project, String> {
    let key: String = input
        .key
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if key.len() < 2 || key.len() > 8 {
        return Err("Project key must be 2-8 alphanumeric characters (e.g. TT, CORE)".into());
    }
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Project name cannot be empty".into());
    }

    let id = format!("p-{}", Uuid::new_v4());
    let ts = now_iso();
    let lead_id = input.lead_id.filter(|value| !value.trim().is_empty());
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO projects (id, key, name, description, category, lead_id, next_issue_num, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?7)",
        params![id, key, name, input.description.trim(), input.category.trim(), lead_id, ts],
    )
    .map_err(|e| format!("Failed to create project (key may already exist): {e}"))?;

    if let Some(member_id) = &lead_id {
        tx.execute(
            "INSERT INTO project_members (project_id, member_id, added_at) VALUES (?1, ?2, ?3)",
            params![id, member_id, ts],
        )
        .map_err(|e| format!("Failed to add project lead as member: {e}"))?;
    }

    insert_default_board_columns(&tx, &id)?;
    tx.commit().map_err(|e| e.to_string())?;
    get_project(conn, &id)
}

pub fn create_board_column(
    conn: &Connection,
    project_id: &str,
    name: &str,
) -> Result<BoardColumn, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Column name cannot be empty".into());
    }
    if name.chars().count() > 40 {
        return Err("Column name cannot exceed 40 characters".into());
    }

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let done_position: Option<i64> = tx
        .query_row(
            "SELECT position FROM project_board_columns
             WHERE project_id = ?1 AND status = 'done'",
            params![project_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let position = if let Some(done_position) = done_position {
        done_position
    } else {
        tx.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1
             FROM project_board_columns WHERE project_id = ?1",
            params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?
    };

    tx.execute(
        "UPDATE project_board_columns
         SET position = position + 1
         WHERE project_id = ?1 AND position >= ?2",
        params![project_id, position],
    )
    .map_err(|e| e.to_string())?;

    let status = format!("custom-{}", Uuid::new_v4());
    tx.execute(
        "INSERT INTO project_board_columns (project_id, status, name, position)
         VALUES (?1, ?2, ?3, ?4)",
        params![project_id, status, name, position],
    )
    .map_err(|e| format!("Failed to create board column: {e}"))?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(BoardColumn {
        project_id: project_id.to_string(),
        status,
        name: Some(name.to_string()),
        color: None,
        is_visible: true,
        position,
    })
}

pub fn set_board_column_color(
    conn: &Connection,
    project_id: &str,
    status: &str,
    color: Option<&str>,
) -> Result<BoardColumn, String> {
    if let Some(value) = color {
        if value.len() != 7
            || !value.starts_with('#')
            || !value[1..]
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        {
            return Err("Board column color must be a six-digit hex value".into());
        }
    }

    let changed = conn
        .execute(
            "UPDATE project_board_columns SET color = ?1
             WHERE project_id = ?2 AND status = ?3",
            params![color, project_id, status],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!("Board column not found: {status}"));
    }

    list_project_board_columns(conn, project_id)?
        .into_iter()
        .find(|column| column.status == status)
        .ok_or_else(|| format!("Board column not found after color update: {status}"))
}

pub fn set_board_column_visibility(
    conn: &Connection,
    project_id: &str,
    status: &str,
    is_visible: bool,
) -> Result<BoardColumn, String> {
    let changed = conn
        .execute(
            "UPDATE project_board_columns SET is_visible = ?1
             WHERE project_id = ?2 AND status = ?3",
            params![is_visible, project_id, status],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!("Board column not found: {status}"));
    }

    list_project_board_columns(conn, project_id)?
        .into_iter()
        .find(|column| column.status == status)
        .ok_or_else(|| format!("Board column not found after visibility update: {status}"))
}

pub fn reorder_board_columns(
    conn: &Connection,
    project_id: &str,
    ordered_statuses: &[String],
) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let columns = list_project_board_columns(&tx, project_id)?;
    if columns.is_empty() {
        return Err(format!("No board columns found for project: {project_id}"));
    }
    if ordered_statuses.len() != columns.len()
        || ordered_statuses
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != ordered_statuses.len()
        || columns
            .iter()
            .any(|column| !ordered_statuses.contains(&column.status))
    {
        return Err("Column order must contain each project column exactly once".into());
    }

    for (position, status) in ordered_statuses.iter().enumerate() {
        tx.execute(
            "UPDATE project_board_columns SET position = ?1
             WHERE project_id = ?2 AND status = ?3",
            params![position as i64, project_id, status],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

pub fn rename_board_column(
    conn: &Connection,
    project_id: &str,
    status: &str,
    name: &str,
) -> Result<BoardColumn, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Column name cannot be empty".into());
    }
    if name.chars().count() > 40 {
        return Err("Column name cannot exceed 40 characters".into());
    }

    let changed = conn
        .execute(
            "UPDATE project_board_columns SET name = ?1
             WHERE project_id = ?2 AND status = ?3",
            params![name, project_id, status],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!("Board column not found: {status}"));
    }

    list_project_board_columns(conn, project_id)?
        .into_iter()
        .find(|column| column.status == status)
        .ok_or_else(|| format!("Board column not found after update: {status}"))
}

pub fn delete_board_column(
    conn: &Connection,
    project_id: &str,
    status: &str,
) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let issue_count: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM issues WHERE project_id = ?1 AND status = ?2 AND archived_at IS NULL",
            params![project_id, status],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if issue_count > 0 {
        return Err(format!(
            "Cannot delete this column while it contains {issue_count} issue(s)"
        ));
    }
    if status == "done" {
        return Err("The Done column is required and cannot be deleted".into());
    }

    let column_count: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM project_board_columns WHERE project_id = ?1",
            params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if column_count <= 1 {
        return Err("At least one board column must remain".into());
    }

    let changed = tx
        .execute(
            "DELETE FROM project_board_columns WHERE project_id = ?1 AND status = ?2",
            params![project_id, status],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!("Board column not found: {status}"));
    }

    for (position, column) in list_project_board_columns(&tx, project_id)?
        .iter()
        .enumerate()
    {
        tx.execute(
            "UPDATE project_board_columns SET position = ?1
             WHERE project_id = ?2 AND status = ?3",
            params![position as i64, project_id, column.status],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())
}

pub fn update_project(conn: &Connection, input: UpdateProjectInput) -> Result<Project, String> {
    let ts = now_iso();
    let lead = input.lead_id.filter(|s| !s.trim().is_empty());
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let changed = tx
        .execute(
        "UPDATE projects SET name = ?1, description = ?2, category = ?3, lead_id = ?4, updated_at = ?5 WHERE id = ?6",
        params![input.name.trim(), input.description.trim(), input.category.trim(), lead, ts, input.id],
    )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err(format!("Project not found: {}", input.id));
    }

    if let Some(member_id) = &lead {
        tx.execute(
            "INSERT OR IGNORE INTO project_members (project_id, member_id, added_at) VALUES (?1, ?2, ?3)",
            params![input.id, member_id, ts],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    get_project(conn, &input.id)
}

pub fn add_project_member(
    conn: &Connection,
    project_id: &str,
    member_id: &str,
) -> Result<Project, String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let updated_at = now_iso();
    tx.execute(
        "INSERT OR IGNORE INTO project_members (project_id, member_id, added_at) VALUES (?1, ?2, ?3)",
        params![project_id, member_id, updated_at],
    )
    .map_err(|e| format!("Failed to add project member: {e}"))?;
    tx.execute(
        "UPDATE projects SET updated_at = ?1 WHERE id = ?2",
        params![updated_at, project_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    get_project(conn, project_id)
}

pub fn remove_project_member(
    conn: &Connection,
    project_id: &str,
    member_id: &str,
) -> Result<Project, String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let project_exists: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1)",
            params![project_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if !project_exists {
        return Err(format!("Project not found: {project_id}"));
    }

    tx.execute(
        "DELETE FROM project_members WHERE project_id = ?1 AND member_id = ?2",
        params![project_id, member_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE projects
         SET lead_id = CASE WHEN lead_id = ?2 THEN NULL ELSE lead_id END,
             updated_at = ?3
         WHERE id = ?1",
        params![project_id, member_id, now_iso()],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    get_project(conn, project_id)
}

pub fn delete_project(conn: &Connection, project_id: &str) -> Result<(), String> {
    conn.execute(
        "DELETE FROM activities WHERE project_id = ?1",
        params![project_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM projects WHERE id = ?1", params![project_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_sprints(conn: &Connection, project_id: Option<&str>) -> Result<Vec<Sprint>, String> {
    let sql = if project_id.is_some() {
        "SELECT id, project_id, name, goal, status, start_date, end_date, completed_at, created_at
         FROM sprints WHERE project_id = ?1 ORDER BY created_at ASC"
    } else {
        "SELECT id, project_id, name, goal, status, start_date, end_date, completed_at, created_at
         FROM sprints ORDER BY created_at ASC"
    };
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let mapper = |r: &rusqlite::Row<'_>| {
        Ok(Sprint {
            id: r.get(0)?,
            project_id: r.get(1)?,
            name: r.get(2)?,
            goal: r.get(3)?,
            status: r.get(4)?,
            start_date: r.get(5)?,
            end_date: r.get(6)?,
            completed_at: r.get(7)?,
            created_at: r.get(8)?,
        })
    };
    let rows = if let Some(pid) = project_id {
        stmt.query_map(params![pid], mapper)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    } else {
        stmt.query_map([], mapper)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    };
    rows.map_err(|e| e.to_string())
}

pub fn create_sprint(conn: &Connection, input: CreateSprintInput) -> Result<Sprint, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Sprint name cannot be empty".into());
    }
    let id = format!("sp-{}", Uuid::new_v4());
    let ts = now_iso();
    let start_date = input.start_date.filter(|s| !s.trim().is_empty());
    let end_date = input.end_date.filter(|s| !s.trim().is_empty());
    conn.execute(
        "INSERT INTO sprints (id, project_id, name, goal, status, start_date, end_date, completed_at, created_at)
         VALUES (?1, ?2, ?3, ?4, 'planned', ?5, ?6, NULL, ?7)",
        params![id, input.project_id, name, input.goal.trim(), start_date, end_date, ts],
    )
    .map_err(|e| e.to_string())?;

    Ok(Sprint {
        id,
        project_id: input.project_id,
        name,
        goal: input.goal.trim().to_string(),
        status: "planned".into(),
        start_date,
        end_date,
        completed_at: None,
        created_at: ts,
    })
}

pub fn update_sprint(conn: &Connection, input: UpdateSprintInput) -> Result<Sprint, String> {
    let existing: Sprint = conn
        .query_row(
            "SELECT id, project_id, name, goal, status, start_date, end_date, completed_at, created_at FROM sprints WHERE id = ?1",
            params![input.id],
            |r| {
                Ok(Sprint {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    name: r.get(2)?,
                    goal: r.get(3)?,
                    status: r.get(4)?,
                    start_date: r.get(5)?,
                    end_date: r.get(6)?,
                    completed_at: r.get(7)?,
                    created_at: r.get(8)?,
                })
            },
        )
        .map_err(|e| format!("Sprint not found: {e}"))?;

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let actor = input.actor_id.unwrap_or_else(|| "u-1".to_string());

    // Enforce at most 1 active sprint per project when starting a sprint
    if input.status == "active" && existing.status != "active" {
        let active_count: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM sprints WHERE project_id = ?1 AND status = 'active' AND id != ?2",
                params![existing.project_id, existing.id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if active_count > 0 {
            return Err("Another sprint is already active in this project. Complete it before starting a new sprint.".into());
        }
        record_activity(
            &tx,
            &existing.project_id,
            None,
            None,
            &actor,
            "sprint_started",
            Some("sprint"),
            Some(&existing.status),
            Some(&input.name),
        )?;
    }

    let mut completed_at = existing.completed_at.clone();
    if input.status == "completed" && existing.status != "completed" {
        completed_at = Some(now_iso());
        let target_sprint = input
            .move_unfinished_to_sprint_id
            .filter(|s| !s.trim().is_empty());
        // Move unfinished non-subtask issues to target sprint or backlog (None)
        tx.execute(
            "UPDATE issues SET sprint_id = ?1, updated_at = ?2
             WHERE sprint_id = ?3 AND status != 'done'",
            params![target_sprint, now_iso(), existing.id],
        )
        .map_err(|e| e.to_string())?;

        record_activity(
            &tx,
            &existing.project_id,
            None,
            None,
            &actor,
            "sprint_completed",
            Some("sprint"),
            Some("active"),
            Some(&input.name),
        )?;
    }

    let start_date = input.start_date.filter(|s| !s.trim().is_empty());
    let end_date = input.end_date.filter(|s| !s.trim().is_empty());

    tx.execute(
        "UPDATE sprints SET name = ?1, goal = ?2, status = ?3, start_date = ?4, end_date = ?5, completed_at = ?6 WHERE id = ?7",
        params![input.name.trim(), input.goal.trim(), input.status, start_date, end_date, completed_at, existing.id],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;

    Ok(Sprint {
        id: existing.id,
        project_id: existing.project_id,
        name: input.name.trim().to_string(),
        goal: input.goal.trim().to_string(),
        status: input.status,
        start_date,
        end_date,
        completed_at,
        created_at: existing.created_at,
    })
}

pub fn delete_sprint(conn: &Connection, sprint_id: &str) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE issues SET sprint_id = NULL WHERE sprint_id = ?1",
        params![sprint_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE project_documents SET sprint_id = NULL WHERE sprint_id = ?1",
        params![sprint_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM sprints WHERE id = ?1", params![sprint_id])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_issues(conn: &Connection, project_id: Option<&str>) -> Result<Vec<Issue>, String> {
    let select_cols =
        "SELECT id, project_id, key, title, description, issue_type, status, priority,
                       assignee_id, reporter_id, sprint_id, parent_id, story_points,
                       estimated_hours, logged_hours, labels_json, component, due_date,
                       position, resolution, created_at, updated_at, archived_at FROM issues";
    let sql = if project_id.is_some() {
        format!("{select_cols} WHERE project_id = ?1 ORDER BY position ASC, created_at DESC")
    } else {
        format!("{select_cols} ORDER BY position ASC, created_at DESC")
    };
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = if let Some(pid) = project_id {
        stmt.query_map(params![pid], map_issue_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    } else {
        stmt.query_map([], map_issue_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    };
    rows.map_err(|e| e.to_string())
}

pub fn get_issue(conn: &Connection, issue_id: &str) -> Result<Issue, String> {
    conn.query_row(
        "SELECT id, project_id, key, title, description, issue_type, status, priority,
                assignee_id, reporter_id, sprint_id, parent_id, story_points,
                estimated_hours, logged_hours, labels_json, component, due_date,
                position, resolution, created_at, updated_at, archived_at
         FROM issues WHERE id = ?1",
        params![issue_id],
        map_issue_row,
    )
    .map_err(|e| format!("Issue not found: {e}"))
}

pub fn create_issue(conn: &Connection, input: CreateIssueInput) -> Result<Issue, String> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err("Issue title cannot be empty".into());
    }

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let (proj_key, next_num): (String, i64) = tx
        .query_row(
            "SELECT key, next_issue_num FROM projects WHERE id = ?1",
            params![input.project_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| format!("Target project not found: {e}"))?;

    let issue_key = format!("{proj_key}-{next_num}");
    tx.execute(
        "UPDATE projects SET next_issue_num = ?1, updated_at = ?2 WHERE id = ?3",
        params![next_num + 1, now_iso(), input.project_id],
    )
    .map_err(|e| e.to_string())?;

    let max_pos: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(position), 0) FROM issues WHERE project_id = ?1 AND status = ?2",
            params![input.project_id, input.status],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let id = format!("iss-{}", Uuid::new_v4());
    let ts = now_iso();
    let labels_json = serde_json::to_string(&input.labels).unwrap_or_else(|_| "[]".into());
    let resolution = if input.status == "done" {
        Some("done".to_string())
    } else {
        None
    };

    let assignee = input.assignee_id.filter(|s| !s.trim().is_empty());
    let reporter = input
        .reporter_id
        .filter(|s| !s.trim().is_empty())
        .or_else(|| Some("u-1".to_string()));
    let sprint = input.sprint_id.filter(|s| !s.trim().is_empty());
    let parent = input.parent_id.filter(|s| !s.trim().is_empty());
    let due_date = input.due_date.filter(|s| !s.trim().is_empty());

    tx.execute(
        "INSERT INTO issues (
            id, project_id, key, title, description, issue_type, status, priority,
            assignee_id, reporter_id, sprint_id, parent_id, story_points,
            estimated_hours, logged_hours, labels_json, component, due_date,
            position, resolution, created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            ?9, ?10, ?11, ?12, ?13,
            ?14, 0.0, ?15, ?16, ?17,
            ?18, ?19, ?20, ?20
        )",
        params![
            id,
            input.project_id,
            issue_key,
            title,
            input.description,
            input.issue_type,
            input.status,
            input.priority,
            assignee,
            reporter,
            sprint,
            parent,
            input.story_points,
            input.estimated_hours.max(0.0),
            labels_json,
            input.component.trim(),
            due_date,
            max_pos + 1,
            resolution,
            ts
        ],
    )
    .map_err(|e| e.to_string())?;

    let actor = reporter.clone().unwrap_or_else(|| "u-1".to_string());
    record_activity(
        &tx,
        &input.project_id,
        Some(&id),
        Some(&issue_key),
        &actor,
        "created",
        None,
        None,
        Some(&title),
    )?;

    tx.commit().map_err(|e| e.to_string())?;
    get_issue(conn, &id)
}

pub fn update_issue(conn: &Connection, input: UpdateIssueInput) -> Result<Issue, String> {
    let current = get_issue(conn, &input.id)?;
    if current.archived_at.is_some() {
        return Err("Archived issues are read-only and cannot be modified".into());
    }
    let actor = input.actor_id.clone().unwrap_or_else(|| "u-1".to_string());

    let new_title = input
        .title
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| current.title.clone());
    let new_desc = input
        .description
        .clone()
        .unwrap_or_else(|| current.description.clone());
    let new_type = input
        .issue_type
        .clone()
        .unwrap_or_else(|| current.issue_type.clone());
    let new_status = input
        .status
        .clone()
        .unwrap_or_else(|| current.status.clone());
    let new_priority = input
        .priority
        .clone()
        .unwrap_or_else(|| current.priority.clone());
    let new_assignee = opt_str_patch(current.assignee_id.clone(), &input.assignee_id);
    let new_sprint = opt_str_patch(current.sprint_id.clone(), &input.sprint_id);
    let new_parent = opt_str_patch(current.parent_id.clone(), &input.parent_id);
    let new_points = match input.story_points {
        None => current.story_points,
        Some(v) if v < 0 => None,
        Some(v) => Some(v),
    };
    let new_est = input
        .estimated_hours
        .map(|h| h.max(0.0))
        .unwrap_or(current.estimated_hours);
    let new_labels = input
        .labels
        .clone()
        .unwrap_or_else(|| current.labels.clone());
    let new_component = input
        .component
        .as_ref()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| current.component.clone());
    let new_due = opt_str_patch(current.due_date.clone(), &input.due_date);
    let new_pos = input.position.unwrap_or(current.position);
    let new_resolution = if input.resolution.is_some() {
        opt_str_patch(current.resolution.clone(), &input.resolution)
    } else if new_status == "done" && current.status != "done" {
        Some("done".to_string())
    } else if new_status != "done" && current.status == "done" {
        None
    } else {
        current.resolution.clone()
    };

    let labels_json = serde_json::to_string(&new_labels).unwrap_or_else(|_| "[]".into());
    let ts = now_iso();

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE issues SET
            title = ?1, description = ?2, issue_type = ?3, status = ?4, priority = ?5,
            assignee_id = ?6, sprint_id = ?7, parent_id = ?8, story_points = ?9,
            estimated_hours = ?10, labels_json = ?11, component = ?12, due_date = ?13,
            position = ?14, resolution = ?15, updated_at = ?16
         WHERE id = ?17",
        params![
            new_title,
            new_desc,
            new_type,
            new_status,
            new_priority,
            new_assignee,
            new_sprint,
            new_parent,
            new_points,
            new_est,
            labels_json,
            new_component,
            new_due,
            new_pos,
            new_resolution,
            ts,
            current.id
        ],
    )
    .map_err(|e| e.to_string())?;

    // Audit field changes
    if new_status != current.status {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "status_changed",
            Some("status"),
            Some(&current.status),
            Some(&new_status),
        )?;
    }
    if new_priority != current.priority {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "priority_changed",
            Some("priority"),
            Some(&current.priority),
            Some(&new_priority),
        )?;
    }
    if new_assignee != current.assignee_id {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "assignee_changed",
            Some("assignee"),
            current.assignee_id.as_deref(),
            new_assignee.as_deref(),
        )?;
    }
    if new_sprint != current.sprint_id {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "sprint_changed",
            Some("sprint"),
            current.sprint_id.as_deref(),
            new_sprint.as_deref(),
        )?;
    }
    if new_title != current.title {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "updated",
            Some("title"),
            Some(&current.title),
            Some(&new_title),
        )?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    get_issue(conn, &current.id)
}

pub fn move_and_reorder_issue(
    conn: &Connection,
    issue_id: &str,
    target_status: &str,
    ordered_issue_ids: &[String],
    actor_id: Option<String>,
) -> Result<Issue, String> {
    let current = get_issue(conn, issue_id)?;
    if current.archived_at.is_some() {
        return Err("Archived issues are read-only and cannot be modified".into());
    }
    let actor = actor_id.unwrap_or_else(|| "u-1".to_string());
    let ts = now_iso();
    let new_resolution = if target_status == "done" && current.status != "done" {
        Some("done".to_string())
    } else if target_status != "done" && current.status == "done" {
        None
    } else {
        current.resolution.clone()
    };

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE issues SET status = ?1, resolution = ?2, updated_at = ?3 WHERE id = ?4",
        params![target_status, new_resolution, ts, issue_id],
    )
    .map_err(|e| e.to_string())?;

    for (idx, id) in ordered_issue_ids.iter().enumerate() {
        tx.execute(
            "UPDATE issues SET position = ?1 WHERE id = ?2",
            params![(idx as i64) + 1, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if target_status != current.status {
        record_activity(
            &tx,
            &current.project_id,
            Some(&current.id),
            Some(&current.key),
            &actor,
            "status_changed",
            Some("status"),
            Some(&current.status),
            Some(target_status),
        )?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    get_issue(conn, issue_id)
}

pub fn archive_issue(
    conn: &Connection,
    issue_id: &str,
    actor_id: Option<String>,
) -> Result<Issue, String> {
    let current = get_issue(conn, issue_id)?;
    if current.archived_at.is_some() {
        return Ok(current);
    }
    let actor = actor_id.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "u-1".to_string());
    let ts = now_iso();

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE issues SET archived_at = ?1, updated_at = ?1 WHERE id = ?2",
        params![ts, issue_id],
    )
    .map_err(|e| e.to_string())?;
    record_activity(
        &tx,
        &current.project_id,
        Some(&current.id),
        Some(&current.key),
        &actor,
        "archived",
        Some("archived_at"),
        None,
        Some("Archived"),
    )?;
    tx.commit().map_err(|e| e.to_string())?;
    get_issue(conn, issue_id)
}

pub fn get_issue_detail(conn: &Connection, issue_id: &str) -> Result<IssueDetailPayload, String> {
    let issue = get_issue(conn, issue_id)?;

    // Subtasks / child issues
    let mut sub_stmt = conn
        .prepare(
            "SELECT id, project_id, key, title, description, issue_type, status, priority,
                    assignee_id, reporter_id, sprint_id, parent_id, story_points,
                    estimated_hours, logged_hours, labels_json, component, due_date,
                    position, resolution, created_at, updated_at, archived_at
             FROM issues WHERE parent_id = ?1 ORDER BY position ASC, created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let subtasks = sub_stmt
        .query_map(params![issue_id], map_issue_row)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // Comments
    let mut cmt_stmt = conn
        .prepare(
            "SELECT id, issue_id, author_id, body, created_at, updated_at
             FROM comments WHERE issue_id = ?1 ORDER BY created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let comments = cmt_stmt
        .query_map(params![issue_id], |r| {
            Ok(Comment {
                id: r.get(0)?,
                issue_id: r.get(1)?,
                author_id: r.get(2)?,
                body: r.get(3)?,
                created_at: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // Worklogs
    let mut wl_stmt = conn
        .prepare(
            "SELECT id, issue_id, author_id, hours, work_date, description, created_at
             FROM worklogs WHERE issue_id = ?1 ORDER BY work_date DESC, created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let worklogs = wl_stmt
        .query_map(params![issue_id], |r| {
            Ok(Worklog {
                id: r.get(0)?,
                issue_id: r.get(1)?,
                author_id: r.get(2)?,
                hours: r.get(3)?,
                work_date: r.get(4)?,
                description: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // Activities
    let mut act_stmt = conn
        .prepare(
            "SELECT id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at
             FROM activities WHERE issue_id = ?1 ORDER BY created_at DESC LIMIT 100",
        )
        .map_err(|e| e.to_string())?;
    let activities = act_stmt
        .query_map(params![issue_id], |r| {
            Ok(ActivityLog {
                id: r.get(0)?,
                project_id: r.get(1)?,
                issue_id: r.get(2)?,
                issue_key: r.get(3)?,
                actor_id: r.get(4)?,
                action: r.get(5)?,
                field_name: r.get(6)?,
                old_value: r.get(7)?,
                new_value: r.get(8)?,
                created_at: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(IssueDetailPayload {
        issue,
        subtasks,
        comments,
        worklogs,
        activities,
    })
}

pub fn add_comment(conn: &Connection, input: CreateCommentInput) -> Result<Comment, String> {
    let body = input.body.trim().to_string();
    if body.is_empty() {
        return Err("Comment body cannot be empty".into());
    }
    let issue = get_issue(conn, &input.issue_id)?;
    if issue.archived_at.is_some() {
        return Err("Archived issues are read-only and cannot be modified".into());
    }
    let id = format!("cmt-{}", Uuid::new_v4());
    let ts = now_iso();

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO comments (id, issue_id, author_id, body, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, issue.id, input.author_id, body, ts],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE issues SET updated_at = ?1 WHERE id = ?2",
        params![ts, issue.id],
    )
    .map_err(|e| e.to_string())?;
    record_activity(
        &tx,
        &issue.project_id,
        Some(&issue.id),
        Some(&issue.key),
        &input.author_id,
        "commented",
        Some("comment"),
        None,
        Some(&body.chars().take(80).collect::<String>()),
    )?;
    tx.commit().map_err(|e| e.to_string())?;

    Ok(Comment {
        id,
        issue_id: issue.id,
        author_id: input.author_id,
        body,
        created_at: ts.clone(),
        updated_at: ts,
    })
}

pub fn delete_comment(conn: &Connection, comment_id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM comments WHERE id = ?1", params![comment_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn recalculate_logged_hours(conn: &Connection, issue_id: &str) -> Result<f64, String> {
    let sum: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(hours), 0.0) FROM worklogs WHERE issue_id = ?1",
            params![issue_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let rounded = (sum * 100.0).round() / 100.0;
    conn.execute(
        "UPDATE issues SET logged_hours = ?1, updated_at = ?2 WHERE id = ?3",
        params![rounded, now_iso(), issue_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(rounded)
}

pub fn add_worklog(conn: &Connection, input: CreateWorklogInput) -> Result<(Worklog, f64), String> {
    if input.hours <= 0.0 {
        return Err("Worklog hours must be greater than 0".into());
    }
    let issue = get_issue(conn, &input.issue_id)?;
    if issue.archived_at.is_some() {
        return Err("Archived issues are read-only and cannot be modified".into());
    }
    let id = format!("wl-{}", Uuid::new_v4());
    let ts = now_iso();

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO worklogs (id, issue_id, author_id, hours, work_date, description, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            issue.id,
            input.author_id,
            input.hours,
            input.work_date,
            input.description.trim(),
            ts
        ],
    )
    .map_err(|e| e.to_string())?;

    let total = recalculate_logged_hours(&tx, &issue.id)?;
    record_activity(
        &tx,
        &issue.project_id,
        Some(&issue.id),
        Some(&issue.key),
        &input.author_id,
        "logged_work",
        Some("logged_hours"),
        Some(&format!("{:.1}h", issue.logged_hours)),
        Some(&format!("{:.1}h (+{:.1}h)", total, input.hours)),
    )?;
    tx.commit().map_err(|e| e.to_string())?;

    Ok((
        Worklog {
            id,
            issue_id: issue.id,
            author_id: input.author_id,
            hours: input.hours,
            work_date: input.work_date,
            description: input.description.trim().to_string(),
            created_at: ts,
        },
        total,
    ))
}

pub fn delete_worklog(
    conn: &Connection,
    worklog_id: &str,
) -> Result<Option<(String, f64)>, String> {
    let issue_id: Option<String> = conn
        .query_row(
            "SELECT issue_id FROM worklogs WHERE id = ?1",
            params![worklog_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;

    if let Some(iid) = issue_id {
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM worklogs WHERE id = ?1", params![worklog_id])
            .map_err(|e| e.to_string())?;
        let total = recalculate_logged_hours(&tx, &iid)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Some((iid, total)))
    } else {
        Ok(None)
    }
}

pub fn list_recent_activities(
    conn: &Connection,
    project_id: Option<&str>,
    limit: i64,
) -> Result<Vec<ActivityLog>, String> {
    let sql = if project_id.is_some() {
        "SELECT id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at
         FROM activities WHERE project_id = ?1 ORDER BY created_at DESC LIMIT ?2"
    } else {
        "SELECT id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at
         FROM activities ORDER BY created_at DESC LIMIT ?1"
    };
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let mapper = |r: &rusqlite::Row<'_>| {
        Ok(ActivityLog {
            id: r.get(0)?,
            project_id: r.get(1)?,
            issue_id: r.get(2)?,
            issue_key: r.get(3)?,
            actor_id: r.get(4)?,
            action: r.get(5)?,
            field_name: r.get(6)?,
            old_value: r.get(7)?,
            new_value: r.get(8)?,
            created_at: r.get(9)?,
        })
    };
    let rows = if let Some(pid) = project_id {
        stmt.query_map(params![pid, limit], mapper)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    } else {
        stmt.query_map(params![limit], mapper)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
    };
    rows.map_err(|e| e.to_string())
}

fn validate_document_category(category: &str) -> Result<(), String> {
    match category {
        "project_info" | "requirement" | "technical_design" | "iteration_plan" | "tech_share"
        | "other" => Ok(()),
        _ => Err("Invalid project document category".into()),
    }
}

pub fn list_project_documents(
    conn: &Connection,
    project_id: Option<&str>,
) -> Result<Vec<ProjectDocument>, String> {
    let sql = if project_id.is_some() {
        "SELECT id, project_id, title, category, content, author_id, epic_id, sprint_id, is_pinned, created_at, updated_at
         FROM project_documents WHERE project_id = ?1 ORDER BY is_pinned DESC, updated_at DESC, title COLLATE NOCASE"
    } else {
        "SELECT id, project_id, title, category, content, author_id, epic_id, sprint_id, is_pinned, created_at, updated_at
         FROM project_documents ORDER BY is_pinned DESC, updated_at DESC, title COLLATE NOCASE"
    };
    let mut stmt = conn.prepare(sql).map_err(|error| error.to_string())?;
    let mapper = |row: &rusqlite::Row<'_>| {
        let is_pinned_int: i64 = row.get(8)?;
        Ok(ProjectDocument {
            id: row.get(0)?,
            project_id: row.get(1)?,
            title: row.get(2)?,
            category: row.get(3)?,
            content: row.get(4)?,
            author_id: row.get(5)?,
            epic_id: row.get(6)?,
            sprint_id: row.get(7)?,
            is_pinned: is_pinned_int != 0,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    };
    let rows = if let Some(project_id) = project_id {
        stmt.query_map(params![project_id], mapper)
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
    } else {
        stmt.query_map([], mapper)
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
    };
    rows.map_err(|error| error.to_string())
}

pub fn create_project_document(
    conn: &Connection,
    input: CreateProjectDocumentInput,
) -> Result<ProjectDocument, String> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err("Document title cannot be empty".into());
    }
    validate_document_category(&input.category)?;
    let id = format!("doc-{}", Uuid::new_v4());
    let created_at = now_iso();
    let epic_id = opt_str_patch(None, &input.epic_id);
    let sprint_id = opt_str_patch(None, &input.sprint_id);
    let is_pinned = input.is_pinned.unwrap_or(false);
    conn.execute(
        "INSERT INTO project_documents
            (id, project_id, title, category, content, author_id, epic_id, sprint_id, is_pinned, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            id,
            input.project_id,
            title,
            input.category,
            input.content,
            input.author_id,
            epic_id,
            sprint_id,
            if is_pinned { 1 } else { 0 },
            created_at
        ],
    )
    .map_err(|error| format!("Failed to create project document: {error}"))?;

    Ok(ProjectDocument {
        id,
        project_id: input.project_id,
        title,
        category: input.category,
        content: input.content,
        author_id: input.author_id,
        epic_id,
        sprint_id,
        is_pinned,
        created_at: created_at.clone(),
        updated_at: created_at,
    })
}

pub fn update_project_document(
    conn: &Connection,
    input: UpdateProjectDocumentInput,
) -> Result<ProjectDocument, String> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err("Document title cannot be empty".into());
    }
    validate_document_category(&input.category)?;
    let current = conn
        .query_row(
            "SELECT id, project_id, title, category, content, author_id, epic_id, sprint_id, is_pinned, created_at, updated_at
             FROM project_documents WHERE id = ?1",
            params![input.id],
            |row| {
                let is_pinned_int: i64 = row.get(8)?;
                Ok(ProjectDocument {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    category: row.get(3)?,
                    content: row.get(4)?,
                    author_id: row.get(5)?,
                    epic_id: row.get(6)?,
                    sprint_id: row.get(7)?,
                    is_pinned: is_pinned_int != 0,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            },
        )
        .optional()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Project document not found".to_string())?;

    let next_epic_id = opt_str_patch(current.epic_id.clone(), &input.epic_id);
    let next_sprint_id = opt_str_patch(current.sprint_id.clone(), &input.sprint_id);
    let next_is_pinned = input.is_pinned.unwrap_or(current.is_pinned);
    let only_pin_toggled = title == current.title
        && input.category == current.category
        && input.content == current.content
        && next_epic_id == current.epic_id
        && next_sprint_id == current.sprint_id
        && next_is_pinned != current.is_pinned;
    let updated_at = if only_pin_toggled {
        current.updated_at.clone()
    } else {
        now_iso()
    };

    conn.execute(
        "UPDATE project_documents
         SET title = ?1, category = ?2, content = ?3, epic_id = ?4, sprint_id = ?5, is_pinned = ?6, updated_at = ?7
         WHERE id = ?8",
        params![
            title,
            input.category,
            input.content,
            next_epic_id,
            next_sprint_id,
            if next_is_pinned { 1 } else { 0 },
            updated_at,
            input.id
        ],
    )
    .map_err(|error| error.to_string())?;

    Ok(ProjectDocument {
        id: current.id,
        project_id: current.project_id,
        title,
        category: input.category,
        content: input.content,
        author_id: current.author_id,
        epic_id: next_epic_id,
        sprint_id: next_sprint_id,
        is_pinned: next_is_pinned,
        created_at: current.created_at,
        updated_at,
    })
}

pub fn delete_project_document(conn: &Connection, document_id: &str) -> Result<(), String> {
    let changed = conn
        .execute(
            "DELETE FROM project_documents WHERE id = ?1",
            params![document_id],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Project document not found".into());
    }
    Ok(())
}

pub fn get_bootstrap(conn: &Connection) -> Result<WorkspaceBootstrap, String> {
    Ok(WorkspaceBootstrap {
        members: list_members(conn)?,
        projects: list_projects(conn)?,
        board_columns: list_board_columns(conn)?,
        sprints: list_sprints(conn, None)?,
        documents: list_project_documents(conn, None)?,
        issues: list_issues(conn, None)?,
        recent_activities: list_recent_activities(conn, None, 60)?,
    })
}

pub fn export_backup(conn: &Connection) -> Result<BackupBundle, String> {
    let members = list_members(conn)?;
    let projects = list_projects(conn)?;
    let board_columns = list_board_columns(conn)?;
    let sprints = list_sprints(conn, None)?;
    let documents = list_project_documents(conn, None)?;
    let issues = list_issues(conn, None)?;

    let mut cmt_stmt = conn
        .prepare("SELECT id, issue_id, author_id, body, created_at, updated_at FROM comments ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let comments = cmt_stmt
        .query_map([], |r| {
            Ok(Comment {
                id: r.get(0)?,
                issue_id: r.get(1)?,
                author_id: r.get(2)?,
                body: r.get(3)?,
                created_at: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    let mut wl_stmt = conn
        .prepare("SELECT id, issue_id, author_id, hours, work_date, description, created_at FROM worklogs ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let worklogs = wl_stmt
        .query_map([], |r| {
            Ok(Worklog {
                id: r.get(0)?,
                issue_id: r.get(1)?,
                author_id: r.get(2)?,
                hours: r.get(3)?,
                work_date: r.get(4)?,
                description: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    let activities = list_recent_activities(conn, None, 1000)?;

    Ok(BackupBundle {
        version: "1.2".into(),
        exported_at: now_iso(),
        members,
        projects,
        board_columns,
        sprints,
        documents,
        issues,
        comments,
        worklogs,
        activities,
    })
}

pub fn import_backup(
    conn: &Connection,
    bundle: BackupBundle,
) -> Result<WorkspaceBootstrap, String> {
    if bundle.projects.is_empty() {
        return Err("Backup contains no projects".into());
    }
    let legacy_backup = bundle.version == "1.0";
    let legacy_member_ids: Vec<String> = bundle
        .members
        .iter()
        .map(|member| member.id.clone())
        .collect();
    let board_columns = bundle.board_columns;
    let documents = bundle.documents;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute_batch(
        "
        DELETE FROM activities;
        DELETE FROM worklogs;
        DELETE FROM comments;
        DELETE FROM issues;
        DELETE FROM project_documents;
        DELETE FROM sprints;
        DELETE FROM project_board_columns;
        DELETE FROM projects;
        DELETE FROM members;
        ",
    )
    .map_err(|e| e.to_string())?;

    for m in bundle.members {
        tx.execute(
            "INSERT INTO members (id, name, email, role, avatar_color, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![m.id, m.name, m.email, m.role, m.avatar_color, m.created_at],
        )
        .map_err(|e| e.to_string())?;
    }

    for p in bundle.projects {
        let project_id = p.id.clone();
        let mut member_ids = if legacy_backup && p.member_ids.is_empty() {
            legacy_member_ids.clone()
        } else {
            p.member_ids.clone()
        };
        if let Some(lead_id) = p.lead_id.as_ref() {
            if !member_ids.contains(lead_id) {
                member_ids.push(lead_id.clone());
            }
        }
        tx.execute(
            "INSERT INTO projects (id, key, name, description, category, lead_id, next_issue_num, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![p.id, p.key, p.name, p.description, p.category, p.lead_id, p.next_issue_num, p.created_at, p.updated_at],
        )
        .map_err(|e| e.to_string())?;
        for member_id in member_ids {
            tx.execute(
                "INSERT OR IGNORE INTO project_members (project_id, member_id, added_at) VALUES (?1, ?2, ?3)",
                params![project_id, member_id, now_iso()],
            )
            .map_err(|e| format!("Failed to restore project membership: {e}"))?;
        }
    }

    for document in documents {
        tx.execute(
            "INSERT INTO project_documents
                (id, project_id, title, category, content, author_id, epic_id, sprint_id, is_pinned, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                document.id,
                document.project_id,
                document.title,
                document.category,
                document.content,
                document.author_id,
                document.epic_id,
                document.sprint_id,
                if document.is_pinned { 1 } else { 0 },
                document.created_at,
                document.updated_at
            ],
        )
        .map_err(|error| format!("Failed to restore project document: {error}"))?;
    }

    for column in board_columns {
        tx.execute(
            "INSERT INTO project_board_columns (project_id, status, name, color, is_visible, position)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                column.project_id,
                column.status,
                column.name,
                column.color,
                column.is_visible,
                column.position
            ],
        )
        .map_err(|e| format!("Failed to restore project board column: {e}"))?;
    }

    for s in bundle.sprints {
        tx.execute(
            "INSERT INTO sprints (id, project_id, name, goal, status, start_date, end_date, completed_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![s.id, s.project_id, s.name, s.goal, s.status, s.start_date, s.end_date, s.completed_at, s.created_at],
        )
        .map_err(|e| e.to_string())?;
    }

    for i in bundle.issues {
        let labels_json = serde_json::to_string(&i.labels).unwrap_or_else(|_| "[]".into());
        tx.execute(
            "INSERT INTO issues (
                id, project_id, key, title, description, issue_type, status, priority,
                assignee_id, reporter_id, sprint_id, parent_id, story_points,
                estimated_hours, logged_hours, labels_json, component, due_date,
                position, resolution, created_at, updated_at, archived_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18,
                ?19, ?20, ?21, ?22, ?23
            )",
            params![
                i.id,
                i.project_id,
                i.key,
                i.title,
                i.description,
                i.issue_type,
                i.status,
                i.priority,
                i.assignee_id,
                i.reporter_id,
                i.sprint_id,
                i.parent_id,
                i.story_points,
                i.estimated_hours,
                i.logged_hours,
                labels_json,
                i.component,
                i.due_date,
                i.position,
                i.resolution,
                i.created_at,
                i.updated_at,
                i.archived_at
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    for c in bundle.comments {
        tx.execute(
            "INSERT INTO comments (id, issue_id, author_id, body, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                c.id,
                c.issue_id,
                c.author_id,
                c.body,
                c.created_at,
                c.updated_at
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    for w in bundle.worklogs {
        tx.execute(
            "INSERT INTO worklogs (id, issue_id, author_id, hours, work_date, description, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![w.id, w.issue_id, w.author_id, w.hours, w.work_date, w.description, w.created_at],
        )
        .map_err(|e| e.to_string())?;
    }

    for a in bundle.activities {
        tx.execute(
            "INSERT INTO activities (id, project_id, issue_id, issue_key, actor_id, action, field_name, old_value, new_value, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![a.id, a.project_id, a.issue_id, a.issue_key, a.actor_id, a.action, a.field_name, a.old_value, a.new_value, a.created_at],
        )
        .map_err(|e| e.to_string())?;
    }

    ensure_default_board_columns(&tx)?;
    tx.commit().map_err(|e| e.to_string())?;
    get_bootstrap(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrates_database_and_persists_selected_location() {
        let root = std::env::temp_dir().join(format!("taskstracer-migration-{}", Uuid::new_v4()));
        let source_directory = root.join("source");
        let target_directory = root.join("target");
        std::fs::create_dir_all(&source_directory).expect("create source directory");
        std::fs::create_dir_all(&target_directory).expect("create target directory");

        let source_path = source_directory.join(DATABASE_FILENAME);
        let source_connection = init_connection(&source_path).expect("initialize source database");
        let source_bootstrap = get_bootstrap(&source_connection).expect("read source database");
        let (target_connection, target_path) =
            migrate_database_file(&source_connection, &target_directory)
                .expect("migrate source database");

        assert!(source_path.is_file());
        assert!(target_path.is_file());
        let target_bootstrap = get_bootstrap(&target_connection).expect("read migrated database");
        assert_eq!(target_bootstrap.issues.len(), source_bootstrap.issues.len());
        assert_eq!(
            target_bootstrap.projects.len(),
            source_bootstrap.projects.len()
        );
        assert!(migrate_database_file(&source_connection, &target_directory).is_err());

        let config_path = root.join("config").join("database-location.txt");
        persist_database_path(&config_path, &target_path).expect("persist database location");
        assert_eq!(
            resolve_database_path(&source_path, &config_path).expect("read configured location"),
            target_path
        );
        persist_database_path(&config_path, &source_path).expect("update database location");
        assert_eq!(
            resolve_database_path(&target_path, &config_path).expect("read updated location"),
            source_path
        );
        persist_database_path(&config_path, &target_path).expect("restore migrated location");

        drop(target_connection);
        drop(source_connection);
        remove_database_files(&target_path).expect("remove migrated database");
        assert!(resolve_database_path(&source_path, &config_path).is_err());
        std::fs::remove_dir_all(root).expect("remove migration test directory");
    }

    #[test]
    fn test_project_document_crud_and_backup_roundtrip() {
        let conn = Connection::open_in_memory().expect("in memory db");
        init_schema_and_seed(&conn).expect("init & seed");

        let created = create_project_document(
            &conn,
            CreateProjectDocumentInput {
                project_id: "p-tt".into(),
                title: "Technical design".into(),
                category: "technical_design".into(),
                content: "<h1>Architecture</h1>".into(),
                author_id: Some("u-1".into()),
                epic_id: Some("iss-1".into()),
                sprint_id: Some("sp-2".into()),
                is_pinned: Some(true),
            },
        )
        .expect("create project document");
        assert_eq!(created.title, "Technical design");
        assert_eq!(created.epic_id.as_deref(), Some("iss-1"));
        assert_eq!(created.sprint_id.as_deref(), Some("sp-2"));
        assert!(created.is_pinned);
        assert_eq!(
            list_project_documents(&conn, Some("p-tt")).unwrap().len(),
            1
        );

        let updated = update_project_document(
            &conn,
            UpdateProjectDocumentInput {
                id: created.id.clone(),
                title: "System design".into(),
                category: "requirement".into(),
                content: "<p>Updated content</p>".into(),
                epic_id: Some(String::new()),
                sprint_id: None,
                is_pinned: Some(false),
            },
        )
        .expect("update project document");
        assert_eq!(updated.title, "System design");
        assert_eq!(updated.content, "<p>Updated content</p>");
        assert_eq!(updated.category, "requirement");
        assert_eq!(updated.epic_id, None);
        assert_eq!(updated.sprint_id.as_deref(), Some("sp-2"));
        assert!(!updated.is_pinned);

        let backup = export_backup(&conn).expect("export project document");
        assert_eq!(backup.documents.len(), 1);
        let restored = import_backup(&conn, backup).expect("restore project document");
        assert_eq!(restored.documents.len(), 1);
        assert_eq!(restored.documents[0].title, "System design");
        assert_eq!(restored.documents[0].sprint_id.as_deref(), Some("sp-2"));

        delete_project_document(&conn, &created.id).expect("delete project document");
        assert!(list_project_documents(&conn, Some("p-tt"))
            .unwrap()
            .is_empty());
        assert!(delete_project_document(&conn, &created.id).is_err());
        assert!(create_project_document(
            &conn,
            CreateProjectDocumentInput {
                project_id: "p-tt".into(),
                title: " ".into(),
                category: "other".into(),
                content: String::new(),
                author_id: None,
                epic_id: None,
                sprint_id: None,
                is_pinned: None,
            },
        )
        .is_err());
    }

    #[test]
    fn test_project_board_column_crud_and_delete_guards() {
        let conn = Connection::open_in_memory().expect("in memory db");
        init_schema_and_seed(&conn).expect("init & seed");

        let defaults = list_project_board_columns(&conn, "p-tt").expect("default columns");
        assert_eq!(defaults.len(), 4);
        assert_eq!(
            defaults.last().map(|column| column.status.as_str()),
            Some("done")
        );

        let created = create_board_column(&conn, "p-tt", "Ready for QA").expect("create column");
        assert_eq!(created.position, 3);
        assert!(created.is_visible);
        let ordered = list_project_board_columns(&conn, "p-tt").expect("ordered columns");
        assert_eq!(ordered[3].status, created.status);
        assert_eq!(ordered[4].status, "done");

        let renamed = rename_board_column(&conn, "p-tt", &created.status, "QA Review")
            .expect("rename column");
        assert_eq!(renamed.name.as_deref(), Some("QA Review"));

        let colored = set_board_column_color(&conn, "p-tt", &created.status, Some("#AABBCC"))
            .expect("set column color");
        assert_eq!(colored.color.as_deref(), Some("#AABBCC"));
        let hidden = set_board_column_visibility(&conn, "p-tt", &created.status, false)
            .expect("hide board column");
        assert!(!hidden.is_visible);
        let backup = export_backup(&conn).expect("export board column color");
        let restored = import_backup(&conn, backup).expect("restore board column color");
        assert!(restored.board_columns.iter().any(|column| {
            column.status == created.status
                && column.color.as_deref() == Some("#AABBCC")
                && !column.is_visible
        }));
        let invalid_color = set_board_column_color(&conn, "p-tt", &created.status, Some("blue"))
            .expect_err("reject invalid color");
        assert!(invalid_color.contains("six-digit hex"));

        let mut reordered = list_project_board_columns(&conn, "p-tt")
            .expect("columns before reorder")
            .into_iter()
            .map(|column| column.status)
            .collect::<Vec<_>>();
        reordered.swap(0, 1);
        reorder_board_columns(&conn, "p-tt", &reordered).expect("reorder columns");
        let reordered_columns =
            list_project_board_columns(&conn, "p-tt").expect("columns after reorder");
        assert_eq!(reordered_columns[0].status, reordered[0]);
        assert_eq!(reordered_columns[1].status, reordered[1]);
        let invalid_order = reorder_board_columns(&conn, "p-tt", &reordered[..1])
            .expect_err("reject incomplete order");
        assert!(invalid_order.contains("exactly once"));

        let error = delete_board_column(&conn, "p-tt", "todo").expect_err("non-empty column");
        assert!(error.contains("contains"));
        delete_board_column(&conn, "p-tt", &created.status).expect("delete empty custom column");
    }

    #[test]
    fn test_migrates_existing_board_columns_color_and_visibility_columns() {
        let conn = Connection::open_in_memory().expect("in memory db");
        conn.execute_batch(
            "CREATE TABLE project_board_columns (
                project_id TEXT NOT NULL,
                status TEXT NOT NULL,
                name TEXT,
                position INTEGER NOT NULL,
                PRIMARY KEY (project_id, status)
            )",
        )
        .expect("create legacy board columns table");

        init_schema_and_seed(&conn).expect("migrate existing board columns table");
        let columns = list_project_board_columns(&conn, "p-tt").expect("read migrated columns");
        assert_eq!(columns.len(), 4);
        assert!(columns.iter().all(|column| column.color.is_none()));
        assert!(columns.iter().all(|column| column.is_visible));
    }

    #[test]
    fn test_seed_and_issue_lifecycle() {
        let conn = Connection::open_in_memory().expect("in memory db");
        init_schema_and_seed(&conn).expect("init & seed");

        let boot = get_bootstrap(&conn).expect("bootstrap");
        assert!(boot.projects.len() >= 2);
        assert!(boot.members.len() >= 5);
        assert!(boot.issues.len() >= 10);
        assert!(boot
            .board_columns
            .iter()
            .any(|column| column.project_id == "p-tt"));

        // Create new issue in TT project
        let created = create_issue(
            &conn,
            CreateIssueInput {
                project_id: "p-tt".into(),
                title: "Verify unit test issue lifecycle".into(),
                description: "Testing sequential Jira keys and worklogs".into(),
                issue_type: "task".into(),
                status: "todo".into(),
                priority: "high".into(),
                assignee_id: Some("u-3".into()),
                reporter_id: Some("u-1".into()),
                sprint_id: Some("sp-2".into()),
                parent_id: None,
                story_points: Some(5),
                estimated_hours: 4.0,
                labels: vec!["test".into(), "rust".into()],
                component: "Rust Core".into(),
                due_date: Some("2026-12-28".into()),
            },
        )
        .expect("create issue");
        assert_eq!(created.key, "TT-14");

        // Transition status & clear sprint
        let updated = update_issue(
            &conn,
            UpdateIssueInput {
                id: created.id.clone(),
                title: None,
                description: None,
                issue_type: None,
                status: Some("done".into()),
                priority: None,
                assignee_id: None,
                sprint_id: Some("".into()), // clear sprint -> Backlog
                parent_id: None,
                story_points: None,
                estimated_hours: None,
                labels: None,
                component: None,
                due_date: None,
                position: None,
                resolution: None,
                actor_id: Some("u-3".into()),
            },
        )
        .expect("update issue");
        assert_eq!(updated.status, "done");
        assert_eq!(updated.resolution.as_deref(), Some("done"));
        assert!(updated.sprint_id.is_none());

        // Add worklog & verify sum
        let (_wl, sum) = add_worklog(
            &conn,
            CreateWorklogInput {
                issue_id: created.id.clone(),
                author_id: "u-3".into(),
                hours: 2.5,
                work_date: "2026-12-20".into(),
                description: "Unit test implementation".into(),
            },
        )
        .expect("add worklog");
        assert!((sum - 2.5).abs() < 0.01);

        let detail = get_issue_detail(&conn, &created.id).expect("issue detail");
        assert_eq!(detail.worklogs.len(), 1);
        assert!(detail.activities.len() >= 3);

        // Archive issue and verify read-only enforcement & persistence
        assert!(created.archived_at.is_none());
        let archived = archive_issue(&conn, &created.id, Some("u-3".into())).expect("archive issue");
        assert!(archived.archived_at.is_some());
        assert_eq!(get_issue(&conn, &created.id).unwrap().archived_at, archived.archived_at);
        assert!(update_issue(
            &conn,
            UpdateIssueInput {
                id: created.id.clone(),
                title: Some("Should not change".into()),
                description: None,
                issue_type: None,
                status: None,
                priority: None,
                assignee_id: None,
                sprint_id: None,
                parent_id: None,
                story_points: None,
                estimated_hours: None,
                labels: None,
                component: None,
                due_date: None,
                position: None,
                resolution: None,
                actor_id: Some("u-3".into()),
            },
        )
        .is_err());
        assert!(move_and_reorder_issue(&conn, &created.id, "in_progress", &[], Some("u-3".into())).is_err());
        assert!(add_comment(
            &conn,
            CreateCommentInput {
                issue_id: created.id.clone(),
                author_id: "u-3".into(),
                body: "blocked comment".into(),
            },
        )
        .is_err());
        assert!(add_worklog(
            &conn,
            CreateWorklogInput {
                issue_id: created.id.clone(),
                author_id: "u-3".into(),
                hours: 1.0,
                work_date: "2026-12-21".into(),
                description: "blocked worklog".into(),
            },
        )
        .is_err());

        // Export & re-import roundtrip
        let backup = export_backup(&conn).expect("export");
        let restored = import_backup(&conn, backup).expect("import");
        let restored_archived = restored
            .issues
            .iter()
            .find(|i| i.key == "TT-14")
            .expect("archived issue restored");
        assert_eq!(restored_archived.archived_at, archived.archived_at);
    }

    #[test]
    fn test_member_crud_and_project_memberships() {
        let conn = Connection::open_in_memory().expect("in memory db");
        init_schema_and_seed(&conn).expect("init & seed");

        let created = create_member(
            &conn,
            CreateMemberInput {
                name: "Test Member".into(),
                email: "test.member@example.com".into(),
                role: "Engineer".into(),
                avatar_color: Some("#123456".into()),
            },
        )
        .expect("create member");
        let updated = update_member(
            &conn,
            UpdateMemberInput {
                id: created.id.clone(),
                name: "Updated Member".into(),
                email: "updated.member@example.com".into(),
                role: "Designer".into(),
                avatar_color: "#654321".into(),
            },
        )
        .expect("update member");
        assert_eq!(updated.name, "Updated Member");
        assert_eq!(updated.role, "Designer");

        let project = add_project_member(&conn, "p-tt", &created.id).expect("add project member");
        assert!(project.member_ids.contains(&created.id));

        let backup = export_backup(&conn).expect("export membership backup");
        let restored = import_backup(&conn, backup).expect("restore membership backup");
        assert!(restored
            .projects
            .iter()
            .find(|project| project.id == "p-tt")
            .expect("restored project")
            .member_ids
            .contains(&created.id));

        let mut legacy_backup = export_backup(&conn).expect("export legacy backup");
        legacy_backup.version = "1.0".into();
        for project in &mut legacy_backup.projects {
            project.member_ids.clear();
        }
        let legacy_member_count = legacy_backup.members.len();
        let restored = import_backup(&conn, legacy_backup).expect("restore legacy backup");
        assert_eq!(
            restored
                .projects
                .iter()
                .find(|project| project.id == "p-tt")
                .expect("legacy project")
                .member_ids
                .len(),
            legacy_member_count
        );

        let removed =
            remove_project_member(&conn, "p-tt", &created.id).expect("remove project member");
        assert!(!removed.member_ids.contains(&created.id));
        delete_member(&conn, &created.id).expect("delete member");
        assert!(!list_members(&conn)
            .expect("list members")
            .iter()
            .any(|member| member.id == created.id));
    }
}
