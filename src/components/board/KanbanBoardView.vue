<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import { Plus, AlertCircle, GripVertical } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import KanbanCardContent from '@/components/board/KanbanCardContent.vue';
import { boardColumnColor } from '@/components/board/columnColor';
import type { BoardColumn, Issue, IssuePriority, IssueStatus } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

interface EnrichedBoardColumn extends BoardColumn {
  color: string;
}

const ALL_COLUMNS = computed<EnrichedBoardColumn[]>(() =>
  ws.projectBoardColumns.map((column) => ({
    ...column,
    color: boardColumnColor(column),
  })),
);
const COLUMNS = computed<EnrichedBoardColumn[]>(() =>
  ALL_COLUMNS.value.filter((column) => column.isVisible),
);

type DragPhase = 'idle' | 'dragging' | 'settling';

interface PendingCardDrag {
  issueId: string;
  pointerId: number;
  sourceLaneId: string;
  sourceStatus: IssueStatus;
  sourceIndex: number;
  startX: number;
  startY: number;
  grabOffsetX: number;
  grabOffsetY: number;
  width: number;
  height: number;
}

interface PendingColumnDrag {
  status: IssueStatus;
  sourceLaneId: string;
  sourceIndex: number;
  pointerId: number;
  startX: number;
  startY: number;
  grabOffsetX: number;
  grabOffsetY: number;
  width: number;
  height: number;
}

interface ColumnRenderItem {
  key: string;
  kind: 'card' | 'placeholder';
  issue?: Issue;
}

interface BoardColumnRenderEntry {
  key: string;
  kind: 'column' | 'placeholder';
  col?: EnrichedBoardColumn;
}

const boardScrollContainer = ref<HTMLElement | null>(null);

// --- Card Drag Reactive State ---
const dragPhase = ref<DragPhase>('idle');
const draggingIssueId = ref<string | null>(null);
const dragCardWidth = ref<number>(260);
const dragCardHeight = ref<number>(108);

const hoverLaneId = ref<string | null>(null);
const hoverStatus = ref<IssueStatus | null>(null);
const hoverIndex = ref<number>(0);

const floatX = ref<number>(0);
const floatY = ref<number>(0);
const grabOriginX = ref<number>(130);
const grabOriginY = ref<number>(40);
const tiltDeg = ref<number>(0);
const liftScale = ref<number>(1);
const isLifted = ref<boolean>(false);
const suppressFlip = ref<boolean>(false);

// --- Column (Swimlane) Drag Reactive State ---
const colDragPhase = ref<DragPhase>('idle');
const draggingColumnStatus = ref<IssueStatus | null>(null);
const colSourceLaneId = ref<string>('default');
const colHoverIndex = ref<number>(0);
const colDragWidth = ref<number>(280);
const colDragHeight = ref<number>(480);
const colFloatX = ref<number>(0);
const colFloatY = ref<number>(0);
const colOriginX = ref<number>(120);
const colOriginY = ref<number>(24);
const colTiltDeg = ref<number>(0);
const colLiftScale = ref<number>(1);
const isColLifted = ref<boolean>(false);
const suppressColFlip = ref<boolean>(false);

let pendingDrag: PendingCardDrag | null = null;
let pendingColumnDrag: PendingColumnDrag | null = null;
let pointerX = 0;
let pointerY = 0;
let prevFramePointerX = 0;
let smoothedVx = 0;
let rafId: number | null = null;
let colRafId: number | null = null;
let settleTimer: number | null = null;
let colSettleTimer: number | null = null;
let suppressCardClick = false;

const epicMap = computed<Record<string, Issue>>(() => {
  const m: Record<string, Issue> = {};
  for (const e of ws.projectEpics) m[e.id] = e;
  return m;
});

const draggedIssue = computed<Issue | null>(() =>
  draggingIssueId.value ? ws.projectIssues.find((i) => i.id === draggingIssueId.value) || null : null,
);

const draggedColumn = computed<EnrichedBoardColumn | null>(() =>
  draggingColumnStatus.value
    ? COLUMNS.value.find((c) => c.status === draggingColumnStatus.value) || null
    : null,
);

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
      title: `${m.name} · ${prefs.roleLabel(m.role)}`,
      issues: list.filter((i) => i.assigneeId === m.id),
    }));
    const unassigned = list.filter((i) => !i.assigneeId);
    if (unassigned.length > 0 || (draggingIssueId.value && hoverLaneId.value === '__unassigned__')) {
      groups.push({
        id: '__unassigned__',
        title: prefs.t.filters.unassigned,
        issues: unassigned,
      });
    }
    return groups.filter(
      (g) => g.issues.length > 0 || (draggingIssueId.value && hoverLaneId.value === g.id),
    );
  }

  if (ws.boardSwimlane === 'priority') {
    const order: IssuePriority[] = ['highest', 'high', 'medium', 'low', 'lowest'];
    return order
      .map((p) => ({
        id: p,
        title: prefs.t.priority[p],
        issues: list.filter((i) => i.priority === p),
      }))
      .filter(
        (g) => g.issues.length > 0 || (draggingIssueId.value && hoverLaneId.value === g.id),
      );
  }

  return [{ id: 'default', title: '', issues: list }];
});

const renderedBoardColumns = computed<BoardColumnRenderEntry[]>(() => {
  const activeColStatus = draggingColumnStatus.value;
  if (!activeColStatus || colDragPhase.value === 'idle') {
    return COLUMNS.value.map((col) => ({
      key: col.status,
      kind: 'column',
      col,
    }));
  }

  const remaining = COLUMNS.value
    .filter((c) => c.status !== activeColStatus)
    .map<BoardColumnRenderEntry>((col) => ({
      key: col.status,
      kind: 'column',
      col,
    }));

  const insertAt = Math.max(0, Math.min(colHoverIndex.value, remaining.length));
  remaining.splice(insertAt, 0, {
    key: '__col-placeholder__',
    kind: 'placeholder',
  });
  return remaining;
});

