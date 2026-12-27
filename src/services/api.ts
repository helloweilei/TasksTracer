import { invoke } from '@tauri-apps/api/core';
import type {
  ActivityLog,
  BoardColumn,
  BackupBundle,
  Comment,
  CreateCommentInput,
  CreateIssueInput,
  CreateMemberInput,
  CreateProjectDocumentInput,
  CreateProjectInput,
  CreateSprintInput,
  CreateWorklogInput,
  Issue,
  IssueDetailPayload,
  IssueStatus,
  Member,
  ProjectDocument,
  Project,
  Sprint,
  UpdateIssueInput,
  UpdateMemberInput,
  UpdateProjectDocumentInput,
  UpdateProjectInput,
  UpdateSprintInput,
  Worklog,
  WorklogMutationResult,
  WorkspaceBootstrap,
} from '@/types/domain';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

const WEB_STORAGE_KEY = 'taskstracer.web.db.v1';
const DEFAULT_BOARD_STATUSES: IssueStatus[] = ['todo', 'in_progress', 'in_review', 'done'];

function uid(prefix: string): string {
  return `${prefix}-${Math.random().toString(36).slice(2, 10)}${Date.now().toString(36).slice(-4)}`;
}

function nowIso(): string {
  return new Date().toISOString();
}

function defaultBoardColumns(projectId: string): BoardColumn[] {
  return DEFAULT_BOARD_STATUSES.map((status, position) => ({
    projectId,
    status,
    name: null,
    color: null,
    isVisible: true,
    position,
  }));
}

