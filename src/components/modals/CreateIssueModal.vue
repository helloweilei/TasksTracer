<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { X } from 'lucide-vue-next';
import { PRESET_ISSUE_COMPONENTS, PRESET_ISSUE_LABELS } from '@/constants/presets';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import LabelTagSelect from '@/components/common/LabelTagSelect.vue';
import RichTextEditor from '@/components/common/RichTextEditor.vue';
import type { IssuePriority, IssueStatus, IssueType } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const projectId = ref<string>('');
const title = ref<string>('');
const description = ref<string>('');
const issueType = ref<IssueType>('task');
const status = ref<IssueStatus>('todo');
const priority = ref<IssuePriority>('medium');
const assigneeId = ref<string>('');
const sprintId = ref<string>('');
const parentId = ref<string>('');
const storyPoints = ref<string>('3');
const estimatedHours = ref<number>(4);
const OTHER_COMPONENT_VALUE = '__other__';
const componentOption = ref<string>('Frontend');
const customComponent = ref<string>('');
const selectedLabels = ref<string[]>([]);
const dueDate = ref<string>('');
const isSubmitting = ref(false);

const availableLabels = computed<string[]>(() => {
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
    if (iss.projectId === projectId.value) {
      for (const lbl of iss.labels) pushUnique(lbl);
    }
  }
  for (const iss of ws.issues) {
    if (iss.projectId !== projectId.value) {
      for (const lbl of iss.labels) pushUnique(lbl);
    }
  }
  return list;
});

watch(
  () => ws.showCreateIssueModal,
  (open) => {
    if (open) {
      const d = ws.createIssueDefaults;
      projectId.value = d.projectId || ws.currentProject?.id || '';
      title.value = d.title || '';
      description.value = d.description || '';
      issueType.value = d.issueType || 'task';
      status.value = d.status || 'todo';
      priority.value = d.priority || 'medium';
      assigneeId.value = d.assigneeId ?? prefs.currentUserId;
      sprintId.value = d.sprintId !== undefined ? d.sprintId || '' : ws.activeSprint?.id || '';
      parentId.value = d.parentId || '';
      storyPoints.value = d.storyPoints !== undefined && d.storyPoints !== null ? String(d.storyPoints) : '3';
      estimatedHours.value = d.estimatedHours ?? 4;
      const initialComponent = d.component || 'Frontend';
      if ((PRESET_ISSUE_COMPONENTS as readonly string[]).includes(initialComponent)) {
        componentOption.value = initialComponent;
        customComponent.value = '';
      } else {
        componentOption.value = OTHER_COMPONENT_VALUE;
        customComponent.value = initialComponent;
      }
      selectedLabels.value = [...(d.labels || [])];
      dueDate.value = d.dueDate || '';
    }
  },
);

async function handleSubmit() {
  if (isSubmitting.value) return;
  if (!projectId.value) {
    ws.pushToast(prefs.t.issue.selectProjectRequired, 'error');
    return;
  }
  if (!title.value.trim()) {
    ws.pushToast(prefs.t.issue.titleRequired, 'error');
    return;
  }

  isSubmitting.value = true;
  try {
    const created = await ws.createIssue({
      projectId: projectId.value,
      title: title.value.trim(),
      description: description.value,
      issueType: issueType.value,
      status: status.value,
      priority: priority.value,
      assigneeId: assigneeId.value || null,
      reporterId: prefs.currentUserId,
      sprintId: sprintId.value || null,
      parentId: parentId.value || null,
      storyPoints: storyPoints.value.trim() === '' ? null : Number(storyPoints.value),
      estimatedHours: Number(estimatedHours.value || 0),
      labels: [...selectedLabels.value],
      component: (
        componentOption.value === OTHER_COMPONENT_VALUE ? customComponent.value : componentOption.value
      ).trim(),
      dueDate: dueDate.value || null,
    });
    if (created) {
      ws.showCreateIssueModal = false;
    }
  } finally {
    isSubmitting.value = false;
  }
}
</script>