const draggedColumnSourceLane = computed<SwimlaneGroup | null>(() => {
  return swimlanes.value.find((l) => l.id === colSourceLaneId.value) || swimlanes.value[0] || null;
});

const draggedColumnCards = computed<Issue[]>(() => {
  const col = draggedColumn.value;
  const lane = draggedColumnSourceLane.value;
  if (!col || !lane) return [];
  return baseColumnIssues(lane.issues, col.status);
});

function baseColumnIssues(source: Issue[], status: IssueStatus): Issue[] {
  return source.filter((i) => i.status === status).sort((a, b) => a.position - b.position);
}

function columnRenderItems(lane: SwimlaneGroup, status: IssueStatus): ColumnRenderItem[] {
  const activeDragId = draggingIssueId.value;
  const hideDragged = activeDragId && dragPhase.value !== 'idle';
  const cards = baseColumnIssues(lane.issues, status).filter(
    (i) => !hideDragged || i.id !== activeDragId,
  );
  const items: ColumnRenderItem[] = cards.map((issue) => ({
    key: issue.id,
    kind: 'card',
    issue,
  }));

  if (
    hideDragged &&
    hoverLaneId.value === lane.id &&
    hoverStatus.value === status
  ) {
    const idx = Math.max(0, Math.min(hoverIndex.value, items.length));
    items.splice(idx, 0, {
      key: '__drop-placeholder__',
      kind: 'placeholder',
    });
  }

  return items;
}

function previewColumnCount(lane: SwimlaneGroup, status: IssueStatus): number {
  return columnRenderItems(lane, status).length;
}

function previewColumnPoints(lane: SwimlaneGroup, status: IssueStatus): number {
  const items = columnRenderItems(lane, status);
  const active = draggedIssue.value;
  return items.reduce((sum, item) => {
    if (item.kind === 'placeholder') {
      return sum + (active?.storyPoints || 0);
    }
    return sum + (item.issue?.storyPoints || 0);
  }, 0);
}

function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
}

function stopCardPhysicsLoop() {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
}

function stopColumnPhysicsLoop() {
  if (colRafId !== null) {
    cancelAnimationFrame(colRafId);
    colRafId = null;
  }
}

function resolveHoveredColumnElement(clientX: number, clientY: number): HTMLElement | null {
  const direct = document.elementFromPoint(clientX, clientY)?.closest<HTMLElement>('[data-kanban-column]');
  if (direct) return direct;

  const container = boardScrollContainer.value;
  if (!container) return null;

  const cols = container.querySelectorAll<HTMLElement>('[data-kanban-column]');
  for (const colEl of cols) {
    const r = colEl.getBoundingClientRect();
    if (clientX >= r.left - 10 && clientX <= r.right + 10 && clientY >= r.top - 12 && clientY <= r.bottom + 24) {
      return colEl;
    }
  }
  return null;
}

function updateCardHoverTarget(clientX: number, clientY: number) {
  if (!pendingDrag || dragPhase.value !== 'dragging') return;

  const colEl = resolveHoveredColumnElement(clientX, clientY);
  if (!colEl) return;

  const laneId = colEl.dataset.swimlaneId || 'default';
  const status = colEl.dataset.kanbanStatus as IssueStatus | undefined;
  if (!status) return;

  const listEl = colEl.querySelector<HTMLElement>('[data-kanban-list]');
  if (!listEl) return;

  // Account for internal vertical scrollTop of the column list + transform-invariant offsetHeight
  const cardEls = Array.from(listEl.querySelectorAll<HTMLElement>('[data-issue-id]'));
  const listRect = listEl.getBoundingClientRect();
  const styles = window.getComputedStyle(listEl);
  const padTop = parseFloat(styles.paddingTop) || 10;
  const gap = parseFloat(styles.rowGap || styles.gap) || 10;

  const dragTop = clientY - pendingDrag.grabOffsetY;
  const sameCol = hoverLaneId.value === laneId && hoverStatus.value === status;

  let cursorY = listRect.top + padTop - listEl.scrollTop;
  let nextIdx = cardEls.length;

  for (let i = 0; i < cardEls.length; i++) {
    const h = cardEls[i].offsetHeight;
    const bias = sameCol ? (hoverIndex.value <= i ? 6 : -6) : 0;
    const threshold = cursorY + h * 0.5 + bias;
    if (dragTop < threshold) {
      nextIdx = i;
      break;
    }
    cursorY += h + gap;
  }

  hoverLaneId.value = laneId;
  hoverStatus.value = status;
  hoverIndex.value = nextIdx;
}

