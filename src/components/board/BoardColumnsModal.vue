<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import {
  Check,
  ChevronDown,
  ChevronUp,
  GripVertical,
  Pencil,
  Plus,
  RotateCcw,
  Trash2,
  X,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import { boardColumnColor } from '@/components/board/columnColor';
import type { BoardColumn, IssueStatus } from '@/types/domain';

const props = defineProps<{ open: boolean }>();
const emit = defineEmits<{ close: [] }>();

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const columns = computed(() => ws.projectBoardColumns);
const visibleColumnCount = computed(() => columns.value.filter((column) => column.isVisible).length);
const newColumnName = ref('');
const editingStatus = ref<string | null>(null);
const editName = ref('');
const errorMessage = ref('');
const warningStatus = ref<string | null>(null);
const warningMessage = ref('');
const confirmingDeleteStatus = ref<string | null>(null);

// --- Tactile Swimlane List Row Drag State ---
type RowDragPhase = 'idle' | 'dragging' | 'settling';

interface PendingRowDrag {
  status: IssueStatus;
  sourceIndex: number;
  pointerId: number;
  startX: number;
  startY: number;
  grabOffsetX: number;
  grabOffsetY: number;
  width: number;
  height: number;
  rowCenters: number[];
}

interface RowRenderItem {
  key: string;
  kind: 'row' | 'placeholder';
  column?: BoardColumn;
}

const listContainerRef = ref<HTMLElement | null>(null);
const rowDragPhase = ref<RowDragPhase>('idle');
const draggingStatus = ref<IssueStatus | null>(null);
const rowHoverIndex = ref<number>(0);
const dragRowWidth = ref<number>(440);
const dragRowHeight = ref<number>(78);
const rowFloatX = ref<number>(0);
const rowFloatY = ref<number>(0);
const rowOriginX = ref<number>(24);
const rowOriginY = ref<number>(24);
const rowTiltDeg = ref<number>(0);
const rowLiftScale = ref<number>(1);
const isRowLifted = ref<boolean>(false);
const suppressRowFlip = ref<boolean>(false);

let pendingRowDrag: PendingRowDrag | null = null;
let pointerY = 0;
let prevPointerY = 0;
let smoothedVy = 0;
let rowRafId: number | null = null;
let rowSettleTimer: number | null = null;

const draggedColumn = computed<BoardColumn | null>(() =>
  draggingStatus.value
    ? columns.value.find((c) => c.status === draggingStatus.value) || null
    : null,
);

const renderedRows = computed<RowRenderItem[]>(() => {
  const activeStatus = draggingStatus.value;
  if (!activeStatus || rowDragPhase.value === 'idle') {
    return columns.value.map((column) => ({
      key: column.status,
      kind: 'row',
      column,
    }));
  }

  const remaining = columns.value
    .filter((c) => c.status !== activeStatus)
    .map<RowRenderItem>((column) => ({
      key: column.status,
      kind: 'row',
      column,
    }));

  const insertAt = Math.max(0, Math.min(rowHoverIndex.value, remaining.length));
  remaining.splice(insertAt, 0, {
    key: '__row-placeholder__',
    kind: 'placeholder',
  });
  return remaining;
});

function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
}

function columnName(column: BoardColumn): string {
  return column.name || ws.statusLabel(column.status);
}

function columnIssueCount(status: IssueStatus): number {
  return ws.projectIssues.filter((issue) => issue.status === status && !issue.archivedAt).length;
}

function startRename(column: BoardColumn) {
  editingStatus.value = column.status;
  editName.value = columnName(column);
  errorMessage.value = '';
  warningStatus.value = null;
}

function cancelRename() {
  editingStatus.value = null;
  editName.value = '';
  errorMessage.value = '';
}

async function saveRename(column: BoardColumn) {
  const name = editName.value.trim();
  if (!name) {
    errorMessage.value = prefs.t.board.columnNameRequired;
    return;
  }
  if (name.length > 40) {
    errorMessage.value = prefs.t.board.columnNameTooLong;
    return;
  }
  if (await ws.renameBoardColumn(column.status, name)) cancelRename();
}

