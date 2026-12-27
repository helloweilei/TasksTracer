<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import {
  BarChart3,
  BookOpen,
  FilePlus2,
  FileText,
  Kanban,
  Languages,
  ListTodo,
  Pin,
  Plus,
  Search,
  SunMoon,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import { buildSearchSnippet, getDocumentSummaryMeta } from '@/utils/documentMarkdown';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const query = ref<string>('');
const inputRef = ref<HTMLInputElement | null>(null);

const projectMap = computed(() => {
  const map: Record<string, string> = {};
  for (const p of ws.projects) map[p.id] = p.key;
  return map;
});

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
  if (!q) return list.slice(0, 6);
  return list
    .filter(
      (i) =>
        i.key.toLowerCase().includes(q) ||
        i.title.toLowerCase().includes(q) ||
        i.component.toLowerCase().includes(q) ||
        i.labels.some((l) => l.toLowerCase().includes(q)),
    )
    .slice(0, 10);
});

const matchingDocuments = computed(() => {
  const q = query.value.trim().toLocaleLowerCase();
  const list = ws.documents;
  if (!q) {
    return list.slice(0, 4).map((doc) => ({
      doc,
      snippet: getDocumentSummaryMeta(doc).preview.slice(0, 60),
    }));
  }
  const results: Array<{ doc: (typeof list)[number]; snippet: string }> = [];
  for (const doc of list) {
    const meta = getDocumentSummaryMeta(doc);
    const projKey = (projectMap.value[doc.projectId] || '').toLocaleLowerCase();
    if (meta.searchText.includes(q) || projKey.includes(q)) {
      const titleHit = doc.title.toLocaleLowerCase().includes(q);
      const snippet = titleHit
        ? meta.preview.slice(0, 64)
        : buildSearchSnippet(doc.content, q, 26) || meta.preview.slice(0, 64);
      results.push({ doc, snippet });
      if (results.length >= 8) break;
    }
  }
  return results;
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
      id: 'new-document',
      label: prefs.t.documents.newDocument,
      icon: FilePlus2,
      run: () => ws.startLinkedProjectDocument(),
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
      id: 'go-documents',
      label: prefs.t.nav.documents,
      icon: BookOpen,
      run: () => {
        ws.activeView = 'documents';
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

function selectDocument(id: string) {
  ws.openProjectDocument(id);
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
        <div class="max-h-[26rem] overflow-y-auto p-2 space-y-3 text-xs">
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

          <div v-if="matchingDocuments.length > 0">
            <div class="px-2.5 py-1 text-[10px] font-bold uppercase tracking-wider text-slate-400">
              {{ prefs.t.command.matchingDocuments }}
            </div>
            <button
              v-for="item in matchingDocuments"
              :key="item.doc.id"
              type="button"
              class="w-full flex items-start justify-between gap-2 px-2.5 py-2 rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 text-left"
              @click="selectDocument(item.doc.id)"
            >
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-1.5">
                  <FileText class="w-3.5 h-3.5 text-blue-500 shrink-0" aria-hidden="true" />
                  <span
                    v-if="projectMap[item.doc.projectId]"
                    class="font-mono text-[10px] font-bold text-slate-500 dark:text-slate-400 shrink-0"
                  >
                    {{ projectMap[item.doc.projectId] }}
                  </span>
                  <span class="truncate font-semibold text-slate-800 dark:text-slate-100">
                    {{ item.doc.title }}
                  </span>
                  <Pin
                    v-if="item.doc.isPinned"
                    class="w-3 h-3 text-amber-500 shrink-0"
                    aria-hidden="true"
                  />
                </div>
                <p v-if="item.snippet" class="mt-0.5 pl-5 truncate text-[11px] text-slate-500 dark:text-slate-400">
                  {{ item.snippet }}
                </p>
              </div>
              <span class="shrink-0 rounded-full bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-[10px] font-medium text-slate-600 dark:text-slate-300">
                {{ prefs.t.documents.categories[item.doc.category] }}
              </span>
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
            v-if="quickActions.length === 0 && matchingIssues.length === 0 && matchingDocuments.length === 0"
            class="py-10 text-center text-slate-400"
          >
            {{ prefs.t.command.noResults }}
          </div>
        </div>
      </div>
    </div>
  </Transition>
</template>
