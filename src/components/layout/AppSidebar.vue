<script setup lang="ts">
import { computed } from 'vue';
import {
  Kanban,
  ListTodo,
  Table2,
  Zap,
  BookOpen,
  BarChart3,
  Settings,
  FolderPlus,
  PanelLeftClose,
  PanelLeftOpen,
  Database,
  Globe,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import type { ActiveView } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const navItems = computed<{ id: ActiveView; label: string; icon: typeof Kanban; count?: number }[]>(() => [
  {
    id: 'board',
    label: prefs.t.nav.board,
    icon: Kanban,
  },
  {
    id: 'backlog',
    label: prefs.t.nav.backlog,
    icon: ListTodo,
    count: ws.projectIssues.filter((i) => i.issueType !== 'epic' && i.issueType !== 'subtask' && i.status !== 'done')
      .length,
  },
  {
    id: 'issues',
    label: prefs.t.nav.issues,
    icon: Table2,
    count: ws.projectIssues.length,
  },
  {
    id: 'epics',
    label: prefs.t.nav.epics,
    icon: Zap,
    count: ws.projectEpics.length,
  },
  {
    id: 'documents',
    label: prefs.t.nav.documents,
    icon: BookOpen,
    count: ws.documents.filter((document) => document.projectId === ws.currentProjectId).length,
  },
  {
    id: 'reports',
    label: prefs.t.nav.reports,
    icon: BarChart3,
  },
  {
    id: 'settings',
    label: prefs.t.nav.settings,
    icon: Settings,
  },
]);
</script>

<template>
  <aside
    :class="[
      'flex flex-col shrink-0 h-full border-r border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0B0F1E] transition-all duration-150 select-none',
      prefs.sidebarCollapsed ? 'w-16' : 'w-60',
    ]"
  >
    <!-- Brand Header -->
    <div class="flex items-center justify-between h-14 px-3.5 border-b border-slate-200 dark:border-slate-800">
      <div class="flex items-center gap-2.5 min-w-0">
        <div
          class="w-8 h-8 rounded-lg bg-blue-600 text-white flex items-center justify-center font-bold text-sm shrink-0"
        >
          TT
        </div>
        <div v-if="!prefs.sidebarCollapsed" class="min-w-0">
          <div class="font-bold text-sm tracking-tight text-slate-900 dark:text-slate-100 truncate">
            {{ prefs.t.app.name }}
          </div>
          <div class="text-[11px] text-slate-500 dark:text-slate-400 truncate">
            {{ prefs.t.app.tagline }}
          </div>
        </div>
      </div>

      <button
        v-if="!prefs.sidebarCollapsed"
        type="button"
        :aria-label="prefs.t.nav.collapse"
        :title="prefs.t.nav.collapse"
        class="p-1.5 rounded-md text-slate-500 hover:text-slate-800 hover:bg-slate-100 dark:text-slate-400 dark:hover:text-slate-100 dark:hover:bg-slate-800 transition-colors"
        @click="prefs.toggleSidebar"
      >
        <PanelLeftClose class="w-4 h-4" aria-hidden="true" />
      </button>
    </div>

    <!-- Expand button when collapsed -->
    <div v-if="prefs.sidebarCollapsed" class="flex justify-center py-2 border-b border-slate-200 dark:border-slate-800">
      <button
        type="button"
        :aria-label="prefs.t.nav.expand"
        :title="prefs.t.nav.expand"
        class="p-1.5 rounded-md text-slate-500 hover:text-slate-800 hover:bg-slate-100 dark:text-slate-400 dark:hover:text-slate-100 dark:hover:bg-slate-800 transition-colors"
        @click="prefs.toggleSidebar"
      >
        <PanelLeftOpen class="w-4 h-4" aria-hidden="true" />
      </button>
    </div>

    <!-- Project Switcher -->
    <div class="p-3 border-b border-slate-200 dark:border-slate-800">
      <div v-if="!prefs.sidebarCollapsed" class="flex items-center justify-between mb-1.5">
        <span class="text-[11px] font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
          {{ prefs.t.nav.projects }}
        </span>
        <button
          type="button"
          :title="prefs.t.app.createProject"
          :aria-label="prefs.t.app.createProject"
          class="p-1 rounded text-slate-500 hover:text-blue-600 hover:bg-blue-50 dark:text-slate-400 dark:hover:text-blue-400 dark:hover:bg-slate-800 transition-colors"
          @click="ws.showCreateProjectModal = true"
        >
          <FolderPlus class="w-3.5 h-3.5" aria-hidden="true" />
        </button>
      </div>

      <div class="space-y-1">
        <button
          v-for="proj in ws.projects"
          :key="proj.id"
          type="button"
          :title="`${proj.key} — ${proj.name}`"
          :class="[
            'w-full flex items-center gap-2.5 rounded-md px-2 py-1.5 text-left text-xs font-medium transition-colors',
            ws.currentProject?.id === proj.id
              ? 'bg-blue-50 text-blue-700 border border-blue-200/80 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800/60'
              : 'text-slate-700 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800/70 border border-transparent',
            prefs.sidebarCollapsed ? 'justify-center' : '',
          ]"
          @click="ws.selectProject(proj.id)"
        >
          <span
            class="inline-flex items-center justify-center px-1.5 py-0.5 rounded text-[10px] font-bold bg-slate-900 text-white dark:bg-slate-700 dark:text-slate-100 shrink-0"
          >
            {{ proj.key }}
          </span>
          <span v-if="!prefs.sidebarCollapsed" class="truncate">{{ proj.name }}</span>
        </button>
      </div>
    </div>

    <!-- Active Sprint Indicator -->
    <div
      v-if="!prefs.sidebarCollapsed && ws.activeSprint"
      class="mx-3 mt-3 px-2.5 py-2 rounded-lg border border-emerald-200/80 bg-emerald-50/70 dark:border-emerald-900/60 dark:bg-emerald-950/30"
    >
      <div class="flex items-center gap-1.5 text-[11px] font-semibold text-emerald-800 dark:text-emerald-300">
        <span class="w-1.5 h-1.5 rounded-full bg-emerald-500" aria-hidden="true" />
        <span class="truncate">{{ ws.activeSprint.name }}</span>
      </div>
      <div
        v-if="ws.activeSprint.endDate"
        class="mt-0.5 text-[11px] text-emerald-700/80 dark:text-emerald-400/80 truncate"
      >
        {{ ws.activeSprint.startDate }} → {{ ws.activeSprint.endDate }}
      </div>
    </div>

    <!-- Navigation Views -->
    <nav class="flex-1 overflow-y-auto p-3 space-y-1">
      <button
        v-for="item in navItems"
        :key="item.id"
        type="button"
        :title="item.label"
        :aria-current="ws.activeView === item.id ? 'page' : undefined"
        :class="[
          'w-full flex items-center justify-between rounded-md px-2.5 py-2 text-xs font-medium transition-colors',
          ws.activeView === item.id
            ? 'bg-slate-900 text-white dark:bg-blue-600 dark:text-white'
            : 'text-slate-700 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800/80',
          prefs.sidebarCollapsed ? 'justify-center px-0' : '',
        ]"
        @click="ws.activeView = item.id"
      >
        <span class="flex items-center gap-2.5 min-w-0">
          <component :is="item.icon" class="w-4 h-4 shrink-0" aria-hidden="true" />
          <span v-if="!prefs.sidebarCollapsed" class="truncate">{{ item.label }}</span>
        </span>
        <span
          v-if="!prefs.sidebarCollapsed && item.count !== undefined"
          :class="[
            'px-1.5 py-0.5 rounded-full text-[10px] font-semibold',
            ws.activeView === item.id
              ? 'bg-white/20 text-white'
              : 'bg-slate-200/80 text-slate-700 dark:bg-slate-800 dark:text-slate-300',
          ]"
        >
          {{ item.count }}
        </span>
      </button>
    </nav>

    <!-- Runtime Engine Footer -->
    <div class="p-3 border-t border-slate-200 dark:border-slate-800">
      <div
        :class="[
          'flex items-center gap-2 text-[11px] text-slate-500 dark:text-slate-400',
          prefs.sidebarCollapsed ? 'justify-center' : '',
        ]"
        :title="ws.isNativeTauri ? prefs.t.app.runtimeTauri : prefs.t.app.runtimeWeb"
      >
        <Database v-if="ws.isNativeTauri" class="w-3.5 h-3.5 text-emerald-500 shrink-0" aria-hidden="true" />
        <Globe v-else class="w-3.5 h-3.5 text-blue-500 shrink-0" aria-hidden="true" />
        <span v-if="!prefs.sidebarCollapsed" class="truncate">
          {{ ws.isNativeTauri ? prefs.t.app.runtimeTauri : prefs.t.app.runtimeWeb }}
        </span>
      </div>
    </div>
  </aside>
</template>