async function addColumn() {
  const name = newColumnName.value.trim();
  if (!name) {
    errorMessage.value = prefs.t.board.columnNameRequired;
    return;
  }
  if (name.length > 40) {
    errorMessage.value = prefs.t.board.columnNameTooLong;
    return;
  }
  if (await ws.createBoardColumn(name)) {
    newColumnName.value = '';
    errorMessage.value = '';
  }
}

function requestDelete(column: BoardColumn) {
  warningStatus.value = column.status;
  confirmingDeleteStatus.value = null;
  const issueCount = columnIssueCount(column.status);
  if (issueCount > 0) {
    warningMessage.value = prefs.t.board.columnDeleteNotEmpty.replace('{count}', String(issueCount));
    return;
  }
  if (column.status === 'done') {
    warningMessage.value = prefs.t.board.columnDeleteDone;
    return;
  }
  if (columns.value.length <= 1) {
    warningMessage.value = prefs.t.board.columnDeleteLast;
    return;
  }
  warningMessage.value = '';
  confirmingDeleteStatus.value = column.status;
}

async function confirmDelete(column: BoardColumn) {
  if (await ws.deleteBoardColumn(column.status)) {
    warningStatus.value = null;
    confirmingDeleteStatus.value = null;
  }
}

async function updateColor(column: BoardColumn, event: Event) {
  const input = event.currentTarget;
  if (!(input instanceof HTMLInputElement)) return;
  await ws.setBoardColumnColor(column.status, input.value);
}

async function updateVisibility(column: BoardColumn, event: Event) {
  const input = event.currentTarget;
  if (!(input instanceof HTMLInputElement)) return;
  if (!input.checked && column.isVisible && visibleColumnCount.value <= 1) return;
  if (!(await ws.setBoardColumnVisibility(column.status, input.checked))) {
    input.checked = column.isVisible;
  }
}

function stopRowPhysicsLoop() {
  if (rowRafId !== null) {
    cancelAnimationFrame(rowRafId);
    rowRafId = null;
  }
}

function resetRowDragImmediately() {
  if (rowSettleTimer !== null) {
    window.clearTimeout(rowSettleTimer);
    rowSettleTimer = null;
  }
  stopRowPhysicsLoop();
  document.body.classList.remove('kanban-column-dragging');
  pendingRowDrag = null;
  rowDragPhase.value = 'idle';
  draggingStatus.value = null;
  rowHoverIndex.value = 0;
  rowTiltDeg.value = 0;
  rowLiftScale.value = 1;
  isRowLifted.value = false;
}

function getListScrollElement(): HTMLElement | null {
  const raw = listContainerRef.value as unknown;
  if (!raw) return null;
  if (raw instanceof HTMLElement) return raw;
  if (typeof raw === 'object' && '$el' in raw && (raw as { $el: unknown }).$el instanceof HTMLElement) {
    return (raw as { $el: HTMLElement }).$el;
  }
  return null;
}

function startRowDrag(event: PointerEvent, status: IssueStatus) {
  if (!event.isPrimary || (event.pointerType === 'mouse' && event.button !== 0)) return;
  if (editingStatus.value) return;

  const targetEl = event.target as HTMLElement | null;
  if (targetEl?.closest('button:not([data-row-drag-handle]), input, label, a, select, textarea')) {
    return;
  }

  if (rowDragPhase.value === 'settling') {
    resetRowDragImmediately();
  }

  const rowEl = (event.currentTarget as HTMLElement | null)?.closest<HTMLElement>('[data-column-row]');
  if (!rowEl) return;

  const sourceIndex = columns.value.findIndex((c) => c.status === status);
  if (sourceIndex < 0) return;

  const listEl = getListScrollElement();
  if (!listEl) return;
  const rowCenters = Array.from(listEl.querySelectorAll<HTMLElement>('[data-column-row]'))
    .filter((row) => row.dataset.columnStatus !== status)
    .map((row) => {
      const rowRect = row.getBoundingClientRect();
      return rowRect.top + rowRect.height / 2 + listEl.scrollTop;
    });
  const rect = rowEl.getBoundingClientRect();
  pointerY = event.clientY;
  prevPointerY = event.clientY;
  smoothedVy = 0;

  pendingRowDrag = {
    status,
    sourceIndex,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    grabOffsetX: event.clientX - rect.left,
    grabOffsetY: event.clientY - rect.top,
    width: rect.width,
    height: rect.height,
    rowCenters,
  };
}

