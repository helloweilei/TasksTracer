<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import {
  Plus,
  Clock,
  GitBranch,
  Calendar,
  ArrowLeft,
  ArrowRight,
  AlertCircle,
  Zap,
  Move,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { Issue, IssuePriority, IssueStatus } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const COLUMNS: { status: IssueStatus; accent: string }[] = [
  { status: 'todo', accent: 'bg-slate-400' },
  { status: 'in_progress', accent: 'bg-blue-500' },
  { status: 'in_review', accent: 'bg-violet-500' },
  { status: 'done', accent: 'bg-emerald-500' },
];

const draggingIssueId = ref<string | null>(null);
const dragOverColumn = ref<IssueStatus | null>(null);
const dragOverCardId = ref<string | null>(null);
const boardScrollContainer = ref<HTMLElement | null>(null);
const dropAfterCard = ref(false);
const dragPointerX = ref(0);
const dragPointerY = ref(0);

interface PointerDragState {
  issueId: string;
  pointerId: number;
  startX: number;
  startY: number;
  started: boolean;
}

let pointerDrag: PointerDragState | null = null;
let suppressCardClick = false;

const epicMap = computed<Record<string, Issue>>(() => {
  const m: Record<string, Issue> = {};
  for (const e of ws.projectEpics) m[e.id] = e;
  return m;
});

const draggedIssue = computed(() =>
  draggingIssueId.value ? ws.projectIssues.find((issue) => issue.id === draggingIssueId.value) : null,
);
const dragFeedbackText = computed(() => {
  if (!draggingIssueId.value) return '';
  if (!dragOverColumn.value) return prefs.t.board.dragToColumn;

  const targetCard = dragOverCardId.value && dragOverCardId.value !== draggingIssueId.value
    ? ws.projectIssues.find((issue) => issue.id === dragOverCardId.value)
    : null;
  if (targetCard) {
    const placement = dropAfterCard.value ? prefs.t.board.insertAfterCard : prefs.t.board.insertBeforeCard;
    return `${placement} ${targetCard.key}`;
  }
  return `${prefs.t.board.dropToColumn} ${prefs.t.status[dragOverColumn.value]}`;
});

interface SwimlaneGroup {
  id: string;
  title: string;
  issues: Issue[];
}

const swimlanes = computed<SwimlaneGroup[]>(() => {
  const list = ws.filteredBoardIssues;
  if (ws.boardSwimlane === 'assignee') {
    const groups: SwimlaneGroup[] = ws.members.map((m) => ({
      id: m.id,
      title: `${m.name} · ${m.role}`,
      issues: list.filter((i) => i.assigneeId === m.id),
    }));
    const unassigned = list.filter((i) => !i.assigneeId);
    if (unassigned.length > 0) {
      groups.push({
        id: '__unassigned__',
        title: prefs.t.filters.unassigned,
        issues: unassigned,
      });
    }
    return groups.filter((g) => g.issues.length > 0);
  }

  if (ws.boardSwimlane === 'priority') {
    const order: IssuePriority[] = ['highest', 'high', 'medium', 'low', 'lowest'];
    return order
      .map((p) => ({
        id: p,
        title: prefs.t.priority[p],
        issues: list.filter((i) => i.priority === p),
      }))
      .filter((g) => g.issues.length > 0);
  }

  return [{ id: 'default', title: '', issues: list }];
});

function columnIssues(source: Issue[], status: IssueStatus): Issue[] {
  return source.filter((i) => i.status === status).sort((a, b) => a.position - b.position);
}

function columnPoints(source: Issue[], status: IssueStatus): number {
  return columnIssues(source, status).reduce((s, i) => s + (i.storyPoints || 0), 0);
}

function isOverdue(issue: Issue): boolean {
  if (!issue.dueDate || issue.status === 'done') return false;
  const today = new Date().toISOString().slice(0, 10);
  return issue.dueDate < today;
}

async function moveIssueToColumn(
  id: string,
  targetStatus: IssueStatus,
  overCardId: string | null = null,
  insertAfter = false,
) {
  const colList = ws.projectIssues
    .filter((i) => i.status === targetStatus && i.id !== id)
    .sort((a, b) => a.position - b.position)
    .map((i) => i.id);

  if (overCardId && colList.includes(overCardId)) {
    const idx = colList.indexOf(overCardId) + (insertAfter ? 1 : 0);
    colList.splice(idx, 0, id);
  } else {
    colList.push(id);
  }

  await ws.moveIssueColumn(id, targetStatus, colList);
}

function onCardPointerDown(e: PointerEvent, issue: Issue) {
  if (!e.isPrimary || (e.pointerType === 'mouse' && e.button !== 0)) return;
  if ((e.target as HTMLElement).closest('button, a, input, select, textarea')) return;

  pointerDrag = {
    issueId: issue.id,
    pointerId: e.pointerId,
    startX: e.clientX,
    startY: e.clientY,
    started: false,
  };
}

function onPointerMove(e: PointerEvent) {
  if (!pointerDrag || e.pointerId !== pointerDrag.pointerId) return;

  if (!pointerDrag.started) {
    const distance = Math.hypot(e.clientX - pointerDrag.startX, e.clientY - pointerDrag.startY);
    if (distance < 6) return;
    pointerDrag.started = true;
    draggingIssueId.value = pointerDrag.issueId;
  }

  dragPointerX.value = Math.max(8, Math.min(e.clientX + 16, window.innerWidth - 300));
  dragPointerY.value = Math.max(8, Math.min(e.clientY + 16, window.innerHeight - 72));

  const scrollContainer = boardScrollContainer.value;
  if (scrollContainer) {
    const bounds = scrollContainer.getBoundingClientRect();
    const edgeSize = 40;
    const maxScrollLeft = scrollContainer.scrollWidth - scrollContainer.clientWidth;
    if (e.clientX > bounds.right - edgeSize) {
      scrollContainer.scrollLeft = Math.min(maxScrollLeft, scrollContainer.scrollLeft + 16);
    } else if (e.clientX < bounds.left + edgeSize) {
      scrollContainer.scrollLeft = Math.max(0, scrollContainer.scrollLeft - 16);
    }
  }

  const target = document.elementFromPoint(e.clientX, e.clientY);
  const column = target?.closest<HTMLElement>('[data-kanban-status]');
  dragOverColumn.value =
    COLUMNS.find((item) => item.status === column?.dataset.kanbanStatus)?.status ?? null;
  const targetCard = target?.closest<HTMLElement>('[data-issue-id]');
  const targetCardBounds = targetCard?.getBoundingClientRect();
  dragOverCardId.value = targetCard?.dataset.issueId ?? null;
  dropAfterCard.value = targetCardBounds
    ? e.clientY >= targetCardBounds.top + targetCardBounds.height / 2
    : false;
}

function clearPointerDrag() {
  pointerDrag = null;
  draggingIssueId.value = null;
  dragOverColumn.value = null;
  dragOverCardId.value = null;
  dropAfterCard.value = false;
}

async function onPointerUp(e: PointerEvent) {
  if (!pointerDrag || e.pointerId !== pointerDrag.pointerId) return;
  const drag = pointerDrag;
  const target = document.elementFromPoint(e.clientX, e.clientY);
  const column = target?.closest<HTMLElement>('[data-kanban-status]');
  const targetStatus = COLUMNS.find((item) => item.status === column?.dataset.kanbanStatus)?.status;
  const targetCard = target?.closest<HTMLElement>('[data-issue-id]');
  const targetCardBounds = targetCard?.getBoundingClientRect();
  const overCardId = targetCard?.dataset.issueId ?? null;
  const insertAfter = targetCardBounds
    ? e.clientY >= targetCardBounds.top + targetCardBounds.height / 2
    : false;
  clearPointerDrag();
  if (!drag.started) return;

  suppressCardClick = true;
  window.setTimeout(() => {
    suppressCardClick = false;
  }, 0);

  if (targetStatus && overCardId !== drag.issueId) {
    await moveIssueToColumn(drag.issueId, targetStatus, overCardId, insertAfter);
  }
}

function onPointerCancel(e: PointerEvent) {
  if (pointerDrag?.pointerId === e.pointerId) clearPointerDrag();
}

function onCardClick(issueId: string) {
  if (suppressCardClick) return;
  ws.openIssueDetail(issueId);
}

onMounted(() => {
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerUp);
  window.addEventListener('pointercancel', onPointerCancel);
});

