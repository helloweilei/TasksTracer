<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';
import { CheckCircle2, AlertTriangle, Info, X } from 'lucide-vue-next';
import { useWorkspaceStore } from '@/stores/workspace';
import AppSidebar from '@/components/layout/AppSidebar.vue';
import AppTopbar from '@/components/layout/AppTopbar.vue';
import KanbanBoardView from '@/components/board/KanbanBoardView.vue';
import BacklogSprintView from '@/components/backlog/BacklogSprintView.vue';
import IssueTableView from '@/components/issues/IssueTableView.vue';
import EpicsRoadmapView from '@/components/epics/EpicsRoadmapView.vue';
import ProjectDocumentsView from '@/components/documents/ProjectDocumentsView.vue';
import ReportsDashboardView from '@/components/reports/ReportsDashboardView.vue';
import ProjectSettingsView from '@/components/settings/ProjectSettingsView.vue';
import IssueDetailDrawer from '@/components/modals/IssueDetailDrawer.vue';
import CreateIssueModal from '@/components/modals/CreateIssueModal.vue';
import CreateProjectModal from '@/components/modals/CreateProjectModal.vue';
import CommandPaletteModal from '@/components/modals/CommandPaletteModal.vue';
import SettingsModal from '@/components/modals/SettingsModal.vue';

const ws = useWorkspaceStore();

function onGlobalKeydown(e: KeyboardEvent) {
  if (ws.showSettingsModal && e.key !== 'Escape') return;

  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    ws.showCommandPalette = !ws.showCommandPalette;
    return;
  }
  if (e.key === 'Escape') {
    if (ws.showCommandPalette) ws.showCommandPalette = false;
    else if (ws.showCreateIssueModal) ws.showCreateIssueModal = false;
    else if (ws.showCreateProjectModal) ws.showCreateProjectModal = false;
    else if (ws.showSettingsModal) ws.showSettingsModal = false;
    else if (ws.selectedIssueId) ws.closeIssueDetail();
    return;
  }
  const target = e.target as HTMLElement | null;
  const tag = target?.tagName?.toLowerCase();
  const isTyping =
    tag === 'input' || tag === 'textarea' || tag === 'select' || Boolean(target?.isContentEditable);
  if (!isTyping && !e.ctrlKey && !e.metaKey && !e.altKey && e.key.toLowerCase() === 'c') {
    e.preventDefault();
    ws.openCreateIssueModal({
      status: 'todo',
      sprintId: ws.activeSprint?.id || null,
    });
  }
}

onMounted(() => {
  ws.initWorkspace();
  window.addEventListener('keydown', onGlobalKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
});
</script>

<template>
  <div
    class="flex h-screen w-screen overflow-hidden bg-[#F8FAFC] dark:bg-[#020617] text-slate-900 dark:text-slate-100"
    @contextmenu.prevent
  >
    <!-- Left Navigation Sidebar -->
    <AppSidebar />

    <!-- Right Main Workspace -->
    <div class="flex-1 flex flex-col min-w-0 overflow-hidden">
      <AppTopbar />

      <main class="flex-1 min-h-0 overflow-hidden">
        <KanbanBoardView v-if="ws.activeView === 'board'" />
        <BacklogSprintView v-else-if="ws.activeView === 'backlog'" />
        <IssueTableView v-else-if="ws.activeView === 'issues'" />
        <EpicsRoadmapView v-else-if="ws.activeView === 'epics'" />
        <ProjectDocumentsView v-else-if="ws.activeView === 'documents'" />
        <ReportsDashboardView v-else-if="ws.activeView === 'reports'" />
        <ProjectSettingsView v-else-if="ws.activeView === 'settings'" />
      </main>
    </div>

    <!-- Global Overlays: Drawer & Modals -->
    <IssueDetailDrawer />
    <CreateIssueModal />
    <CreateProjectModal />
    <CommandPaletteModal />
    <SettingsModal />

    <!-- Toast Stack -->
    <div class="fixed bottom-4 right-4 z-50 flex flex-col gap-2 max-w-sm pointer-events-none">
      <div
        v-for="toast in ws.toasts"
        :key="toast.id"
        class="pointer-events-auto flex items-center gap-2.5 px-3.5 py-2.5 rounded-lg border shadow-lg text-xs font-medium bg-white dark:bg-[#14192D] border-slate-200 dark:border-slate-700"
      >
        <CheckCircle2
          v-if="toast.type === 'success'"
          class="w-4 h-4 text-emerald-500 shrink-0"
          aria-hidden="true"
        />
        <AlertTriangle
          v-else-if="toast.type === 'error'"
          class="w-4 h-4 text-rose-500 shrink-0"
          aria-hidden="true"
        />
        <Info v-else class="w-4 h-4 text-blue-500 shrink-0" aria-hidden="true" />
        <span class="truncate flex-1">{{ toast.message }}</span>
        <button
          type="button"
          class="text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
          @click="ws.dismissToast(toast.id)"
        >
          <X class="w-3.5 h-3.5" aria-hidden="true" />
        </button>
      </div>
    </div>
  </div>
</template>
