<script setup lang="ts">
import { computed } from 'vue';
import {
  Zap,
  BookmarkCheck,
  CheckSquare,
  Bug,
  GitBranch,
  ChevronsUp,
  ChevronUp,
  Equal,
  ChevronDown,
  ChevronsDown,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import type { IssuePriority, IssueStatus, IssueType } from '@/types/domain';

const props = defineProps<{
  kind: 'type' | 'priority' | 'status';
  value: string;
  compact?: boolean;
}>();

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const typeConfig = computed(() => {
  const v = props.value as IssueType;
  switch (v) {
    case 'epic':
      return {
        icon: Zap,
        label: prefs.t.type.epic,
        cls: 'bg-purple-100 text-purple-800 border-purple-200 dark:bg-purple-950/70 dark:text-purple-300 dark:border-purple-800/70',
        iconCls: 'text-purple-600 dark:text-purple-400',
      };
    case 'story':
      return {
        icon: BookmarkCheck,
        label: prefs.t.type.story,
        cls: 'bg-emerald-100 text-emerald-800 border-emerald-200 dark:bg-emerald-950/70 dark:text-emerald-300 dark:border-emerald-800/70',
        iconCls: 'text-emerald-600 dark:text-emerald-400',
      };
    case 'bug':
      return {
        icon: Bug,
        label: prefs.t.type.bug,
        cls: 'bg-rose-100 text-rose-800 border-rose-200 dark:bg-rose-950/70 dark:text-rose-300 dark:border-rose-800/70',
        iconCls: 'text-rose-600 dark:text-rose-400',
      };
    case 'subtask':
      return {
        icon: GitBranch,
        label: prefs.t.type.subtask,
        cls: 'bg-cyan-100 text-cyan-800 border-cyan-200 dark:bg-cyan-950/70 dark:text-cyan-300 dark:border-cyan-800/70',
        iconCls: 'text-cyan-600 dark:text-cyan-400',
      };
    default:
      return {
        icon: CheckSquare,
        label: prefs.t.type.task,
        cls: 'bg-blue-100 text-blue-800 border-blue-200 dark:bg-blue-950/70 dark:text-blue-300 dark:border-blue-800/70',
        iconCls: 'text-blue-600 dark:text-blue-400',
      };
  }
});

const priorityConfig = computed(() => {
  const v = props.value as IssuePriority;
  switch (v) {
    case 'highest':
      return {
        icon: ChevronsUp,
        label: prefs.t.priority.highest,
        cls: 'bg-red-100 text-red-800 border-red-200 dark:bg-red-950/70 dark:text-red-300 dark:border-red-800/70',
        iconCls: 'text-red-600 dark:text-red-400',
      };
    case 'high':
      return {
        icon: ChevronUp,
        label: prefs.t.priority.high,
        cls: 'bg-orange-100 text-orange-800 border-orange-200 dark:bg-orange-950/70 dark:text-orange-300 dark:border-orange-800/70',
        iconCls: 'text-orange-600 dark:text-orange-400',
      };
    case 'low':
      return {
        icon: ChevronDown,
        label: prefs.t.priority.low,
        cls: 'bg-sky-100 text-sky-800 border-sky-200 dark:bg-sky-950/70 dark:text-sky-300 dark:border-sky-800/70',
        iconCls: 'text-sky-600 dark:text-sky-400',
      };
    case 'lowest':
      return {
        icon: ChevronsDown,
        label: prefs.t.priority.lowest,
        cls: 'bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-800/80 dark:text-slate-300 dark:border-slate-700',
        iconCls: 'text-slate-500 dark:text-slate-400',
      };
    default:
      return {
        icon: Equal,
        label: prefs.t.priority.medium,
        cls: 'bg-amber-100 text-amber-800 border-amber-200 dark:bg-amber-950/70 dark:text-amber-300 dark:border-amber-800/70',
        iconCls: 'text-amber-600 dark:text-amber-400',
      };
  }
});

const statusConfig = computed(() => {
  const v = props.value as IssueStatus;
  if (ws.isDoneStatus(v)) {
    return {
      label: ws.statusLabel(v),
      dot: 'bg-emerald-500',
      cls: 'bg-emerald-100 text-emerald-800 border-emerald-200 dark:bg-emerald-950/70 dark:text-emerald-300 dark:border-emerald-800/70',
    };
  }
  switch (v) {
    case 'in_review':
      return {
        label: ws.statusLabel(v),
        dot: 'bg-violet-500',
        cls: 'bg-violet-100 text-violet-800 border-violet-200 dark:bg-violet-950/70 dark:text-violet-300 dark:border-violet-800/70',
      };
    case 'in_progress':
      return {
        label: ws.statusLabel(v),
        dot: 'bg-blue-500',
        cls: 'bg-blue-100 text-blue-800 border-blue-200 dark:bg-blue-950/70 dark:text-blue-300 dark:border-blue-800/70',
      };
    case 'todo':
      return {
        label: ws.statusLabel(v),
        dot: 'bg-slate-500',
        cls: 'bg-slate-100 text-slate-800 border-slate-200 dark:bg-slate-800 dark:text-slate-200 dark:border-slate-700',
      };
    case 'backlog':
      return {
        label: ws.statusLabel(v),
        dot: 'bg-slate-400',
        cls: 'bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-800',
      };
    default:
      return {
        label: ws.statusLabel(v),
        dot: 'bg-cyan-500',
        cls: 'bg-cyan-100 text-cyan-800 border-cyan-200 dark:bg-cyan-950/70 dark:text-cyan-300 dark:border-cyan-800/70',
      };
  }
});
</script>

<template>
  <span
    v-if="kind === 'type'"
    :title="typeConfig.label"
    :class="[
      'inline-flex items-center gap-1 rounded border font-medium whitespace-nowrap',
      compact ? 'px-1.5 py-0.5 text-[11px]' : 'px-2 py-0.5 text-xs',
      typeConfig.cls,
    ]"
  >
    <component :is="typeConfig.icon" class="w-3.5 h-3.5 shrink-0" :class="typeConfig.iconCls" aria-hidden="true" />
    <span v-if="!compact">{{ typeConfig.label }}</span>
  </span>

  <span
    v-else-if="kind === 'priority'"
    :title="priorityConfig.label"
    :class="[
      'inline-flex items-center gap-1 rounded border font-medium whitespace-nowrap',
      compact ? 'px-1.5 py-0.5 text-[11px]' : 'px-2 py-0.5 text-xs',
      priorityConfig.cls,
    ]"
  >
    <component
      :is="priorityConfig.icon"
      class="w-3.5 h-3.5 shrink-0"
      :class="priorityConfig.iconCls"
      aria-hidden="true"
    />
    <span v-if="!compact">{{ priorityConfig.label }}</span>
  </span>

  <span
    v-else
    :class="[
      'inline-flex items-center gap-1.5 rounded border font-medium whitespace-nowrap',
      compact ? 'px-1.5 py-0.5 text-[11px]' : 'px-2 py-0.5 text-xs',
      statusConfig.cls,
    ]"
  >
    <span class="w-1.5 h-1.5 rounded-full shrink-0" :class="statusConfig.dot" aria-hidden="true" />
    <span>{{ statusConfig.label }}</span>
  </span>
</template>
