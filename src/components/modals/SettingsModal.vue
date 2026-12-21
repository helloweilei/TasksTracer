<script setup lang="ts">
import { computed, ref } from 'vue';
import { Database, Download, Upload, X } from 'lucide-vue-next';
import { open, save } from '@tauri-apps/plugin-dialog';
import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs';
import { isTauriRuntime } from '@/services/api';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const activeTab = ref('backup');
const fileInputRef = ref<HTMLInputElement | null>(null);
const tabs = computed(() => [
  { id: 'backup', label: prefs.t.settings.backupTab, icon: Database },
]);

async function handleExportJson() {
  try {
    const json = await ws.exportBackup();
    const defaultName = `taskstracer-backup-${new Date().toISOString().slice(0, 10)}.json`;
    if (isTauriRuntime()) {
      const targetPath = await save({
        defaultPath: defaultName,
        filters: [{ name: 'JSON Snapshot', extensions: ['json'] }],
      });
      if (targetPath) {
        await writeTextFile(targetPath, json);
        ws.pushToast(`Exported: ${targetPath}`);
      }
    } else {
      const blob = new Blob([json], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = defaultName;
      link.click();
      URL.revokeObjectURL(url);
      ws.pushToast(`Exported ${defaultName}`);
    }
  } catch (error) {
    ws.pushToast(String(error), 'error');
  }
}

async function handleImportJson() {
  try {
    if (isTauriRuntime()) {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'JSON Snapshot', extensions: ['json'] }],
      });
      if (typeof selected === 'string' && selected) {
        const content = await readTextFile(selected);
        await ws.importBackup(content);
      }
    } else {
      fileInputRef.value?.click();
    }
  } catch (error) {
    ws.pushToast(String(error), 'error');
  }
}

async function onWebFileSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  try {
    await ws.importBackup(await file.text());
  } catch (error) {
    ws.pushToast(String(error), 'error');
  } finally {
    input.value = '';
  }
}
</script>

<template>
  <div
    v-if="ws.showSettingsModal"
    class="fixed inset-0 z-60 flex items-center justify-center bg-slate-950/60 p-4"
    @click.self="ws.showSettingsModal = false"
  >
    <section
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-modal-title"
      class="flex h-[min(620px,calc(100vh-2rem))] w-full max-w-4xl flex-col overflow-hidden rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] shadow-2xl"
    >
      <header class="flex shrink-0 items-center justify-between border-b border-slate-200 dark:border-slate-800 px-5 py-3.5">
        <h2 id="settings-modal-title" class="text-sm font-bold text-slate-900 dark:text-slate-100">
          {{ prefs.t.settings.settingsTitle }}
        </h2>
        <button
          type="button"
          :aria-label="prefs.t.settings.closeSettings"
          class="rounded-md p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700 dark:hover:bg-slate-800 dark:hover:text-slate-200"
          @click="ws.showSettingsModal = false"
        >
          <X class="h-4 w-4" aria-hidden="true" />
        </button>
      </header>

      <div class="flex min-h-0 flex-1">
        <aside class="w-52 shrink-0 border-r border-slate-200 dark:border-slate-800 p-3">
          <nav role="tablist" aria-orientation="vertical" class="space-y-1">
            <button
              v-for="tab in tabs"
              :id="`settings-tab-${tab.id}`"
              :key="tab.id"
              type="button"
              role="tab"
              :aria-selected="activeTab === tab.id"
              :aria-controls="`settings-panel-${tab.id}`"
              :class="[
                'flex w-full items-center gap-2 rounded-lg px-3 py-2 text-left text-xs font-medium transition-colors',
                activeTab === tab.id
                  ? 'bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300'
                  : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800',
              ]"
              @click="activeTab = tab.id"
            >
              <component :is="tab.icon" class="h-4 w-4 shrink-0" aria-hidden="true" />
              <span>{{ tab.label }}</span>
            </button>
          </nav>
        </aside>

        <main class="min-w-0 flex-1 overflow-y-auto p-5">
          <section
            v-if="activeTab === 'backup'"
            id="settings-panel-backup"
            role="tabpanel"
            aria-labelledby="settings-tab-backup"
            class="space-y-4"
          >
            <div class="flex items-center gap-2">
              <Database class="h-4 w-4 text-blue-500" aria-hidden="true" />
              <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">
                {{ prefs.t.settings.backupTitle }}
              </h3>
            </div>
            <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-400">
              {{ prefs.t.settings.backupDesc }}
            </p>

            <div class="flex flex-wrap items-center gap-3 pt-1">
              <button
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white transition-colors hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-700"
                @click="handleExportJson"
              >
                <Download class="h-4 w-4" aria-hidden="true" />
                <span>{{ prefs.t.settings.exportJson }}</span>
              </button>
              <button
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3.5 py-2 text-xs font-semibold transition-colors hover:bg-slate-100 dark:border-slate-700 dark:hover:bg-slate-800"
                @click="handleImportJson"
              >
                <Upload class="h-4 w-4" aria-hidden="true" />
                <span>{{ prefs.t.settings.importJson }}</span>
              </button>
              <input
                ref="fileInputRef"
                type="file"
                accept="application/json,.json"
                class="hidden"
                @change="onWebFileSelected"
              />
            </div>
          </section>
        </main>
      </div>
    </section>
  </div>
</template>
