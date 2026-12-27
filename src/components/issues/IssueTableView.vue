<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { ArrowUpDown } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import Pagination from '@/components/common/Pagination.vue';
import type { IssuePriority, IssueStatus } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const sortField = ref<'key' | 'priority' | 'status' | 'updatedAt' | 'loggedHours'>('updatedAt');
const sortAsc = ref<boolean>(false);
const currentPage = ref<number>(1);
const pageSize = ref<number>(10);

const PRIORITY_WEIGHT: Record<IssuePriority, number> = {
  highest: 5,
  high: 4,
  medium: 3,
  low: 2,
  lowest: 1,
};

const sortedIssues = computed(() => {
  const arr = [...ws.filteredAllProjectIssues];
  arr.sort((a, b) => {
    let cmp = 0;
    if (sortField.value === 'key') {
      const na = parseInt(a.key.split('-')[1] || '0', 10);
      const nb = parseInt(b.key.split('-')[1] || '0', 10);
      cmp = na - nb;
    } else if (sortField.value === 'priority') {
      cmp = PRIORITY_WEIGHT[a.priority] - PRIORITY_WEIGHT[b.priority];
    } else if (sortField.value === 'status') {
      cmp = a.status.localeCompare(b.status);
    } else if (sortField.value === 'loggedHours') {
      cmp = a.loggedHours - b.loggedHours;
    } else {
      cmp = a.updatedAt.localeCompare(b.updatedAt);
    }
    return sortAsc.value ? cmp : -cmp;
  });
  return arr;
});

const paginatedIssues = computed(() => {
  const start = (currentPage.value - 1) * pageSize.value;
  return sortedIssues.value.slice(start, start + pageSize.value);
});

watch(
  [() => ws.currentProjectId, () => ws.filters],
  () => {
    currentPage.value = 1;
  },
  { deep: true },
);

function toggleSort(field: typeof sortField.value) {
  if (sortField.value === field) {
    sortAsc.value = !sortAsc.value;
  } else {
    sortField.value = field;
    sortAsc.value = false;
  }
}

async function quickStatusChange(id: string, status: string) {
  const target = ws.issues.find((i) => i.id === id);
  if (target?.archivedAt) return;
  await ws.updateIssue({ id, status: status as IssueStatus });
}
</script>

<template>
  <div class="h-full w-full min-w-0 overflow-y-auto overflow-x-hidden p-5">
    <div
      class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] overflow-hidden"
    >
      <div class="overflow-x-auto">
        <table class="w-full min-w-275 text-left border-collapse">
        <thead>
          <tr
            class="border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-[#11162A] text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400"
          >
            <th class="py-2.5 px-3.5">
              <button type="button" class="inline-flex items-center gap-1" @click="toggleSort('key')">
                <span>{{ prefs.t.issue.key }}</span>
                <ArrowUpDown class="w-3 h-3" aria-hidden="true" />
              </button>
            </th>
            <th class="py-2.5 px-3.5">{{ prefs.t.issue.title }}</th>
            <th class="py-2.5 px-3.5">
              <button type="button" class="inline-flex items-center gap-1" @click="toggleSort('status')">
                <span>{{ prefs.t.issue.status }}</span>
                <ArrowUpDown class="w-3 h-3" aria-hidden="true" />
              </button>
            </th>
            <th class="py-2.5 px-3.5">
              <button type="button" class="inline-flex items-center gap-1" @click="toggleSort('priority')">
                <span>{{ prefs.t.issue.priority }}</span>
                <ArrowUpDown class="w-3 h-3" aria-hidden="true" />
              </button>
            </th>
            <th class="py-2.5 px-3.5">{{ prefs.t.issue.assignee }}</th>
            <th class="py-2.5 px-3.5">{{ prefs.t.issue.storyPoints }}</th>
            <th class="py-2.5 px-3.5">
              <button type="button" class="inline-flex items-center gap-1" @click="toggleSort('loggedHours')">
                <span>{{ prefs.t.issue.loggedHours }}</span>
                <ArrowUpDown class="w-3 h-3" aria-hidden="true" />
              </button>
            </th>
            <th class="py-2.5 px-3.5">{{ prefs.t.issue.dueDate }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-100 dark:divide-slate-800/80 text-xs">
          <tr
            v-for="issue in paginatedIssues"
            :key="issue.id"
            class="hover:bg-slate-50 dark:hover:bg-slate-800/40 cursor-pointer transition-colors"
            @click="ws.openIssueDetail(issue.id)"
          >
            <td class="py-2.5 px-3.5 font-mono font-semibold text-blue-600 dark:text-blue-400 whitespace-nowrap">
              {{ issue.key }}
            </td>
            <td class="py-2.5 px-3.5 overflow-hidden">
              <div class="flex items-center gap-1.5 min-w-0 max-w-full overflow-hidden">
                <IssueBadges kind="type" :value="issue.issueType" compact class="shrink-0" />
                <span
                  v-if="issue.archivedAt"
                  class="shrink-0 inline-flex items-center rounded bg-amber-100 px-1.5 py-0.5 text-[10px] font-semibold text-amber-700 dark:bg-amber-950/60 dark:text-amber-300"
                >
                  {{ prefs.t.issue.archivedBadge }}
                </span>
                <div
                  class="font-medium truncate min-w-0"
                  :class="issue.archivedAt ? 'text-slate-500 dark:text-slate-400' : 'text-slate-900 dark:text-slate-100'"
                  :title="issue.title"
                >
                  {{ issue.title }}
                </div>
              </div>
              <div
                v-if="issue.component || issue.labels.length"
                class="flex items-center gap-1 mt-0.5 max-w-full overflow-hidden whitespace-nowrap"
              >
                <span v-if="issue.component" class="text-[10px] text-slate-500 dark:text-slate-400">
                  {{ issue.component }}
                </span>
                <span
                  v-for="l in issue.labels.slice(0, 3)"
                  :key="l"
                  class="px-1.5 py-0 rounded bg-slate-100 dark:bg-slate-800 text-[10px] text-slate-600 dark:text-slate-300"
                >
                  {{ l }}
                </span>
              </div>
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap" @click.stop>
              <select
                :value="issue.status"
                :disabled="Boolean(issue.archivedAt)"
                class="px-2 py-0.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs font-medium disabled:cursor-not-allowed disabled:opacity-60"
                @change="quickStatusChange(issue.id, ($event.target as HTMLSelectElement).value)"
              >
                <option value="backlog">{{ prefs.t.status.backlog }}</option>
                <option v-for="column in ws.projectBoardColumns" :key="column.status" :value="column.status">
                  {{ ws.statusLabel(column.status) }}
                </option>
              </select>
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap">
              <IssueBadges kind="priority" :value="issue.priority" />
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap">
              <MemberAvatar
                :member="issue.assigneeId ? ws.memberMap[issue.assigneeId] : null"
                size="xs"
                show-name
              />
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap font-semibold text-slate-700 dark:text-slate-300">
              {{ issue.storyPoints ?? '-' }}
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap text-slate-600 dark:text-slate-300">
              {{ issue.loggedHours }}h / {{ issue.estimatedHours }}h
            </td>
            <td class="py-2.5 px-3.5 whitespace-nowrap text-slate-500 dark:text-slate-400">
              {{ issue.dueDate || '-' }}
            </td>
          </tr>
          </tbody>
        </table>
      </div>

      <Pagination
        v-model:page="currentPage"
        v-model:page-size="pageSize"
        :total="sortedIssues.length"
        class="border-t border-slate-200 dark:border-slate-800"
      />
    </div>
  </div>
</template>
