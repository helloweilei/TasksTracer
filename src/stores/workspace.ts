import { computed, ref } from 'vue';
import { defineStore } from 'pinia';
import { api, isTauriRuntime } from '@/services/api';
import { usePreferencesStore } from '@/stores/preferences';
import type {
  ActiveView,
  ActivityLog,
  CreateCommentInput,
  CreateIssueInput,
  CreateMemberInput,
  CreateProjectInput,
  CreateSprintInput,
  CreateWorklogInput,
  FilterState,
  Issue,
  IssueDetailPayload,
  IssueStatus,
  Member,
  Project,
  Sprint,
  ToastItem,
  UpdateIssueInput,
  UpdateMemberInput,
  UpdateProjectInput,
  UpdateSprintInput,
} from '@/types/domain';

export const useWorkspaceStore = defineStore('workspace', () => {
  const prefs = usePreferencesStore();

  const loading = ref<boolean>(true);
  const members = ref<Member[]>([]);
  const projects = ref<Project[]>([]);
  const sprints = ref<Sprint[]>([]);
  const issues = ref<Issue[]>([]);
  const recentActivities = ref<ActivityLog[]>([]);

  const currentProjectId = ref<string>(localStorage.getItem('taskstracer.currentProjectId') || '');
  const activeView = ref<ActiveView>('board');
  const boardSwimlane = ref<'none' | 'assignee' | 'priority'>('none');

  // Modals & Drawers
  const selectedIssueId = ref<string | null>(null);
  const issueDetail = ref<IssueDetailPayload | null>(null);
  const detailLoading = ref<boolean>(false);

  const showCreateIssueModal = ref<boolean>(false);
  const createIssueDefaults = ref<Partial<CreateIssueInput>>({});
  const showCreateProjectModal = ref<boolean>(false);
  const showCommandPalette = ref<boolean>(false);
  const showSettingsModal = ref<boolean>(false);

  const toasts = ref<ToastItem[]>([]);
  const isNativeTauri = isTauriRuntime();

  const filters = ref<FilterState>({
    query: '',
    assigneeId: '',
    priority: '',
    issueType: '',
    status: '',
    sprintScope: 'active',
    onlyMine: false,
    component: '',
  });

  function pushToast(message: string, type: ToastItem['type'] = 'success') {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    toasts.value.push({ id, type, message });
    setTimeout(() => {
      toasts.value = toasts.value.filter((x) => x.id !== id);
    }, 3400);
  }

  function dismissToast(id: string) {
    toasts.value = toasts.value.filter((x) => x.id !== id);
  }

  const currentProject = computed<Project | null>(() => {
    return projects.value.find((p) => p.id === currentProjectId.value) || projects.value[0] || null;
  });

  const memberMap = computed<Record<string, Member>>(() => {
    const map: Record<string, Member> = {};
    for (const m of members.value) map[m.id] = m;
    return map;
  });

  const projectSprints = computed<Sprint[]>(() => {
    const pid = currentProject.value?.id;
    if (!pid) return [];
    return sprints.value.filter((s) => s.projectId === pid);
  });

  const activeSprint = computed<Sprint | null>(() => {
    return projectSprints.value.find((s) => s.status === 'active') || null;
  });

  const projectIssues = computed<Issue[]>(() => {
    const pid = currentProject.value?.id;
    if (!pid) return [];
    return issues.value.filter((i) => i.projectId === pid);
  });

  const projectEpics = computed<Issue[]>(() => {
    return projectIssues.value.filter((i) => i.issueType === 'epic');
  });

  const subtaskStatsByParent = computed<Record<string, { total: number; done: number }>>(() => {
    const stats: Record<string, { total: number; done: number }> = {};
    for (const iss of projectIssues.value) {
      if (iss.parentId && iss.issueType === 'subtask') {
        if (!stats[iss.parentId]) stats[iss.parentId] = { total: 0, done: 0 };
        stats[iss.parentId].total += 1;
        if (iss.status === 'done') stats[iss.parentId].done += 1;
      }
    }
    return stats;
  });

  function matchesBaseFilter(issue: Issue): boolean {
    const f = filters.value;
    if (f.query.trim()) {
      const q = f.query.trim().toLowerCase();
      const inKey = issue.key.toLowerCase().includes(q);
      const inTitle = issue.title.toLowerCase().includes(q);
      const inLabels = issue.labels.some((l) => l.toLowerCase().includes(q));
      const inComp = issue.component.toLowerCase().includes(q);
      if (!inKey && !inTitle && !inLabels && !inComp) return false;
    }
    if (f.onlyMine && issue.assigneeId !== prefs.currentUserId) return false;
    if (f.assigneeId === '__unassigned__' && issue.assigneeId !== null) return false;
    if (f.assigneeId && f.assigneeId !== '__unassigned__' && issue.assigneeId !== f.assigneeId) return false;
    if (f.priority && issue.priority !== f.priority) return false;
    if (f.issueType && issue.issueType !== f.issueType) return false;
    if (f.status && issue.status !== f.status) return false;
    if (f.component && issue.component !== f.component) return false;
    return true;
  }

  const filteredBoardIssues = computed<Issue[]>(() => {
    return projectIssues.value
      .filter((i) => i.issueType !== 'epic' && i.issueType !== 'subtask')
      .filter((i) => {
        const scope = filters.value.sprintScope;
        if (scope === 'active') {
          if (activeSprint.value) {
            return i.sprintId === activeSprint.value.id;
          }
          return i.status !== 'backlog';
        }
        if (scope === 'backlog') {
          return !i.sprintId;
        }
        if (scope !== 'all') {
          return i.sprintId === scope;
        }
        return true;
      })
      .filter(matchesBaseFilter)
      .sort((a, b) => a.position - b.position);
  });

  const filteredAllProjectIssues = computed<Issue[]>(() => {
    return projectIssues.value.filter(matchesBaseFilter);
  });

  function resetFilters() {
    filters.value = {
      query: '',
      assigneeId: '',
      priority: '',
      issueType: '',
      status: '',
      sprintScope: 'active',
      onlyMine: false,
      component: '',
    };
  }

  function selectProject(projectId: string) {
    currentProjectId.value = projectId;
    localStorage.setItem('taskstracer.currentProjectId', projectId);
    selectedIssueId.value = null;
    issueDetail.value = null;
  }

  function hydrateBootstrap(data: {
    members: Member[];
    projects: Project[];
    sprints: Sprint[];
    issues: Issue[];
    recentActivities: ActivityLog[];
  }) {
    members.value = data.members;
    projects.value = data.projects;
    sprints.value = data.sprints;
    issues.value = data.issues;
    recentActivities.value = data.recentActivities;

    if (!projects.value.some((p) => p.id === currentProjectId.value)) {
      currentProjectId.value = projects.value[0]?.id || '';
      localStorage.setItem('taskstracer.currentProjectId', currentProjectId.value);
    }
    if (!members.value.some((m) => m.id === prefs.currentUserId) && members.value[0]) {
      prefs.currentUserId = members.value[0].id;
    }
  }

  async function initWorkspace() {
    loading.value = true;
    try {
      const boot = await api.bootstrapWorkspace();
      hydrateBootstrap(boot);
    } catch (err) {
      pushToast(String(err), 'error');
    } finally {
      loading.value = false;
    }
  }

  async function openIssueDetail(issueId: string) {
    selectedIssueId.value = issueId;
    detailLoading.value = true;
    try {
      const detail = await api.getIssueDetail(issueId);
      issueDetail.value = detail;
      // Ensure current project switches if opened from global search
      if (detail.issue.projectId !== currentProjectId.value) {
        currentProjectId.value = detail.issue.projectId;
        localStorage.setItem('taskstracer.currentProjectId', detail.issue.projectId);
      }
    } catch (err) {
      pushToast(String(err), 'error');
    } finally {
      detailLoading.value = false;
    }
  }

  function closeIssueDetail() {
    selectedIssueId.value = null;
    issueDetail.value = null;
  }

  function openCreateIssueModal(defaults: Partial<CreateIssueInput> = {}) {
    createIssueDefaults.value = defaults;
    showCreateIssueModal.value = true;
  }

  async function createIssue(input: CreateIssueInput): Promise<Issue | null> {
    try {
      const created = await api.createIssue({
        ...input,
        reporterId: input.reporterId || prefs.currentUserId,
      });
      issues.value.push(created);
      const proj = projects.value.find((p) => p.id === created.projectId);
      if (proj) proj.nextIssueNum += 1;

      if (selectedIssueId.value && created.parentId === selectedIssueId.value) {
        await openIssueDetail(selectedIssueId.value);
      }
      const boot = await api.bootstrapWorkspace();
      recentActivities.value = boot.recentActivities;
      pushToast(`${created.key} — ${created.title}`);
      return created;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function updateIssue(input: UpdateIssueInput): Promise<Issue | null> {
    try {
      const updated = await api.updateIssue({
        ...input,
        actorId: input.actorId || prefs.currentUserId,
      });
      const idx = issues.value.findIndex((i) => i.id === updated.id);
      if (idx >= 0) issues.value[idx] = updated;

      if (selectedIssueId.value === updated.id) {
        await openIssueDetail(updated.id);
      } else if (selectedIssueId.value && updated.parentId === selectedIssueId.value) {
        await openIssueDetail(selectedIssueId.value);
      }
      const boot = await api.bootstrapWorkspace();
      recentActivities.value = boot.recentActivities;
      return updated;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function moveIssueColumn(issueId: string, targetStatus: IssueStatus, orderedIds: string[]) {
    // Optimistic UI update for snappy drag & drop
    const prevSnapshot = issues.value.map((i) => ({ ...i }));
    const item = issues.value.find((i) => i.id === issueId);
    if (item) {
      item.status = targetStatus;
      item.resolution = targetStatus === 'done' ? 'done' : null;
    }
    orderedIds.forEach((id, idx) => {
      const target = issues.value.find((x) => x.id === id);
      if (target) target.position = idx + 1;
    });

    try {
      const updated = await api.moveIssue(issueId, targetStatus, orderedIds, prefs.currentUserId);
      const idx = issues.value.findIndex((i) => i.id === updated.id);
      if (idx >= 0) issues.value[idx] = updated;
      if (selectedIssueId.value === issueId) {
        await openIssueDetail(issueId);
      }
      const boot = await api.bootstrapWorkspace();
      recentActivities.value = boot.recentActivities;
    } catch (err) {
      issues.value = prevSnapshot;
      pushToast(String(err), 'error');
    }
  }

  async function deleteIssue(issueId: string) {
    try {
      await api.deleteIssue(issueId, prefs.currentUserId);
      issues.value = issues.value
        .filter((i) => i.id !== issueId && !(i.parentId === issueId && i.issueType === 'subtask'))
        .map((i) => (i.parentId === issueId ? { ...i, parentId: null } : i));
      if (selectedIssueId.value === issueId) {
        closeIssueDetail();
      } else if (selectedIssueId.value) {
        await openIssueDetail(selectedIssueId.value);
      }
      pushToast('Issue deleted');
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function addComment(input: Omit<CreateCommentInput, 'authorId'>) {
    try {
      await api.addComment({
        ...input,
        authorId: prefs.currentUserId,
      });
      if (selectedIssueId.value === input.issueId) {
        await openIssueDetail(input.issueId);
      }
      const boot = await api.bootstrapWorkspace();
      recentActivities.value = boot.recentActivities;
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function deleteComment(commentId: string) {
    try {
      await api.deleteComment(commentId);
      if (selectedIssueId.value) {
        await openIssueDetail(selectedIssueId.value);
      }
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function addWorklog(input: Omit<CreateWorklogInput, 'authorId'>) {
    try {
      const res = await api.addWorklog({
        ...input,
        authorId: prefs.currentUserId,
      });
      const iss = issues.value.find((i) => i.id === res.issueId);
      if (iss) iss.loggedHours = res.totalLoggedHours;
      if (selectedIssueId.value === res.issueId) {
        await openIssueDetail(res.issueId);
      }
      const boot = await api.bootstrapWorkspace();
      recentActivities.value = boot.recentActivities;
      pushToast(`+${input.hours}h logged`);
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function deleteWorklog(worklogId: string) {
    try {
      const res = await api.deleteWorklog(worklogId);
      if (res) {
        const iss = issues.value.find((i) => i.id === res.issueId);
        if (iss) iss.loggedHours = res.totalLoggedHours;
        if (selectedIssueId.value === res.issueId) {
          await openIssueDetail(res.issueId);
        }
      }
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function createSprint(input: CreateSprintInput) {
    try {
      const sp = await api.createSprint(input);
      sprints.value.push(sp);
      pushToast(sp.name);
      return sp;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function updateSprint(input: UpdateSprintInput) {
    try {
      const updated = await api.updateSprint({
        ...input,
        actorId: prefs.currentUserId,
      });
      const boot = await api.bootstrapWorkspace();
      hydrateBootstrap(boot);
      pushToast(updated.name);
      return updated;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function deleteSprint(sprintId: string) {
    try {
      await api.deleteSprint(sprintId);
      sprints.value = sprints.value.filter((s) => s.id !== sprintId);
      issues.value = issues.value.map((i) => (i.sprintId === sprintId ? { ...i, sprintId: null } : i));
      pushToast('Sprint removed');
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function createProject(input: CreateProjectInput) {
    try {
      const proj = await api.createProject(input);
      projects.value.push(proj);
      selectProject(proj.id);
      pushToast(`${proj.key} — ${proj.name}`);
      return proj;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function updateProject(input: UpdateProjectInput) {
    try {
      const proj = await api.updateProject(input);
      const idx = projects.value.findIndex((p) => p.id === proj.id);
      if (idx >= 0) projects.value[idx] = proj;
      pushToast(proj.name);
      return proj;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function addProjectMember(projectId: string, memberId: string): Promise<boolean> {
    try {
      const project = await api.addProjectMember(projectId, memberId);
      const idx = projects.value.findIndex((item) => item.id === project.id);
      if (idx >= 0) projects.value[idx] = project;
      pushToast(`${memberMap.value[memberId]?.name || memberId} added to project`);
      return true;
    } catch (err) {
      pushToast(String(err), 'error');
      return false;
    }
  }

  async function removeProjectMember(projectId: string, memberId: string): Promise<boolean> {
    try {
      const project = await api.removeProjectMember(projectId, memberId);
      const idx = projects.value.findIndex((item) => item.id === project.id);
      if (idx >= 0) projects.value[idx] = project;
      pushToast(`${memberMap.value[memberId]?.name || memberId} removed from project`);
      return true;
    } catch (err) {
      pushToast(String(err), 'error');
      return false;
    }
  }

  async function deleteProject(projectId: string) {
    if (projects.value.length <= 1) {
      pushToast('At least one project must be kept.', 'error');
      return;
    }
    try {
      await api.deleteProject(projectId);
      const boot = await api.bootstrapWorkspace();
      hydrateBootstrap(boot);
      activeView.value = 'board';
      pushToast('Project deleted');
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  async function createMember(input: CreateMemberInput) {
    try {
      const member = await api.createMember(input);
      members.value.push(member);
      pushToast(member.name);
      return member;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function updateMember(input: UpdateMemberInput) {
    try {
      const member = await api.updateMember(input);
      const idx = members.value.findIndex((item) => item.id === member.id);
      if (idx >= 0) members.value[idx] = member;
      pushToast(member.name);
      return member;
    } catch (err) {
      pushToast(String(err), 'error');
      return null;
    }
  }

  async function deleteMember(memberId: string): Promise<boolean> {
    if (members.value.length <= 1) {
      pushToast('At least one member must remain.', 'error');
      return false;
    }

    try {
      await api.deleteMember(memberId);
      members.value = members.value.filter((member) => member.id !== memberId);
      projects.value = projects.value.map((project) => ({
        ...project,
        memberIds: project.memberIds.filter((id) => id !== memberId),
        leadId: project.leadId === memberId ? null : project.leadId,
      }));
      issues.value = issues.value.map((issue) => ({
        ...issue,
        assigneeId: issue.assigneeId === memberId ? null : issue.assigneeId,
        reporterId: issue.reporterId === memberId ? null : issue.reporterId,
      }));
      if (prefs.currentUserId === memberId) {
        prefs.currentUserId = members.value[0]?.id || '';
      }
      pushToast('Member deleted');
      return true;
    } catch (err) {
      pushToast(String(err), 'error');
      return false;
    }
  }

  async function exportBackup(): Promise<string> {
    return api.exportBackupJson();
  }

  async function importBackup(jsonContent: string) {
    try {
      const boot = await api.importBackupJson(jsonContent);
      hydrateBootstrap(boot);
      closeIssueDetail();
      pushToast('Workspace backup restored successfully');
    } catch (err) {
      pushToast(String(err), 'error');
    }
  }

  return {
    loading,
    isNativeTauri,
    members,
    projects,
    sprints,
    issues,
    recentActivities,
    currentProjectId,
    currentProject,
    memberMap,
    projectSprints,
    activeSprint,
    projectIssues,
    projectEpics,
    subtaskStatsByParent,
    filteredBoardIssues,
    filteredAllProjectIssues,
    activeView,
    boardSwimlane,
    filters,
    selectedIssueId,
    issueDetail,
    detailLoading,
    showCreateIssueModal,
    createIssueDefaults,
    showCreateProjectModal,
    showCommandPalette,
    showSettingsModal,
    toasts,
    pushToast,
    dismissToast,
    resetFilters,
    selectProject,
    initWorkspace,
    openIssueDetail,
    closeIssueDetail,
    openCreateIssueModal,
    createIssue,
    updateIssue,
    moveIssueColumn,
    deleteIssue,
    addComment,
    deleteComment,
    addWorklog,
    deleteWorklog,
    createSprint,
    updateSprint,
    deleteSprint,
    createProject,
    updateProject,
    addProjectMember,
    removeProjectMember,
    deleteProject,
    createMember,
    updateMember,
    deleteMember,
    exportBackup,
    importBackup,
  };
});