function tickCardDragPhysics() {
  if (dragPhase.value !== 'dragging' || !pendingDrag) {
    rafId = null;
    return;
  }

  const instantVx = pointerX - prevFramePointerX;
  prevFramePointerX = pointerX;
  smoothedVx = smoothedVx * 0.72 + instantVx * 0.28;

  if (prefersReducedMotion()) {
    tiltDeg.value = 0;
    liftScale.value = 1;
  } else {
    const targetTilt = Math.max(-5.2, Math.min(5.2, smoothedVx * 0.36));
    const nextTilt = tiltDeg.value + (targetTilt - tiltDeg.value) * 0.24;
    tiltDeg.value = Math.abs(nextTilt) < 0.02 ? 0 : nextTilt;
    liftScale.value += (1.03 - liftScale.value) * 0.26;
  }

  const scroller = boardScrollContainer.value;
  if (scroller) {
    const rect = scroller.getBoundingClientRect();
    const edge = 60;
    const maxSpeed = 15;
    let scrolled = false;

    if (pointerX > rect.right - edge && scroller.scrollLeft < scroller.scrollWidth - scroller.clientWidth) {
      const ratio = Math.min(1, (pointerX - (rect.right - edge)) / edge);
      scroller.scrollLeft += Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    } else if (pointerX < rect.left + edge && scroller.scrollLeft > 0) {
      const ratio = Math.min(1, (rect.left + edge - pointerX) / edge);
      scroller.scrollLeft -= Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    }

    const column = resolveHoveredColumnElement(pointerX, pointerY);
    const listScroller = column?.querySelector<HTMLElement>('[data-kanban-list]');
    if (listScroller && listScroller.scrollHeight > listScroller.clientHeight) {
      const listRect = listScroller.getBoundingClientRect();
      if (pointerY > listRect.bottom - edge && listScroller.scrollTop < listScroller.scrollHeight - listScroller.clientHeight) {
        const ratio = Math.min(1, (pointerY - (listRect.bottom - edge)) / edge);
        listScroller.scrollTop += Math.ceil(maxSpeed * ratio * ratio);
        scrolled = true;
      } else if (pointerY < listRect.top + edge && listScroller.scrollTop > 0) {
        const ratio = Math.min(1, (listRect.top + edge - pointerY) / edge);
        listScroller.scrollTop -= Math.ceil(maxSpeed * ratio * ratio);
        scrolled = true;
      }
    }

    if (
      ws.boardSwimlane !== 'none' &&
      !scrolled &&
      pointerY > rect.bottom - edge &&
      scroller.scrollTop < scroller.scrollHeight - scroller.clientHeight
    ) {
      const ratio = Math.min(1, (pointerY - (rect.bottom - edge)) / edge);
      scroller.scrollTop += Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    } else if (
      ws.boardSwimlane !== 'none' &&
      !scrolled &&
      pointerY < rect.top + edge &&
      scroller.scrollTop > 0
    ) {
      const ratio = Math.min(1, (rect.top + edge - pointerY) / edge);
      scroller.scrollTop -= Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    }

    if (scrolled) {
      updateCardHoverTarget(pointerX, pointerY);
    }
  }

  rafId = requestAnimationFrame(tickCardDragPhysics);
}

function resetCardDragStateImmediately() {
  if (settleTimer !== null) {
    window.clearTimeout(settleTimer);
    settleTimer = null;
  }
  stopCardPhysicsLoop();
  document.body.classList.remove('kanban-dragging');
  pendingDrag = null;
  dragPhase.value = 'idle';
  draggingIssueId.value = null;
  hoverLaneId.value = null;
  hoverStatus.value = null;
  hoverIndex.value = 0;
  tiltDeg.value = 0;
  liftScale.value = 1;
  isLifted.value = false;
}

function resetColumnDragStateImmediately() {
  if (colSettleTimer !== null) {
    window.clearTimeout(colSettleTimer);
    colSettleTimer = null;
  }
  stopColumnPhysicsLoop();
  document.body.classList.remove('kanban-column-dragging');
  pendingColumnDrag = null;
  colDragPhase.value = 'idle';
  draggingColumnStatus.value = null;
  colHoverIndex.value = 0;
  colTiltDeg.value = 0;
  colLiftScale.value = 1;
  isColLifted.value = false;
}

function onCardPointerDown(
  e: PointerEvent,
  issue: Issue,
  laneId: string,
  status: IssueStatus,
  cardIndex: number,
) {
  if (!e.isPrimary || (e.pointerType === 'mouse' && e.button !== 0)) return;
  if (colDragPhase.value !== 'idle' || pendingColumnDrag) return;
  if ((e.target as HTMLElement).closest('button, a, input, select, textarea')) return;

  if (dragPhase.value === 'settling') {
    resetCardDragStateImmediately();
  }

  const cardEl = e.currentTarget as HTMLElement | null;
  if (!cardEl) return;
  const rect = cardEl.getBoundingClientRect();

  pointerX = e.clientX;
  pointerY = e.clientY;
  prevFramePointerX = e.clientX;
  smoothedVx = 0;

  pendingDrag = {
    issueId: issue.id,
    pointerId: e.pointerId,
    sourceLaneId: laneId,
    sourceStatus: status,
    sourceIndex: cardIndex,
    startX: e.clientX,
    startY: e.clientY,
    grabOffsetX: e.clientX - rect.left,
    grabOffsetY: e.clientY - rect.top,
    width: rect.width,
    height: rect.height,
  };
}

// --- Column (Swimlane) Drag Handlers ---
function startBoardColumnDrag(event: PointerEvent, status: IssueStatus, laneId: string) {
  if (!event.isPrimary || (event.pointerType === 'mouse' && event.button !== 0)) return;
  if (dragPhase.value !== 'idle' || pendingDrag) return;
  if ((event.target as HTMLElement).closest('button:not([data-column-drag-handle])')) return;

  if (colDragPhase.value === 'settling') {
    resetColumnDragStateImmediately();
  }

  const colSection = (event.currentTarget as HTMLElement | null)?.closest<HTMLElement>(
    '[data-kanban-column]',
  );
  if (!colSection) return;

  const sourceIndex = COLUMNS.value.findIndex((c) => c.status === status);
  if (sourceIndex < 0) return;

  const rect = colSection.getBoundingClientRect();
  pointerX = event.clientX;
  pointerY = event.clientY;
  prevFramePointerX = event.clientX;
  smoothedVx = 0;

  pendingColumnDrag = {
    status,
    sourceLaneId: laneId,
    sourceIndex,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    grabOffsetX: event.clientX - rect.left,
    grabOffsetY: event.clientY - rect.top,
    width: rect.width,
    height: Math.min(rect.height, window.innerHeight - 40),
  };
  event.preventDefault();
}

function updateColumnHoverSlot(clientX: number) {
  if (!pendingColumnDrag || colDragPhase.value !== 'dragging') return;
  const container = boardScrollContainer.value;
  if (!container) return;

  const gridEl =
    container.querySelector<HTMLElement>(
      `[data-kanban-grid="true"][data-grid-lane="${pendingColumnDrag.sourceLaneId}"]`,
    ) || container.querySelector<HTMLElement>('[data-kanban-grid="true"]');
  if (!gridEl) return;

  const count = COLUMNS.value.length;
  if (count <= 1) {
    colHoverIndex.value = 0;
    return;
  }

  const gridRect = gridEl.getBoundingClientRect();
  const styles = window.getComputedStyle(gridEl);
  const gap = parseFloat(styles.columnGap || styles.gap) || 16;
  const colW = (gridRect.width - gap * (count - 1)) / count;

  const floatLeft = clientX - pendingColumnDrag.grabOffsetX;
  const floatCenterX = floatLeft + colW * 0.5;

  let nextIdx = count - 1;
  for (let i = 0; i < count - 1; i++) {
    const boundary = gridRect.left + (i + 1) * colW + (i + 0.5) * gap;
    const bias = colHoverIndex.value <= i ? 12 : -12;
    if (floatCenterX < boundary + bias) {
      nextIdx = i;
      break;
    }
  }

  colHoverIndex.value = nextIdx;
}

