<script setup lang="ts">
import { computed, ref } from 'vue';
import { ArrowUpDown } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { IssuePriority, IssueStatus } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const sortField = ref<'key' | 'priority' | 'status' | 'updatedAt' | 'loggedHours'>('updatedAt');
const sortAsc = ref<boolean>(false);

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

function toggleSort(field: typeof sortField.value) {
  if (sortField.value === field) {
    sortAsc.value = !sortAsc.value;
  } else {
    sortField.value = field;
    sortAsc.value = false;
  }
}

async function quickStatusChange(id: string, status: string) {
  await ws.updateIssue({ id, status: status as IssueStatus });
}
</script>

<template>
  <div class="h-full overflow-auto p-5">
    <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] overflow-hidden">
      <table class="w-full text-left border-collapse">
        <thead>
          <tr
            class="border-b border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-[#11162A] text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400"
          >
            <th class="py-2.5 px-3.5">{{ prefs.t.issue.type }}</th>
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
            v-for="issue in sortedIssues"
            :key="issue.id"
            class="hover:bg-slate-50 dark:hover:bg-slate-800/40 cursor-pointer transition-colors"
            @click="ws.openIssueDetail(issue.id)"
          >
            <td class="py-2.5 px-3.5 whitespace-nowrap">
              <IssueBadges kind="type" :value="issue.issueType" compact />
            </td>
            <td class="py-2.5 px-3.5 font-mono font-semibold text-blue-600 dark:text-blue-400 whitespace-nowrap">
              {{ issue.key }}
            </td>
            <td class="py-2.5 px-3.5 max-w-md">
              <div class="font-medium text-slate-900 dark:text-slate-100 truncate">{{ issue.title }}</div>
              <div v-if="issue.component || issue.labels.length" class="flex items-center gap-1 mt-0.5">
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
                class="px-2 py-0.5 rounded border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs font-medium"
                @change="quickStatusChange(issue.id, ($event.target as HTMLSelectElement).value)"
              >
                <option value="backlog">{{ prefs.t.status.backlog }}</option>
                <option value="todo">{{ prefs.t.status.todo }}</option>
                <option value="in_progress">{{ prefs.t.status.in_progress }}</option>
                <option value="in_review">{{ prefs.t.status.in_review }}</option>
                <option value="done">{{ prefs.t.status.done }}</option>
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
  </div>
</template>