function updateRowHoverSlot(clientY: number) {
  if (!pendingRowDrag || rowDragPhase.value !== 'dragging') return;
  const listEl = getListScrollElement();
  if (!listEl) return;

  const dragTop = clientY - pendingRowDrag.grabOffsetY;
  let nextIdx = pendingRowDrag.rowCenters.length;

  for (let i = 0; i < pendingRowDrag.rowCenters.length; i++) {
    const bias = rowHoverIndex.value <= i ? 5 : -5;
    const threshold = pendingRowDrag.rowCenters[i] - listEl.scrollTop + bias;
    if (dragTop < threshold) {
      nextIdx = i;
      break;
    }
  }

  rowHoverIndex.value = nextIdx;
}

function tickRowPhysics() {
  if (rowDragPhase.value !== 'dragging' || !pendingRowDrag) {
    rowRafId = null;
    return;
  }

  const instantVy = pointerY - prevPointerY;
  prevPointerY = pointerY;
  smoothedVy = smoothedVy * 0.72 + instantVy * 0.28;

  if (prefersReducedMotion()) {
    rowTiltDeg.value = 0;
    rowLiftScale.value = 1;
  } else {
    const targetTilt = Math.max(-1.6, Math.min(1.6, smoothedVy * 0.14));
    const nextTilt = rowTiltDeg.value + (targetTilt - rowTiltDeg.value) * 0.24;
    rowTiltDeg.value = Math.abs(nextTilt) < 0.015 ? 0 : nextTilt;
    rowLiftScale.value += (1.022 - rowLiftScale.value) * 0.26;
  }

  // Smooth vertical auto-scroll inside the modal's swimlane list
  const listEl = getListScrollElement();
  if (listEl && listEl.scrollHeight > listEl.clientHeight) {
    const rect = listEl.getBoundingClientRect();
    const edge = 44;
    const maxSpeed = 11;
    let scrolled = false;

    if (pointerY > rect.bottom - edge && listEl.scrollTop < listEl.scrollHeight - listEl.clientHeight) {
      const ratio = Math.min(1, (pointerY - (rect.bottom - edge)) / edge);
      listEl.scrollTop += Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    } else if (pointerY < rect.top + edge && listEl.scrollTop > 0) {
      const ratio = Math.min(1, (rect.top + edge - pointerY) / edge);
      listEl.scrollTop -= Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    }

    if (scrolled) {
      updateRowHoverSlot(pointerY);
    }
  }

  rowRafId = requestAnimationFrame(tickRowPhysics);
}

function settleRowThen(onSettled: () => void) {
  stopRowPhysicsLoop();
  document.body.classList.remove('kanban-column-dragging');

  const listEl = getListScrollElement();
  const placeholderEl = listEl?.querySelector<HTMLElement>('[data-row-placeholder="true"]');

  if (!placeholderEl || prefersReducedMotion()) {
    suppressRowFlip.value = true;
    onSettled();
    resetRowDragImmediately();
    requestAnimationFrame(() => {
      suppressRowFlip.value = false;
    });
    return;
  }

  const slotRect = placeholderEl.getBoundingClientRect();
  rowDragPhase.value = 'settling';
  rowFloatX.value = slotRect.left;
  rowFloatY.value = slotRect.top;
  rowTiltDeg.value = 0;
  rowLiftScale.value = 1;
  isRowLifted.value = false;

  rowSettleTimer = window.setTimeout(() => {
    rowSettleTimer = null;
    suppressRowFlip.value = true;
    onSettled();
    resetRowDragImmediately();
    requestAnimationFrame(() => {
      suppressRowFlip.value = false;
    });
  }, 165);
}