function tickColumnDragPhysics() {
  if (colDragPhase.value !== 'dragging' || !pendingColumnDrag) {
    colRafId = null;
    return;
  }

  const instantVx = pointerX - prevFramePointerX;
  prevFramePointerX = pointerX;
  smoothedVx = smoothedVx * 0.75 + instantVx * 0.25;

  if (prefersReducedMotion()) {
    colTiltDeg.value = 0;
    colLiftScale.value = 1;
  } else {
    // Heavier mass feel for a full column: gentler ±2.2 deg inertia tilt & 1.018 lift scale
    const targetTilt = Math.max(-2.2, Math.min(2.2, smoothedVx * 0.18));
    const nextTilt = colTiltDeg.value + (targetTilt - colTiltDeg.value) * 0.22;
    colTiltDeg.value = Math.abs(nextTilt) < 0.015 ? 0 : nextTilt;
    colLiftScale.value += (1.018 - colLiftScale.value) * 0.24;
  }

  const scroller = boardScrollContainer.value;
  if (scroller) {
    const rect = scroller.getBoundingClientRect();
    const edge = 76;
    const maxSpeed = 16;
    let scrolled = false;

    if (pointerX > rect.right - edge && scroller.scrollLeft < scroller.scrollWidth - scroller.clientWidth) {
      const ratio = Math.min(1, (pointerX - (rect.right - edge)) / edge);
      scroller.scrollLeft += Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    } else if (pointerX < rect.left + edge && scroller.scrollLeft > 0) {
      const ratio = Math.min(1, (rect.left + edge - pointerX) / edge);
      scroller.scrollLeft -= Math.ceil(maxSpeed * ratio * ratio);
      scrolled = true;
    }

    if (scrolled) {
      updateColumnHoverSlot(pointerX);
    }
  }

  colRafId = requestAnimationFrame(tickColumnDragPhysics);
}

function settleFloatingColumnThen(onSettled: () => void) {
  stopColumnPhysicsLoop();
  document.body.classList.remove('kanban-column-dragging');

  const placeholderEl =
    boardScrollContainer.value?.querySelector<HTMLElement>(
      `[data-col-placeholder="true"][data-placeholder-lane="${colSourceLaneId.value}"]`,
    ) || boardScrollContainer.value?.querySelector<HTMLElement>('[data-col-placeholder="true"]');

  if (!placeholderEl || prefersReducedMotion()) {
    suppressColFlip.value = true;
    onSettled();
    resetColumnDragStateImmediately();
    requestAnimationFrame(() => {
      suppressColFlip.value = false;
    });
    return;
  }

  const slotRect = placeholderEl.getBoundingClientRect();
  colDragPhase.value = 'settling';
  colFloatX.value = slotRect.left;
  colFloatY.value = slotRect.top;
  colTiltDeg.value = 0;
  colLiftScale.value = 1;
  isColLifted.value = false;

  colSettleTimer = window.setTimeout(() => {
    colSettleTimer = null;
    suppressColFlip.value = true;
    onSettled();
    resetColumnDragStateImmediately();
    requestAnimationFrame(() => {
      suppressColFlip.value = false;
    });
  }, 185);
}

function cancelColumnDragWithSpringBack() {
  if (!pendingColumnDrag || colDragPhase.value !== 'dragging') {
    resetColumnDragStateImmediately();
    return;
  }

  colHoverIndex.value = pendingColumnDrag.sourceIndex;
  void nextTick(() => {
    settleFloatingColumnThen(() => {
      // Cancelled: restore column in original slot without store mutation
    });
  });
}

