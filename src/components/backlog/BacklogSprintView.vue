<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import {
  Plus,
  Play,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Trash2,
  Calendar,
  Pencil,
  GripVertical,
  FileText,
  FilePlus2,
  X,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { Issue, Sprint } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const pageScrollRef = ref<HTMLElement | null>(null);
const collapsedGroups = ref<Record<string, boolean>>({});
const showSprintForm = ref<boolean>(false);
const editingSprint = ref<Sprint | null>(null);
const sprintName = ref<string>('');
const sprintGoal = ref<string>('');
const sprintStart = ref<string>('');
const sprintEnd = ref<string>('');

const completingSprint = ref<Sprint | null>(null);
const moveUnfinishedTarget = ref<string>('');

const quickBacklogTitle = ref<string>('');
const showCompletedSprints = ref<boolean>(false);

// --- Tactile Pointer Row Drag between Sprints & Backlog ---
interface PendingBacklogDrag {
  issueId: string;
  sourceGroupId: string; // sprintId or '__backlog__'
  pointerId: number;
  startX: number;
  startY: number;
  grabOffsetX: number;
  grabOffsetY: number;
  width: number;
  height: number;
}

const draggingIssueId = ref<string | null>(null);
const hoverGroupId = ref<string | null>(null);
const dragRowWidth = ref<number>(640);
const dragRowHeight = ref<number>(42);
const rowFloatX = ref<number>(0);
const rowFloatY = ref<number>(0);
const rowOriginX = ref<number>(120);
const rowOriginY = ref<number>(20);
const rowLiftScale = ref<number>(1);
const isRowLifted = ref<boolean>(false);

let pendingDrag: PendingBacklogDrag | null = null;
let pointerX = 0;
let pointerY = 0;
let dragRafId: number | null = null;
let suppressRowClick = false;

const draggedIssue = computed<Issue | null>(() =>
  draggingIssueId.value ? ws.projectIssues.find((i) => i.id === draggingIssueId.value) || null : null,
);

const visibleSprints = computed(() => {
  const order = { active: 0, planned: 1, completed: 2 };
  return [...ws.projectSprints]
    .filter((s) => showCompletedSprints.value || s.status !== 'completed')
    .sort((a, b) => order[a.status] - order[b.status]);
});

const plannedSprints = computed(() => ws.projectSprints.filter((s) => s.status === 'planned'));

const nonEpicNonSubIssues = computed(() =>
  ws.filteredAllProjectIssues.filter(
    (i) => !i.archivedAt && i.issueType !== 'epic' && i.issueType !== 'subtask',
  ),
);

function issuesForSprint(sprintId: string): Issue[] {
  return nonEpicNonSubIssues.value.filter((i) => i.sprintId === sprintId);
}

function documentsForSprint(sprintId: string) {
  return ws.documents.filter((doc) => doc.projectId === ws.currentProjectId && doc.sprintId === sprintId);
}

function openOrCreateSprintDoc(sp: Sprint) {
  const existing = documentsForSprint(sp.id);
  if (existing.length > 0) {
    ws.openProjectDocument(existing[0].id);
    return;
  }
  const sprintIssues = issuesForSprint(sp.id);
  const checklist = sprintIssues
    .map((iss) => `- [${ws.isDoneStatus(iss.status) ? 'x' : ' '}] #${iss.key}`)
    .join('\n');
  ws.startLinkedProjectDocument({
    projectId: sp.projectId,
    category: 'iteration_plan',
    title: `${sp.name} — ${prefs.t.documents.categories.iteration_plan}`,
    sprintId: sp.id,
    initialContent:
      `## 迭代目标\n\n${sp.goal || '补充本轮迭代核心交付目标…'}\n\n` +
      `## 排期与范围 (${sp.startDate || '?'} → ${sp.endDate || '?'})\n\n` +
      `${checklist || '- [ ] 待规划任务'}\n\n## 迭代回顾与风险记录\n\n`,
  });
}

const backlogIssues = computed(() => nonEpicNonSubIssues.value.filter((i) => !i.sprintId));

function sprintPointsStats(list: Issue[]) {
  const total = list.reduce((s, i) => s + (i.storyPoints || 0), 0);
  const done = list.filter((i) => ws.isDoneStatus(i.status)).reduce((s, i) => s + (i.storyPoints || 0), 0);
  return { total, done };
}

function toggleGroup(id: string) {
  collapsedGroups.value[id] = !collapsedGroups.value[id];
}

function openCreateSprint() {
  editingSprint.value = null;
  const idx = ws.projectSprints.length + 1;
  const today = new Date().toISOString().slice(0, 10);
  const twoWeeks = new Date(Date.now() + 14 * 86400 * 1000).toISOString().slice(0, 10);
  sprintName.value = `Sprint ${idx}`;
  sprintGoal.value = '';
  sprintStart.value = today;
  sprintEnd.value = twoWeeks;
  showSprintForm.value = true;
}

function openEditSprint(sp: Sprint) {
  editingSprint.value = sp;
  sprintName.value = sp.name;
  sprintGoal.value = sp.goal;
  sprintStart.value = sp.startDate || '';
  sprintEnd.value = sp.endDate || '';
  showSprintForm.value = true;
}

async function submitSprintForm() {
  if (!ws.currentProject || !sprintName.value.trim()) return;
  if (editingSprint.value) {
    await ws.updateSprint({
      id: editingSprint.value.id,
      name: sprintName.value,
      goal: sprintGoal.value,
      status: editingSprint.value.status,
      startDate: sprintStart.value || null,
      endDate: sprintEnd.value || null,
    });
  } else {
    await ws.createSprint({
      projectId: ws.currentProject.id,
      name: sprintName.value,
      goal: sprintGoal.value,
      startDate: sprintStart.value || null,
      endDate: sprintEnd.value || null,
    });
  }
  showSprintForm.value = false;
}

async function handleStartSprint(sp: Sprint) {
  const today = sp.startDate || new Date().toISOString().slice(0, 10);
  const end = sp.endDate || new Date(Date.now() + 14 * 86400 * 1000).toISOString().slice(0, 10);
  await ws.updateSprint({
    id: sp.id,
    name: sp.name,
    goal: sp.goal,
    status: 'active',
    startDate: today,
    endDate: end,
  });
}

function openCompleteSprintModal(sp: Sprint) {
  completingSprint.value = sp;
  moveUnfinishedTarget.value = plannedSprints.value[0]?.id || '';
}

async function confirmCompleteSprint() {
  if (!completingSprint.value) return;
  await ws.updateSprint({
    id: completingSprint.value.id,
    name: completingSprint.value.name,
    goal: completingSprint.value.goal,
    status: 'completed',
    startDate: completingSprint.value.startDate,
    endDate: completingSprint.value.endDate,
    moveUnfinishedToSprintId: moveUnfinishedTarget.value || null,
  });
  completingSprint.value = null;
}

async function assignIssueSprint(issue: Issue, targetSprintId: string) {
  const firstBoardStatus =
    ws.visibleProjectBoardColumns[0]?.status || ws.projectBoardColumns[0]?.status || 'todo';
  await ws.updateIssue({
    id: issue.id,
    sprintId: targetSprintId, // "" moves to Backlog
    status: targetSprintId && issue.status === 'backlog' ? firstBoardStatus : issue.status,
  });
}

function stopDragLoop() {
  if (dragRafId !== null) {
    cancelAnimationFrame(dragRafId);
    dragRafId = null;
  }
}

function resetBacklogDrag() {
  stopDragLoop();
  document.body.classList.remove('kanban-dragging');
  pendingDrag = null;
  draggingIssueId.value = null;
  hoverGroupId.value = null;
  rowLiftScale.value = 1;
  isRowLifted.value = false;
}

function updateHoveredGroup(clientX: number, clientY: number) {
  const groupEl = document
    .elementFromPoint(clientX, clientY)
    ?.closest<HTMLElement>('[data-backlog-group]');
  hoverGroupId.value = groupEl?.dataset.backlogGroup || null;
}

function tickBacklogDrag() {
  if (!draggingIssueId.value || !pendingDrag) {
    dragRafId = null;
    return;
  }

  rowLiftScale.value += (1.015 - rowLiftScale.value) * 0.25;

  const scroller = pageScrollRef.value;
  if (scroller && scroller.scrollHeight > scroller.clientHeight) {
    const rect = scroller.getBoundingClientRect();
    const edge = 56;
    const maxSpeed = 14;
    let scrolled = false;

    if (pointerY > rect.bottom - edge && scroller.scrollTop < scroller.scrollHeight - scroller.clientHeight) {
      const ratio = Math.min(1, (pointerY - (rect.bottom - edge)) / edge);
      scroller.scrollTop += Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    } else if (pointerY < rect.top + edge && scroller.scrollTop > 0) {
      const ratio = Math.min(1, (rect.top + edge - pointerY) / edge);
      scroller.scrollTop -= Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    }

    if (scrolled) {
      updateHoveredGroup(pointerX, pointerY);
    }
  }

  dragRafId = requestAnimationFrame(tickBacklogDrag);
}

function onRowPointerDown(e: PointerEvent, issue: Issue, groupId: string) {
  if (!e.isPrimary || (e.pointerType === 'mouse' && e.button !== 0)) return;
  if ((e.target as HTMLElement).closest('button:not([data-issue-drag-handle]), select, input, a')) return;

  const rowEl = e.currentTarget as HTMLElement | null;
  if (!rowEl) return;
  const rect = rowEl.getBoundingClientRect();

  pointerX = e.clientX;
  pointerY = e.clientY;
  pendingDrag = {
    issueId: issue.id,
    sourceGroupId: groupId,
    pointerId: e.pointerId,
    startX: e.clientX,
    startY: e.clientY,
    grabOffsetX: e.clientX - rect.left,
    grabOffsetY: e.clientY - rect.top,
    width: Math.min(rect.width, 720),
    height: rect.height,
  };
}

function onWindowPointerMove(e: PointerEvent) {
  if (!pendingDrag || e.pointerId !== pendingDrag.pointerId) return;

  pointerX = e.clientX;
  pointerY = e.clientY;

  if (!draggingIssueId.value) {
    if (Math.hypot(e.clientX - pendingDrag.startX, e.clientY - pendingDrag.startY) < 5) return;

    window.getSelection()?.removeAllRanges();
    document.body.classList.add('kanban-dragging');

    dragRowWidth.value = pendingDrag.width;
    dragRowHeight.value = pendingDrag.height;
    rowOriginX.value = Math.min(pendingDrag.grabOffsetX, pendingDrag.width - 24);
    rowOriginY.value = pendingDrag.grabOffsetY;
    draggingIssueId.value = pendingDrag.issueId;
    hoverGroupId.value = pendingDrag.sourceGroupId;
    rowLiftScale.value = 1;
    isRowLifted.value = false;

    requestAnimationFrame(() => {
      if (draggingIssueId.value) isRowLifted.value = true;
    });

    stopDragLoop();
    dragRafId = requestAnimationFrame(tickBacklogDrag);
  }

  rowFloatX.value = e.clientX - rowOriginX.value;
  rowFloatY.value = e.clientY - rowOriginY.value;
  updateHoveredGroup(e.clientX, e.clientY);
}

async function onWindowPointerUp(e: PointerEvent) {
  if (!pendingDrag || e.pointerId !== pendingDrag.pointerId) return;

  if (!draggingIssueId.value) {
    pendingDrag = null;
    return;
  }

  suppressRowClick = true;
  window.setTimeout(() => {
    suppressRowClick = false;
  }, 60);

  const issueId = pendingDrag.issueId;
  const sourceGroup = pendingDrag.sourceGroupId;
  const targetGroup = hoverGroupId.value;
  resetBacklogDrag();

  if (targetGroup && targetGroup !== sourceGroup) {
    const issue = ws.projectIssues.find((i) => i.id === issueId);
    if (issue) {
      await assignIssueSprint(issue, targetGroup === '__backlog__' ? '' : targetGroup);
    }
  }
}

function onWindowPointerCancel(e: PointerEvent) {
  if (pendingDrag?.pointerId === e.pointerId) {
    resetBacklogDrag();
  }
}

function onWindowKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape' && draggingIssueId.value) {
    e.preventDefault();
    e.stopPropagation();
    resetBacklogDrag();
  }
}

