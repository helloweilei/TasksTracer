export type IssueType = 'epic' | 'story' | 'task' | 'bug' | 'subtask';
export type IssueStatus = 'backlog' | 'todo' | 'in_progress' | 'in_review' | 'done' | (string & {});
export type IssuePriority = 'highest' | 'high' | 'medium' | 'low' | 'lowest';
export type SprintStatus = 'planned' | 'active' | 'completed';
export type ActiveView = 'board' | 'backlog' | 'issues' | 'epics' | 'documents' | 'reports' | 'settings';
export type ProjectDocumentCategory =
  | 'project_info'
  | 'requirement'
  | 'technical_design'
  | 'iteration_plan'
  | 'tech_share'
  | 'other';

export interface Member {
  id: string;
  name: string;
  email: string;
  role: string;
  avatarColor: string;
  createdAt: string;
}

export interface CreateMemberInput {
  name: string;
  email: string;
  role: string;
  avatarColor?: string;
}

export interface UpdateMemberInput {
  id: string;
  name: string;
  email: string;
  role: string;
  avatarColor: string;
}

export interface Project {
  id: string;
  key: string;
  name: string;
  description: string;
  category: string;
  leadId: string | null;
  memberIds: string[];
  nextIssueNum: number;
  createdAt: string;
  updatedAt: string;
}

export interface BoardColumn {
  projectId: string;
  status: IssueStatus;
  name: string | null;
  color: string | null;
  isVisible: boolean;
  position: number;
}

export interface CreateProjectInput {
  key: string;
  name: string;
  description: string;
  category: string;
  leadId?: string | null;
}

export interface UpdateProjectInput {
  id: string;
  name: string;
  description: string;
  category: string;
  leadId?: string | null;
}

export interface Sprint {
  id: string;
  projectId: string;
  name: string;
  goal: string;
  status: SprintStatus;
  startDate: string | null;
  endDate: string | null;
  completedAt: string | null;
  createdAt: string;
}

export interface ProjectDocument {
  id: string;
  projectId: string;
  title: string;
  category: ProjectDocumentCategory;
  content: string;
  authorId: string | null;
  epicId: string | null;
  sprintId: string | null;
  isPinned: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface CreateProjectDocumentInput {
  projectId: string;
  title: string;
  category: ProjectDocumentCategory;
  content: string;
  authorId?: string | null;
  epicId?: string | null;
  sprintId?: string | null;
  isPinned?: boolean;
}

export interface UpdateProjectDocumentInput {
  id: string;
  title: string;
  category: ProjectDocumentCategory;
  content: string;
  /** Pass "" to clear to null */
  epicId?: string;
  /** Pass "" to clear to null */
  sprintId?: string;
  isPinned?: boolean;
}

export interface PendingDocumentDraft {
  projectId?: string;
  category?: ProjectDocumentCategory;
  title?: string;
  epicId?: string | null;
  sprintId?: string | null;
  initialContent?: string;
}

export interface CreateSprintInput {
  projectId: string;
  name: string;
  goal: string;
  startDate?: string | null;
  endDate?: string | null;
}

export interface UpdateSprintInput {
  id: string;
  name: string;
  goal: string;
  status: SprintStatus;
  startDate?: string | null;
  endDate?: string | null;
  moveUnfinishedToSprintId?: string | null;
  actorId?: string | null;
}

export interface Issue {
  id: string;
  projectId: string;
  key: string;
  title: string;
  description: string;
  issueType: IssueType;
  status: IssueStatus;
  priority: IssuePriority;
  assigneeId: string | null;
  reporterId: string | null;
  sprintId: string | null;
  parentId: string | null;
  storyPoints: number | null;
  estimatedHours: number;
  loggedHours: number;
  labels: string[];
  component: string;
  dueDate: string | null;
  position: number;
  resolution: string | null;
  createdAt: string;
  updatedAt: string;
  archivedAt?: string | null;
}

export interface CreateIssueInput {
  projectId: string;
  title: string;
  description: string;
  issueType: IssueType;
  status: IssueStatus;
  priority: IssuePriority;
  assigneeId?: string | null;
  reporterId?: string | null;
  sprintId?: string | null;
  parentId?: string | null;
  storyPoints?: number | null;
  estimatedHours: number;
  labels: string[];
  component: string;
  dueDate?: string | null;
}

export interface UpdateIssueInput {
  id: string;
  title?: string;
  description?: string;
  issueType?: IssueType;
  status?: IssueStatus;
  priority?: IssuePriority;
  /** Pass "" to clear to null */
  assigneeId?: string;
  /** Pass "" to clear to null (Backlog) */
  sprintId?: string;
  /** Pass "" to clear to null */
  parentId?: string;
  /** Pass -1 to clear to null */
  storyPoints?: number;
  estimatedHours?: number;
  labels?: string[];
  component?: string;
  /** Pass "" to clear to null */
  dueDate?: string;
  position?: number;
  resolution?: string;
  actorId?: string;
}

export interface Comment {
  id: string;
  issueId: string;
  authorId: string;
  body: string;
  createdAt: string;
  updatedAt: string;
}

export interface CreateCommentInput {
  issueId: string;
  authorId: string;
  body: string;
}

export interface Worklog {
  id: string;
  issueId: string;
  authorId: string;
  hours: number;
  workDate: string;
  description: string;
  createdAt: string;
}

export interface CreateWorklogInput {
  issueId: string;
  authorId: string;
  hours: number;
  workDate: string;
  description: string;
}

export interface WorklogMutationResult {
  worklog: Worklog | null;
  issueId: string;
  totalLoggedHours: number;
}

export interface ActivityLog {
  id: string;
  projectId: string;
  issueId: string | null;
  issueKey: string | null;
  actorId: string;
  action: string;
  fieldName: string | null;
  oldValue: string | null;
  newValue: string | null;
  createdAt: string;
}

export interface IssueDetailPayload {
  issue: Issue;
  subtasks: Issue[];
  comments: Comment[];
  worklogs: Worklog[];
  activities: ActivityLog[];
}

export interface WorkspaceBootstrap {
  members: Member[];
  projects: Project[];
  boardColumns: BoardColumn[];
  sprints: Sprint[];
  documents: ProjectDocument[];
  issues: Issue[];
  recentActivities: ActivityLog[];
}

export interface BackupBundle {
  version: string;
  exportedAt: string;
  members: Member[];
  projects: Project[];
  boardColumns: BoardColumn[];
  sprints: Sprint[];
  documents: ProjectDocument[];
  issues: Issue[];
  comments: Comment[];
  worklogs: Worklog[];
  activities: ActivityLog[];
}

export interface FilterState {
  query: string;
  assigneeId: string;
  priority: string;
  issueType: string;
  status: string;
  sprintScope: string; // 'active' | 'all' | sprintId | 'backlog'
  onlyMine: boolean;
  component: string;
}

export interface ToastItem {
  id: string;
  type: 'success' | 'error' | 'info';
  message: string;
}