function onWindowPointerMove(e: PointerEvent) {
  // 1. Active or pending Column (Swimlane) drag
  if (pendingColumnDrag?.pointerId === e.pointerId && colDragPhase.value !== 'settling') {
    pointerX = e.clientX;
    pointerY = e.clientY;

    if (colDragPhase.value === 'idle') {
      if (Math.hypot(e.clientX - pendingColumnDrag.startX, e.clientY - pendingColumnDrag.startY) < 5) {
        return;
      }

      window.getSelection()?.removeAllRanges();
      document.body.classList.add('kanban-column-dragging');

      colDragWidth.value = pendingColumnDrag.width;
      colDragHeight.value = pendingColumnDrag.height;
      colOriginX.value = pendingColumnDrag.grabOffsetX;
      colOriginY.value = pendingColumnDrag.grabOffsetY;
      colSourceLaneId.value = pendingColumnDrag.sourceLaneId;
      draggingColumnStatus.value = pendingColumnDrag.status;
      colHoverIndex.value = pendingColumnDrag.sourceIndex;
      colFloatX.value = e.clientX - pendingColumnDrag.grabOffsetX;
      colFloatY.value = e.clientY - pendingColumnDrag.grabOffsetY;
      colTiltDeg.value = 0;
      colLiftScale.value = 1;
      isColLifted.value = false;
      prevFramePointerX = e.clientX;
      smoothedVx = 0;
      colDragPhase.value = 'dragging';

      requestAnimationFrame(() => {
        if (colDragPhase.value === 'dragging') {
          isColLifted.value = true;
        }
      });

      stopColumnPhysicsLoop();
      colRafId = requestAnimationFrame(tickColumnDragPhysics);
    }

    colFloatX.value = e.clientX - pendingColumnDrag.grabOffsetX;
    colFloatY.value = e.clientY - pendingColumnDrag.grabOffsetY;
    updateColumnHoverSlot(e.clientX);
    e.preventDefault();
    return;
  }

  // 2. Active or pending Card drag
  if (!pendingDrag || e.pointerId !== pendingDrag.pointerId || dragPhase.value === 'settling') return;

  pointerX = e.clientX;
  pointerY = e.clientY;

  if (dragPhase.value === 'idle') {
    const dist = Math.hypot(e.clientX - pendingDrag.startX, e.clientY - pendingDrag.startY);
    if (dist < 5) return;

    window.getSelection()?.removeAllRanges();
    document.body.classList.add('kanban-dragging');

    dragCardWidth.value = pendingDrag.width;
    dragCardHeight.value = pendingDrag.height;
    grabOriginX.value = pendingDrag.grabOffsetX;
    grabOriginY.value = pendingDrag.grabOffsetY;
    draggingIssueId.value = pendingDrag.issueId;
    hoverLaneId.value = pendingDrag.sourceLaneId;
    hoverStatus.value = pendingDrag.sourceStatus;
    hoverIndex.value = pendingDrag.sourceIndex;
    floatX.value = e.clientX - pendingDrag.grabOffsetX;
    floatY.value = e.clientY - pendingDrag.grabOffsetY;
    isLifted.value = false;
    liftScale.value = 1;
    tiltDeg.value = 0;
    prevFramePointerX = e.clientX;
    smoothedVx = 0;
    dragPhase.value = 'dragging';

    requestAnimationFrame(() => {
      if (dragPhase.value === 'dragging') {
        isLifted.value = true;
      }
    });

    stopCardPhysicsLoop();
    rafId = requestAnimationFrame(tickCardDragPhysics);
  }

  floatX.value = e.clientX - pendingDrag.grabOffsetX;
  floatY.value = e.clientY - pendingDrag.grabOffsetY;
  updateCardHoverTarget(e.clientX, e.clientY);
}

async function commitDropPlacement(
  issueId: string,
  targetLaneId: string,
  targetStatus: IssueStatus,
  targetIndex: number,
) {
  const lane = swimlanes.value.find((l) => l.id === targetLaneId);
  const laneCards = lane
    ? baseColumnIssues(lane.issues, targetStatus).filter((i) => i.id !== issueId)
    : [];

  const allColIds = ws.projectIssues
    .filter((i) => i.status === targetStatus && i.id !== issueId && !i.archivedAt)
    .sort((a, b) => a.position - b.position)
    .map((i) => i.id);

  const clampedIdx = Math.max(0, Math.min(targetIndex, laneCards.length));
  if (clampedIdx < laneCards.length) {
    const anchorId = laneCards[clampedIdx].id;
    const anchorPos = allColIds.indexOf(anchorId);
    if (anchorPos >= 0) {
      allColIds.splice(anchorPos, 0, issueId);
    } else {
      allColIds.push(issueId);
    }
  } else if (laneCards.length > 0) {
    const lastId = laneCards[laneCards.length - 1].id;
    const lastPos = allColIds.indexOf(lastId);
    allColIds.splice(lastPos >= 0 ? lastPos + 1 : allColIds.length, 0, issueId);
  } else {
    allColIds.push(issueId);
  }

  let swimlanePatch: { priority?: IssuePriority; assigneeId?: string } | undefined;
  const current = ws.projectIssues.find((i) => i.id === issueId);
  if (current && ws.boardSwimlane === 'priority' && current.priority !== targetLaneId) {
    swimlanePatch = { priority: targetLaneId as IssuePriority };
  } else if (current && ws.boardSwimlane === 'assignee') {
    const desiredAssignee = targetLaneId === '__unassigned__' ? null : targetLaneId;
    if (current.assigneeId !== desiredAssignee) {
      swimlanePatch = { assigneeId: desiredAssignee ?? '' };
    }
  }

  await ws.moveIssueColumn(issueId, targetStatus, allColIds, swimlanePatch);
}

function settleFloatingCardThen(onSettled: () => void) {
  stopCardPhysicsLoop();
  document.body.classList.remove('kanban-dragging');

  const placeholderEl = boardScrollContainer.value?.querySelector<HTMLElement>(
    '[data-drop-placeholder="true"]',
  );

  if (!placeholderEl || prefersReducedMotion()) {
    suppressFlip.value = true;
    onSettled();
    resetCardDragStateImmediately();
    requestAnimationFrame(() => {
      suppressFlip.value = false;
    });
    return;
  }

  const slotRect = placeholderEl.getBoundingClientRect();
  dragPhase.value = 'settling';
  floatX.value = slotRect.left;
  floatY.value = slotRect.top;
  tiltDeg.value = 0;
  liftScale.value = 1;
  isLifted.value = false;

  settleTimer = window.setTimeout(() => {
    settleTimer = null;
    suppressFlip.value = true;
    onSettled();
    resetCardDragStateImmediately();
    requestAnimationFrame(() => {
      suppressFlip.value = false;
    });
  }, 175);
}