function cancelRowDragWithSpringBack() {
  if (!pendingRowDrag || rowDragPhase.value !== 'dragging') {
    resetRowDragImmediately();
    return;
  }
  rowHoverIndex.value = pendingRowDrag.sourceIndex;
  void nextTick(() => {
    settleRowThen(() => {
      // Cancelled: restore original row position without store mutation
    });
  });
}

function onWindowPointerMove(event: PointerEvent) {
  if (!pendingRowDrag || event.pointerId !== pendingRowDrag.pointerId || editingStatus.value) return;
  if (rowDragPhase.value === 'settling') return;

  pointerY = event.clientY;

  if (rowDragPhase.value === 'idle') {
    if (Math.hypot(event.clientX - pendingRowDrag.startX, event.clientY - pendingRowDrag.startY) < 4) {
      return;
    }

    window.getSelection()?.removeAllRanges();
    document.body.classList.add('kanban-column-dragging');

    dragRowWidth.value = pendingRowDrag.width;
    dragRowHeight.value = pendingRowDrag.height;
    rowOriginX.value = pendingRowDrag.grabOffsetX;
    rowOriginY.value = pendingRowDrag.grabOffsetY;
    draggingStatus.value = pendingRowDrag.status;
    rowHoverIndex.value = pendingRowDrag.sourceIndex;
    rowFloatX.value = event.clientX - pendingRowDrag.grabOffsetX;
    rowFloatY.value = event.clientY - pendingRowDrag.grabOffsetY;
    rowTiltDeg.value = 0;
    rowLiftScale.value = 1;
    isRowLifted.value = false;
    prevPointerY = event.clientY;
    smoothedVy = 0;
    rowDragPhase.value = 'dragging';

    requestAnimationFrame(() => {
      if (rowDragPhase.value === 'dragging') {
        isRowLifted.value = true;
      }
    });

    stopRowPhysicsLoop();
    rowRafId = requestAnimationFrame(tickRowPhysics);
  }

  rowFloatX.value = event.clientX - pendingRowDrag.grabOffsetX;
  rowFloatY.value = event.clientY - pendingRowDrag.grabOffsetY;
  updateRowHoverSlot(event.clientY);
  event.preventDefault();
}

function onWindowPointerUp(event: PointerEvent) {
  if (!pendingRowDrag || event.pointerId !== pendingRowDrag.pointerId) return;

  if (rowDragPhase.value !== 'dragging') {
    pendingRowDrag = null;
    return;
  }

  const dragged = pendingRowDrag.status;
  const sourceIdx = pendingRowDrag.sourceIndex;
  const targetIdx = rowHoverIndex.value;

  settleRowThen(() => {
    if (targetIdx !== sourceIdx) {
      const ordered = columns.value.map((c) => c.status).filter((s) => s !== dragged);
      const clamped = Math.max(0, Math.min(targetIdx, ordered.length));
      ordered.splice(clamped, 0, dragged);
      void ws.reorderBoardColumns(ordered);
    }
  });
}

function onWindowPointerCancel(event: PointerEvent) {
  if (pendingRowDrag?.pointerId === event.pointerId) {
    cancelRowDragWithSpringBack();
  }
}

function onWindowKeyDown(event: KeyboardEvent) {
  if (event.key === 'Escape' && rowDragPhase.value === 'dragging') {
    event.preventDefault();
    event.stopPropagation();
    cancelRowDragWithSpringBack();
  }
}