<template>
  <Transition name="dialog">
    <div
      v-if="ws.showCreateIssueModal"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/60 p-4"
    >
      <form
        role="dialog"
        aria-modal="true"
        class="dialog-surface w-full max-w-2xl max-h-[90vh] flex flex-col rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] shadow-2xl overflow-hidden"
        @submit.prevent="handleSubmit"
      >
        <div class="flex items-center justify-between px-5 py-3.5 border-b border-slate-200 dark:border-slate-800">
          <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.app.createIssue }}</h2>
          <button
            type="button"
            class="p-1 rounded text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
            @click="ws.showCreateIssueModal = false"
          >
            <X class="w-4 h-4" aria-hidden="true" />
          </button>
        </div>

        <div class="p-5 overflow-y-auto space-y-4 text-xs">
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.nav.projects }}
            </label>
            <select
              v-model="projectId"
              required
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option v-for="p in ws.projects" :key="p.id" :value="p.id">{{ p.key }} — {{ p.name }}</option>
            </select>
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.type }}
            </label>
            <select
              v-model="issueType"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="story">{{ prefs.t.type.story }}</option>
              <option value="task">{{ prefs.t.type.task }}</option>
              <option value="bug">{{ prefs.t.type.bug }}</option>
              <option value="epic">{{ prefs.t.type.epic }}</option>
              <option value="subtask">{{ prefs.t.type.subtask }}</option>
            </select>
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.status }}
            </label>
            <select
              v-model="status"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="backlog">{{ prefs.t.status.backlog }}</option>
              <option v-for="column in ws.projectBoardColumns" :key="column.status" :value="column.status">
                {{ ws.statusLabel(column.status) }}
              </option>
            </select>
          </div>
        </div>

        <div>
          <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1 is-required">
            {{ prefs.t.issue.title }}
          </label>
          <input
            v-model="title"
            type="text"
            required
            autofocus
            class="w-full px-3 py-2 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 text-sm font-medium"
          />
        </div>

        <div>
          <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
            {{ prefs.t.issue.description }}
          </label>
          <RichTextEditor
            v-model="description"
            :label="prefs.t.issue.description"
            :placeholder="prefs.t.issue.descriptionPlaceholder"
          />
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.priority }}
            </label>
            <select
              v-model="priority"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="highest">{{ prefs.t.priority.highest }}</option>
              <option value="high">{{ prefs.t.priority.high }}</option>
              <option value="medium">{{ prefs.t.priority.medium }}</option>
              <option value="low">{{ prefs.t.priority.low }}</option>
              <option value="lowest">{{ prefs.t.priority.lowest }}</option>
            </select>
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.assignee }}
            </label>
            <select
              v-model="assigneeId"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="">{{ prefs.t.filters.unassigned }}</option>
              <option v-for="m in ws.members" :key="m.id" :value="m.id">{{ m.name }}</option>
            </select>
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.sprint }}
            </label>
            <select
              v-model="sprintId"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="">Backlog</option>
              <option v-for="s in ws.sprints.filter((x) => x.projectId === projectId && x.status !== 'completed')" :key="s.id" :value="s.id">
                {{ s.name }}
              </option>
            </select>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-4 gap-3">
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.storyPoints }}
            </label>
            <input
              v-model="storyPoints"
              type="number"
              min="0"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            />
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.estimatedHours }}
            </label>
            <input
              v-model.number="estimatedHours"
              type="number"
              step="0.5"
              min="0"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            />
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.component }}
            </label>
            <select
              v-model="componentOption"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option v-for="opt in PRESET_ISSUE_COMPONENTS" :key="opt" :value="opt">{{ opt }}</option>
              <option :value="OTHER_COMPONENT_VALUE">{{ prefs.t.issue.componentOther }}</option>
            </select>
            <input
              v-if="componentOption === OTHER_COMPONENT_VALUE"
              v-model="customComponent"
              type="text"
              :placeholder="prefs.t.issue.componentOtherPlaceholder"
              class="mt-1.5 w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            />
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.dueDate }}
            </label>
            <input
              v-model="dueDate"
              type="date"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            />
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 items-start gap-3">
          <div v-if="issueType !== 'epic'">
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.issue.epicLink }}
            </label>
            <select
              v-model="parentId"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="">{{ prefs.t.issue.none }}</option>
              <option
                v-for="e in ws.issues.filter((i) =>
                  i.projectId === projectId && (issueType === 'subtask' ? i.issueType !== 'subtask' && i.issueType !== 'epic' : i.issueType === 'epic'),
                )"
                :key="e.id"
                :value="e.id"
              >
                {{ e.key }} — {{ e.title }}
              </option>
            </select>
          </div>
          <div :class="issueType === 'epic' ? 'sm:col-span-2' : ''">
            <label
              for="create-issue-labels-input"
              class="block font-medium text-slate-600 dark:text-slate-300 mb-1"
            >
              {{ prefs.t.issue.labels }}
            </label>
            <LabelTagSelect
              v-model="selectedLabels"
              :options="availableLabels"
              input-id="create-issue-labels-input"
            />
          </div>
        </div>
        </div>

        <div class="flex justify-end gap-2 px-5 py-3 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-[#0E1223]">
          <button
            type="button"
            class="px-3.5 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 text-xs font-medium"
            @click="ws.showCreateIssueModal = false"
          >
            {{ prefs.t.issue.cancel }}
          </button>
          <button
            type="submit"
            :disabled="isSubmitting"
            class="px-4 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold"
          >
            {{ isSubmitting ? prefs.t.issue.creating : prefs.t.issue.create }}
          </button>
        </div>
      </form>
    </div>
  </Transition>
</template>