function onWindowPointerUp(e: PointerEvent) {
  // 1. Finish Column (Swimlane) drag
  if (pendingColumnDrag?.pointerId === e.pointerId) {
    if (colDragPhase.value !== 'dragging') {
      pendingColumnDrag = null;
      return;
    }

    const draggedStatus = pendingColumnDrag.status;
    const sourceIdx = pendingColumnDrag.sourceIndex;
    const targetIdx = colHoverIndex.value;

    settleFloatingColumnThen(() => {
      if (targetIdx !== sourceIdx) {
        const orderedVisible = COLUMNS.value.map((column) => column.status).filter(
          (status) => status !== draggedStatus,
        );
        const clamped = Math.max(0, Math.min(targetIdx, orderedVisible.length));
        orderedVisible.splice(clamped, 0, draggedStatus);
        let visibleIndex = 0;
        const ordered = ws.projectBoardColumns.map((column) =>
          column.isVisible ? orderedVisible[visibleIndex++] : column.status,
        );
        void ws.reorderBoardColumns(ordered);
      }
    });
    return;
  }

  // 2. Finish Card drag
  if (!pendingDrag || e.pointerId !== pendingDrag.pointerId) return;

  if (dragPhase.value !== 'dragging') {
    pendingDrag = null;
    return;
  }

  suppressCardClick = true;
  window.setTimeout(() => {
    suppressCardClick = false;
  }, 60);

  const issueId = pendingDrag.issueId;
  const targetLaneId = hoverLaneId.value || pendingDrag.sourceLaneId;
  const targetStatus = hoverStatus.value || pendingDrag.sourceStatus;
  const targetIndex = hoverIndex.value;
  const unchanged =
    targetLaneId === pendingDrag.sourceLaneId &&
    targetStatus === pendingDrag.sourceStatus &&
    targetIndex === pendingDrag.sourceIndex;

  settleFloatingCardThen(() => {
    if (!unchanged) {
      void commitDropPlacement(issueId, targetLaneId, targetStatus, targetIndex);
    }
  });
}

function cancelActiveCardDragWithSpringBack() {
  if (!pendingDrag || dragPhase.value !== 'dragging') {
    resetCardDragStateImmediately();
    return;
  }

  hoverLaneId.value = pendingDrag.sourceLaneId;
  hoverStatus.value = pendingDrag.sourceStatus;
  hoverIndex.value = pendingDrag.sourceIndex;

  void nextTick(() => {
    settleFloatingCardThen(() => {
      // Cancelled: restore card in original slot without mutation
    });
  });
}

function onWindowPointerCancel(e: PointerEvent) {
  if (pendingColumnDrag?.pointerId === e.pointerId) {
    cancelColumnDragWithSpringBack();
    return;
  }
  if (pendingDrag?.pointerId === e.pointerId) {
    cancelActiveCardDragWithSpringBack();
  }
}

function onWindowKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    if (colDragPhase.value === 'dragging') {
      e.preventDefault();
      e.stopPropagation();
      cancelColumnDragWithSpringBack();
      return;
    }
    if (dragPhase.value === 'dragging') {
      e.preventDefault();
      e.stopPropagation();
      cancelActiveCardDragWithSpringBack();
    }
  }
}

function onCardClick(issueId: string) {
  if (suppressCardClick || dragPhase.value !== 'idle' || colDragPhase.value !== 'idle') return;
  ws.openIssueDetail(issueId);
}

async function stepStatus(issue: Issue, delta: -1 | 1) {
  const order = ws.projectBoardColumns.map((column) => column.status);
  const idx = order.indexOf(issue.status);
  const nextIdx = idx + delta;
  if (nextIdx < 0 || nextIdx >= order.length) return;
  const targetStatus = order[nextIdx];
  const colList = ws.projectIssues
    .filter((i) => i.status === targetStatus && i.id !== issue.id && !i.archivedAt)
    .sort((a, b) => a.position - b.position)
    .map((i) => i.id);
  colList.push(issue.id);
  await ws.moveIssueColumn(issue.id, targetStatus, colList);
}

onMounted(() => {
  window.addEventListener('pointermove', onWindowPointerMove);
  window.addEventListener('pointerup', onWindowPointerUp);
  window.addEventListener('pointercancel', onWindowPointerCancel);
  window.addEventListener('keydown', onWindowKeyDown, true);
});

onUnmounted(() => {
  resetCardDragStateImmediately();
  resetColumnDragStateImmediately();
  window.removeEventListener('pointermove', onWindowPointerMove);
  window.removeEventListener('pointerup', onWindowPointerUp);
  window.removeEventListener('pointercancel', onWindowPointerCancel);
  window.removeEventListener('keydown', onWindowKeyDown, true);
});
</script>