async function moveColumn(column: BoardColumn, delta: -1 | 1) {
  const orderedStatuses = columns.value.map((item) => item.status);
  const from = orderedStatuses.indexOf(column.status);
  const to = from + delta;
  if (from < 0 || to < 0 || to >= orderedStatuses.length) return;
  orderedStatuses.splice(from, 1);
  orderedStatuses.splice(to, 0, column.status);
  await ws.reorderBoardColumns(orderedStatuses);
}

function onBackdropEscape() {
  if (rowDragPhase.value !== 'idle') return;
  emit('close');
}

watch(
  () => props.open,
  (open) => {
    if (open) return;
    resetRowDragImmediately();
    newColumnName.value = '';
    editingStatus.value = null;
    editName.value = '';
    errorMessage.value = '';
    warningStatus.value = null;
    warningMessage.value = '';
    confirmingDeleteStatus.value = null;
  },
);

onMounted(() => {
  window.addEventListener('pointermove', onWindowPointerMove);
  window.addEventListener('pointerup', onWindowPointerUp);
  window.addEventListener('pointercancel', onWindowPointerCancel);
  window.addEventListener('keydown', onWindowKeyDown, true);
});

onUnmounted(() => {
  resetRowDragImmediately();
  window.removeEventListener('pointermove', onWindowPointerMove);
  window.removeEventListener('pointerup', onWindowPointerUp);
  window.removeEventListener('pointercancel', onWindowPointerCancel);
  window.removeEventListener('keydown', onWindowKeyDown, true);
});
</script>