function onRowClick(issueId: string) {
  if (suppressRowClick || draggingIssueId.value) return;
  ws.openIssueDetail(issueId);
}

async function submitQuickBacklog() {
  const title = quickBacklogTitle.value.trim();
  if (!title || !ws.currentProject) return;
  quickBacklogTitle.value = '';
  await ws.createIssue({
    projectId: ws.currentProject.id,
    title,
    description: '',
    issueType: 'task',
    status: 'backlog',
    priority: 'medium',
    sprintId: null,
    estimatedHours: 0,
    labels: [],
    component: '',
  });
}

onMounted(() => {
  window.addEventListener('pointermove', onWindowPointerMove);
  window.addEventListener('pointerup', onWindowPointerUp);
  window.addEventListener('pointercancel', onWindowPointerCancel);
  window.addEventListener('keydown', onWindowKeyDown, true);
});

onUnmounted(() => {
  resetBacklogDrag();
  window.removeEventListener('pointermove', onWindowPointerMove);
  window.removeEventListener('pointerup', onWindowPointerUp);
  window.removeEventListener('pointercancel', onWindowPointerCancel);
  window.removeEventListener('keydown', onWindowKeyDown, true);
});
</script>

<template>
  <div ref="pageScrollRef" class="h-full overflow-y-auto p-5 space-y-5">
    <!-- Top Actions Bar -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <button
          type="button"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-slate-900 hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-700 text-white text-xs font-semibold transition-colors"
          @click="openCreateSprint"
        >
          <Plus class="w-3.5 h-3.5" aria-hidden="true" />
          <span>{{ prefs.t.backlog.createSprint }}</span>
        </button>

        <label class="inline-flex items-center gap-1.5 text-xs text-slate-600 dark:text-slate-400 select-none">
          <input
            v-model="showCompletedSprints"
            type="checkbox"
            class="rounded border-slate-300 dark:border-slate-700 text-blue-600"
          />
          <span>{{ prefs.t.sprintStatus.completed }} ({{ ws.projectSprints.filter((s) => s.status === 'completed').length }})</span>
        </label>
      </div>
    </div>

    <!-- Create / Edit Sprint Inline Panel -->
    <form
      v-if="showSprintForm"
      class="rounded-xl border border-blue-200 dark:border-blue-800/80 bg-white dark:bg-[#11162A] p-4 space-y-3"
      @submit.prevent="submitSprintForm"
    >
      <div class="flex items-center justify-between">
        <h3 class="text-xs font-bold uppercase tracking-wider text-blue-700 dark:text-blue-300">
          {{ editingSprint ? prefs.t.backlog.editSprint : prefs.t.backlog.createSprint }}
        </h3>
        <button
          type="button"
          class="p-1 rounded text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
          @click="showSprintForm = false"
        >
          <X class="w-4 h-4" aria-hidden="true" />
        </button>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <label class="block text-[11px] font-medium text-slate-600 dark:text-slate-400 mb-1">Sprint</label>
          <input
            v-model="sprintName"
            type="text"
            required
            :placeholder="prefs.t.backlog.sprintNamePlaceholder"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-xs"
          />
        </div>
        <div>
          <label class="block text-[11px] font-medium text-slate-600 dark:text-slate-400 mb-1">
            {{ prefs.t.backlog.startDate }}
          </label>
          <input
            v-model="sprintStart"
            type="date"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-xs"
          />
        </div>
        <div>
          <label class="block text-[11px] font-medium text-slate-600 dark:text-slate-400 mb-1">
            {{ prefs.t.backlog.endDate }}
          </label>
          <input
            v-model="sprintEnd"
            type="date"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-xs"
          />
        </div>
      </div>

      <div>
        <input
          v-model="sprintGoal"
          type="text"
          :placeholder="prefs.t.backlog.sprintGoalPlaceholder"
          class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-xs"
        />
      </div>

      <div class="flex justify-end gap-2">
        <button
          type="button"
          class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-xs font-medium"
          @click="showSprintForm = false"
        >
          {{ prefs.t.issue.cancel }}
        </button>
        <button
          type="submit"
          class="px-3.5 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold"
        >
          {{ prefs.t.issue.save }}
        </button>
      </div>
    </form>

    <!-- Sprint Containers -->
    <section
      v-for="sp in visibleSprints"
      :key="sp.id"
      :data-backlog-group="sp.id"
      :class="[
        'rounded-xl border bg-white dark:bg-[#0E1223] overflow-hidden transition-[border-color,box-shadow,background-color] duration-150',
        draggingIssueId && hoverGroupId === sp.id
          ? 'border-blue-500 ring-2 ring-blue-500/25 bg-blue-50/20 dark:bg-blue-950/15'
          : 'border-slate-200 dark:border-slate-800',
      ]"
    >
      <!-- Sprint Header -->
      <div
        class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 bg-slate-50/90 dark:bg-[#11162A] border-b border-slate-200/80 dark:border-slate-800"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <button
            type="button"
            class="p-0.5 rounded hover:bg-slate-200 dark:hover:bg-slate-800"
            @click="toggleGroup(sp.id)"
          >
            <ChevronRight v-if="collapsedGroups[sp.id]" class="w-4 h-4" aria-hidden="true" />
            <ChevronDown v-else class="w-4 h-4" aria-hidden="true" />
          </button>

          <div>
            <div class="flex items-center gap-2 flex-wrap">
              <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ sp.name }}</h3>
              <span
                :class="[
                  'px-2 py-0.5 rounded-full text-[10px] font-bold uppercase',
                  sp.status === 'active'
                    ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-300'
                    : sp.status === 'completed'
                      ? 'bg-slate-200 text-slate-700 dark:bg-slate-800 dark:text-slate-300'
                      : 'bg-blue-100 text-blue-800 dark:bg-blue-950 dark:text-blue-300',
                ]"
              >
                {{ prefs.t.sprintStatus[sp.status] }}
              </span>
              <span
                v-if="sp.startDate || sp.endDate"
                class="inline-flex items-center gap-1 text-[11px] text-slate-500 dark:text-slate-400"
              >
                <Calendar class="w-3 h-3" aria-hidden="true" />
                {{ sp.startDate || '?' }} → {{ sp.endDate || '?' }}
              </span>
            </div>
            <p v-if="sp.goal" class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">{{ sp.goal }}</p>
          </div>
        </div>

        <div class="flex items-center gap-2">
          <button
            type="button"
            :title="
              documentsForSprint(sp.id).length > 0
                ? documentsForSprint(sp.id)[0].title
                : prefs.t.documents.createLinkedDocument
            "
            :class="[
              'inline-flex items-center gap-1 px-2 py-1 rounded-md border text-xs font-medium transition-colors',
              documentsForSprint(sp.id).length > 0
                ? 'border-blue-200 bg-blue-50 text-blue-700 hover:bg-blue-100 dark:border-blue-800/70 dark:bg-blue-950/40 dark:text-blue-300 dark:hover:bg-blue-900/50'
                : 'border-slate-200 bg-white text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300 dark:hover:bg-slate-800',
            ]"
            @click="openOrCreateSprintDoc(sp)"
          >
            <FileText v-if="documentsForSprint(sp.id).length > 0" class="w-3.5 h-3.5" aria-hidden="true" />
            <FilePlus2 v-else class="w-3.5 h-3.5" aria-hidden="true" />
            <span class="hidden sm:inline">
              {{
                documentsForSprint(sp.id).length > 0
                  ? `${documentsForSprint(sp.id).length} ${prefs.t.documents.docsCountUnit}`
                  : prefs.t.documents.sprintPlanDoc
              }}
            </span>
          </button>

          <span
            class="px-2 py-1 rounded-md text-xs font-semibold bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-300"
          >
            {{ sprintPointsStats(issuesForSprint(sp.id)).done }} /
            {{ sprintPointsStats(issuesForSprint(sp.id)).total }} SP · {{ issuesForSprint(sp.id).length }}
          </span>

          <button
            v-if="sp.status === 'planned' && !ws.activeSprint"
            type="button"
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold transition-colors"
            @click="handleStartSprint(sp)"
          >
            <Play class="w-3.5 h-3.5" aria-hidden="true" />
            <span>{{ prefs.t.backlog.startSprint }}</span>
          </button>

          <button
            v-if="sp.status === 'active'"
            type="button"
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold transition-colors"
            @click="openCompleteSprintModal(sp)"
          >
            <CheckCircle2 class="w-3.5 h-3.5" aria-hidden="true" />
            <span>{{ prefs.t.backlog.completeSprint }}</span>
          </button>

          <button
            type="button"
            :title="prefs.t.backlog.editSprint"
            class="p-1.5 rounded-md border border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800"
            @click="openEditSprint(sp)"
          >
            <Pencil class="w-3.5 h-3.5" aria-hidden="true" />
          </button>

          <button
            v-if="sp.status !== 'active'"
            type="button"
            :title="prefs.t.backlog.deleteSprint"
            class="p-1.5 rounded-md border border-slate-200 dark:border-slate-700 text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40"
            @click="ws.deleteSprint(sp.id)"
          >
            <Trash2 class="w-3.5 h-3.5" aria-hidden="true" />
          </button>
        </div>
      </div>

      <!-- Sprint Issue Rows -->
      <div v-if="!collapsedGroups[sp.id]" class="divide-y divide-slate-100 dark:divide-slate-800/80">
        <div
          v-for="issue in issuesForSprint(sp.id)"
          :key="issue.id"
          :class="[
            'group flex items-center justify-between gap-3 px-4 py-2.5 cursor-grab active:cursor-grabbing select-none touch-none transition-colors',
            draggingIssueId === issue.id
              ? 'opacity-35 bg-blue-50/40 dark:bg-blue-950/20'
              : 'hover:bg-slate-50 dark:hover:bg-slate-800/40',
          ]"
          @pointerdown="onRowPointerDown($event, issue, sp.id)"
          @click="onRowClick(issue.id)"
        >
          <div class="flex items-center gap-2 min-w-0 flex-1">
            <GripVertical
              data-issue-drag-handle
              class="w-3.5 h-3.5 text-slate-300 group-hover:text-slate-500 dark:text-slate-600 dark:group-hover:text-slate-400 shrink-0 transition-colors"
              aria-hidden="true"
            />
            <IssueBadges kind="type" :value="issue.issueType" compact />
            <span class="font-mono text-xs font-semibold text-slate-500 dark:text-slate-400 shrink-0">
              {{ issue.key }}
            </span>
            <span
              :class="[
                'text-xs font-medium truncate',
                ws.isDoneStatus(issue.status)
                  ? 'line-through text-slate-400 dark:text-slate-500'
                  : 'text-slate-900 dark:text-slate-100',
              ]"
            >
              {{ issue.title }}
            </span>
          </div>

          <div class="flex items-center gap-2.5 shrink-0" @click.stop>
            <IssueBadges kind="priority" :value="issue.priority" compact />
            <IssueBadges kind="status" :value="issue.status" compact />

            <select
              :value="issue.sprintId || ''"
              class="px-2 py-0.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-[11px] text-slate-600 dark:text-slate-300 max-w-28 truncate"
              @change="assignIssueSprint(issue, ($event.target as HTMLSelectElement).value)"
            >
              <option value="">Backlog</option>
              <option v-for="s in ws.projectSprints" :key="s.id" :value="s.id">{{ s.name }}</option>
            </select>

            <span
              class="inline-flex items-center justify-center min-w-6 h-5 px-1.5 rounded-full text-[11px] font-bold bg-slate-100 dark:bg-slate-800 text-slate-700 dark:text-slate-300"
            >
              {{ issue.storyPoints ?? '-' }}
            </span>
            <MemberAvatar :member="issue.assigneeId ? ws.memberMap[issue.assigneeId] : null" size="sm" />
          </div>
        </div>

        <!-- Dashed Drop Slot Preview when dragging from another group -->
        <div
          v-if="draggingIssueId && hoverGroupId === sp.id && draggedIssue?.sprintId !== sp.id"
          :style="{ height: `${dragRowHeight}px` }"
          class="mx-3 my-2 rounded-lg border-2 border-dashed border-blue-400/75 bg-blue-500/6 dark:border-blue-500/60 dark:bg-blue-400/8"
          aria-hidden="true"
        />

        <div
          v-if="issuesForSprint(sp.id).length === 0 && !(draggingIssueId && hoverGroupId === sp.id)"
          class="px-4 py-6 text-center text-xs text-slate-400 dark:text-slate-500"
        >
          {{ prefs.t.backlog.noIssuesInSprint }}
        </div>
      </div>
    </section>

    <!-- Product Backlog Pool -->
    <section
      data-backlog-group="__backlog__"
      :class="[
        'rounded-xl border bg-white dark:bg-[#0E1223] overflow-hidden transition-[border-color,box-shadow,background-color] duration-150',
        draggingIssueId && hoverGroupId === '__backlog__'
          ? 'border-blue-500 ring-2 ring-blue-500/25 bg-blue-50/20 dark:bg-blue-950/15'
          : 'border-slate-200 dark:border-slate-800',
      ]"
    >
      <div
        class="flex items-center justify-between px-4 py-3 bg-slate-50/90 dark:bg-[#11162A] border-b border-slate-200/80 dark:border-slate-800"
      >
        <div>
          <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">
            {{ prefs.t.backlog.backlogPool }}
            <span class="ml-1.5 text-xs font-normal text-slate-500">({{ backlogIssues.length }})</span>
          </h3>
          <p class="text-xs text-slate-500 dark:text-slate-400">{{ prefs.t.backlog.backlogDesc }}</p>
        </div>

        <button
          type="button"
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 text-xs font-medium hover:bg-slate-100 dark:hover:bg-slate-800"
          @click="ws.openCreateIssueModal({ status: 'backlog', sprintId: null })"
        >
          <Plus class="w-3.5 h-3.5" aria-hidden="true" />
          <span>{{ prefs.t.app.createIssue }}</span>
        </button>
      </div>

      <div class="divide-y divide-slate-100 dark:divide-slate-800/80">
        <div
          v-for="issue in backlogIssues"
          :key="issue.id"
          :class="[
            'group flex items-center justify-between gap-3 px-4 py-2.5 cursor-grab active:cursor-grabbing select-none touch-none transition-colors',
            draggingIssueId === issue.id
              ? 'opacity-35 bg-blue-50/40 dark:bg-blue-950/20'
              : 'hover:bg-slate-50 dark:hover:bg-slate-800/40',
          ]"
          @pointerdown="onRowPointerDown($event, issue, '__backlog__')"
          @click="onRowClick(issue.id)"
        >
          <div class="flex items-center gap-2 min-w-0 flex-1">
            <GripVertical
              data-issue-drag-handle
              class="w-3.5 h-3.5 text-slate-300 group-hover:text-slate-500 dark:text-slate-600 dark:group-hover:text-slate-400 shrink-0 transition-colors"
              aria-hidden="true"
            />
            <IssueBadges kind="type" :value="issue.issueType" compact />
            <span class="font-mono text-xs font-semibold text-slate-500 dark:text-slate-400 shrink-0">
              {{ issue.key }}
            </span>
            <span class="text-xs font-medium text-slate-900 dark:text-slate-100 truncate">
              {{ issue.title }}
            </span>
          </div>

          <div class="flex items-center gap-2.5 shrink-0" @click.stop>
            <IssueBadges kind="priority" :value="issue.priority" compact />
            <IssueBadges kind="status" :value="issue.status" compact />

            <select
              :value="issue.sprintId || ''"
              class="px-2 py-0.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-[11px] text-slate-600 dark:text-slate-300 max-w-28 truncate"
              @change="assignIssueSprint(issue, ($event.target as HTMLSelectElement).value)"
            >
              <option value="">Backlog</option>
              <option v-for="s in ws.projectSprints.filter((x) => x.status !== 'completed')" :key="s.id" :value="s.id">
                {{ s.name }}
              </option>
            </select>

            <span
              class="inline-flex items-center justify-center min-w-6 h-5 px-1.5 rounded-full text-[11px] font-bold bg-slate-100 dark:bg-slate-800 text-slate-700 dark:text-slate-300"
            >
              {{ issue.storyPoints ?? '-' }}
            </span>
            <MemberAvatar :member="issue.assigneeId ? ws.memberMap[issue.assigneeId] : null" size="sm" />
          </div>
        </div>

        <!-- Dashed Drop Slot Preview when dragging back into Backlog -->
        <div
          v-if="draggingIssueId && hoverGroupId === '__backlog__' && Boolean(draggedIssue?.sprintId)"
          :style="{ height: `${dragRowHeight}px` }"
          class="mx-3 my-2 rounded-lg border-2 border-dashed border-blue-400/75 bg-blue-500/6 dark:border-blue-500/60 dark:bg-blue-400/8"
          aria-hidden="true"
        />
      </div>

      <!-- Inline Quick Add to Backlog -->
      <form
        class="p-3 bg-slate-50/50 dark:bg-[#0B0F1E]/60 border-t border-slate-100 dark:border-slate-800"
        @submit.prevent="submitQuickBacklog"
      >
        <input
          v-model="quickBacklogTitle"
          type="text"
          :placeholder="prefs.t.backlog.quickCreatePlaceholder"
          class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs"
        />
      </form>
    </section>

    <!-- Complete Sprint Modal -->
    <Transition name="dialog">
      <div
        v-if="completingSprint"
        class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/60 p-4"
      >
        <div class="dialog-surface w-full max-w-md rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] p-5 space-y-4">
          <div class="flex items-center justify-between">
            <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">
              {{ prefs.t.backlog.completeModalTitle }} — {{ completingSprint?.name }}
            </h3>
            <button type="button" @click="completingSprint = null">
              <X class="w-4 h-4 text-slate-400" aria-hidden="true" />
            </button>
          </div>

          <p class="text-xs text-slate-600 dark:text-slate-300">{{ prefs.t.backlog.completeSummary }}</p>

          <div class="grid grid-cols-2 gap-3 text-center">
            <div class="p-3 rounded-lg bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200 dark:border-emerald-900">
              <div class="text-lg font-bold text-emerald-700 dark:text-emerald-300">
                {{ issuesForSprint(completingSprint?.id || '').filter((i) => ws.isDoneStatus(i.status)).length }}
              </div>
              <div class="text-[11px] text-emerald-700/80 dark:text-emerald-400">
                {{ prefs.t.backlog.CompletedCount }}
              </div>
            </div>
            <div class="p-3 rounded-lg bg-amber-50 dark:bg-amber-950/40 border border-amber-200 dark:border-amber-900">
              <div class="text-lg font-bold text-amber-700 dark:text-amber-300">
                {{ issuesForSprint(completingSprint?.id || '').filter((i) => !ws.isDoneStatus(i.status)).length }}
              </div>
              <div class="text-[11px] text-amber-700/80 dark:text-amber-400">
                {{ prefs.t.backlog.UnfinishedCount }}
              </div>
            </div>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-700 dark:text-slate-300 mb-1">
              {{ prefs.t.backlog.moveUnfinishedTo }}
            </label>
            <select
              v-model="moveUnfinishedTarget"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-xs"
            >
              <option value="">{{ prefs.t.backlog.backlogPool }}</option>
              <option v-for="s in plannedSprints" :key="s.id" :value="s.id">{{ s.name }}</option>
            </select>
          </div>

          <div class="flex justify-end gap-2 pt-2">
            <button
              type="button"
              class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-xs font-medium"
              @click="completingSprint = null"
            >
              {{ prefs.t.issue.cancel }}
            </button>
            <button
              type="button"
              class="px-3.5 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold"
              @click="confirmCompleteSprint"
            >
              {{ prefs.t.backlog.completeSprint }}
            </button>
          </div>
        </div>
      </div>
    </Transition>

    <!-- Physical Floating Lifted Backlog/Sprint Row Overlay -->
    <Teleport to="body">
      <div
        v-if="draggingIssueId && draggedIssue"
        aria-hidden="true"
        :style="{
          width: `${dragRowWidth}px`,
          transform: `translate3d(${rowFloatX}px, ${rowFloatY}px, 0)`,
        }"
        class="pointer-events-none fixed left-0 top-0 z-120 will-change-transform"
      >
        <div
          :style="{
            transformOrigin: `${rowOriginX}px ${rowOriginY}px`,
            transform: `scale(${rowLiftScale})`,
          }"
          :class="[
            'flex items-center justify-between gap-3 rounded-lg border px-4 py-2.5 bg-white dark:bg-[#141A30] transition-shadow duration-150',
            isRowLifted
              ? 'border-blue-500 ring-2 ring-blue-500/20 shadow-[0_18px_36px_-10px_rgba(15,23,42,0.32)] dark:shadow-[0_20px_40px_-10px_rgba(0,0,0,0.72)]'
              : 'border-slate-300 dark:border-slate-700 shadow-md',
          ]"
        >
          <div class="flex items-center gap-2 min-w-0 flex-1">
            <GripVertical class="w-3.5 h-3.5 text-blue-500 shrink-0" />
            <IssueBadges kind="type" :value="draggedIssue.issueType" compact />
            <span class="font-mono text-xs font-semibold text-slate-500 dark:text-slate-400 shrink-0">
              {{ draggedIssue.key }}
            </span>
            <span class="text-xs font-semibold text-slate-900 dark:text-slate-100 truncate">
              {{ draggedIssue.title }}
            </span>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <IssueBadges kind="priority" :value="draggedIssue.priority" compact />
            <IssueBadges kind="status" :value="draggedIssue.status" compact />
            <MemberAvatar :member="draggedIssue.assigneeId ? ws.memberMap[draggedIssue.assigneeId] : null" size="sm" />
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
