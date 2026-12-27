use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_color: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberInput {
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberInput {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub key: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub lead_id: Option<String>,
    #[serde(default)]
    pub member_ids: Vec<String>,
    pub next_issue_num: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardColumn {
    pub project_id: String,
    pub status: String,
    pub name: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default = "default_true")]
    pub is_visible: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub key: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub lead_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub lead_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sprint {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub goal: String,
    pub status: String, // "planned" | "active" | "completed"
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDocument {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub author_id: Option<String>,
    #[serde(default)]
    pub epic_id: Option<String>,
    #[serde(default)]
    pub sprint_id: Option<String>,
    #[serde(default)]
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectDocumentInput {
    pub project_id: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub author_id: Option<String>,
    #[serde(default)]
    pub epic_id: Option<String>,
    #[serde(default)]
    pub sprint_id: Option<String>,
    #[serde(default)]
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectDocumentInput {
    pub id: String,
    pub title: String,
    pub category: String,
    pub content: String,
    #[serde(default)]
    pub epic_id: Option<String>,
    #[serde(default)]
    pub sprint_id: Option<String>,
    #[serde(default)]
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSprintInput {
    pub project_id: String,
    pub name: String,
    pub goal: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSprintInput {
    pub id: String,
    pub name: String,
    pub goal: String,
    pub status: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub move_unfinished_to_sprint_id: Option<String>,
    pub actor_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub id: String,
    pub project_id: String,
    pub key: String,
    pub title: String,
    pub description: String,
    pub issue_type: String, // "epic" | "story" | "task" | "bug" | "subtask"
    pub status: String,     // "backlog" | "todo" | "in_progress" | "in_review" | "done"
    pub priority: String,   // "highest" | "high" | "medium" | "low" | "lowest"
    pub assignee_id: Option<String>,
    pub reporter_id: Option<String>,
    pub sprint_id: Option<String>,
    pub parent_id: Option<String>,
    pub story_points: Option<i64>,
    pub estimated_hours: f64,
    pub logged_hours: f64,
    pub labels: Vec<String>,
    pub component: String,
    pub due_date: Option<String>,
    pub position: i64,
    pub resolution: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub archived_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIssueInput {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub issue_type: String,
    pub status: String,
    pub priority: String,
    pub assignee_id: Option<String>,
    pub reporter_id: Option<String>,
    pub sprint_id: Option<String>,
    pub parent_id: Option<String>,
    pub story_points: Option<i64>,
    pub estimated_hours: f64,
    pub labels: Vec<String>,
    pub component: String,
    pub due_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateIssueInput {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub issue_type: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    /// Empty string "" clears to None; Some(non-empty) sets value; None keeps current.
    pub assignee_id: Option<String>,
    /// Empty string "" moves to Backlog (None); Some(non-empty) sets sprint; None keeps current.
    pub sprint_id: Option<String>,
    /// Empty string "" clears parent; Some(non-empty) sets parent; None keeps current.
    pub parent_id: Option<String>,
    /// Negative value (-1) clears story_points; >= 0 sets value; None keeps current.
    pub story_points: Option<i64>,
    pub estimated_hours: Option<f64>,
    pub labels: Option<Vec<String>>,
    pub component: Option<String>,
    /// Empty string "" clears due_date; Some(non-empty) sets value; None keeps current.
    pub due_date: Option<String>,
    pub position: Option<i64>,
    /// Empty string "" clears resolution; Some(non-empty) sets value; None keeps current.
    pub resolution: Option<String>,
    pub actor_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub issue_id: String,
    pub author_id: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommentInput {
    pub issue_id: String,
    pub author_id: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Worklog {
    pub id: String,
    pub issue_id: String,
    pub author_id: String,
    pub hours: f64,
    pub work_date: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorklogInput {
    pub issue_id: String,
    pub author_id: String,
    pub hours: f64,
    pub work_date: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLog {
    pub id: String,
    pub project_id: String,
    pub issue_id: Option<String>,
    pub issue_key: Option<String>,
    pub actor_id: String,
    pub action: String,
    pub field_name: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueDetailPayload {
    pub issue: Issue,
    pub subtasks: Vec<Issue>,
    pub comments: Vec<Comment>,
    pub worklogs: Vec<Worklog>,
    pub activities: Vec<ActivityLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBootstrap {
    pub members: Vec<Member>,
    pub projects: Vec<Project>,
    pub board_columns: Vec<BoardColumn>,
    pub sprints: Vec<Sprint>,
    #[serde(default)]
    pub documents: Vec<ProjectDocument>,
    pub issues: Vec<Issue>,
    pub recent_activities: Vec<ActivityLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupBundle {
    pub version: String,
    pub exported_at: String,
    pub members: Vec<Member>,
    pub projects: Vec<Project>,
    #[serde(default)]
    pub board_columns: Vec<BoardColumn>,
    pub sprints: Vec<Sprint>,
    #[serde(default)]
    pub documents: Vec<ProjectDocument>,
    pub issues: Vec<Issue>,
    pub comments: Vec<Comment>,
    pub worklogs: Vec<Worklog>,
    pub activities: Vec<ActivityLog>,
}