function buildWebSeedBundle(): BackupBundle {
  const members: Member[] = [
    { id: 'u-1', name: '林知远 (Alex Lin)', email: 'alex.lin@taskstracer.dev', role: 'Product Owner', avatarColor: '#2563EB', createdAt: '2026-12-01T09:00:00Z' },
    { id: 'u-2', name: '陈思琪 (Siqi Chen)', email: 'siqi.chen@taskstracer.dev', role: 'Tech Lead', avatarColor: '#7C3AED', createdAt: '2026-12-01T09:00:00Z' },
    { id: 'u-3', name: '周明轩 (Ming Zhou)', email: 'ming.zhou@taskstracer.dev', role: 'Rust Engineer', avatarColor: '#0D9488', createdAt: '2026-12-01T09:00:00Z' },
    { id: 'u-4', name: '苏婉清 (Wanqing Su)', email: 'wanqing.su@taskstracer.dev', role: 'Frontend Lead', avatarColor: '#D97706', createdAt: '2026-12-01T09:00:00Z' },
    { id: 'u-5', name: '赵嘉豪 (Jiahao Zhao)', email: 'jiahao.zhao@taskstracer.dev', role: 'QA & DevOps', avatarColor: '#E11D48', createdAt: '2026-12-01T09:00:00Z' },
  ];

  const projects: Project[] = [
    {
      id: 'p-tt',
      key: 'TT',
      name: 'TasksTracer Desktop Core',
      description: '基于 Tauri v2 + Rust + Vue 3 构建的本地优先敏捷研发项目管理与缺陷追踪平台',
      category: 'Software',
      leadId: 'u-2',
      memberIds: members.map((member) => member.id),
      nextIssueNum: 14,
      createdAt: '2026-12-01T09:05:00Z',
      updatedAt: '2026-12-20T08:30:00Z',
    },
    {
      id: 'p-ops',
      key: 'OPS',
      name: 'CI/CD & Release Pipeline',
      description: '跨平台自动化构建流水线、签名分发与性能监控基础设施',
      category: 'Infrastructure',
      leadId: 'u-5',
      memberIds: members.map((member) => member.id),
      nextIssueNum: 4,
      createdAt: '2026-12-03T10:00:00Z',
      updatedAt: '2026-12-19T17:00:00Z',
    },
  ];

  const sprints: Sprint[] = [
    {
      id: 'sp-1',
      projectId: 'p-tt',
      name: 'Sprint 1 — 核心存储与模型架构',
      goal: '完成 SQLite 持久化层、多项目隔离与基础 Issue CRUD 接口',
      status: 'completed',
      startDate: '2026-12-01',
      endDate: '2026-12-10',
      completedAt: '2026-12-10T18:00:00Z',
      createdAt: '2026-12-01T09:10:00Z',
    },
    {
      id: 'sp-2',
      projectId: 'p-tt',
      name: 'Sprint 2 — 敏捷看板与工时审计引擎',
      goal: '交付拖拽看板、Sprint 规划、燃尽图报表与工作日志审计追踪',
      status: 'active',
      startDate: '2026-12-11',
      endDate: '2026-12-25',
      completedAt: null,
      createdAt: '2026-12-11T09:00:00Z',
    },
    {
      id: 'sp-3',
      projectId: 'p-tt',
      name: 'Sprint 3 — 快捷键体系与自动化规则',
      goal: '支持自定义状态流转校验、批量操作与通知提醒',
      status: 'planned',
      startDate: '2026-12-26',
      endDate: '2027-01-08',
      completedAt: null,
      createdAt: '2026-12-15T11:00:00Z',
    },
    {
      id: 'sp-ops-1',
      projectId: 'p-ops',
      name: 'OPS Sprint 1 — Windows & macOS 签名打包',
      goal: '实现 GitHub Actions 多端自动编译构建与安装包校验',
      status: 'active',
      startDate: '2026-12-12',
      endDate: '2026-12-26',
      completedAt: null,
      createdAt: '2026-12-12T09:00:00Z',
    },
  ];

  const issues: Issue[] = [
    {
      id: 'iss-1', projectId: 'p-tt', key: 'TT-1',
      title: '敏捷研发核心引擎与看板工作流 (Agile Core Epic)',
      description: '构建支持 Epic -> Story/Task/Bug -> Subtask 多层级关联的敏捷追踪体系，覆盖看板流转与迭代规划。',
      issueType: 'epic', status: 'in_progress', priority: 'highest',
      assigneeId: 'u-1', reporterId: 'u-1', sprintId: null, parentId: null,
      storyPoints: 21, estimatedHours: 40, loggedHours: 18.5,
      labels: ['epic', 'architecture'], component: 'Product', dueDate: '2026-12-30',
      position: 1, resolution: null, createdAt: '2026-12-01T10:00:00Z', updatedAt: '2026-12-18T14:00:00Z',
    },
    {
      id: 'iss-2', projectId: 'p-tt', key: 'TT-2',
      title: '数据可视化报表与效能洞察 (Analytics Epic)',
      description: '提供燃尽图、状态分布、成员负载与工时消耗对比，帮助团队识别研发瓶颈。',
      issueType: 'epic', status: 'in_progress', priority: 'high',
      assigneeId: 'u-2', reporterId: 'u-1', sprintId: null, parentId: null,
      storyPoints: 13, estimatedHours: 24, loggedHours: 9,
      labels: ['epic', 'analytics'], component: 'UI/UX', dueDate: '2027-01-05',
      position: 2, resolution: null, createdAt: '2026-12-02T10:00:00Z', updatedAt: '2026-12-19T11:00:00Z',
    },
    {
      id: 'iss-3', projectId: 'p-tt', key: 'TT-3',
      title: '设计并实现 SQLite WAL 高并发本地存储层',
      description: '使用 rusqlite bundled 模式管理项目、迭代、问题、评论、工时与审计流水，支持外键级联删除与事务导入导出。',
      issueType: 'story', status: 'done', priority: 'highest',
      assigneeId: 'u-3', reporterId: 'u-2', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 8, estimatedHours: 12, loggedHours: 11.5,
      labels: ['rust', 'sqlite', 'storage'], component: 'Rust Core', dueDate: '2026-12-14',
      position: 1, resolution: 'done', createdAt: '2026-12-11T09:30:00Z', updatedAt: '2026-12-14T17:20:00Z',
    },
    {
      id: 'iss-4', projectId: 'p-tt', key: 'TT-4',
      title: '实现看板列拖拽流转与键盘无障碍状态切换',
      description: '支持在 Todo / In Progress / In Review / Done 列间顺滑拖拽排序，同时提供快捷状态选择器满足无障碍规范。',
      issueType: 'story', status: 'done', priority: 'high',
      assigneeId: 'u-4', reporterId: 'u-1', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 5, estimatedHours: 10, loggedHours: 9.5,
      labels: ['kanban', 'ux', 'a11y'], component: 'Frontend', dueDate: '2026-12-16',
      position: 2, resolution: 'done', createdAt: '2026-12-12T10:15:00Z', updatedAt: '2026-12-16T18:10:00Z',
    },
    {
      id: 'iss-5', projectId: 'p-tt', key: 'TT-5',
      title: '构建问题详情侧边抽屉：子任务拆解、评论与工时记录',
      description: '在右侧滑出抽屉中聚合展示描述、属性编辑、子任务进度条、预估/已耗工时对比、讨论评论与完整字段变更历史。',
      issueType: 'story', status: 'in_progress', priority: 'highest',
      assigneeId: 'u-4', reporterId: 'u-1', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 8, estimatedHours: 14, loggedHours: 8.5,
      labels: ['drawer', 'worklog', 'subtasks'], component: 'Frontend', dueDate: '2026-12-22',
      position: 1, resolution: null, createdAt: '2026-12-14T09:00:00Z', updatedAt: '2026-12-20T08:00:00Z',
    },
    {
      id: 'iss-6', projectId: 'p-tt', key: 'TT-6',
      title: '修复快速连续拖拽卡片时列内 position 排序偶发重复的问题',
      description: '当同一列在 200ms 内连续触发两次状态重排时，需要按目标索引重新归一化列内顺序并持久化到 SQLite。',
      issueType: 'bug', status: 'in_review', priority: 'high',
      assigneeId: 'u-3', reporterId: 'u-5', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 3, estimatedHours: 4, loggedHours: 3.5,
      labels: ['bug', 'kanban', 'concurrency'], component: 'Rust Core', dueDate: '2026-12-21',
      position: 1, resolution: null, createdAt: '2026-12-17T14:20:00Z', updatedAt: '2026-12-19T19:40:00Z',
    },
    {
      id: 'iss-7', projectId: 'p-tt', key: 'TT-7',
      title: '实现 Sprint 迭代燃尽图与成员工作量分布报表',
      description: '基于当前活跃 Sprint 的起始日期、总故事点与每日完成进度绘制 SVG 理想燃尽线与实际剩余曲线。',
      issueType: 'story', status: 'in_progress', priority: 'high',
      assigneeId: 'u-2', reporterId: 'u-1', sprintId: 'sp-2', parentId: 'iss-2',
      storyPoints: 5, estimatedHours: 10, loggedHours: 6,
      labels: ['charts', 'burndown', 'reports'], component: 'UI/UX', dueDate: '2026-12-23',
      position: 2, resolution: null, createdAt: '2026-12-15T11:30:00Z', updatedAt: '2026-12-20T09:10:00Z',
    },
    {
      id: 'iss-8', projectId: 'p-tt', key: 'TT-8',
      title: '支持 Ctrl+K 全局命令搜索面板与多维组合过滤器',
      description: '允许按关键字、问题 Key、经办人、优先级、类型和标签毫秒级检索任意项目中的任务。',
      issueType: 'task', status: 'todo', priority: 'medium',
      assigneeId: 'u-4', reporterId: 'u-2', sprintId: 'sp-2', parentId: 'iss-2',
      storyPoints: 3, estimatedHours: 6, loggedHours: 0,
      labels: ['search', 'shortcut'], component: 'Frontend', dueDate: '2026-12-24',
      position: 1, resolution: null, createdAt: '2026-12-16T15:00:00Z', updatedAt: '2026-12-18T10:00:00Z',
    },
    {
      id: 'iss-9', projectId: 'p-tt', key: 'TT-9',
      title: '深色/浅色主题无闪烁切换与中英文双语实时切换',
      description: '基于语义化 CSS Token 构建高对比度深浅色主题，覆盖所有图表、徽章和弹窗。',
      issueType: 'task', status: 'in_review', priority: 'medium',
      assigneeId: 'u-4', reporterId: 'u-1', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 3, estimatedHours: 5, loggedHours: 4.5,
      labels: ['theme', 'i18n'], component: 'UI/UX', dueDate: '2026-12-21',
      position: 2, resolution: null, createdAt: '2026-12-16T16:00:00Z', updatedAt: '2026-12-19T16:30:00Z',
    },
    {
      id: 'iss-10', projectId: 'p-tt', key: 'TT-10',
      title: '工作空间 JSON 全量备份导出与一键恢复校验',
      description: '支持将本地 SQLite 数据库完整导出为结构化 JSON 快照文件，并在导入时执行事务级回滚保护。',
      issueType: 'task', status: 'todo', priority: 'high',
      assigneeId: 'u-3', reporterId: 'u-2', sprintId: 'sp-2', parentId: 'iss-1',
      storyPoints: 5, estimatedHours: 6, loggedHours: 1,
      labels: ['backup', 'json', 'security'], component: 'Rust Core', dueDate: '2026-12-25',
      position: 2, resolution: null, createdAt: '2026-12-18T09:20:00Z', updatedAt: '2026-12-19T11:00:00Z',
    },
    {
      id: 'iss-11', projectId: 'p-tt', key: 'TT-11',
      title: '实现子任务快速创建、勾选完成与进度百分比计算',
      description: '在父问题详情页直接回车添加子任务并实时联动父任务完成率。',
      issueType: 'subtask', status: 'done', priority: 'medium',
      assigneeId: 'u-4', reporterId: 'u-4', sprintId: 'sp-2', parentId: 'iss-5',
      storyPoints: 2, estimatedHours: 3, loggedHours: 3,
      labels: ['subtask'], component: 'Frontend', dueDate: '2026-12-19',
      position: 1, resolution: 'done', createdAt: '2026-12-15T10:00:00Z', updatedAt: '2026-12-18T17:00:00Z',
    },
    {
      id: 'iss-12', projectId: 'p-tt', key: 'TT-12',
      title: '实现工时进度条超支预警（超出预估工时高亮提示）',
      description: '当已登记工时超过 Original Estimate 时切换琥珀色/红色视觉提示。',
      issueType: 'subtask', status: 'in_progress', priority: 'medium',
      assigneeId: 'u-4', reporterId: 'u-2', sprintId: 'sp-2', parentId: 'iss-5',
      storyPoints: 1, estimatedHours: 2.5, loggedHours: 1.5,
      labels: ['worklog', 'ui'], component: 'UI/UX', dueDate: '2026-12-21',
      position: 2, resolution: null, createdAt: '2026-12-18T10:30:00Z', updatedAt: '2026-12-20T08:15:00Z',
    },
    {
      id: 'iss-13', projectId: 'p-tt', key: 'TT-13',
      title: '支持自定义工作流状态流转拦截规则与必填字段检查',
      description: '当问题流转到 Done 时可配置自动设置解决结果（Resolution）并校验剩余子任务。',
      issueType: 'story', status: 'backlog', priority: 'low',
      assigneeId: 'u-2', reporterId: 'u-1', sprintId: 'sp-3', parentId: 'iss-1',
      storyPoints: 5, estimatedHours: 8, loggedHours: 0,
      labels: ['workflow', 'rules'], component: 'Rust Core', dueDate: null,
      position: 1, resolution: null, createdAt: '2026-12-18T15:00:00Z', updatedAt: '2026-12-18T15:00:00Z',
    },
    {
      id: 'iss-ops-1', projectId: 'p-ops', key: 'OPS-1',
      title: '配置 Windows MSI / NSIS 安装包构建流水线',
      description: '集成 cargo tauri build 自动化缓存优化，缩短 CI 构建耗时至 4 分钟以内。',
      issueType: 'task', status: 'done', priority: 'highest',
      assigneeId: 'u-5', reporterId: 'u-5', sprintId: 'sp-ops-1', parentId: null,
      storyPoints: 5, estimatedHours: 8, loggedHours: 7.5,
      labels: ['ci', 'windows', 'installer'], component: 'QA', dueDate: '2026-12-18',
      position: 1, resolution: 'done', createdAt: '2026-12-12T10:00:00Z', updatedAt: '2026-12-17T18:00:00Z',
    },
  ];

  const comments: Comment[] = [
    { id: 'cmt-1', issueId: 'iss-5', authorId: 'u-2', body: '子任务进度条与工时统计建议放在详情抽屉右上方概览卡片里，方便一眼看出风险。', createdAt: '2026-12-16T11:20:00Z', updatedAt: '2026-12-16T11:20:00Z' },
    { id: 'cmt-2', issueId: 'iss-5', authorId: 'u-4', body: '已完成子任务折叠列表与实时完成率联动，正在补充工时超支的视觉高亮状态。', createdAt: '2026-12-19T15:45:00Z', updatedAt: '2026-12-19T15:45:00Z' },
  ];

  const worklogs: Worklog[] = [
    { id: 'wl-1', issueId: 'iss-3', authorId: 'u-3', hours: 6.5, workDate: '2026-12-12', description: '完成 SQLite 表结构设计与外键级联测试', createdAt: '2026-12-12T18:00:00Z' },
    { id: 'wl-2', issueId: 'iss-3', authorId: 'u-3', hours: 5.0, workDate: '2026-12-14', description: '封装 Rust Tauri IPC 指令与错误处理', createdAt: '2026-12-14T17:15:00Z' },
    { id: 'wl-4', issueId: 'iss-5', authorId: 'u-4', hours: 5.0, workDate: '2026-12-17', description: '构建问题详情抽屉主体布局与属性即时编辑', createdAt: '2026-12-17T18:30:00Z' },
    { id: 'wl-5', issueId: 'iss-5', authorId: 'u-4', hours: 3.5, workDate: '2026-12-19', description: '联调评论流、活动历史时间线与工时录入表单', createdAt: '2026-12-19T17:40:00Z' },
  ];

  const activities: ActivityLog[] = [
    { id: 'act-1', projectId: 'p-tt', issueId: 'iss-3', issueKey: 'TT-3', actorId: 'u-3', action: 'status_changed', fieldName: 'status', oldValue: 'in_progress', newValue: 'done', createdAt: '2026-12-14T17:20:00Z' },
    { id: 'act-2', projectId: 'p-tt', issueId: 'iss-4', issueKey: 'TT-4', actorId: 'u-4', action: 'status_changed', fieldName: 'status', oldValue: 'in_review', newValue: 'done', createdAt: '2026-12-16T18:10:00Z' },
    { id: 'act-3', projectId: 'p-tt', issueId: 'iss-5', issueKey: 'TT-5', actorId: 'u-4', action: 'logged_work', fieldName: 'logged_hours', oldValue: '5.0h', newValue: '8.5h', createdAt: '2026-12-19T17:40:00Z' },
    { id: 'act-4', projectId: 'p-tt', issueId: 'iss-6', issueKey: 'TT-6', actorId: 'u-3', action: 'status_changed', fieldName: 'status', oldValue: 'in_progress', newValue: 'in_review', createdAt: '2026-12-19T19:40:00Z' },
  ];

  return {
    version: '1.1',
    exportedAt: nowIso(),
    members,
    projects,
    boardColumns: projects.flatMap((project) => defaultBoardColumns(project.id)),
    sprints,
    documents: [],
    issues,
    comments,
    worklogs,
    activities,
  };
}

