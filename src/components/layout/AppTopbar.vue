<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { save } from '@tauri-apps/plugin-dialog';
import { writeTextFile } from '@tauri-apps/plugin-fs';
import { Search, Plus, Sun, Moon, Languages, RotateCcw, Filter, Columns3 } from 'lucide-vue-next';
import { isTauriRuntime } from '@/services/api';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import BoardColumnsModal from '@/components/board/BoardColumnsModal.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();
const currentMember = computed(() => ws.memberMap[prefs.currentUserId] || ws.members[0] || null);
const showBoardColumnsModal = ref(false);
let unlistenNativeMenu: (() => void) | undefined;

async function savePageAs() {
  const defaultName = `taskstracer-page-${new Date().toISOString().slice(0, 10)}.html`;

  try {
    const snapshot = document.documentElement.cloneNode(true) as HTMLHtmlElement;
    const stylesheets = snapshot.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]');
    for (const stylesheet of stylesheets) {
      const response = await fetch(stylesheet.href);
      if (!response.ok) throw new Error(`Unable to load stylesheet: ${stylesheet.href}`);
      const inlineStyle = document.createElement('style');
      inlineStyle.textContent = await response.text();
      stylesheet.replaceWith(inlineStyle);
    }
    snapshot.querySelectorAll('script, link[rel="modulepreload"]').forEach((element) => element.remove());
    const html = `<!doctype html>\n${snapshot.outerHTML}`;

    if (isTauriRuntime()) {
      const targetPath = await save({
        defaultPath: defaultName,
        filters: [{ name: 'HTML Document', extensions: ['html'] }],
      });
      if (!targetPath) return;
      await writeTextFile(targetPath, html);
      ws.pushToast(`Saved: ${targetPath}`);
      return;
    }

    const url = URL.createObjectURL(new Blob([html], { type: 'text/html' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = defaultName;
    link.click();
    URL.revokeObjectURL(url);
    ws.pushToast(`Saved ${defaultName}`);
  } catch (error) {
    ws.pushToast(String(error), 'error');
  }
}

const hasActiveFilter = computed(() => {
  const f = ws.filters;
  return Boolean(
    f.query.trim() || f.assigneeId || f.priority || f.issueType || f.status || f.onlyMine || f.component,
  );
});

const showFilterBar = computed(() => ['board', 'backlog', 'issues'].includes(ws.activeView));

onMounted(() => {
  if (!isTauriRuntime()) return;

  void listen<string>('app-menu-action', ({ payload }) => {
    if (payload === 'refresh') window.location.reload();
    else if (payload === 'save-as') void savePageAs();
    else if (payload === 'print') window.print();
    else if (payload === 'settings') ws.showSettingsModal = true;
  })
    .then((unlisten) => {
      unlistenNativeMenu = unlisten;
    })
    .catch((error: unknown) => {
      ws.pushToast(String(error), 'error');
    });
});

onUnmounted(() => {
  unlistenNativeMenu?.();
});
</script>

<template>
  <header class="shrink-0 border-b border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223]">
    <!-- Top Primary Row -->
    <div class="flex items-center justify-between gap-3 h-14 px-5">
      <!-- Project Breadcrumb -->
      <div class="flex min-w-0 items-center gap-2">
        <span
          v-if="ws.currentProject"
          class="shrink-0 rounded bg-blue-100 px-2 py-0.5 text-xs font-bold whitespace-nowrap text-blue-800 dark:bg-blue-950 dark:text-blue-300"
        >
          {{ ws.currentProject.key }}
        </span>
        <h1 class="min-w-0 truncate text-sm font-semibold text-slate-900 dark:text-slate-100">
          {{ ws.currentProject?.name || prefs.t.app.name }}
        </h1>
        <span class="shrink-0 text-slate-300 dark:text-slate-700" aria-hidden="true">/</span>
        <span class="shrink-0 whitespace-nowrap text-xs font-medium text-slate-600 dark:text-slate-400">
          {{ prefs.t.nav[ws.activeView] }}
        </span>
      </div>

      <!-- Command Search Trigger + Global Controls -->
      <div class="flex min-w-0 flex-1 items-center justify-end gap-2.5">
        <!-- Command Palette Trigger -->
        <button
          type="button"
          class="hidden min-w-[8rem] max-w-64 flex-1 items-center gap-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs text-slate-500 transition-colors hover:border-slate-300 dark:border-slate-700 dark:bg-slate-900/70 dark:text-slate-400 dark:hover:border-slate-600 sm:flex"
          @click="ws.showCommandPalette = true"
        >
          <Search class="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
          <span class="truncate flex-1 text-left">{{ prefs.t.app.searchPlaceholder }}</span>
          <kbd
            class="px-1.5 py-0.5 text-[10px] font-mono rounded bg-white dark:bg-slate-800 border border-slate-200 dark:border-slate-700 text-slate-500 dark:text-slate-400"
          >
            Ctrl+K
          </kbd>
        </button>

        <!-- Create Issue Primary CTA -->
        <button
          type="button"
          class="inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap rounded-lg bg-blue-600 px-3.5 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-blue-700"
          @click="
            ws.openCreateIssueModal({
              sprintId: ws.activeSprint?.id || null,
              status: 'todo',
            })
          "
        >
          <Plus class="w-4 h-4" aria-hidden="true" />
          <span>{{ prefs.t.app.createIssue }}</span>
        </button>

        <!-- Acting Member Switcher -->
        <div class="flex shrink-0 items-center gap-1.5 border-l border-slate-200 pl-1 dark:border-slate-800">
          <MemberAvatar :member="currentMember" size="sm" />
          <select
            v-model="prefs.currentUserId"
            :aria-label="prefs.t.app.currentUser"
            :title="prefs.t.app.currentUser"
            class="text-xs bg-transparent text-slate-700 dark:text-slate-200 font-medium focus:outline-none max-w-32 truncate"
          >
            <option
              v-for="m in ws.members"
              :key="m.id"
              :value="m.id"
              class="bg-white dark:bg-slate-900 text-slate-900 dark:text-slate-100"
            >
              {{ m.name }}
            </option>
          </select>
        </div>

        <!-- Locale Switch -->
        <button
          type="button"
          :aria-label="prefs.t.app.switchLang"
          :title="prefs.t.app.switchLang"
          class="inline-flex shrink-0 items-center gap-1 whitespace-nowrap rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          @click="prefs.toggleLocale"
        >
          <Languages class="w-3.5 h-3.5" aria-hidden="true" />
          <span>{{ prefs.t.app.switchLang }}</span>
        </button>

        <!-- Theme Switch -->
        <button
          type="button"
          :aria-label="prefs.theme === 'dark' ? prefs.t.app.lightMode : prefs.t.app.darkMode"
          :title="prefs.theme === 'dark' ? prefs.t.app.lightMode : prefs.t.app.darkMode"
          class="shrink-0 rounded-lg border border-slate-200 p-2 text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          @click="prefs.toggleTheme"
        >
          <Sun v-if="prefs.theme === 'dark'" class="w-4 h-4 text-amber-400" aria-hidden="true" />
          <Moon v-else class="w-4 h-4 text-slate-700" aria-hidden="true" />
        </button>
      </div>
    </div>

    <!-- Secondary Filter Toolbar (Board / Backlog / Issues) -->
    <div
      v-if="showFilterBar"
      class="flex flex-wrap items-center justify-between gap-2 px-5 py-2 border-t border-slate-100 dark:border-slate-800/80 bg-slate-50/70 dark:bg-[#0B0F1E]/70"
    >
      <div class="flex flex-wrap items-center gap-2">
        <div class="relative">
          <Filter
            class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none"
            aria-hidden="true"
          />
          <input
            v-model="ws.filters.query"
            type="text"
            :placeholder="prefs.t.app.searchPlaceholder"
            class="pl-8 pr-2.5 py-1 w-48 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-800 dark:text-slate-100 placeholder:text-slate-400"
          />
        </div>

        <!-- Only My Issues Toggle -->
        <button
          type="button"
          :aria-pressed="ws.filters.onlyMine"
          :class="[
            'px-2.5 py-1 rounded-md text-xs font-medium border transition-colors',
            ws.filters.onlyMine
              ? 'bg-blue-600 text-white border-blue-600'
              : 'bg-white dark:bg-slate-900 text-slate-700 dark:text-slate-300 border-slate-200 dark:border-slate-700 hover:bg-slate-100 dark:hover:bg-slate-800',
          ]"
          @click="ws.filters.onlyMine = !ws.filters.onlyMine"
        >
          {{ prefs.t.filters.onlyMine }}
        </button>

        <!-- Assignee Filter -->
        <select
          v-model="ws.filters.assigneeId"
          :aria-label="prefs.t.filters.allAssignees"
          class="px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-700 dark:text-slate-200"
        >
          <option value="">{{ prefs.t.filters.allAssignees }}</option>
          <option value="__unassigned__">{{ prefs.t.filters.unassigned }}</option>
          <option v-for="m in ws.members" :key="m.id" :value="m.id">{{ m.name }}</option>
        </select>

        <!-- Priority Filter -->
        <select
          v-model="ws.filters.priority"
          :aria-label="prefs.t.filters.allPriorities"
          class="px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-700 dark:text-slate-200"
        >
          <option value="">{{ prefs.t.filters.allPriorities }}</option>
          <option value="highest">{{ prefs.t.priority.highest }}</option>
          <option value="high">{{ prefs.t.priority.high }}</option>
          <option value="medium">{{ prefs.t.priority.medium }}</option>
          <option value="low">{{ prefs.t.priority.low }}</option>
          <option value="lowest">{{ prefs.t.priority.lowest }}</option>
        </select>

        <!-- Type Filter -->
        <select
          v-model="ws.filters.issueType"
          :aria-label="prefs.t.filters.allTypes"
          class="px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-700 dark:text-slate-200"
        >
          <option value="">{{ prefs.t.filters.allTypes }}</option>
          <option value="story">{{ prefs.t.type.story }}</option>
          <option value="task">{{ prefs.t.type.task }}</option>
          <option value="bug">{{ prefs.t.type.bug }}</option>
          <option v-if="ws.activeView === 'issues'" value="epic">{{ prefs.t.type.epic }}</option>
          <option v-if="ws.activeView === 'issues'" value="subtask">{{ prefs.t.type.subtask }}</option>
        </select>

        <!-- Clear Filters -->
        <button
          v-if="hasActiveFilter"
          type="button"
          class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs font-medium text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/50 transition-colors"
          @click="ws.resetFilters"
        >
          <RotateCcw class="w-3.5 h-3.5" aria-hidden="true" />
          <span>{{ prefs.t.filters.clearFilters }}</span>
        </button>
      </div>

      <!-- Board-specific Sprint Scope & Swimlane Selector -->
      <div v-if="ws.activeView === 'board'" class="flex items-center gap-2">
        <select
          v-model="ws.filters.sprintScope"
          class="px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs font-medium text-slate-700 dark:text-slate-200"
        >
          <option value="active">{{ prefs.t.filters.activeSprintOnly }}</option>
          <option value="all">{{ prefs.t.filters.allProjectIssues }}</option>
          <option value="backlog">{{ prefs.t.filters.backlogOnly }}</option>
          <option v-for="sp in ws.projectSprints" :key="sp.id" :value="sp.id">
            {{ sp.name }}
          </option>
        </select>

        <select
          v-model="ws.boardSwimlane"
          class="px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-700 dark:text-slate-200"
        >
          <option value="none">{{ prefs.t.filters.swimlaneNone }}</option>
          <option value="assignee">{{ prefs.t.filters.swimlaneAssignee }}</option>
          <option value="priority">{{ prefs.t.filters.swimlanePriority }}</option>
        </select>

        <button
          type="button"
          :aria-label="prefs.t.board.manageColumns"
          :title="prefs.t.board.manageColumns"
          class="inline-flex items-center gap-1.5 rounded-md border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
          @click="showBoardColumnsModal = true"
        >
          <Columns3 class="h-3.5 w-3.5" aria-hidden="true" />
          <span>{{ prefs.t.board.manageColumns }}</span>
        </button>
      </div>
    </div>

    <BoardColumnsModal v-if="showBoardColumnsModal" @close="showBoardColumnsModal = false" />
  </header>
</template>