<template>
  <div
    :class="[
      'h-full flex flex-col overflow-hidden',
      suppressFlip ? 'kanban-no-flip' : '',
      suppressColFlip ? 'kanban-col-no-flip' : '',
    ]"
  >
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
    <div
      ref="boardScrollContainer"
      :class="[
        'flex-1 min-h-0 flex flex-col overflow-x-auto p-5 space-y-6',
        ws.boardSwimlane === 'none' ? 'overflow-y-hidden' : 'overflow-y-auto',
      ]"
    >
      <div
        v-for="lane in swimlanes"
        :key="lane.id"
        :class="[
          'flex flex-col',
          ws.boardSwimlane === 'none'
            ? 'flex-1 min-h-0'
            : 'h-[calc(100vh-220px)] min-h-[360px] shrink-0',
        ]"
      >
        <!-- Swimlane Heading -->
        <div
          v-if="ws.boardSwimlane !== 'none'"
          class="flex shrink-0 items-center gap-2 px-1 mb-2 text-xs font-bold uppercase tracking-wide text-slate-600 dark:text-slate-300"
        >
          <span>{{ lane.title }}</span>
          <span class="px-1.5 py-0.5 rounded bg-slate-200 dark:bg-slate-800 text-[11px]">
            {{ lane.issues.length }}
          </span>
        </div>

        <!-- Horizontal Kanban Columns Grid with FLIP Column Gliding -->
        <TransitionGroup
          tag="div"
          name="kanban-col"
          data-kanban-grid="true"
          :data-grid-lane="lane.id"
          class="grid min-h-0 flex-1 grid-rows-1 items-stretch gap-4"
          :style="{
            gridTemplateColumns: `repeat(${COLUMNS.length}, minmax(220px, 1fr))`,
            minWidth: `${Math.max(920, COLUMNS.length * 220 + (COLUMNS.length - 1) * 16)}px`,
          }"
        >
          <template v-for="colEntry in renderedBoardColumns" :key="colEntry.key">
            <!-- Full-Height Recessed Column Drop Slot Placeholder -->
            <div
              v-if="colEntry.kind === 'placeholder'"
              data-col-placeholder="true"
              :data-placeholder-lane="lane.id"
              class="h-full min-h-0 rounded-xl border-2 border-dashed border-blue-400/75 bg-blue-500/[0.05] dark:border-blue-500/60 dark:bg-blue-400/[0.07]"
              aria-hidden="true"
            />

            <!-- Real Kanban Column -->
            <section
              v-else-if="colEntry.col"
              :data-kanban-column="true"
              :data-kanban-status="colEntry.col.status"
              :data-swimlane-id="lane.id"
              :class="[
                'flex h-full min-h-0 flex-col rounded-xl border transition-[border-color,background-color,box-shadow] duration-150',
                dragPhase !== 'idle' && hoverLaneId === lane.id && hoverStatus === colEntry.col.status
                  ? 'border-blue-400/90 bg-blue-50/45 shadow-sm dark:border-blue-500/70 dark:bg-blue-950/20'
                  : 'border-slate-200/90 dark:border-slate-800 bg-slate-100/80 dark:bg-[#0B0F1E]',
              ]"
            >
              <!-- Column Header (Grab to Reorder Column) -->
              <div
                class="group/colhdr relative flex cursor-grab touch-none select-none items-center justify-between px-3.5 py-2.5 border-b border-slate-200/80 dark:border-slate-800/80 active:cursor-grabbing hover:bg-slate-200/40 dark:hover:bg-slate-800/35 rounded-t-xl transition-colors"
                :title="prefs.t.board.dragColumn"
                @pointerdown="startBoardColumnDrag($event, colEntry.col.status, lane.id)"
              >
                <div class="flex items-center gap-1.5 min-w-0">
                  <button
                    type="button"
                    :title="prefs.t.board.dragColumn"
                    :aria-label="`${prefs.t.board.dragColumn}: ${ws.statusLabel(colEntry.col.status)}`"
                    data-column-drag-handle
                    class="cursor-grab rounded-md p-1 -ml-1 text-slate-400 hover:bg-white hover:text-blue-600 active:cursor-grabbing dark:text-slate-500 dark:hover:bg-slate-800 dark:hover:text-blue-400 transition-colors"
                    @pointerdown.stop="startBoardColumnDrag($event, colEntry.col.status, lane.id)"
                  >
                    <GripVertical class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <span
                    class="w-2 h-2 rounded-full shrink-0"
                    :style="{ backgroundColor: colEntry.col.color }"
                    aria-hidden="true"
                  />
                  <h2 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200 truncate">
                    {{ ws.statusLabel(colEntry.col.status) }}
                  </h2>
                  <span
                    class="px-1.5 py-0.5 rounded-full text-[11px] font-semibold bg-slate-200/90 text-slate-700 dark:bg-slate-800 dark:text-slate-300"
                  >
                    {{ previewColumnCount(lane, colEntry.col.status) }}
                  </span>
                </div>

                <div class="flex items-center gap-1.5">
                  <span
                    v-if="previewColumnPoints(lane, colEntry.col.status) > 0"
                    class="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-300"
                  >
                    {{ previewColumnPoints(lane, colEntry.col.status) }}{{ prefs.t.board.pointsUnit }}
                  </span>
                  <button
                    type="button"
                    :title="prefs.t.board.quickAdd"
                    :aria-label="prefs.t.board.quickAdd"
                    class="p-1 rounded text-slate-500 hover:text-blue-600 hover:bg-white dark:text-slate-400 dark:hover:text-blue-400 dark:hover:bg-slate-800 transition-colors"
                    @pointerdown.stop
                    @click="
                      ws.openCreateIssueModal({
                        status: colEntry.col.status,
                        sprintId: ws.activeSprint?.id || null,
                      })
                    "
                  >
                    <Plus class="w-3.5 h-3.5" aria-hidden="true" />
                  </button>
                </div>
              </div>

              <!-- Cards Stack with FLIP displacement -->
              <TransitionGroup
                tag="div"
                name="kanban-list"
                data-kanban-list="true"
                class="relative flex-1 min-h-0 overflow-y-auto overscroll-y-contain p-2.5 flex flex-col gap-2.5"
              >
                <template
                  v-for="(item, itemIdx) in columnRenderItems(lane, colEntry.col.status)"
                  :key="item.key"
                >
                  <!-- Recessed Drop Slot Placeholder matching lifted card's exact height -->
                  <div
                    v-if="item.kind === 'placeholder'"
                    data-drop-placeholder="true"
                    :style="{ height: `${dragCardHeight}px` }"
                    class="rounded-lg border-2 border-dashed border-blue-400/75 bg-blue-500/[0.06] dark:border-blue-500/60 dark:bg-blue-400/[0.08] transition-none shrink-0"
                    aria-hidden="true"
                  />

                  <!-- Interactive Kanban Card -->
                  <article
                    v-else-if="item.issue"
                    role="button"
                    tabindex="0"
                    :data-issue-id="item.issue.id"
                    :class="[
                      'group relative shrink-0 cursor-grab active:cursor-grabbing select-none touch-none rounded-lg border p-3 bg-white dark:bg-[#11162A] transition-[border-color,box-shadow] duration-150 text-left',
                      ws.selectedIssueId === item.issue.id
                        ? 'border-blue-500 ring-1 ring-blue-500'
                        : 'border-slate-200/90 dark:border-slate-800 hover:border-blue-400 hover:shadow-sm dark:hover:border-blue-500/70',
                    ]"
                    @pointerdown="onCardPointerDown($event, item.issue, lane.id, colEntry.col.status, itemIdx)"
                    @click="onCardClick(item.issue.id)"
                    @keydown.enter="ws.openIssueDetail(item.issue.id)"
                  >
                    <KanbanCardContent
                      :issue="item.issue"
                      :column-status="colEntry.col.status"
                      :epic="item.issue.parentId ? epicMap[item.issue.parentId] || null : null"
                      @step="stepStatus(item.issue, $event)"
                    />
                  </article>
                </template>

                <!-- Empty Column Placeholder -->
                <div
                  v-if="columnRenderItems(lane, colEntry.col.status).length === 0"
                  key="__empty-col__"
                  class="py-10 px-3 text-center rounded-lg border border-dashed border-slate-300/80 dark:border-slate-800 text-xs text-slate-400 dark:text-slate-500"
                >
                  {{ prefs.t.board.emptyColumn }}
                </div>
              </TransitionGroup>
            </section>
          </template>
        </TransitionGroup>
      </div>
    </div>

    <!-- Physical Floating Lifted Column (Swimlane) Overlay -->
    <Teleport to="body">
      <div
        v-if="colDragPhase !== 'idle' && draggedColumn"
        aria-hidden="true"
        :style="{
          width: `${colDragWidth}px`,
          height: `${colDragHeight}px`,
          transform: `translate3d(${colFloatX}px, ${colFloatY}px, 0)`,
        }"
        :class="[
          'pointer-events-none fixed left-0 top-0 z-[120] will-change-transform',
          colDragPhase === 'settling'
            ? 'transition-transform duration-[185ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
            : '',
        ]"
      >
        <div
          :style="{
            transformOrigin: `${colOriginX}px ${colOriginY}px`,
            transform: `rotate(${colTiltDeg}deg) scale(${colLiftScale})`,
          }"
          :class="[
            'flex h-full w-full flex-col overflow-hidden rounded-xl border bg-slate-100/95 dark:bg-[#0D1224]/95 backdrop-blur-sm',
            colDragPhase === 'settling'
              ? 'border-slate-200/90 dark:border-slate-800 shadow-md transition-[transform,box-shadow,border-color] duration-[185ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
              : isColLifted
                ? 'border-blue-500/90 ring-2 ring-blue-500/25 shadow-[0_28px_56px_-12px_rgba(15,23,42,0.36),0_12px_24px_-8px_rgba(37,99,235,0.22)] dark:shadow-[0_30px_60px_-12px_rgba(0,0,0,0.78)]'
                : 'border-slate-300 dark:border-slate-700 shadow-lg',
          ]"
        >
          <!-- Floating Column Header -->
          <div
            class="flex items-center justify-between px-3.5 py-2.5 border-b border-slate-200/80 dark:border-slate-800/80 bg-white/60 dark:bg-slate-900/40 shrink-0"
          >
            <div class="flex items-center gap-1.5 min-w-0">
              <GripVertical class="h-3.5 w-3.5 text-blue-500 shrink-0" />
              <span
                class="w-2 h-2 rounded-full shrink-0"
                :style="{ backgroundColor: draggedColumn.color }"
              />
              <span class="text-xs font-bold uppercase tracking-wider text-slate-800 dark:text-slate-100 truncate">
                {{ ws.statusLabel(draggedColumn.status) }}
              </span>
              <span
                class="px-1.5 py-0.5 rounded-full text-[11px] font-semibold bg-slate-200/90 text-slate-700 dark:bg-slate-800 dark:text-slate-300"
              >
                {{ draggedColumnCards.length }}
              </span>
            </div>

            <span
              v-if="draggedColumnCards.reduce((s, i) => s + (i.storyPoints || 0), 0) > 0"
              class="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-300"
            >
              {{ draggedColumnCards.reduce((s, i) => s + (i.storyPoints || 0), 0) }}{{ prefs.t.board.pointsUnit }}
            </span>
          </div>

          <!-- Floating Column Cards Preview -->
          <div class="flex-1 min-h-0 overflow-hidden p-2.5 flex flex-col gap-2.5">
            <div
              v-for="card in draggedColumnCards"
              :key="card.id"
              class="shrink-0 rounded-lg border border-slate-200/90 dark:border-slate-800 p-3 bg-white dark:bg-[#11162A] text-left"
            >
              <KanbanCardContent
                :issue="card"
                :column-status="draggedColumn.status"
                :epic="card.parentId ? epicMap[card.parentId] || null : null"
                is-overlay
              />
            </div>
            <div
              v-if="draggedColumnCards.length === 0"
              class="py-10 px-3 text-center rounded-lg border border-dashed border-slate-300/80 dark:border-slate-800 text-xs text-slate-400 dark:text-slate-500"
            >
              {{ prefs.t.board.emptyColumn }}
            </div>
          </div>
        </div>
      </div>
    </Teleport>

    <!-- Physical Floating Lifted Card Overlay -->
    <Teleport to="body">
      <div
        v-if="dragPhase !== 'idle' && draggedIssue"
        aria-hidden="true"
        :style="{
          width: `${dragCardWidth}px`,
          transform: `translate3d(${floatX}px, ${floatY}px, 0)`,
        }"
        :class="[
          'pointer-events-none fixed left-0 top-0 z-[100] will-change-transform',
          dragPhase === 'settling'
            ? 'transition-transform duration-[175ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
            : '',
        ]"
      >
        <div
          :style="{
            transformOrigin: `${grabOriginX}px ${grabOriginY}px`,
            transform: `rotate(${tiltDeg}deg) scale(${liftScale})`,
          }"
          :class="[
            'rounded-lg border p-3 bg-white dark:bg-[#141A30] text-left transition-[box-shadow,border-color] duration-150',
            dragPhase === 'settling'
              ? 'border-slate-200/90 dark:border-slate-800 shadow-sm transition-[transform,box-shadow,border-color] duration-[175ms] ease-[cubic-bezier(0.22,1,0.36,1)]'
              : isLifted
                ? 'border-blue-500/90 ring-2 ring-blue-500/20 shadow-[0_24px_48px_-12px_rgba(15,23,42,0.32),0_12px_24px_-8px_rgba(37,99,235,0.2)] dark:shadow-[0_26px_52px_-12px_rgba(0,0,0,0.72)]'
                : 'border-slate-200/90 dark:border-slate-800 shadow-md',
          ]"
        >
          <KanbanCardContent
            :issue="draggedIssue"
            :column-status="hoverStatus || draggedIssue.status"
            :epic="draggedIssue.parentId ? epicMap[draggedIssue.parentId] || null : null"
            is-overlay
          />
        </div>
      </div>
    </Teleport>
  </div>
</template>