function readWebDb(): BackupBundle {
  try {
    const raw = localStorage.getItem(WEB_STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as BackupBundle;
      if (parsed && Array.isArray(parsed.projects) && parsed.projects.length > 0) {
        const normalized = normalizeIssuesArchivedAt(
          normalizeProjectDocuments(
            normalizeProjectBoardColumns(normalizeProjectMemberships(parsed)),
          ),
        );
        if (normalized !== parsed) writeWebDb(normalized);
        return normalized;
      }
    }
  } catch {
    // Fallback to seed
  }
  const seeded = buildWebSeedBundle();
  localStorage.setItem(WEB_STORAGE_KEY, JSON.stringify(seeded));
  return seeded;
}

function writeWebDb(db: BackupBundle): void {
  localStorage.setItem(WEB_STORAGE_KEY, JSON.stringify(db));
}

function normalizeIssuesArchivedAt(bundle: BackupBundle): BackupBundle {
  if (!Array.isArray(bundle.issues)) return { ...bundle, issues: [] };
  const needsNormalization = bundle.issues.some((issue) => issue.archivedAt === undefined);
  if (!needsNormalization) return bundle;
  return {
    ...bundle,
    issues: bundle.issues.map((issue) => ({
      ...issue,
      archivedAt: issue.archivedAt ?? null,
    })),
  };
}

