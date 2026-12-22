<script setup lang="ts">
import { computed } from 'vue';
import { Clock, GitBranch, Calendar, ArrowLeft, ArrowRight, Zap } from 'lucide-vue-next';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { Issue, IssueStatus } from '@/types/domain';

const props = withDefaults(
  defineProps<{
    issue: Issue;
    columnStatus: IssueStatus;
    epic?: Issue | null;
    isOverlay?: boolean;
  }>(),
  {
    epic: null,
    isOverlay: false,
  },
);

const emit = defineEmits<{
  step: [delta: -1 | 1];
}>();

const ws = useWorkspaceStore();
const columnIndex = computed(() =>
  ws.projectBoardColumns.findIndex((column) => column.status === props.columnStatus),
);

function isOverdue(issue: Issue): boolean {
  if (!issue.dueDate || ws.isDoneStatus(issue.status)) return false;
  const today = new Date().toISOString().slice(0, 10);
  return issue.dueDate < today;
}
</script>

<template>
  <!-- Top Row: Key + Accessible Quick Move Arrows -->
  <div class="flex items-center justify-between gap-2 mb-1.5">
    <div class="flex items-center gap-1.5 min-w-0">
      <IssueBadges kind="type" :value="props.issue.issueType" compact />
      <span class="font-mono text-[11px] font-semibold text-slate-500 dark:text-slate-400">
        {{ props.issue.key }}
      </span>
    </div>

    <div
      v-if="!props.isOverlay"
      class="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 transition-opacity"
      @click.stop
    >
      <button
        v-if="columnIndex > 0"
        type="button"
        :aria-label="`Move ${props.issue.key} left`"
        class="p-1 rounded hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-500 dark:text-slate-400"
        @click="emit('step', -1)"
      >
        <ArrowLeft class="w-3 h-3" aria-hidden="true" />
      </button>
      <button
        v-if="columnIndex >= 0 && columnIndex < ws.projectBoardColumns.length - 1"
        type="button"
        :aria-label="`Move ${props.issue.key} right`"
        class="p-1 rounded hover:bg-slate-100 dark:hover:bg-slate-800 text-slate-500 dark:text-slate-400"
        @click="emit('step', 1)"
      >
        <ArrowRight class="w-3 h-3" aria-hidden="true" />
      </button>
    </div>
  </div>

  <!-- Issue Summary Title -->
  <h3
    :class="[
      'text-[13px] font-medium leading-snug mb-2 line-clamp-2',
      ws.isDoneStatus(props.issue.status)
        ? 'line-through text-slate-400 dark:text-slate-500'
        : 'text-slate-900 dark:text-slate-100',
    ]"
  >
    {{ props.issue.title }}
  </h3>

  <!-- Epic Link & Labels Row -->
  <div
    v-if="props.epic || props.issue.labels.length > 0"
    class="flex flex-wrap items-center gap-1 mb-2.5"
  >
    <span
      v-if="props.epic"
      class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-semibold bg-purple-100 text-purple-800 dark:bg-purple-950/80 dark:text-purple-300 max-w-[170px] truncate"
    >
      <Zap class="w-2.5 h-2.5 shrink-0" aria-hidden="true" />
      <span class="truncate">{{ props.epic.key }}</span>
    </span>

    <span
      v-for="lbl in props.issue.labels.slice(0, 2)"
      :key="lbl"
      class="px-1.5 py-0.5 rounded text-[10px] font-medium bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300"
    >
      {{ lbl }}
    </span>
  </div>

  <!-- Bottom Metadata Row -->
  <div class="flex items-center justify-between gap-2 pt-2 border-t border-slate-100 dark:border-slate-800/80">
    <div class="flex items-center gap-1.5 flex-wrap">
      <IssueBadges kind="priority" :value="props.issue.priority" compact />

      <!-- Subtask Count -->
      <span
        v-if="ws.subtaskStatsByParent[props.issue.id]"
        class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium bg-cyan-50 text-cyan-800 dark:bg-cyan-950/60 dark:text-cyan-300"
      >
        <GitBranch class="w-2.5 h-2.5" aria-hidden="true" />
        {{ ws.subtaskStatsByParent[props.issue.id].done }}/{{ ws.subtaskStatsByParent[props.issue.id].total }}
      </span>

      <!-- Worklog / Estimate Pill -->
      <span
        v-if="props.issue.estimatedHours > 0 || props.issue.loggedHours > 0"
        :class="[
          'inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium',
          props.issue.estimatedHours > 0 && props.issue.loggedHours > props.issue.estimatedHours
            ? 'bg-rose-50 text-rose-700 dark:bg-rose-950/60 dark:text-rose-300'
            : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300',
        ]"
      >
        <Clock class="w-2.5 h-2.5" aria-hidden="true" />
        {{ props.issue.loggedHours }}/{{ props.issue.estimatedHours }}h
      </span>

      <!-- Overdue / Due Date -->
      <span
        v-if="props.issue.dueDate"
        :class="[
          'inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium',
          isOverdue(props.issue)
            ? 'bg-red-100 text-red-800 dark:bg-red-950/70 dark:text-red-300'
            : 'text-slate-500 dark:text-slate-400',
        ]"
      >
        <Calendar class="w-2.5 h-2.5" aria-hidden="true" />
        {{ props.issue.dueDate.slice(5) }}
      </span>
    </div>

    <div class="flex items-center gap-1.5 shrink-0">
      <span
        v-if="props.issue.storyPoints !== null"
        class="inline-flex items-center justify-center min-w-5 h-5 px-1.5 rounded-full text-[10px] font-bold bg-slate-200/80 text-slate-800 dark:bg-slate-800 dark:text-slate-200"
      >
        {{ props.issue.storyPoints }}
      </span>
      <MemberAvatar
        :member="props.issue.assigneeId ? ws.memberMap[props.issue.assigneeId] : null"
        size="sm"
      />
    </div>
  </div>
</template>