<template>
  <Teleport to="body">
    <Transition name="dialog">
      <div
        v-if="props.open"
        class="fixed inset-0 z-[120] flex items-center justify-center bg-slate-950/45 p-4 backdrop-blur-[2px]"
        role="presentation"
        @keydown.esc="onBackdropEscape"
      >
        <section
          role="dialog"
          aria-modal="true"
          :aria-label="prefs.t.board.manageColumnsTitle"
          :class="[
            'dialog-surface w-full max-w-lg overflow-hidden rounded-xl border border-slate-200 bg-white shadow-2xl dark:border-slate-700 dark:bg-[#11162A]',
            suppressRowFlip ? 'swimlane-row-no-flip' : '',
          ]"
        >
        <header class="flex items-start justify-between gap-4 border-b border-slate-200 px-5 py-4 dark:border-slate-800">
          <div class="min-w-0">
            <h2 class="text-base font-semibold text-slate-900 dark:text-slate-100">
              {{ prefs.t.board.manageColumnsTitle }}
            </h2>
            <p class="mt-1 text-xs leading-relaxed text-slate-500 dark:text-slate-400">
              {{ prefs.t.board.manageColumnsDesc }}
            </p>
          </div>
          <button
            type="button"
            :aria-label="prefs.t.board.cancelColumnEdit"
            class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800"
            @click="emit('close')"
          >
            <X class="h-4 w-4" aria-hidden="true" />
          </button>
        </header>

        <!-- Swimlane List with Vertical FLIP Displacement -->
        <TransitionGroup
          ref="listContainerRef"
          tag="div"
          name="swimlane-row"
          class="relative max-h-[60vh] flex flex-col gap-2 overflow-y-auto p-4"
        >
          <template v-for="entry in renderedRows" :key="entry.key">
            <!-- Recessed Row Drop Slot Placeholder matching lifted row's exact height -->
            <div
              v-if="entry.kind === 'placeholder'"
              data-row-placeholder="true"
              :style="{ height: `${dragRowHeight}px` }"
              class="shrink-0 rounded-lg border-2 border-dashed border-blue-400/75 bg-blue-500/[0.06] dark:border-blue-500/60 dark:bg-blue-400/[0.08]"
              aria-hidden="true"
            />

            <!-- Draggable Swimlane Row -->
            <div
              v-else-if="entry.column"
              data-column-row="true"
              :data-column-status="entry.column.status"
              :class="[
                'shrink-0 rounded-lg border border-slate-200 bg-white p-3 transition-[border-color,box-shadow,background-color] duration-150 dark:border-slate-800 dark:bg-[#141A30]',
                editingStatus !== entry.column.status
                  ? 'cursor-grab active:cursor-grabbing hover:border-blue-400/80 hover:shadow-sm dark:hover:border-blue-500/60 select-none touch-none'
                  : '',
              ]"
              @pointerdown="startRowDrag($event, entry.column.status)"
            >
              <div v-if="editingStatus === entry.column.status" class="flex items-center gap-2">
                <input
                  v-model="editName"
                  :aria-label="prefs.t.board.columnName"
                  maxlength="40"
                  class="min-w-0 flex-1 rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm text-slate-900 outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
                  @keydown.enter.prevent="saveRename(entry.column)"
                />
                <button
                  type="button"
                  :aria-label="prefs.t.board.saveColumn"
                  class="rounded-md p-1.5 text-emerald-700 hover:bg-emerald-50 dark:text-emerald-400 dark:hover:bg-emerald-950/40"
                  @click="saveRename(entry.column)"
                >
                  <Check class="h-4 w-4" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  :aria-label="prefs.t.board.cancelColumnEdit"
                  class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800"
                  @click="cancelRename"
                >
                  <X class="h-4 w-4" aria-hidden="true" />
                </button>
              </div>

              <div v-else class="flex items-center justify-between gap-3">
                <div class="flex min-w-0 items-center gap-2">
                  <button
                    type="button"
                    data-row-drag-handle
                    :title="prefs.t.board.dragColumn"
                    :aria-label="`${prefs.t.board.dragColumn}: ${columnName(entry.column)}`"
                    class="cursor-grab touch-none select-none rounded p-1 -ml-1 text-slate-400 hover:bg-slate-100 hover:text-blue-600 active:cursor-grabbing dark:hover:bg-slate-800 dark:hover:text-blue-400 transition-colors"
                    @pointerdown.stop="startRowDrag($event, entry.column.status)"
                  >
                    <GripVertical class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <span
                    class="h-2.5 w-2.5 shrink-0 rounded-full"
                    :style="{ backgroundColor: boardColumnColor(entry.column) }"
                    aria-hidden="true"
                  />
                  <span class="truncate text-sm font-medium text-slate-800 dark:text-slate-100">
                    {{ columnName(entry.column) }}
                  </span>
                  <span class="shrink-0 rounded-full bg-slate-100 px-2 py-0.5 text-[11px] font-semibold text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                    {{ columnIssueCount(entry.column.status) }}
                  </span>
                </div>
                <div class="flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    :disabled="entry.column.position <= 0"
                    :aria-label="`${prefs.t.board.moveColumnUp}: ${columnName(entry.column)}`"
                    class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-35 dark:text-slate-400 dark:hover:bg-slate-800"
                    @click="moveColumn(entry.column, -1)"
                  >
                    <ChevronUp class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    :disabled="entry.column.position >= columns.length - 1"
                    :aria-label="`${prefs.t.board.moveColumnDown}: ${columnName(entry.column)}`"
                    class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-35 dark:text-slate-400 dark:hover:bg-slate-800"
                    @click="moveColumn(entry.column, 1)"
                  >
                    <ChevronDown class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    :aria-label="`${prefs.t.board.renameColumn}: ${columnName(entry.column)}`"
                    class="rounded-md p-1.5 text-slate-500 hover:bg-slate-100 hover:text-blue-600 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-blue-400"
                    @click="startRename(entry.column)"
                  >
                    <Pencil class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    :aria-label="`${prefs.t.board.deleteColumn}: ${columnName(entry.column)}`"
                    class="rounded-md p-1.5 text-slate-500 hover:bg-rose-50 hover:text-rose-600 dark:text-slate-400 dark:hover:bg-rose-950/40 dark:hover:text-rose-400"
                    @click="requestDelete(entry.column)"
                  >
                    <Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                </div>
              </div>

              <div v-if="editingStatus !== entry.column.status" class="mt-2 flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap items-center gap-4">
                  <label class="inline-flex items-center gap-1.5 text-xs text-slate-600 dark:text-slate-300">
                    <input
                      type="checkbox"
                      :checked="entry.column.isVisible"
                      :disabled="entry.column.isVisible && visibleColumnCount <= 1"
                      :aria-label="`${prefs.t.board.showColumn}: ${columnName(entry.column)}`"
                      :title="entry.column.isVisible && visibleColumnCount <= 1 ? prefs.t.board.columnKeepVisible : ''"
                      class="h-3.5 w-3.5 rounded border-slate-300 text-blue-600 focus:ring-blue-500 disabled:cursor-not-allowed disabled:opacity-50 dark:border-slate-600"
                      @change="updateVisibility(entry.column, $event)"
                    />
                    {{ prefs.t.board.showColumn }}
                  </label>
                  <label class="inline-flex items-center text-xs text-slate-500 dark:text-slate-400">
                    {{ prefs.t.board.columnColor }}
                    <input
                      type="color"
                      :aria-label="`${prefs.t.board.columnColor}: ${columnName(entry.column)}`"
                      :value="boardColumnColor(entry.column)"
                      class="ml-2 h-6 w-8 cursor-pointer rounded border border-slate-300 bg-transparent p-0.5 align-middle dark:border-slate-700"
                      @change="updateColor(entry.column, $event)"
                    />
                  </label>
                </div>
                <button
                  type="button"
                  :aria-label="`${prefs.t.board.resetColumnColor}: ${columnName(entry.column)}`"
                  :title="prefs.t.board.resetColumnColor"
                  class="inline-flex items-center gap-1 rounded px-2 py-1 text-[11px] text-slate-500 hover:bg-slate-100 hover:text-slate-700 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-200"
                  @click="ws.setBoardColumnColor(entry.column.status, null)"
                >
                  <RotateCcw class="h-3 w-3" aria-hidden="true" />
                  {{ prefs.t.board.resetColumnColor }}
                </button>
              </div>

              <p v-if="editingStatus === entry.column.status && errorMessage" role="alert" class="mt-2 text-xs text-rose-600 dark:text-rose-400">
                {{ errorMessage }}
              </p>
              <div v-if="warningStatus === entry.column.status" class="mt-2 flex flex-wrap items-center justify-between gap-2">
                <p v-if="warningMessage" role="alert" class="text-xs text-amber-700 dark:text-amber-300">
                  {{ warningMessage }}
                </p>
                <div v-else-if="confirmingDeleteStatus === entry.column.status" class="flex items-center gap-2">
                  <span class="text-xs text-slate-600 dark:text-slate-300">{{ prefs.t.board.confirmDeleteColumn }}</span>
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-xs font-medium text-rose-700 hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/40"
                    @click="confirmDelete(entry.column)"
                  >
                    {{ prefs.t.board.deleteColumn }}
                  </button>
                  <button
                    type="button"
                    class="rounded px-2 py-1 text-xs text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                    @click="warningStatus = null"
                  >
                    {{ prefs.t.board.cancelDeleteColumn }}
                  </button>
                </div>
              </div>
            </div>
          </template>
        </TransitionGroup>

        <form
          class="border-t border-slate-200 p-4 dark:border-slate-800"
          @submit.prevent="addColumn"
        >
          <label for="new-board-column" class="mb-1.5 block text-xs font-medium text-slate-600 dark:text-slate-300">
            {{ prefs.t.board.columnName }}
          </label>
          <div class="flex gap-2">
            <input
              id="new-board-column"
              v-model="newColumnName"
              :placeholder="prefs.t.board.newColumnPlaceholder"
              maxlength="40"
              class="min-w-0 flex-1 rounded-md border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 outline-none focus:border-blue-500 focus:ring-2 focus:ring-blue-500/20 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
            />
            <button
              type="submit"
              class="inline-flex shrink-0 items-center gap-1.5 rounded-md bg-blue-600 px-3 py-2 text-xs font-semibold text-white hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <Plus class="h-3.5 w-3.5" aria-hidden="true" />
              {{ prefs.t.board.addColumn }}
            </button>
          </div>
          <p v-if="editingStatus === null && errorMessage" role="alert" class="mt-2 text-xs text-rose-600 dark:text-rose-400">
            {{ errorMessage }}
          </p>
        </form>
        </section>
      </div>
    </Transition>

    <!-- Physical Floating Lifted Swimlane Row Overlay -->
    <div
      v-if="rowDragPhase !== 'idle' && draggedColumn"
      aria-hidden="true"
      :style="{
        width: `${dragRowWidth}px`,
        transform: `translate3d(${rowFloatX}px, ${rowFloatY}px, 0)`,
      }"
      :class="[
        'pointer-events-none fixed left-0 top-0 z-[200] will-change-transform',
        rowDragPhase === 'settling'
          ? 'transition-transform duration-[165ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
          : '',
      ]"
    >
      <div
        :style="{
          transformOrigin: `${rowOriginX}px ${rowOriginY}px`,
          transform: `rotate(${rowTiltDeg}deg) scale(${rowLiftScale})`,
        }"
        :class="[
          'rounded-lg border p-3 bg-white dark:bg-[#18203B] transition-[box-shadow,border-color] duration-150',
          rowDragPhase === 'settling'
            ? 'border-slate-200 dark:border-slate-700 shadow-sm transition-[transform,box-shadow,border-color] duration-[165ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
            : isRowLifted
              ? 'border-blue-500 ring-2 ring-blue-500/25 shadow-[0_20px_40px_-10px_rgba(15,23,42,0.35),0_8px_16px_-6px_rgba(37,99,235,0.2)] dark:shadow-[0_22px_44px_-10px_rgba(0,0,0,0.75)]'
              : 'border-slate-300 dark:border-slate-700 shadow-md',
        ]"
      >
        <div class="flex items-center justify-between gap-3">
          <div class="flex min-w-0 items-center gap-2">
            <span class="rounded p-1 -ml-1 text-blue-600 dark:text-blue-400">
              <GripVertical class="h-4 w-4" />
            </span>
            <span
              class="h-2.5 w-2.5 shrink-0 rounded-full"
              :style="{ backgroundColor: boardColumnColor(draggedColumn) }"
            />
            <span class="truncate text-sm font-semibold text-slate-900 dark:text-slate-100">
              {{ columnName(draggedColumn) }}
            </span>
            <span class="shrink-0 rounded-full bg-blue-50 px-2 py-0.5 text-[11px] font-semibold text-blue-700 dark:bg-blue-950 dark:text-blue-300">
              {{ columnIssueCount(draggedColumn.status) }}
            </span>
          </div>
          <div class="flex shrink-0 items-center gap-1 opacity-45">
            <span class="p-1.5"><ChevronUp class="h-3.5 w-3.5" /></span>
            <span class="p-1.5"><ChevronDown class="h-3.5 w-3.5" /></span>
            <span class="p-1.5"><Pencil class="h-3.5 w-3.5" /></span>
            <span class="p-1.5"><Trash2 class="h-3.5 w-3.5" /></span>
          </div>
        </div>

        <div class="mt-2 flex items-center justify-between gap-3">
          <div class="inline-flex items-center text-xs text-slate-500 dark:text-slate-400">
            {{ prefs.t.board.columnColor }}
            <span
              class="ml-2 inline-block h-5 w-7 rounded border border-slate-300 dark:border-slate-700"
              :style="{ backgroundColor: boardColumnColor(draggedColumn) }"
            />
          </div>
          <span class="inline-flex items-center gap-1 px-2 py-1 text-[11px] text-slate-400">
            <RotateCcw class="h-3 w-3" />
            {{ prefs.t.board.resetColumnColor }}
          </span>
        </div>
      </div>
    </div>
  </Teleport>
</template>