function normalizeProjectDocuments(bundle: BackupBundle): BackupBundle {
  if (!Array.isArray(bundle.documents)) {
    return { ...bundle, documents: [] };
  }
  const needsNormalization = bundle.documents.some(
    (doc) => doc.epicId === undefined || doc.sprintId === undefined || doc.isPinned === undefined,
  );
  if (!needsNormalization) return bundle;
  return {
    ...bundle,
    documents: bundle.documents.map((doc) => ({
      ...doc,
      epicId: doc.epicId ?? null,
      sprintId: doc.sprintId ?? null,
      isPinned: Boolean(doc.isPinned),
    })),
  };
}

function normalizeProjectMemberships(bundle: BackupBundle): BackupBundle {
  if (bundle.projects.every((project) => Array.isArray(project.memberIds))) return bundle;
  const allMemberIds = (Array.isArray(bundle.members) ? bundle.members : []).map((member) => member.id);
  return {
    ...bundle,
    projects: bundle.projects.map((project) => ({
      ...project,
      memberIds: Array.isArray(project.memberIds) ? project.memberIds : allMemberIds,
    })),
  };
}

function normalizeProjectBoardColumns(bundle: BackupBundle): BackupBundle {
  const columns = Array.isArray(bundle.boardColumns) ? bundle.boardColumns : [];
  const normalizedColumns = columns.map((column) => ({
    ...column,
    color: column.color ?? null,
    isVisible: column.isVisible ?? true,
  }));
  const configuredProjectIds = new Set(columns.map((column) => column.projectId));
  const missingProjects = bundle.projects.filter((project) => !configuredProjectIds.has(project.id));
  const needsColorNormalization = columns.some((column) => column.color === undefined);
  const needsVisibilityNormalization = columns.some((column) => column.isVisible === undefined);
  if (
    missingProjects.length === 0 &&
    !needsColorNormalization &&
    !needsVisibilityNormalization &&
    columns === bundle.boardColumns
  ) {
    return bundle;
  }
  return {
    ...bundle,
    boardColumns: [
      ...normalizedColumns,
      ...missingProjects.flatMap((project) => defaultBoardColumns(project.id)),
    ],
  };
}