onUnmounted(() => {
  window.removeEventListener('pointermove', onPointerMove);
  window.removeEventListener('pointerup', onPointerUp);
  window.removeEventListener('pointercancel', onPointerCancel);
});

async function stepStatus(issue: Issue, delta: -1 | 1) {
  const order: IssueStatus[] = ['todo', 'in_progress', 'in_review', 'done'];
  const idx = order.indexOf(issue.status);
  const nextIdx = idx + delta;
  if (nextIdx < 0 || nextIdx >= order.length) return;
  const targetStatus = order[nextIdx];
  await moveIssueToColumn(issue.id, targetStatus);
}
</script>

<template>
  <div class="h-full flex flex-col overflow-hidden">
    <!-- Banner if viewing active sprint scope when no sprint is active -->
    <div
      v-if="ws.filters.sprintScope === 'active' && !ws.activeSprint"
      class="mx-5 mt-3 px-3.5 py-2 rounded-lg border border-amber-200 bg-amber-50 dark:border-amber-900/60 dark:bg-amber-950/40 flex items-center justify-between gap-3 shrink-0"
    >
      <div class="flex items-center gap-2 text-xs text-amber-800 dark:text-amber-300">
        <AlertCircle class="w-4 h-4 shrink-0" aria-hidden="true" />
        <span>
          <strong class="font-semibold">{{ prefs.t.board.noActiveSprintTitle }}：</strong>
          {{ prefs.t.board.noActiveSprintDesc }}
        </span>
      </div>
      <button
        type="button"
        class="px-2.5 py-1 rounded bg-amber-600 hover:bg-amber-700 text-white text-xs font-medium shrink-0 transition-colors"
        @click="ws.activeView = 'backlog'"
      >
        {{ prefs.t.board.goToBacklog }}
      </button>
    </div>

    <!-- Columns / Swimlanes Container -->
    <div ref="boardScrollContainer" class="flex-1 overflow-auto p-5 space-y-6">
      <div v-for="lane in swimlanes" :key="lane.id" class="space-y-2.5">
        <!-- Swimlane Heading -->
        <div
          v-if="ws.boardSwimlane !== 'none'"
          class="flex items-center gap-2 px-1 text-xs font-bold uppercase tracking-wide text-slate-600 dark:text-slate-300"
        >
          <span>{{ lane.title }}</span>
          <span class="px-1.5 py-0.5 rounded bg-slate-200 dark:bg-slate-800 text-[11px]">
            {{ lane.issues.length }}
          </span>
        </div>

        <!-- 4 Kanban Columns Grid -->
        <div class="grid grid-cols-4 gap-4 items-start min-w-[920px]">
          <section
            v-for="col in COLUMNS"
            :key="col.status"
            :class="[
              'flex flex-col rounded-xl border transition-colors motion-reduce:transition-none min-h-[360px]',
              dragOverColumn === col.status
                ? 'border-blue-500 bg-blue-50/70 ring-2 ring-blue-400/30 shadow-md dark:bg-blue-950/35 dark:ring-blue-500/25'
                : 'border-slate-200/90 dark:border-slate-800 bg-slate-100/80 dark:bg-[#0B0F1E]',
            ]"
            :data-kanban-status="col.status"
          >
            <!-- Column Header -->
            <div
              class="flex items-center justify-between px-3.5 py-2.5 border-b border-slate-200/80 dark:border-slate-800/80"
            >
              <div class="flex items-center gap-2 min-w-0">
                <span class="w-2 h-2 rounded-full shrink-0" :class="col.accent" aria-hidden="true" />
                <h2 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200 truncate">
                  {{ prefs.t.status[col.status] }}
                </h2>
                <span
                  class="px-1.5 py-0.5 rounded-full text-[11px] font-semibold bg-slate-200/90 text-slate-700 dark:bg-slate-800 dark:text-slate-300"
                >
                  {{ columnIssues(lane.issues, col.status).length }}
                </span>
              </div>

              <div class="flex items-center gap-1.5">
                <span
                  v-if="columnPoints(lane.issues, col.status) > 0"
                  class="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-300"
                >
                  {{ columnPoints(lane.issues, col.status) }}{{ prefs.t.board.pointsUnit }}
                </span>
                <button
                  type="button"
                  :title="prefs.t.board.quickAdd"
                  :aria-label="prefs.t.board.quickAdd"
                  class="p-1 rounded text-slate-500 hover:text-blue-600 hover:bg-white dark:text-slate-400 dark:hover:text-blue-400 dark:hover:bg-slate-800 transition-colors"
                  @click="
                    ws.openCreateIssueModal({
                      status: col.status,
                      sprintId: ws.activeSprint?.id || null,
                    })
                  "
                >
                  <Plus class="w-3.5 h-3.5" aria-hidden="true" />
                </button>
              </div>
            </div>

            <!-- Cards Stack -->
            <div class="flex-1 p-2.5 space-y-2.5">
              <article
                v-for="issue in columnIssues(lane.issues, col.status)"
                :key="issue.id"
                role="button"
                tabindex="0"
                :data-issue-id="issue.id"
                :class="[
                  'group relative cursor-grab active:cursor-grabbing select-none touch-pan-y rounded-lg border p-3 bg-white dark:bg-[#11162A] transition-[opacity,transform,border-color,box-shadow] duration-150 motion-reduce:transition-none text-left',
                  ws.selectedIssueId === issue.id
                    ? 'border-blue-500 ring-1 ring-blue-500'
                    : 'border-slate-200/90 dark:border-slate-800 hover:border-blue-400 dark:hover:border-blue-500/70',
                  draggingIssueId === issue.id
                    ? 'opacity-35 scale-[0.98] border-dashed border-blue-500 shadow-sm'
                    : '',
                  dragOverCardId === issue.id && draggingIssueId !== issue.id
                    ? 'border-blue-500 ring-2 ring-blue-400/40 dark:ring-blue-500/30'
                    : '',
                ]"
                :title="prefs.t.board.dragCardHint"
                @pointerdown="onCardPointerDown($event, issue)"
                @click="onCardClick(issue.id)"
                @keydown.enter="ws.openIssueDetail(issue.id)"
              >
                <div
                  v-if="draggingIssueId && dragOverCardId === issue.id && issue.id !== draggingIssueId"
                  :class="[
                    'pointer-events-none absolute -left-1 -right-1 z-20 h-0.5 rounded-full bg-blue-600 shadow-[0_0_8px_rgba(37,99,235,0.8)] dark:bg-blue-400',
                    dropAfterCard ? 'bottom-[-6px]' : 'top-[-6px]',
                  ]"
                  aria-hidden="true"
                >
                  <span class="absolute -left-0.5 top-1/2 h-2 w-2 -translate-y-1/2 rounded-full bg-blue-600 dark:bg-blue-400" />
                  <span class="absolute -right-0.5 top-1/2 h-2 w-2 -translate-y-1/2 rounded-full bg-blue-600 dark:bg-blue-400" />
                </div>

                <!-- Top Row: Key + Epic Tag + Accessible Quick Move Arrows -->
                <div class="flex items-center justify-between gap-2 mb-1.5">
                  <div class="flex items-center gap-1.5 min-w-0">
                    <IssueBadges kind="type" :value="issue.issueType" compact />
                    <span class="font-mono text-[11px] font-semibold text-slate-500 dark:text-slate-400">
                      {{ issue.key }}
                    </span>
                  </div>

                  <!-- Accessible Keyboard/Click Status Transition Buttons -->
                  <div
                    class="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 transition-opacity"
                    @click.stop
                  >
                    <button
                      v-if="col.status !== 'todo'"
                      type="button"
                      :aria-label="`Move ${issue.key} left`"
                      class="p-1 rounded hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-500 dark:text-slate-400"
                      @click="stepStatus(issue, -1)"
                    >
                      <ArrowLeft class="w-3 h-3" aria-hidden="true" />
                    </button>
                    <button
                      v-if="col.status !== 'done'"
                      type="button"
                      :aria-label="`Move ${issue.key} right`"
                      class="p-1 rounded hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-500 dark:text-slate-400"
                      @click="stepStatus(issue, 1)"
                    >
                      <ArrowRight class="w-3 h-3" aria-hidden="true" />
                    </button>
                  </div>
                </div>

                <!-- Issue Summary Title -->
                <h3
                  :class="[
                    'text-[13px] font-medium leading-snug mb-2 line-clamp-2',
                    issue.status === 'done'
                      ? 'line-through text-slate-400 dark:text-slate-500'
                      : 'text-slate-900 dark:text-slate-100',
                  ]"
                >
                  {{ issue.title }}
                </h3>

                <!-- Epic Link & Labels Row -->
                <div
                  v-if="(issue.parentId && epicMap[issue.parentId]) || issue.labels.length > 0"
                  class="flex flex-wrap items-center gap-1 mb-2.5"
                >
                  <span
                    v-if="issue.parentId && epicMap[issue.parentId]"
                    class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-semibold bg-purple-100 text-purple-800 dark:bg-purple-950/80 dark:text-purple-300 max-w-[170px] truncate"
                  >
                    <Zap class="w-2.5 h-2.5 shrink-0" aria-hidden="true" />
                    <span class="truncate">{{ epicMap[issue.parentId].key }}</span>
                  </span>

                  <span
                    v-for="lbl in issue.labels.slice(0, 2)"
                    :key="lbl"
                    class="px-1.5 py-0.5 rounded text-[10px] font-medium bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300"
                  >
                    {{ lbl }}
                  </span>
                </div>

                <!-- Bottom Metadata Row -->
                <div class="flex items-center justify-between gap-2 pt-2 border-t border-slate-100 dark:border-slate-800/80">
                  <div class="flex items-center gap-1.5 flex-wrap">
                    <IssueBadges kind="priority" :value="issue.priority" compact />

                    <!-- Subtask Count -->
                    <span
                      v-if="ws.subtaskStatsByParent[issue.id]"
                      class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium bg-cyan-50 text-cyan-800 dark:bg-cyan-950/60 dark:text-cyan-300"
                    >
                      <GitBranch class="w-2.5 h-2.5" aria-hidden="true" />
                      {{ ws.subtaskStatsByParent[issue.id].done }}/{{ ws.subtaskStatsByParent[issue.id].total }}
                    </span>

                    <!-- Worklog / Estimate Pill -->
                    <span
                      v-if="issue.estimatedHours > 0 || issue.loggedHours > 0"
                      :class="[
                        'inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium',
                        issue.estimatedHours > 0 && issue.loggedHours > issue.estimatedHours
                          ? 'bg-rose-50 text-rose-700 dark:bg-rose-950/60 dark:text-rose-300'
                          : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300',
                      ]"
                    >
                      <Clock class="w-2.5 h-2.5" aria-hidden="true" />
                      {{ issue.loggedHours }}/{{ issue.estimatedHours }}h
                    </span>

                    <!-- Overdue / Due Date -->
                    <span
                      v-if="issue.dueDate"
                      :class="[
                        'inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium',
                        isOverdue(issue)
                          ? 'bg-red-100 text-red-800 dark:bg-red-950/70 dark:text-red-300'
                          : 'text-slate-500 dark:text-slate-400',
                      ]"
                    >
                      <Calendar class="w-2.5 h-2.5" aria-hidden="true" />
                      {{ issue.dueDate.slice(5) }}
                    </span>
                  </div>

                  <div class="flex items-center gap-1.5 shrink-0">
                    <span
                      v-if="issue.storyPoints !== null"
                      class="inline-flex items-center justify-center min-w-5 h-5 px-1.5 rounded-full text-[10px] font-bold bg-slate-200/80 text-slate-800 dark:bg-slate-800 dark:text-slate-200"
                    >
                      {{ issue.storyPoints }}
                    </span>
                    <MemberAvatar
                      :member="issue.assigneeId ? ws.memberMap[issue.assigneeId] : null"
                      size="sm"
                    />
                  </div>
                </div>
              </article>

              <!-- Empty Column Placeholder -->
              <div
                v-if="columnIssues(lane.issues, col.status).length === 0"
                class="py-10 px-3 text-center rounded-lg border border-dashed border-slate-300/80 dark:border-slate-800 text-xs text-slate-400 dark:text-slate-500"
              >
                {{ prefs.t.board.emptyColumn }}
              </div>
            </div>
          </section>
        </div>
      </div>
    </div>

    <div
      v-if="draggingIssueId && draggedIssue"
      class="pointer-events-none fixed z-[80] max-w-[280px] rounded-lg border border-blue-300 bg-white/95 px-3 py-2 shadow-xl ring-1 ring-blue-500/20 backdrop-blur dark:border-blue-700 dark:bg-slate-900/95"
      :style="{ left: `${dragPointerX}px`, top: `${dragPointerY}px` }"
      role="status"
      aria-live="polite"
    >
      <div class="flex items-center gap-2 text-xs font-semibold text-slate-800 dark:text-slate-100">
        <Move class="h-3.5 w-3.5 shrink-0 text-blue-600 dark:text-blue-400" aria-hidden="true" />
        <span class="font-mono">{{ draggedIssue.key }}</span>
        <span>{{ prefs.t.board.draggingCard }}</span>
      </div>
      <div class="mt-1 flex items-center gap-1.5 text-[11px] text-blue-700 dark:text-blue-300">
        <ArrowRight class="h-3 w-3 shrink-0" aria-hidden="true" />
        <span>{{ dragFeedbackText }}</span>
      </div>
    </div>
  </div>
</template>
