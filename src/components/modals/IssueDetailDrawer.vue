<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from 'vue';
import {
  X,
  Trash2,
  Clock,
  Plus,
  CheckSquare,
  Square,
  MessageSquare,
  History,
  Timer,
  Send,
  CornerLeftUp,
  FileText,
  FilePlus2,
  Archive,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import { PRESET_ISSUE_COMPONENTS, PRESET_ISSUE_LABELS } from '@/constants/presets';
import IssueBadges from '@/components/common/IssueBadges.vue';
import LabelTagSelect from '@/components/common/LabelTagSelect.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import RichTextEditor from '@/components/common/RichTextEditor.vue';
import { getDocumentSummaryMeta } from '@/utils/documentMarkdown';
import type { IssueDetailPayload, IssuePriority, IssueStatus, IssueType } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const OTHER_COMPONENT_VALUE = '__other__';
const editTitle = ref<string>('');
const editDesc = ref<string>('');
const editLabels = ref<string[]>([]);
const componentOption = ref<string>('Frontend');
const customComponent = ref<string>('');
const customComponentInput = ref<HTMLInputElement | null>(null);
const previewImage = ref<{ src: string; alt: string } | null>(null);
const previewCloseButton = ref<HTMLButtonElement | null>(null);
const previewFocusTarget = ref<HTMLElement | null>(null);
const imageZoom = ref(1);
const imageOffsetX = ref(0);
const imageOffsetY = ref(0);
const leavingIssueDetail = ref<IssueDetailPayload | null>(null);
const imageTransform = computed(
  () => `translate3d(${imageOffsetX.value}px, ${imageOffsetY.value}px, 0) scale(${imageZoom.value})`,
);

const newSubtaskTitle = ref<string>('');
const activeTab = ref<'comments' | 'worklogs' | 'activity'>('comments');
const newCommentBody = ref<string>('');

const showLogWorkForm = ref<boolean>(false);
const workHours = ref<number>(1.5);
const workDate = ref<string>(new Date().toISOString().slice(0, 10));
const workNote = ref<string>('');

const displayedIssueDetail = computed(() => ws.issueDetail || leavingIssueDetail.value);
const issue = computed(() => displayedIssueDetail.value?.issue || null);
const subtasks = computed(() => displayedIssueDetail.value?.subtasks || []);
const comments = computed(() => displayedIssueDetail.value?.comments || []);
const worklogs = computed(() => displayedIssueDetail.value?.worklogs || []);
const activities = computed(() => displayedIssueDetail.value?.activities || []);
const isArchived = computed(() => Boolean(issue.value?.archivedAt));
const confirmingArchive = ref(false);
const isArchiving = ref(false);

watch(
  () => ws.selectedIssueId,
  () => {
    confirmingArchive.value = false;
    showLogWorkForm.value = false;
  },
);

watch(isArchived, (archived) => {
  if (archived) {
    confirmingArchive.value = false;
    showLogWorkForm.value = false;
  }
});

async function handleArchive() {
  if (!issue.value || isArchived.value || isArchiving.value) return;
  isArchiving.value = true;
  try {
    const updated = await ws.archiveIssue(issue.value.id);
    if (updated) confirmingArchive.value = false;
  } finally {
    isArchiving.value = false;
  }
}

watch(
  () => ws.selectedIssueId,
  (issueId, previousIssueId) => {
    if (issueId) {
      leavingIssueDetail.value = null;
    } else if (previousIssueId && ws.issueDetail) {
      leavingIssueDetail.value = ws.issueDetail;
    }
  },
  { flush: 'sync' },
);

function clearLeavingIssueDetail() {
  leavingIssueDetail.value = null;
}

function handleDescriptionImageClick(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof HTMLImageElement) || !target.closest('.rich-text-editor-area')) return;

  event.preventDefault();
  resetImageZoom();
  previewFocusTarget.value = target.closest<HTMLElement>('.rich-text-editor-area');
  previewImage.value = { src: target.currentSrc || target.src, alt: target.alt };
}

function resetImageZoom() {
  imageZoom.value = 1;
  imageOffsetX.value = 0;
  imageOffsetY.value = 0;
}

function zoomPreviewImage(event: WheelEvent) {
  const viewport = event.currentTarget;
  if (!(viewport instanceof HTMLElement)) return;

  const nextZoom = Math.min(5, Math.max(1, imageZoom.value * Math.exp(-event.deltaY * 0.0015)));
  if (nextZoom === imageZoom.value) return;

  const bounds = viewport.getBoundingClientRect();
  const cursorX = event.clientX - (bounds.left + bounds.width / 2);
  const cursorY = event.clientY - (bounds.top + bounds.height / 2);
  const zoomRatio = nextZoom / imageZoom.value;
  imageOffsetX.value = cursorX + (imageOffsetX.value - cursorX) * zoomRatio;
  imageOffsetY.value = cursorY + (imageOffsetY.value - cursorY) * zoomRatio;
  imageZoom.value = nextZoom;
}

function closeImagePreview() {
  previewImage.value = null;
  resetImageZoom();
  const target = previewFocusTarget.value;
  previewFocusTarget.value = null;
  if (target) void nextTick(() => target.focus());
}

function handlePreviewKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    closeImagePreview();
  }
}

watch(previewImage, async (image) => {
  if (image) {
    window.addEventListener('keydown', handlePreviewKeydown, true);
    await nextTick();
    previewCloseButton.value?.focus();
  } else {
    window.removeEventListener('keydown', handlePreviewKeydown, true);
  }
});

onUnmounted(() => window.removeEventListener('keydown', handlePreviewKeydown, true));

const parentIssue = computed(() => {
  const pid = issue.value?.parentId;
  if (!pid) return null;
  return ws.projectIssues.find((i) => i.id === pid) || null;
});

const linkedDocuments = computed(() => {
  const cur = issue.value;
  if (!cur) return [];
  const targetKey = cur.key.toUpperCase();
  return ws.documents.filter((doc) => {
    if (doc.projectId !== cur.projectId) return false;
    if (doc.epicId === cur.id) return true;
    const meta = getDocumentSummaryMeta(doc);
    return meta.mentionedKeys.includes(targetKey);
  });
});

function createDocumentFromIssue() {
  const cur = issue.value;
  if (!cur) return;
  const isEpic = cur.issueType === 'epic';
  ws.startLinkedProjectDocument({
    projectId: cur.projectId,
    category: isEpic ? 'requirement' : 'technical_design',
    title: `${cur.key} ${cur.title}`,
    epicId: isEpic ? cur.id : cur.parentId,
    sprintId: cur.sprintId,
    initialContent: `# ${cur.title}\n\n> #${cur.key}\n\n## 1. 背景与目标\n\n\n## 2. 方案与结论\n\n`,
  });
}

const availableLabels = computed<string[]>(() => {
  const projectId = issue.value?.projectId;
  const seen = new Set<string>();
  const list: string[] = [];
  const pushUnique = (raw: string) => {
    const trimmed = raw.trim();
    if (!trimmed) return;
    const key = trimmed.toLowerCase();
    if (seen.has(key)) return;
    seen.add(key);
    list.push(trimmed);
  };
  for (const preset of PRESET_ISSUE_LABELS) pushUnique(preset);
  for (const iss of ws.issues) {
    if (iss.projectId === projectId) {
      for (const lbl of iss.labels) pushUnique(lbl);
    }
  }
  for (const iss of ws.issues) {
    if (iss.projectId !== projectId) {
      for (const lbl of iss.labels) pushUnique(lbl);
    }
  }
  return list;
});

watch(
  issue,
  (val) => {
    if (val) {
      editTitle.value = val.title;
      editDesc.value = val.description;
      editLabels.value = [...val.labels];
      if ((PRESET_ISSUE_COMPONENTS as readonly string[]).includes(val.component)) {
        componentOption.value = val.component;
        customComponent.value = '';
      } else {
        componentOption.value = OTHER_COMPONENT_VALUE;
        customComponent.value = val.component;
      }
    }
  },
  { immediate: true },
);

const subtaskProgress = computed(() => {
  const total = subtasks.value.length;
  if (total === 0) return { total: 0, done: 0, pct: 0 };
  const done = subtasks.value.filter((s) => s.status === 'done').length;
  return { total, done, pct: Math.round((done / total) * 100) };
});

const timeStats = computed(() => {
  const est = issue.value?.estimatedHours || 0;
  const logged = issue.value?.loggedHours || 0;
  if (est <= 0) {
    return {
      est,
      logged,
      pct: logged > 0 ? 100 : 0,
      over: 0,
      remaining: 0,
      isOver: false,
    };
  }
  const pct = Math.min(100, Math.round((logged / est) * 100));
  const isOver = logged > est;
  return {
    est,
    logged,
    pct,
    over: isOver ? Math.round((logged - est) * 10) / 10 : 0,
    remaining: !isOver ? Math.round((est - logged) * 10) / 10 : 0,
    isOver,
  };
});

async function saveTitle() {
  if (!issue.value) return;
  const trimmed = editTitle.value.trim();
  if (!isArchived.value && trimmed && trimmed !== issue.value.title) {
    await ws.updateIssue({ id: issue.value.id, title: trimmed });
  } else {
    editTitle.value = issue.value.title;
  }
}

async function saveDescription() {
  if (!issue.value || isArchived.value) return;
  if (editDesc.value !== issue.value.description) {
    await ws.updateIssue({ id: issue.value.id, description: editDesc.value });
  }
}

async function saveLabels(next: string[]) {
  if (!issue.value || isArchived.value) return;
  await ws.updateIssue({ id: issue.value.id, labels: [...next] });
}

async function handleComponentOptionChange(event: Event) {
  const value = (event.target as HTMLSelectElement).value;
  componentOption.value = value;
  if (!issue.value || isArchived.value) return;
  if (value === OTHER_COMPONENT_VALUE) {
    await nextTick();
    customComponentInput.value?.focus();
    return;
  }
  if (value !== issue.value.component) {
    await ws.updateIssue({ id: issue.value.id, component: value });
  }
}

async function saveCustomComponent() {
  if (!issue.value || isArchived.value || componentOption.value !== OTHER_COMPONENT_VALUE) return;
  const trimmed = customComponent.value.trim();
  customComponent.value = trimmed;
  if (trimmed !== issue.value.component) {
    await ws.updateIssue({ id: issue.value.id, component: trimmed });
  }
}