export const api = {
  async bootstrapWorkspace(): Promise<WorkspaceBootstrap> {
    if (isTauriRuntime()) {
      return invoke<WorkspaceBootstrap>('bootstrap_workspace');
    }
    const db = readWebDb();
    return {
      members: db.members,
      projects: db.projects,
      boardColumns: db.boardColumns,
      sprints: db.sprints,
      documents: db.documents,
      issues: db.issues,
      recentActivities: [...db.activities].sort((a, b) => b.createdAt.localeCompare(a.createdAt)).slice(0, 60),
    };
  },

  async getDatabaseLocation(): Promise<string> {
    if (!isTauriRuntime()) return '';
    return invoke<string>('get_database_location_cmd');
  },

  async migrateDatabaseStorage(directoryPath: string): Promise<string> {
    if (!isTauriRuntime()) {
      throw new Error('Changing the database location is only available in the desktop app.');
    }
    return invoke<string>('migrate_database_storage_cmd', { directoryPath });
  },

  async createMember(input: CreateMemberInput): Promise<Member> {
    if (isTauriRuntime()) {
      return invoke<Member>('create_member_cmd', { input });
    }
    const db = readWebDb();
    const m: Member = {
      id: uid('u'),
      name: input.name.trim(),
      email: input.email.trim(),
      role: input.role.trim(),
      avatarColor: input.avatarColor || '#2563EB',
      createdAt: nowIso(),
    };
    db.members.push(m);
    writeWebDb(db);
    return m;
  },

  async updateMember(input: UpdateMemberInput): Promise<Member> {
    if (isTauriRuntime()) {
      return invoke<Member>('update_member_cmd', { input });
    }
    const db = readWebDb();
    const idx = db.members.findIndex((member) => member.id === input.id);
    if (idx < 0) throw new Error('Member not found');
    const updated: Member = {
      ...db.members[idx],
      name: input.name.trim(),
      email: input.email.trim(),
      role: input.role.trim(),
      avatarColor: input.avatarColor,
    };
    db.members[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async deleteMember(memberId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_member_cmd', { memberId });
    }
    const db = readWebDb();
    if (db.members.length <= 1) throw new Error('At least one member must remain');
    const exists = db.members.some((member) => member.id === memberId);
    if (!exists) throw new Error('Member not found');

    db.members = db.members.filter((member) => member.id !== memberId);
    db.projects = db.projects.map((project) => ({
      ...project,
      memberIds: project.memberIds.filter((id) => id !== memberId),
      leadId: project.leadId === memberId ? null : project.leadId,
    }));
    db.issues = db.issues.map((issue) => ({
      ...issue,
      assigneeId: issue.assigneeId === memberId ? null : issue.assigneeId,
      reporterId: issue.reporterId === memberId ? null : issue.reporterId,
    }));
    db.documents = db.documents.map((doc) => ({
      ...doc,
      authorId: doc.authorId === memberId ? null : doc.authorId,
    }));
    writeWebDb(db);
  },

  async createProject(input: CreateProjectInput): Promise<Project> {
    if (isTauriRuntime()) {
      return invoke<Project>('create_project_cmd', { input });
    }
    const db = readWebDb();
    const key = input.key.trim().toUpperCase().replace(/[^A-Z0-9]/g, '');
    if (key.length < 2 || key.length > 8) {
      throw new Error('Project key must be 2-8 alphanumeric characters');
    }
    if (db.projects.some((p) => p.key === key)) {
      throw new Error(`Project key ${key} already exists`);
    }
    const ts = nowIso();
    const project: Project = {
      id: uid('p'),
      key,
      name: input.name.trim(),
      description: input.description.trim(),
      category: input.category,
      leadId: input.leadId || null,
      memberIds: input.leadId ? [input.leadId] : [],
      nextIssueNum: 1,
      createdAt: ts,
      updatedAt: ts,
    };
    db.projects.push(project);
    db.boardColumns.push(...defaultBoardColumns(project.id));
    writeWebDb(db);
    return project;
  },

  async updateProject(input: UpdateProjectInput): Promise<Project> {
    if (isTauriRuntime()) {
      return invoke<Project>('update_project_cmd', { input });
    }
    const db = readWebDb();
    const idx = db.projects.findIndex((p) => p.id === input.id);
    if (idx < 0) throw new Error('Project not found');
    const updated: Project = {
      ...db.projects[idx],
      name: input.name.trim(),
      description: input.description.trim(),
      category: input.category,
      leadId: input.leadId || null,
      updatedAt: nowIso(),
    };
    if (updated.leadId && !updated.memberIds.includes(updated.leadId)) {
      updated.memberIds.push(updated.leadId);
    }
    db.projects[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async createBoardColumn(projectId: string, name: string): Promise<BoardColumn> {
    if (isTauriRuntime()) {
      return invoke<BoardColumn>('create_board_column_cmd', { projectId, name });
    }
    const db = readWebDb();
    if (!db.projects.some((project) => project.id === projectId)) {
      throw new Error('Project not found');
    }
    const trimmedName = name.trim();
    if (!trimmedName || trimmedName.length > 40) {
      throw new Error('Column name must be between 1 and 40 characters');
    }

    const columns = db.boardColumns.filter((column) => column.projectId === projectId);
    const doneColumn = columns.find((column) => column.status === 'done');
    const position = doneColumn?.position ?? Math.max(-1, ...columns.map((column) => column.position)) + 1;
    db.boardColumns = db.boardColumns.map((column) =>
      column.projectId === projectId && column.position >= position
        ? { ...column, position: column.position + 1 }
        : column,
    );
    const created: BoardColumn = {
      projectId,
      status: uid('status'),
      name: trimmedName,
      color: null,
      isVisible: true,
      position,
    };
    db.boardColumns.push(created);
    writeWebDb(db);
    return created;
  },

  async renameBoardColumn(projectId: string, status: IssueStatus, name: string): Promise<BoardColumn> {
    if (isTauriRuntime()) {
      return invoke<BoardColumn>('rename_board_column_cmd', { projectId, status, name });
    }
    const db = readWebDb();
    const idx = db.boardColumns.findIndex(
      (column) => column.projectId === projectId && column.status === status,
    );
    if (idx < 0) throw new Error('Board column not found');
    const trimmedName = name.trim();
    if (!trimmedName || trimmedName.length > 40) {
      throw new Error('Column name must be between 1 and 40 characters');
    }
    const updated = { ...db.boardColumns[idx], name: trimmedName };
    db.boardColumns[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async setBoardColumnColor(
    projectId: string,
    status: IssueStatus,
    color: string | null,
  ): Promise<BoardColumn> {
    if (isTauriRuntime()) {
      return invoke<BoardColumn>('set_board_column_color_cmd', { projectId, status, color });
    }
    const db = readWebDb();
    const idx = db.boardColumns.findIndex(
      (column) => column.projectId === projectId && column.status === status,
    );
    if (idx < 0) throw new Error('Board column not found');
    if (color !== null && !/^#[0-9a-fA-F]{6}$/.test(color)) {
      throw new Error('Board column color must be a six-digit hex value');
    }
    const updated = { ...db.boardColumns[idx], color };
    db.boardColumns[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async setBoardColumnVisibility(
    projectId: string,
    status: IssueStatus,
    isVisible: boolean,
  ): Promise<BoardColumn> {
    if (isTauriRuntime()) {
      return invoke<BoardColumn>('set_board_column_visibility_cmd', {
        projectId,
        status,
        isVisible,
      });
    }
    const db = readWebDb();
    const idx = db.boardColumns.findIndex(
      (column) => column.projectId === projectId && column.status === status,
    );
    if (idx < 0) throw new Error('Board column not found');
    const updated = { ...db.boardColumns[idx], isVisible };
    db.boardColumns[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async reorderBoardColumns(projectId: string, orderedStatuses: IssueStatus[]): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('reorder_board_columns_cmd', { projectId, orderedStatuses });
    }
    const db = readWebDb();
    const columns = db.boardColumns.filter((column) => column.projectId === projectId);
    const uniqueStatuses = new Set(orderedStatuses);
    if (
      columns.length !== orderedStatuses.length ||
      uniqueStatuses.size !== orderedStatuses.length ||
      columns.some((column) => !uniqueStatuses.has(column.status))
    ) {
      throw new Error('Column order must contain each project column exactly once');
    }
    const positions = new Map(orderedStatuses.map((status, position) => [status, position]));
    db.boardColumns = db.boardColumns.map((column) => {
      const position = column.projectId === projectId ? positions.get(column.status) : undefined;
      return position === undefined ? column : { ...column, position };
    });
    writeWebDb(db);
  },

  async deleteBoardColumn(projectId: string, status: IssueStatus): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_board_column_cmd', { projectId, status });
    }
    const db = readWebDb();
    const exists = db.boardColumns.some(
      (column) => column.projectId === projectId && column.status === status,
    );
    if (!exists) throw new Error('Board column not found');
    const issueCount = db.issues.filter(
      (issue) => issue.projectId === projectId && issue.status === status && !issue.archivedAt,
    ).length;
    if (issueCount > 0) {
      throw new Error(`Cannot delete this column while it contains ${issueCount} issue(s)`);
    }
    if (status === 'done') {
      throw new Error('The Done column is required and cannot be deleted');
    }
    const columns = db.boardColumns.filter((column) => column.projectId === projectId);
    if (columns.length <= 1) throw new Error('At least one board column must remain');

    const remaining = columns.filter((column) => column.status !== status);
    const positions = new Map(remaining.map((column, position) => [column.status, position]));
    db.boardColumns = db.boardColumns.map((column) => {
      const position = positions.get(column.status);
      return column.projectId === projectId && position !== undefined
        ? { ...column, position }
        : column;
    }).filter((column) => column.projectId !== projectId || column.status !== status);
    writeWebDb(db);
  },

  async addProjectMember(projectId: string, memberId: string): Promise<Project> {
    if (isTauriRuntime()) {
      return invoke<Project>('add_project_member_cmd', { projectId, memberId });
    }
    const db = readWebDb();
    const idx = db.projects.findIndex((project) => project.id === projectId);
    if (idx < 0) throw new Error('Project not found');
    if (!db.members.some((member) => member.id === memberId)) throw new Error('Member not found');
    const project = db.projects[idx];
    if (!project.memberIds.includes(memberId)) {
      project.memberIds.push(memberId);
      project.updatedAt = nowIso();
      writeWebDb(db);
    }
    return project;
  },

  async removeProjectMember(projectId: string, memberId: string): Promise<Project> {
    if (isTauriRuntime()) {
      return invoke<Project>('remove_project_member_cmd', { projectId, memberId });
    }
    const db = readWebDb();
    const idx = db.projects.findIndex((project) => project.id === projectId);
    if (idx < 0) throw new Error('Project not found');
    const project = db.projects[idx];
    project.memberIds = project.memberIds.filter((id) => id !== memberId);
    if (project.leadId === memberId) project.leadId = null;
    project.updatedAt = nowIso();
    writeWebDb(db);
    return project;
  },

  async deleteProject(projectId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_project_cmd', { projectId });
    }
    const db = readWebDb();
    const issueIds = new Set(db.issues.filter((i) => i.projectId === projectId).map((i) => i.id));
    db.projects = db.projects.filter((p) => p.id !== projectId);
    db.boardColumns = db.boardColumns.filter((column) => column.projectId !== projectId);
    db.sprints = db.sprints.filter((s) => s.projectId !== projectId);
    db.issues = db.issues.filter((i) => i.projectId !== projectId);
    db.comments = db.comments.filter((c) => !issueIds.has(c.issueId));
    db.worklogs = db.worklogs.filter((w) => !issueIds.has(w.issueId));
    db.activities = db.activities.filter((a) => a.projectId !== projectId);
    writeWebDb(db);
  },

  async createSprint(input: CreateSprintInput): Promise<Sprint> {
    if (isTauriRuntime()) {
      return invoke<Sprint>('create_sprint_cmd', { input });
    }
    const db = readWebDb();
    const sp: Sprint = {
      id: uid('sp'),
      projectId: input.projectId,
      name: input.name.trim(),
      goal: input.goal.trim(),
      status: 'planned',
      startDate: input.startDate || null,
      endDate: input.endDate || null,
      completedAt: null,
      createdAt: nowIso(),
    };
    db.sprints.push(sp);
    writeWebDb(db);
    return sp;
  },

  async updateSprint(input: UpdateSprintInput): Promise<Sprint> {
    if (isTauriRuntime()) {
      return invoke<Sprint>('update_sprint_cmd', { input });
    }
    const db = readWebDb();
    const idx = db.sprints.findIndex((s) => s.id === input.id);
    if (idx < 0) throw new Error('Sprint not found');
    const existing = db.sprints[idx];
    if (input.status === 'active' && existing.status !== 'active') {
      const hasOtherActive = db.sprints.some(
        (s) => s.projectId === existing.projectId && s.status === 'active' && s.id !== existing.id,
      );
      if (hasOtherActive) {
        throw new Error('Another sprint is already active in this project.');
      }
    }
    let completedAt = existing.completedAt;
    if (input.status === 'completed' && existing.status !== 'completed') {
      completedAt = nowIso();
      const target = input.moveUnfinishedToSprintId || null;
      db.issues = db.issues.map((iss) =>
        iss.sprintId === existing.id && iss.status !== 'done'
          ? { ...iss, sprintId: target, updatedAt: nowIso() }
          : iss,
      );
    }
    const updated: Sprint = {
      ...existing,
      name: input.name.trim(),
      goal: input.goal.trim(),
      status: input.status,
      startDate: input.startDate || null,
      endDate: input.endDate || null,
      completedAt,
    };
    db.sprints[idx] = updated;
    writeWebDb(db);
    return updated;
  },

  async deleteSprint(sprintId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_sprint_cmd', { sprintId });
    }
    const db = readWebDb();
    db.issues = db.issues.map((i) => (i.sprintId === sprintId ? { ...i, sprintId: null } : i));
    db.documents = db.documents.map((d) => (d.sprintId === sprintId ? { ...d, sprintId: null } : d));
    db.sprints = db.sprints.filter((s) => s.id !== sprintId);
    writeWebDb(db);
  },

  async createProjectDocument(input: CreateProjectDocumentInput): Promise<ProjectDocument> {
    if (isTauriRuntime()) {
      return invoke<ProjectDocument>('create_project_document_cmd', { input });
    }
    const db = readWebDb();
    if (!db.projects.some((project) => project.id === input.projectId)) {
      throw new Error('Project not found');
    }
    const title = input.title.trim();
    if (!title) throw new Error('Document title cannot be empty');
    const timestamp = nowIso();
    const document: ProjectDocument = {
      id: uid('doc'),
      projectId: input.projectId,
      title,
      category: input.category,
      content: input.content,
      authorId: input.authorId || null,
      epicId: input.epicId || null,
      sprintId: input.sprintId || null,
      isPinned: Boolean(input.isPinned),
      createdAt: timestamp,
      updatedAt: timestamp,
    };
    db.documents.push(document);
    writeWebDb(db);
    return document;
  },

  async updateProjectDocument(input: UpdateProjectDocumentInput): Promise<ProjectDocument> {
    if (isTauriRuntime()) {
      return invoke<ProjectDocument>('update_project_document_cmd', { input });
    }
    const db = readWebDb();
    const index = db.documents.findIndex((document) => document.id === input.id);
    if (index < 0) throw new Error('Project document not found');
    const title = input.title.trim();
    if (!title) throw new Error('Document title cannot be empty');
    const current = db.documents[index];
    const patchOpt = (oldVal: string | null, next?: string) =>
      next === undefined ? oldVal : next.trim() === '' ? null : next;
    const nextEpicId = patchOpt(current.epicId, input.epicId);
    const nextSprintId = patchOpt(current.sprintId, input.sprintId);
    const nextIsPinned = input.isPinned ?? current.isPinned;
    const onlyPinToggled =
      title === current.title &&
      input.category === current.category &&
      input.content === current.content &&
      nextEpicId === current.epicId &&
      nextSprintId === current.sprintId &&
      nextIsPinned !== current.isPinned;
    const updated: ProjectDocument = {
      ...current,
      title,
      category: input.category,
      content: input.content,
      epicId: nextEpicId,
      sprintId: nextSprintId,
      isPinned: nextIsPinned,
      updatedAt: onlyPinToggled ? current.updatedAt : nowIso(),
    };
    db.documents[index] = updated;
    writeWebDb(db);
    return updated;
  },

  async deleteProjectDocument(documentId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_project_document_cmd', { documentId });
    }
    const db = readWebDb();
    const exists = db.documents.some((document) => document.id === documentId);
    if (!exists) throw new Error('Project document not found');
    db.documents = db.documents.filter((document) => document.id !== documentId);
    writeWebDb(db);
  },

  async createIssue(input: CreateIssueInput): Promise<Issue> {
    if (isTauriRuntime()) {
      return invoke<Issue>('create_issue_cmd', { input });
    }
    const db = readWebDb();
    const proj = db.projects.find((p) => p.id === input.projectId);
    if (!proj) throw new Error('Project not found');
    const key = `${proj.key}-${proj.nextIssueNum}`;
    proj.nextIssueNum += 1;
    const ts = nowIso();
    const maxPos = db.issues
      .filter((i) => i.projectId === input.projectId && i.status === input.status)
      .reduce((m, i) => Math.max(m, i.position), 0);

    const issue: Issue = {
      id: uid('iss'),
      projectId: input.projectId,
      key,
      title: input.title.trim(),
      description: input.description,
      issueType: input.issueType,
      status: input.status,
      priority: input.priority,
      assigneeId: input.assigneeId || null,
      reporterId: input.reporterId || 'u-1',
      sprintId: input.sprintId || null,
      parentId: input.parentId || null,
      storyPoints: input.storyPoints ?? null,
      estimatedHours: Math.max(0, input.estimatedHours || 0),
      loggedHours: 0,
      labels: input.labels,
      component: input.component.trim(),
      dueDate: input.dueDate || null,
      position: maxPos + 1,
      resolution: input.status === 'done' ? 'done' : null,
      createdAt: ts,
      updatedAt: ts,
      archivedAt: null,
    };
    db.issues.push(issue);
    db.activities.unshift({
      id: uid('act'),
      projectId: issue.projectId,
      issueId: issue.id,
      issueKey: issue.key,
      actorId: issue.reporterId || 'u-1',
      action: 'created',
      fieldName: null,
      oldValue: null,
      newValue: issue.title,
      createdAt: ts,
    });
    writeWebDb(db);
    return issue;
  },

  async updateIssue(input: UpdateIssueInput): Promise<Issue> {
    if (isTauriRuntime()) {
      return invoke<Issue>('update_issue_cmd', { input });
    }
    const db = readWebDb();
    const idx = db.issues.findIndex((i) => i.id === input.id);
    if (idx < 0) throw new Error('Issue not found');
    const cur = db.issues[idx];
    if (cur.archivedAt) throw new Error('Archived issues are read-only and cannot be modified');
    const patchOpt = (oldVal: string | null, next?: string) =>
      next === undefined ? oldVal : next.trim() === '' ? null : next;
    const nextStatus = input.status ?? cur.status;
    const ts = nowIso();
    const actor = input.actorId || 'u-1';

    const updated: Issue = {
      ...cur,
      title: input.title !== undefined && input.title.trim() ? input.title.trim() : cur.title,
      description: input.description !== undefined ? input.description : cur.description,
      issueType: input.issueType ?? cur.issueType,
      status: nextStatus,
      priority: input.priority ?? cur.priority,
      assigneeId: patchOpt(cur.assigneeId, input.assigneeId),
      sprintId: patchOpt(cur.sprintId, input.sprintId),
      parentId: patchOpt(cur.parentId, input.parentId),
      storyPoints:
        input.storyPoints === undefined ? cur.storyPoints : input.storyPoints < 0 ? null : input.storyPoints,
      estimatedHours: input.estimatedHours !== undefined ? Math.max(0, input.estimatedHours) : cur.estimatedHours,
      labels: input.labels ?? cur.labels,
      component: input.component !== undefined ? input.component.trim() : cur.component,
      dueDate: patchOpt(cur.dueDate, input.dueDate),
      position: input.position ?? cur.position,
      resolution:
        nextStatus === 'done' && cur.status !== 'done'
          ? 'done'
          : nextStatus !== 'done' && cur.status === 'done'
            ? null
            : cur.resolution,
      updatedAt: ts,
    };
    db.issues[idx] = updated;

    if (updated.status !== cur.status) {
      db.activities.unshift({
        id: uid('act'),
        projectId: cur.projectId,
        issueId: cur.id,
        issueKey: cur.key,
        actorId: actor,
        action: 'status_changed',
        fieldName: 'status',
        oldValue: cur.status,
        newValue: updated.status,
        createdAt: ts,
      });
    }
    if (updated.priority !== cur.priority) {
      db.activities.unshift({
        id: uid('act'),
        projectId: cur.projectId,
        issueId: cur.id,
        issueKey: cur.key,
        actorId: actor,
        action: 'priority_changed',
        fieldName: 'priority',
        oldValue: cur.priority,
        newValue: updated.priority,
        createdAt: ts,
      });
    }
    writeWebDb(db);
    return updated;
  },

  async moveIssue(
    issueId: string,
    targetStatus: string,
    orderedIssueIds: string[],
    actorId?: string,
  ): Promise<Issue> {
    if (isTauriRuntime()) {
      return invoke<Issue>('move_issue_cmd', {
        issueId,
        targetStatus,
        orderedIssueIds,
        actorId,
      });
    }
    const db = readWebDb();
    const idx = db.issues.findIndex((i) => i.id === issueId);
    if (idx < 0) throw new Error('Issue not found');
    const cur = db.issues[idx];
    if (cur.archivedAt) throw new Error('Archived issues are read-only and cannot be modified');
    const ts = nowIso();
    db.issues[idx] = {
      ...cur,
      status: targetStatus as Issue['status'],
      resolution: targetStatus === 'done' ? 'done' : null,
      updatedAt: ts,
    };
    orderedIssueIds.forEach((id, posIdx) => {
      const item = db.issues.find((x) => x.id === id);
      if (item) item.position = posIdx + 1;
    });
    if (cur.status !== targetStatus) {
      db.activities.unshift({
        id: uid('act'),
        projectId: cur.projectId,
        issueId: cur.id,
        issueKey: cur.key,
        actorId: actorId || 'u-1',
        action: 'status_changed',
        fieldName: 'status',
        oldValue: cur.status,
        newValue: targetStatus,
        createdAt: ts,
      });
    }
    writeWebDb(db);
    return db.issues[idx];
  },

  async archiveIssue(issueId: string, actorId?: string): Promise<Issue> {
    if (isTauriRuntime()) {
      return invoke<Issue>('archive_issue_cmd', { issueId, actorId });
    }
    const db = readWebDb();
    const idx = db.issues.findIndex((i) => i.id === issueId);
    if (idx < 0) throw new Error('Issue not found');
    const cur = db.issues[idx];
    if (cur.archivedAt) return cur;
    const ts = nowIso();
    const actor = actorId || 'u-1';
    db.issues[idx] = { ...cur, archivedAt: ts, updatedAt: ts };
    db.activities.unshift({
      id: uid('act'),
      projectId: cur.projectId,
      issueId: cur.id,
      issueKey: cur.key,
      actorId: actor,
      action: 'archived',
      fieldName: 'archived_at',
      oldValue: null,
      newValue: 'Archived',
      createdAt: ts,
    });
    writeWebDb(db);
    return db.issues[idx];
  },

  async getIssueDetail(issueId: string): Promise<IssueDetailPayload> {
    if (isTauriRuntime()) {
      return invoke<IssueDetailPayload>('get_issue_detail_cmd', { issueId });
    }
    const db = readWebDb();
    const issue = db.issues.find((i) => i.id === issueId);
    if (!issue) throw new Error('Issue not found');
    return {
      issue,
      subtasks: db.issues.filter((i) => i.parentId === issueId),
      comments: db.comments.filter((c) => c.issueId === issueId),
      worklogs: [...db.worklogs.filter((w) => w.issueId === issueId)].sort((a, b) =>
        b.workDate.localeCompare(a.workDate),
      ),
      activities: [...db.activities.filter((a) => a.issueId === issueId)].sort((a, b) =>
        b.createdAt.localeCompare(a.createdAt),
      ),
    };
  },

  async addComment(input: CreateCommentInput): Promise<Comment> {
    if (isTauriRuntime()) {
      return invoke<Comment>('add_comment_cmd', { input });
    }
    const db = readWebDb();
    const ts = nowIso();
    const targetIssue = db.issues.find((i) => i.id === input.issueId);
    if (targetIssue?.archivedAt) {
      throw new Error('Archived issues are read-only and cannot be modified');
    }
    const cmt: Comment = {
      id: uid('cmt'),
      issueId: input.issueId,
      authorId: input.authorId,
      body: input.body.trim(),
      createdAt: ts,
      updatedAt: ts,
    };
    db.comments.push(cmt);
    const iss = db.issues.find((i) => i.id === input.issueId);
    if (iss) {
      db.activities.unshift({
        id: uid('act'),
        projectId: iss.projectId,
        issueId: iss.id,
        issueKey: iss.key,
        actorId: input.authorId,
        action: 'commented',
        fieldName: 'comment',
        oldValue: null,
        newValue: cmt.body.slice(0, 80),
        createdAt: ts,
      });
    }
    writeWebDb(db);
    return cmt;
  },

  async deleteComment(commentId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('delete_comment_cmd', { commentId });
    }
    const db = readWebDb();
    db.comments = db.comments.filter((c) => c.id !== commentId);
    writeWebDb(db);
  },

  async addWorklog(input: CreateWorklogInput): Promise<WorklogMutationResult> {
    if (isTauriRuntime()) {
      return invoke<WorklogMutationResult>('add_worklog_cmd', { input });
    }
    const db = readWebDb();
    const ts = nowIso();
    const targetIssue = db.issues.find((i) => i.id === input.issueId);
    if (targetIssue?.archivedAt) {
      throw new Error('Archived issues are read-only and cannot be modified');
    }
    const wl: Worklog = {
      id: uid('wl'),
      issueId: input.issueId,
      authorId: input.authorId,
      hours: input.hours,
      workDate: input.workDate,
      description: input.description.trim(),
      createdAt: ts,
    };
    db.worklogs.push(wl);
    const total =
      Math.round(
        db.worklogs.filter((w) => w.issueId === input.issueId).reduce((s, w) => s + w.hours, 0) * 100,
      ) / 100;
    const iss = db.issues.find((i) => i.id === input.issueId);
    if (iss) {
      const prev = iss.loggedHours;
      iss.loggedHours = total;
      iss.updatedAt = ts;
      db.activities.unshift({
        id: uid('act'),
        projectId: iss.projectId,
        issueId: iss.id,
        issueKey: iss.key,
        actorId: input.authorId,
        action: 'logged_work',
        fieldName: 'logged_hours',
        oldValue: `${prev.toFixed(1)}h`,
        newValue: `${total.toFixed(1)}h (+${input.hours.toFixed(1)}h)`,
        createdAt: ts,
      });
    }
    writeWebDb(db);
    return { worklog: wl, issueId: input.issueId, totalLoggedHours: total };
  },

  async deleteWorklog(worklogId: string): Promise<WorklogMutationResult | null> {
    if (isTauriRuntime()) {
      return invoke<WorklogMutationResult | null>('delete_worklog_cmd', { worklogId });
    }
    const db = readWebDb();
    const wl = db.worklogs.find((w) => w.id === worklogId);
    if (!wl) return null;
    db.worklogs = db.worklogs.filter((w) => w.id !== worklogId);
    const total =
      Math.round(
        db.worklogs.filter((w) => w.issueId === wl.issueId).reduce((s, w) => s + w.hours, 0) * 100,
      ) / 100;
    const iss = db.issues.find((i) => i.id === wl.issueId);
    if (iss) iss.loggedHours = total;
    writeWebDb(db);
    return { worklog: null, issueId: wl.issueId, totalLoggedHours: total };
  },

  async exportBackupJson(): Promise<string> {
    if (isTauriRuntime()) {
      return invoke<string>('export_backup_cmd');
    }
    const db = readWebDb();
    db.exportedAt = nowIso();
    return JSON.stringify(db, null, 2);
  },

  async importBackupJson(jsonContent: string): Promise<WorkspaceBootstrap> {
    if (isTauriRuntime()) {
      return invoke<WorkspaceBootstrap>('import_backup_cmd', { jsonContent });
    }
    const parsed = JSON.parse(jsonContent) as BackupBundle;
    if (!parsed || !Array.isArray(parsed.projects) || parsed.projects.length === 0) {
      throw new Error('Invalid backup file: no projects found');
    }
    writeWebDb(
      normalizeIssuesArchivedAt(
        normalizeProjectDocuments(
          normalizeProjectBoardColumns(normalizeProjectMemberships(parsed)),
        ),
      ),
    );
    return this.bootstrapWorkspace();
  },
};
