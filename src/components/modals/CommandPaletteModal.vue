<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { Search, Kanban, ListTodo, BarChart3, Plus, SunMoon, Languages } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const query = ref<string>('');
const inputRef = ref<HTMLInputElement | null>(null);

watch(
  () => ws.showCommandPalette,
  async (open) => {
    if (open) {
      query.value = '';
      await nextTick();
      inputRef.value?.focus();
    }
  },
);

const matchingIssues = computed(() => {
  const q = query.value.trim().toLowerCase();
  const list = ws.issues;
  if (!q) return list.slice(0, 8);
  return list
    .filter(
      (i) =>
        i.key.toLowerCase().includes(q) ||
        i.title.toLowerCase().includes(q) ||
        i.component.toLowerCase().includes(q) ||
        i.labels.some((l) => l.toLowerCase().includes(q)),
    )
    .slice(0, 12);
});

const quickActions = computed(() => {
  const actions = [
    {
      id: 'new-issue',
      label: prefs.t.app.createIssue,
      icon: Plus,
      run: () => ws.openCreateIssueModal({ status: 'todo' }),
    },
    {
      id: 'go-board',
      label: prefs.t.nav.board,
      icon: Kanban,
      run: () => {
        ws.activeView = 'board';
      },
    },
    {
      id: 'go-backlog',
      label: prefs.t.nav.backlog,
      icon: ListTodo,
      run: () => {
        ws.activeView = 'backlog';
      },
    },
    {
      id: 'go-reports',
      label: prefs.t.nav.reports,
      icon: BarChart3,
      run: () => {
        ws.activeView = 'reports';
      },
    },
    {
      id: 'toggle-theme',
      label: prefs.theme === 'dark' ? prefs.t.app.lightMode : prefs.t.app.darkMode,
      icon: SunMoon,
      run: () => prefs.toggleTheme(),
    },
    {
      id: 'toggle-lang',
      label: prefs.t.app.switchLang,
      icon: Languages,
      run: () => prefs.toggleLocale(),
    },
  ];
  const q = query.value.trim().toLowerCase();
  if (!q) return actions;
  return actions.filter((a) => a.label.toLowerCase().includes(q));
});

function selectAction(fn: () => void) {
  ws.showCommandPalette = false;
  fn();
}

function selectIssue(id: string) {
  ws.showCommandPalette = false;
  ws.openIssueDetail(id);
}
</script>

<template>
  <Transition name="dialog">
    <div
      v-if="ws.showCommandPalette"
      class="fixed inset-0 z-50 flex items-start justify-center pt-20 bg-slate-950/60 p-4"
      @click.self="ws.showCommandPalette = false"
    >
      <div
        role="dialog"
        aria-modal="true"
        class="dialog-surface w-full max-w-xl rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] shadow-2xl overflow-hidden"
      >
      <!-- Search Input -->
      <div class="flex items-center gap-2.5 px-4 py-3 border-b border-slate-200 dark:border-slate-800">
        <Search class="w-4 h-4 text-slate-400 shrink-0" aria-hidden="true" />
        <input
          ref="inputRef"
          v-model="query"
          type="text"
          :placeholder="prefs.t.command.placeholder"
          class="flex-1 bg-transparent text-sm text-slate-900 dark:text-slate-100 focus:outline-none"
          @keydown.esc="ws.showCommandPalette = false"
        />
        <kbd class="px-1.5 py-0.5 rounded text-[10px] bg-slate-100 dark:bg-slate-800 text-slate-500">
          {{ prefs.t.command.escToClose }}
        </kbd>
      </div>

      <!-- Results List -->
      <div class="max-h-96 overflow-y-auto p-2 space-y-3 text-xs">
        <div v-if="quickActions.length > 0">
          <div class="px-2.5 py-1 text-[10px] font-bold uppercase tracking-wider text-slate-400">
            {{ prefs.t.command.quickActions }}
          </div>
          <button
            v-for="act in quickActions"
            :key="act.id"
            type="button"
            class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 text-left font-medium text-slate-700 dark:text-slate-200"
            @click="selectAction(act.run)"
          >
            <component :is="act.icon" class="w-4 h-4 text-blue-500" aria-hidden="true" />
            <span>{{ act.label }}</span>
          </button>
        </div>

        <div v-if="matchingIssues.length > 0">
          <div class="px-2.5 py-1 text-[10px] font-bold uppercase tracking-wider text-slate-400">
            {{ prefs.t.command.matchingIssues }}
          </div>
          <button
            v-for="iss in matchingIssues"
            :key="iss.id"
            type="button"
            class="w-full flex items-center justify-between gap-2 px-2.5 py-2 rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 text-left"
            @click="selectIssue(iss.id)"
          >
            <div class="flex items-center gap-2 min-w-0">
              <IssueBadges kind="type" :value="iss.issueType" compact />
              <span class="font-mono font-bold text-blue-600 dark:text-blue-400 shrink-0">{{ iss.key }}</span>
              <span class="truncate text-slate-800 dark:text-slate-100">{{ iss.title }}</span>
            </div>
            <IssueBadges kind="status" :value="iss.status" compact />
          </button>
        </div>

        <div
          v-if="quickActions.length === 0 && matchingIssues.length === 0"
          class="py-10 text-center text-slate-400"
        >
          {{ prefs.t.command.noResults }}
        </div>
      </div>
      </div>
    </div>
  </Transition>
</template>