async function handleAddSubtask() {
  if (isArchived.value) return;
  const title = newSubtaskTitle.value.trim();
  if (!title || !issue.value) return;
  newSubtaskTitle.value = '';
  await ws.createIssue({
    projectId: issue.value.projectId,
    title,
    description: '',
    issueType: 'subtask',
    status: 'todo',
    priority: 'medium',
    assigneeId: issue.value.assigneeId,
    sprintId: issue.value.sprintId,
    parentId: issue.value.id,
    storyPoints: 1,
    estimatedHours: 1,
    labels: [],
    component: issue.value.component,
  });
}

async function toggleSubtaskDone(subId: string, currentStatus: IssueStatus) {
  if (isArchived.value) return;
  await ws.updateIssue({
    id: subId,
    status: currentStatus === 'done' ? 'todo' : 'done',
  });
}

async function submitWorklog() {
  if (!issue.value || isArchived.value || workHours.value <= 0) return;
  await ws.addWorklog({
    issueId: issue.value.id,
    hours: Number(workHours.value),
    workDate: workDate.value || new Date().toISOString().slice(0, 10),
    description: workNote.value,
  });
  workNote.value = '';
  showLogWorkForm.value = false;
}

async function submitComment() {
  if (isArchived.value) return;
  const body = newCommentBody.value.trim();
  if (!body || !issue.value) return;
  newCommentBody.value = '';
  await ws.addComment({
    issueId: issue.value.id,
    body,
  });
}

function formatTime(iso: string): string {
  try {
    return new Date(iso).toLocaleString(prefs.locale, {
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    });
  } catch {
    return iso.slice(0, 16);
  }
}

function formatActionLabel(action: string): string {
  const dict = prefs.t.activityAction as Record<string, string>;
  return dict[action] || action;
}
</script>

<template>
  <Transition name="drawer" @after-leave="clearLeavingIssueDetail">
    <div
      v-if="ws.selectedIssueId"
      class="fixed inset-0 z-40 flex justify-end bg-slate-950/50 backdrop-blur-[1px]"
    >
      <aside
        role="dialog"
        aria-modal="true"
        class="drawer-surface w-full max-w-4xl h-full flex flex-col bg-white dark:bg-[#0E1223] border-l border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden"
      >
      <!-- Top Drawer Bar -->
      <div
        class="flex items-center justify-between gap-3 px-5 py-3.5 border-b border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-[#11162A]"
      >
        <div v-if="issue" class="flex items-center gap-2 flex-wrap min-w-0">
          <!-- Parent / Epic Breadcrumb -->
          <button
            v-if="parentIssue"
            type="button"
            class="inline-flex items-center gap-1 px-2 py-0.5 rounded text-xs font-medium bg-purple-50 text-purple-700 hover:bg-purple-100 dark:bg-purple-950/70 dark:text-purple-300 transition-colors"
            @click="ws.openIssueDetail(parentIssue.id)"
          >
            <CornerLeftUp class="w-3 h-3" aria-hidden="true" />
            <span>{{ parentIssue.key }}</span>
          </button>

          <IssueBadges kind="type" :value="issue.issueType" />
          <span class="font-mono text-sm font-bold text-slate-800 dark:text-slate-100">
            {{ issue.key }}
          </span>
          <span
            v-if="isArchived"
            class="inline-flex items-center gap-1 rounded-full bg-amber-100 px-2 py-0.5 text-[11px] font-semibold text-amber-700 dark:bg-amber-950/60 dark:text-amber-300"
          >
            <Archive class="w-3 h-3" aria-hidden="true" />
            {{ prefs.t.issue.archivedBadge }}
          </span>
        </div>

        <div v-if="issue" class="flex items-center gap-2">
          <!-- Status Selector -->
          <select
            :value="issue.status"
            :disabled="isArchived"
            :aria-label="prefs.t.issue.status"
            class="px-2.5 py-1 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs font-semibold text-slate-800 dark:text-slate-100 disabled:cursor-not-allowed disabled:opacity-60"
            @change="ws.updateIssue({ id: issue.id, status: ($event.target as HTMLSelectElement).value as IssueStatus })"
          >
            <option value="backlog">{{ prefs.t.status.backlog }}</option>
            <option v-for="column in ws.projectBoardColumns" :key="column.status" :value="column.status">
              {{ ws.statusLabel(column.status) }}
            </option>
          </select>

          <button
            type="button"
            aria-label="Close drawer"
            class="p-1.5 rounded-lg text-slate-500 hover:bg-slate-200/70 dark:hover:bg-slate-800 transition-colors"
            @click="ws.closeIssueDetail"
          >
            <X class="w-4 h-4" aria-hidden="true" />
          </button>
        </div>
      </div>

      <!-- Drawer Body (2-Column Responsive Split) -->
      <div v-if="issue" class="flex-1 overflow-y-auto grid grid-cols-1 lg:grid-cols-12 divide-y lg:divide-y-0 lg:divide-x divide-slate-200 dark:divide-slate-800">
        <!-- Main Left Column (7 cols) -->
        <div class="lg:col-span-7 p-5 space-y-6">
          <!-- Summary Title Input -->
          <div>
            <label class="sr-only">{{ prefs.t.issue.title }}</label>
            <input
              v-model="editTitle"
              type="text"
              :readonly="isArchived"
              :class="[
                'w-full text-lg font-bold text-slate-900 dark:text-slate-100 bg-transparent border border-transparent rounded-lg px-2 py-1 -mx-2 transition-colors',
                isArchived
                  ? 'cursor-default'
                  : 'hover:border-slate-200 dark:hover:border-slate-800 focus:border-blue-500',
              ]"
              @blur="saveTitle"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
          </div>

          <!-- Description -->
          <div>
            <label class="block text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400 mb-1.5">
              {{ prefs.t.issue.description }}
            </label>
            <RichTextEditor
              v-model="editDesc"
              class="issue-description-editor"
              :label="prefs.t.issue.description"
              :placeholder="prefs.t.issue.descriptionPlaceholder"
              :readonly="isArchived"
              @click="handleDescriptionImageClick"
              @blur="saveDescription"
            />
          </div>

          <!-- Time Tracking & Worklog Progress Card -->
          <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-[#11162A] p-4 space-y-3">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-2 text-xs font-bold text-slate-800 dark:text-slate-100">
                <Clock class="w-4 h-4 text-blue-500" aria-hidden="true" />
                <span>{{ prefs.t.issue.timeTracking }}</span>
              </div>

              <button
                v-if="!isArchived"
                type="button"
                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold transition-colors"
                @click="showLogWorkForm = !showLogWorkForm"
              >
                <Plus class="w-3.5 h-3.5" aria-hidden="true" />
                <span>{{ prefs.t.issue.logWork }}</span>
              </button>
            </div>

            <!-- Visual Progress Bar -->
            <div class="space-y-1">
              <div class="flex items-center justify-between text-xs">
                <span class="text-slate-600 dark:text-slate-300 font-medium">
                  {{ prefs.t.issue.loggedHours }}: <strong>{{ timeStats.logged }}h</strong> /
                  {{ timeStats.est }}h
                </span>
                <span
                  v-if="timeStats.isOver"
                  class="text-rose-600 dark:text-rose-400 font-semibold"
                >
                  {{ prefs.t.issue.overtimeHours }}: +{{ timeStats.over }}h
                </span>
                <span v-else-if="timeStats.est > 0" class="text-slate-500 dark:text-slate-400">
                  {{ prefs.t.issue.remainingHours }}: {{ timeStats.remaining }}h
                </span>
              </div>
              <div class="h-2 rounded-full bg-slate-200 dark:bg-slate-800 overflow-hidden">
                <div
                  :class="[
                    'h-full rounded-full transition-all duration-300',
                    timeStats.isOver ? 'bg-rose-500' : 'bg-blue-600',
                  ]"
                  :style="{ width: `${timeStats.pct}%` }"
                />
              </div>
            </div>

            <!-- Inline Log Work Form -->
            <form
              v-if="showLogWorkForm"
              class="pt-2 border-t border-slate-200 dark:border-slate-800 grid grid-cols-1 sm:grid-cols-3 gap-2.5"
              @submit.prevent="submitWorklog"
            >
              <div>
                <label class="block text-[11px] text-slate-500 mb-0.5">{{ prefs.t.issue.workHours }}</label>
                <input
                  v-model.number="workHours"
                  type="number"
                  step="0.25"
                  min="0.25"
                  required
                  class="w-full px-2.5 py-1.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs"
                />
              </div>
              <div>
                <label class="block text-[11px] text-slate-500 mb-0.5">{{ prefs.t.issue.workDate }}</label>
                <input
                  v-model="workDate"
                  type="date"
                  required
                  class="w-full px-2.5 py-1.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs"
                />
              </div>
              <div class="sm:col-span-3">
                <input
                  v-model="workNote"
                  type="text"
                  :placeholder="prefs.t.issue.workNotePlaceholder"
                  class="w-full px-2.5 py-1.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs"
                />
              </div>
              <div class="sm:col-span-3 flex justify-end gap-2">
                <button
                  type="button"
                  class="px-2.5 py-1 rounded border border-slate-200 dark:border-slate-700 text-xs"
                  @click="showLogWorkForm = false"
                >
                  {{ prefs.t.issue.cancel }}
                </button>
                <button
                  type="submit"
                  class="px-3 py-1 rounded bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold"
                >
                  {{ prefs.t.issue.save }}
                </button>
              </div>
            </form>
          </div>

          <!-- Subtasks Section (for non-subtasks) -->
          <div v-if="issue.issueType !== 'subtask'" class="space-y-2.5">
            <div class="flex items-center justify-between">
              <label class="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                {{ prefs.t.issue.subtasks }}
                <span v-if="subtasks.length > 0" class="ml-1 text-slate-700 dark:text-slate-200">
                  ({{ subtaskProgress.done }}/{{ subtaskProgress.total }} · {{ subtaskProgress.pct }}%)
                </span>
              </label>
            </div>

            <div v-if="subtasks.length > 0" class="h-1.5 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
              <div
                class="h-full rounded-full bg-emerald-500 transition-all duration-300"
                :style="{ width: `${subtaskProgress.pct}%` }"
              />
            </div>

            <div class="divide-y divide-slate-100 dark:divide-slate-800 rounded-lg border border-slate-200 dark:border-slate-800 overflow-hidden">
              <div
                v-for="sub in subtasks"
                :key="sub.id"
                class="flex items-center justify-between gap-2 px-3 py-2 bg-white dark:bg-[#11162A] hover:bg-slate-50 dark:hover:bg-slate-800/50 text-xs"
              >
                <div class="flex items-center gap-2 min-w-0">
                  <button
                    type="button"
                    :disabled="isArchived"
                    :aria-label="`Toggle ${sub.key}`"
                    class="text-slate-500 hover:text-emerald-600 shrink-0 disabled:cursor-not-allowed disabled:opacity-50"
                    @click="toggleSubtaskDone(sub.id, sub.status)"
                  >
                    <CheckSquare
                      v-if="sub.status === 'done'"
                      class="w-4 h-4 text-emerald-500"
                      aria-hidden="true"
                    />
                    <Square v-else class="w-4 h-4" aria-hidden="true" />
                  </button>
                  <span class="font-mono text-[11px] text-slate-400 shrink-0">{{ sub.key }}</span>
                  <button
                    type="button"
                    :class="[
                      'truncate text-left hover:text-blue-600',
                      sub.status === 'done'
                        ? 'line-through text-slate-400'
                        : 'text-slate-800 dark:text-slate-200',
                    ]"
                    @click="ws.openIssueDetail(sub.id)"
                  >
                    {{ sub.title }}
                  </button>
                </div>
                <IssueBadges kind="status" :value="sub.status" compact />
              </div>
            </div>

            <form v-if="!isArchived" @submit.prevent="handleAddSubtask">
              <input
                v-model="newSubtaskTitle"
                type="text"
                :placeholder="prefs.t.issue.addSubtaskPlaceholder"
                class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-[#11162A] text-xs"
              />
            </form>
          </div>

          <!-- Linked Project Documents Section -->
          <div class="space-y-2">
            <div class="flex items-center justify-between">
              <label class="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                {{ prefs.t.documents.linkedDocuments }}
                <span v-if="linkedDocuments.length > 0" class="ml-1 text-slate-700 dark:text-slate-200">
                  ({{ linkedDocuments.length }})
                </span>
              </label>
              <button
                type="button"
                class="inline-flex items-center gap-1 rounded-md border border-slate-200 px-2 py-1 text-[11px] font-medium text-blue-600 transition-colors hover:bg-blue-50 dark:border-slate-700 dark:text-blue-400 dark:hover:bg-slate-800"
                @click="createDocumentFromIssue"
              >
                <FilePlus2 class="h-3 w-3" aria-hidden="true" />
                <span>{{ prefs.t.documents.createLinkedDocument }}</span>
              </button>
            </div>

            <div
              v-if="linkedDocuments.length > 0"
              class="divide-y divide-slate-100 dark:divide-slate-800 rounded-lg border border-slate-200 dark:border-slate-800 overflow-hidden"
            >
              <button
                v-for="doc in linkedDocuments"
                :key="doc.id"
                type="button"
                class="flex w-full items-center justify-between gap-2 bg-white px-3 py-2 text-left text-xs transition-colors hover:bg-slate-50 dark:bg-[#11162A] dark:hover:bg-slate-800/60"
                @click="ws.openProjectDocument(doc.id)"
              >
                <span class="flex min-w-0 items-center gap-2">
                  <FileText class="h-3.5 w-3.5 shrink-0 text-blue-500" aria-hidden="true" />
                  <span class="truncate font-medium text-slate-800 dark:text-slate-100">{{ doc.title }}</span>
                </span>
                <span class="shrink-0 rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-medium text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                  {{ prefs.t.documents.categories[doc.category] }}
                </span>
              </button>
            </div>
            <p v-else class="text-[11px] text-slate-400 dark:text-slate-500">
              {{ prefs.t.documents.noLinkedDocuments }}
            </p>
          </div>

          <!-- Comments / Worklogs / Audit History Tabs -->
          <div class="space-y-3 pt-2 border-t border-slate-200 dark:border-slate-800">
            <div class="flex items-center gap-1 border-b border-slate-200 dark:border-slate-800">
              <button
                type="button"
                :class="[
                  'inline-flex items-center gap-1.5 px-3 py-2 text-xs font-semibold border-b-2 -mb-px transition-colors',
                  activeTab === 'comments'
                    ? 'border-blue-600 text-blue-600 dark:text-blue-400'
                    : 'border-transparent text-slate-500 hover:text-slate-800 dark:hover:text-slate-200',
                ]"
                @click="activeTab = 'comments'"
              >
                <MessageSquare class="w-3.5 h-3.5" aria-hidden="true" />
                <span>{{ prefs.t.issue.comments }} ({{ comments.length }})</span>
              </button>

              <button
                type="button"
                :class="[
                  'inline-flex items-center gap-1.5 px-3 py-2 text-xs font-semibold border-b-2 -mb-px transition-colors',
                  activeTab === 'worklogs'
                    ? 'border-blue-600 text-blue-600 dark:text-blue-400'
                    : 'border-transparent text-slate-500 hover:text-slate-800 dark:hover:text-slate-200',
                ]"
                @click="activeTab = 'worklogs'"
              >
                <Timer class="w-3.5 h-3.5" aria-hidden="true" />
                <span>{{ prefs.t.issue.worklogs }} ({{ worklogs.length }})</span>
              </button>

              <button
                type="button"
                :class="[
                  'inline-flex items-center gap-1.5 px-3 py-2 text-xs font-semibold border-b-2 -mb-px transition-colors',
                  activeTab === 'activity'
                    ? 'border-blue-600 text-blue-600 dark:text-blue-400'
                    : 'border-transparent text-slate-500 hover:text-slate-800 dark:hover:text-slate-200',
                ]"
                @click="activeTab = 'activity'"
              >
                <History class="w-3.5 h-3.5" aria-hidden="true" />
                <span>{{ prefs.t.issue.activity }} ({{ activities.length }})</span>
              </button>
            </div>

            <!-- Comments Tab -->
            <div v-if="activeTab === 'comments'" class="space-y-3">
              <form v-if="!isArchived" class="space-y-2" @submit.prevent="submitComment">
                <textarea
                  v-model="newCommentBody"
                  rows="2"
                  :placeholder="prefs.t.issue.commentPlaceholder"
                  class="w-full px-3 py-2 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-[#11162A] text-xs"
                  @keydown.ctrl.enter="submitComment"
                />
                <div class="flex justify-end">
                  <button
                    type="submit"
                    :disabled="!newCommentBody.trim()"
                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold"
                  >
                    <Send class="w-3.5 h-3.5" aria-hidden="true" />
                    <span>{{ prefs.t.issue.sendComment }}</span>
                  </button>
                </div>
              </form>

              <div class="space-y-2.5">
                <div
                  v-for="cmt in comments"
                  :key="cmt.id"
                  class="rounded-lg border border-slate-200 dark:border-slate-800 p-3 bg-slate-50/50 dark:bg-[#11162A] space-y-1.5"
                >
                  <div class="flex items-center justify-between">
                    <MemberAvatar :member="ws.memberMap[cmt.authorId]" size="xs" show-name />
                    <div class="flex items-center gap-2">
                      <span class="text-[11px] text-slate-400">{{ formatTime(cmt.createdAt) }}</span>
                      <button
                        v-if="!isArchived"
                        type="button"
                        class="text-slate-400 hover:text-rose-500"
                        @click="ws.deleteComment(cmt.id)"
                      >
                        <Trash2 class="w-3 h-3" aria-hidden="true" />
                      </button>
                    </div>
                  </div>
                  <p class="text-xs text-slate-700 dark:text-slate-200 whitespace-pre-wrap leading-relaxed">
                    {{ cmt.body }}
                  </p>
                </div>
              </div>
            </div>

            <!-- Worklogs Tab -->
            <div v-else-if="activeTab === 'worklogs'" class="space-y-2">
              <div
                v-for="wl in worklogs"
                :key="wl.id"
                class="flex items-center justify-between gap-3 rounded-lg border border-slate-200 dark:border-slate-800 p-2.5 bg-slate-50/50 dark:bg-[#11162A] text-xs"
              >
                <div class="space-y-0.5 min-w-0">
                  <div class="flex items-center gap-2">
                    <MemberAvatar :member="ws.memberMap[wl.authorId]" size="xs" show-name />
                    <span class="px-1.5 py-0.5 rounded bg-blue-100 text-blue-800 dark:bg-blue-950 dark:text-blue-300 font-bold text-[11px]">
                      {{ wl.hours }}h
                    </span>
                    <span class="text-[11px] text-slate-400">{{ wl.workDate }}</span>
                  </div>
                  <p v-if="wl.description" class="text-xs text-slate-600 dark:text-slate-300 truncate">
                    {{ wl.description }}
                  </p>
                </div>

                <button
                  v-if="!isArchived"
                  type="button"
                  class="p-1 text-slate-400 hover:text-rose-500 shrink-0"
                  @click="ws.deleteWorklog(wl.id)"
                >
                  <Trash2 class="w-3.5 h-3.5" aria-hidden="true" />
                </button>
              </div>
            </div>

            <!-- Audit History Tab -->
            <div v-else class="space-y-2">
              <div
                v-for="act in activities"
                :key="act.id"
                class="flex items-start justify-between gap-2 py-2 border-b border-slate-100 dark:border-slate-800/80 text-xs"
              >
                <div class="flex items-center gap-2 flex-wrap">
                  <MemberAvatar :member="ws.memberMap[act.actorId]" size="xs" show-name />
                  <span class="text-slate-600 dark:text-slate-400">{{ formatActionLabel(act.action) }}</span>
                  <span
                    v-if="act.oldValue"
                    class="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-[11px] line-through text-slate-500"
                  >
                    {{ act.oldValue }}
                  </span>
                  <span
                    v-if="act.newValue"
                    class="px-1.5 py-0.5 rounded bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 text-[11px] font-medium"
                  >
                    {{ act.newValue }}
                  </span>
                </div>
                <span class="text-[11px] text-slate-400 shrink-0">{{ formatTime(act.createdAt) }}</span>
              </div>
            </div>
          </div>
        </div>

        <!-- Right Properties Sidebar (5 cols) -->
        <div class="lg:col-span-5 p-5 bg-slate-50/40 dark:bg-[#0B0F1E]/60 space-y-3.5 text-xs">
          <!-- Issue Type -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">{{ prefs.t.issue.type }}</label>
            <select
              :value="issue.issueType"
              :disabled="isArchived"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  issueType: ($event.target as HTMLSelectElement).value as IssueType,
                })
              "
            >
              <option value="epic">{{ prefs.t.type.epic }}</option>
              <option value="story">{{ prefs.t.type.story }}</option>
              <option value="task">{{ prefs.t.type.task }}</option>
              <option value="bug">{{ prefs.t.type.bug }}</option>
              <option value="subtask">{{ prefs.t.type.subtask }}</option>
            </select>
          </div>

          <!-- Priority -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.priority }}
            </label>
            <select
              :value="issue.priority"
              :disabled="isArchived"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  priority: ($event.target as HTMLSelectElement).value as IssuePriority,
                })
              "
            >
              <option value="highest">{{ prefs.t.priority.highest }}</option>
              <option value="high">{{ prefs.t.priority.high }}</option>
              <option value="medium">{{ prefs.t.priority.medium }}</option>
              <option value="low">{{ prefs.t.priority.low }}</option>
              <option value="lowest">{{ prefs.t.priority.lowest }}</option>
            </select>
          </div>

          <!-- Assignee -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.assignee }}
            </label>
            <select
              :value="issue.assigneeId || ''"
              :disabled="isArchived"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  assigneeId: ($event.target as HTMLSelectElement).value,
                })
              "
            >
              <option value="">{{ prefs.t.filters.unassigned }}</option>
              <option v-for="m in ws.members" :key="m.id" :value="m.id">{{ m.name }}</option>
            </select>
          </div>

          <!-- Reporter (Read-only display) -->
          <div class="grid grid-cols-5 items-center gap-2">
            <span class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.reporter }}
            </span>
            <div class="col-span-3">
              <MemberAvatar
                :member="issue.reporterId ? ws.memberMap[issue.reporterId] : null"
                size="xs"
                show-name
              />
            </div>
          </div>

          <!-- Sprint -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.sprint }}
            </label>
            <select
              :value="issue.sprintId || ''"
              :disabled="isArchived"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  sprintId: ($event.target as HTMLSelectElement).value,
                })
              "
            >
              <option value="">Backlog ({{ prefs.t.issue.none }})</option>
              <option v-for="sp in ws.projectSprints" :key="sp.id" :value="sp.id">
                {{ sp.name }}
              </option>
            </select>
          </div>

          <!-- Parent / Epic Link -->
          <div v-if="issue.issueType !== 'epic'" class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.epicLink }}
            </label>
            <select
              :value="issue.parentId || ''"
              :disabled="isArchived"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  parentId: ($event.target as HTMLSelectElement).value,
                })
              "
            >
              <option value="">{{ prefs.t.issue.none }}</option>
              <option
                v-for="cand in ws.projectIssues.filter((x) =>
                  issue?.issueType === 'subtask'
                    ? x.issueType !== 'subtask' && x.issueType !== 'epic' && x.id !== issue?.id
                    : x.issueType === 'epic',
                )"
                :key="cand.id"
                :value="cand.id"
              >
                {{ cand.key }} — {{ cand.title }}
              </option>
            </select>
          </div>

          <!-- Story Points -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.storyPoints }}
            </label>
            <input
              :value="issue.storyPoints ?? ''"
              :disabled="isArchived"
              type="number"
              min="0"
              max="100"
              placeholder="-"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  storyPoints:
                    ($event.target as HTMLInputElement).value === ''
                      ? -1
                      : Number(($event.target as HTMLInputElement).value),
                })
              "
            />
          </div>

          <!-- Estimated Hours -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.estimatedHours }}
            </label>
            <input
              :value="issue.estimatedHours"
              :disabled="isArchived"
              type="number"
              step="0.5"
              min="0"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  estimatedHours: Number(($event.target as HTMLInputElement).value || 0),
                })
              "
            />
          </div>

          <!-- Due Date -->
          <div class="grid grid-cols-5 items-center gap-2">
            <label class="col-span-2 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.dueDate }}
            </label>
            <input
              :value="issue.dueDate || ''"
              :disabled="isArchived"
              type="date"
              class="col-span-3 px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
              @change="
                ws.updateIssue({
                  id: issue.id,
                  dueDate: ($event.target as HTMLInputElement).value,
                })
              "
            />
          </div>

          <!-- Component -->
          <div class="grid grid-cols-5 items-start gap-2">
            <label class="col-span-2 pt-1.5 text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.component }}
            </label>
            <div class="col-span-3">
              <select
                :value="componentOption"
                :disabled="isArchived"
                :aria-label="prefs.t.issue.component"
                class="w-full px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
                @change="handleComponentOptionChange"
              >
                <option v-for="opt in PRESET_ISSUE_COMPONENTS" :key="opt" :value="opt">{{ opt }}</option>
                <option :value="OTHER_COMPONENT_VALUE">{{ prefs.t.issue.componentOther }}</option>
              </select>
              <input
                v-if="componentOption === OTHER_COMPONENT_VALUE"
                ref="customComponentInput"
                v-model="customComponent"
                type="text"
                :disabled="isArchived"
                :placeholder="prefs.t.issue.componentOtherPlaceholder"
                class="mt-1.5 w-full px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 disabled:cursor-not-allowed disabled:opacity-60"
                @blur="saveCustomComponent"
                @keydown.enter="($event.target as HTMLInputElement).blur()"
              />
            </div>
          </div>

          <!-- Labels -->
          <div class="space-y-1">
            <label :for="`detail-labels-${issue.id}`" class="block text-slate-500 dark:text-slate-400 font-medium">
              {{ prefs.t.issue.labels }}
            </label>
            <LabelTagSelect
              v-model="editLabels"
              :options="availableLabels"
              :input-id="`detail-labels-${issue.id}`"
              :disabled="isArchived"
              @update:model-value="saveLabels"
            />
          </div>

          <!-- Timestamps Footer -->
          <div class="pt-3 border-t border-slate-200 dark:border-slate-800 space-y-1 text-[11px] text-slate-400">
            <div>{{ prefs.t.issue.created }}: {{ formatTime(issue.createdAt) }}</div>
            <div>{{ prefs.t.issue.updated }}: {{ formatTime(issue.updatedAt) }}</div>
            <div v-if="issue.archivedAt">{{ prefs.t.issue.archivedBadge }}: {{ formatTime(issue.archivedAt) }}</div>
          </div>
        </div>
      </div>

      <!-- Bottom Action Bar: Archive -->
      <div
        class="shrink-0 flex flex-wrap items-center justify-between gap-3 px-5 py-3 border-t border-slate-200 dark:border-slate-800 bg-slate-50/80 dark:bg-[#11162A]"
      >
        <div
          v-if="isArchived"
          class="flex items-center gap-1.5 text-xs text-slate-500 dark:text-slate-400"
        >
          <Archive class="w-3.5 h-3.5 shrink-0 text-amber-500" aria-hidden="true" />
          <span>{{ prefs.t.issue.archivedHint }}</span>
        </div>

        <div v-if="!isArchived" class="ml-auto flex flex-wrap items-center justify-end gap-2">
          <template v-if="confirmingArchive">
            <span class="text-xs font-medium text-amber-600 dark:text-amber-400">
              {{ prefs.t.issue.archiveConfirmHint }}
            </span>
            <button
              type="button"
              :disabled="isArchiving"
              class="px-2.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-60"
              @click="confirmingArchive = false"
            >
              {{ prefs.t.issue.cancel }}
            </button>
            <button
              type="button"
              :disabled="isArchiving"
              class="px-3 py-1.5 rounded-lg bg-amber-600 hover:bg-amber-700 text-white text-xs font-semibold disabled:opacity-60"
              @click="handleArchive"
            >
              {{ prefs.t.issue.archiveConfirmAction }}
            </button>
          </template>
          <button
            v-else
            type="button"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-amber-200 dark:border-amber-900/60 bg-amber-50 dark:bg-amber-950/30 text-amber-700 dark:text-amber-300 hover:bg-amber-100 dark:hover:bg-amber-950/50 text-xs font-semibold transition-colors"
            @click="confirmingArchive = true"
          >
            <Archive class="w-3.5 h-3.5" aria-hidden="true" />
            <span>{{ prefs.t.issue.archive }}</span>
          </button>
        </div>
      </div>
      </aside>
    </div>
  </Transition>

  <Teleport to="body">
    <Transition name="dialog">
      <div
        v-if="previewImage"
        role="dialog"
        aria-modal="true"
        :aria-label="prefs.t.issue.imagePreview"
        class="fixed inset-0 z-100 flex items-center justify-center bg-slate-950/90 p-4 backdrop-blur-sm"
        @click.self="closeImagePreview"
        @wheel.prevent="zoomPreviewImage"
      >
        <button
          ref="previewCloseButton"
          type="button"
          :aria-label="prefs.t.issue.closeImagePreview"
          class="absolute right-4 top-4 flex h-11 w-11 items-center justify-center rounded-full bg-white/10 text-white transition-colors hover:bg-white/20 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white"
          @click="closeImagePreview"
        >
          <X class="h-5 w-5" aria-hidden="true" />
        </button>
        <div class="dialog-surface flex items-center justify-center">
          <img
            :src="previewImage.src"
            :alt="previewImage.alt"
            :style="{ transform: imageTransform }"
            class="max-h-[85vh] max-w-[90vw] rounded-lg object-contain shadow-2xl"
            @click.stop
          />
        </div>
        <div
          class="absolute bottom-4 left-1/2 flex -translate-x-1/2 items-center gap-3 rounded-full bg-white/10 px-3 py-2 text-xs text-white backdrop-blur-sm"
        >
          <span>{{ prefs.t.issue.imageZoomHint }} · {{ Math.round(imageZoom * 100) }}%</span>
          <button
            v-if="imageZoom !== 1"
            type="button"
            class="font-semibold underline underline-offset-2 hover:text-blue-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white"
            @click="resetImageZoom"
          >
            {{ prefs.t.issue.resetImageZoom }}
          </button>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
