<script setup lang="ts">
import { ref, watch } from 'vue';
import { Download, Upload, UserPlus, Trash2, Save, Database } from 'lucide-vue-next';
import { save, open } from '@tauri-apps/plugin-dialog';
import { writeTextFile, readTextFile } from '@tauri-apps/plugin-fs';
import { isTauriRuntime } from '@/services/api';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import MemberAvatar from '@/components/common/MemberAvatar.vue';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const projName = ref<string>('');
const projCategory = ref<string>('Software');
const projLead = ref<string>('');
const projDesc = ref<string>('');

const memberName = ref<string>('');
const memberEmail = ref<string>('');
const memberRole = ref<string>('Engineer');
const memberColor = ref<string>('#2563EB');

const fileInputRef = ref<HTMLInputElement | null>(null);
const confirmProjectDelete = ref<boolean>(false);

watch(
  () => ws.currentProject,
  (p) => {
    if (p) {
      projName.value = p.name;
      projCategory.value = p.category;
      projLead.value = p.leadId || '';
      projDesc.value = p.description;
      confirmProjectDelete.value = false;
    }
  },
  { immediate: true },
);

async function saveProjectConfig() {
  if (!ws.currentProject || !projName.value.trim()) return;
  await ws.updateProject({
    id: ws.currentProject.id,
    name: projName.value.trim(),
    category: projCategory.value,
    leadId: projLead.value || null,
    description: projDesc.value.trim(),
  });
}

async function handleAddMember() {
  if (!memberName.value.trim()) return;
  const created = await ws.createMember({
    name: memberName.value.trim(),
    email: memberEmail.value.trim() || `${memberName.value.trim().toLowerCase().replace(/\s+/g, '.')}@team.local`,
    role: memberRole.value.trim() || 'Engineer',
    avatarColor: memberColor.value,
  });
  if (created) {
    memberName.value = '';
    memberEmail.value = '';
  }
}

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
      const a = document.createElement('a');
      a.href = url;
      a.download = defaultName;
      a.click();
      URL.revokeObjectURL(url);
      ws.pushToast(`Exported ${defaultName}`);
    }
  } catch (err) {
    ws.pushToast(String(err), 'error');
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
  } catch (err) {
    ws.pushToast(String(err), 'error');
  }
}

async function onWebFileSelected(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  const content = await file.text();
  await ws.importBackup(content);
  (e.target as HTMLInputElement).value = '';
}
</script>

<template>
  <div class="h-full overflow-y-auto p-5">
    <div class="max-w-4xl mx-auto space-y-6 text-xs">
      <!-- Project Settings Card -->
      <form
        v-if="ws.currentProject"
        class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-5 space-y-4"
        @submit.prevent="saveProjectConfig"
      >
        <div class="flex items-center justify-between border-b border-slate-100 dark:border-slate-800 pb-3">
          <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">
            {{ prefs.t.settings.projectSettings }} ({{ ws.currentProject.key }})
          </h2>
          <button
            type="submit"
            class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white font-semibold"
          >
            <Save class="w-3.5 h-3.5" aria-hidden="true" />
            <span>{{ prefs.t.settings.saveProject }}</span>
          </button>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.settings.projectName }}
            </label>
            <input
              v-model="projName"
              type="text"
              required
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            />
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.settings.projectCategory }}
            </label>
            <select
              v-model="projCategory"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option value="Software">Software</option>
              <option value="Product">Product</option>
              <option value="Infrastructure">Infrastructure</option>
            </select>
          </div>
          <div>
            <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
              {{ prefs.t.settings.projectLead }}
            </label>
            <select
              v-model="projLead"
              class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
            >
              <option v-for="m in ws.members" :key="m.id" :value="m.id">{{ m.name }}</option>
            </select>
          </div>
        </div>

        <div>
          <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
            {{ prefs.t.settings.projectDesc }}
          </label>
          <textarea
            v-model="projDesc"
            rows="2"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
          />
        </div>
      </form>

      <!-- SQLite JSON Backup & Restore -->
      <section class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-5 space-y-3">
        <div class="flex items-center gap-2">
          <Database class="w-4 h-4 text-blue-500" aria-hidden="true" />
          <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.settings.backupTitle }}</h2>
        </div>
        <p class="text-slate-600 dark:text-slate-400 leading-relaxed">
          {{ prefs.t.settings.backupDesc }}
        </p>

        <div class="flex flex-wrap items-center gap-3 pt-1">
          <button
            type="button"
            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-slate-900 hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-700 text-white font-semibold transition-colors"
            @click="handleExportJson"
          >
            <Download class="w-4 h-4" aria-hidden="true" />
            <span>{{ prefs.t.settings.exportJson }}</span>
          </button>

          <button
            type="button"
            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-slate-300 dark:border-slate-700 hover:bg-slate-100 dark:hover:bg-slate-800 font-semibold transition-colors"
            @click="handleImportJson"
          >
            <Upload class="w-4 h-4" aria-hidden="true" />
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

      <!-- Team Members Management -->
      <section class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-5 space-y-4">
        <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.settings.teamMembers }}</h2>

        <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-2.5">
          <div
            v-for="m in ws.members"
            :key="m.id"
            class="flex items-center gap-2.5 p-2.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/50 dark:bg-[#11162A]"
          >
            <MemberAvatar :member="m" size="md" />
            <div class="min-w-0">
              <div class="font-semibold text-slate-900 dark:text-slate-100 truncate">{{ m.name }}</div>
              <div class="text-[11px] text-slate-500 truncate">{{ m.role }} · {{ m.email }}</div>
            </div>
          </div>
        </div>

        <form class="pt-3 border-t border-slate-100 dark:border-slate-800 grid grid-cols-1 sm:grid-cols-4 gap-2.5" @submit.prevent="handleAddMember">
          <input
            v-model="memberName"
            type="text"
            required
            :placeholder="prefs.t.settings.memberName"
            class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
          />
          <input
            v-model="memberEmail"
            type="email"
            :placeholder="prefs.t.settings.memberEmail"
            class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
          />
          <input
            v-model="memberRole"
            type="text"
            :placeholder="prefs.t.settings.memberRole"
            class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
          />
          <div class="flex items-center gap-2">
            <input
              v-model="memberColor"
              type="color"
              class="w-8 h-8 rounded border border-slate-200 dark:border-slate-700 bg-transparent p-0.5"
            />
            <button
              type="submit"
              class="flex-1 inline-flex items-center justify-center gap-1 px-3 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white font-semibold"
            >
              <UserPlus class="w-3.5 h-3.5" aria-hidden="true" />
              <span>{{ prefs.t.settings.addMember }}</span>
            </button>
          </div>
        </form>
      </section>

      <!-- Danger Zone -->
      <section
        v-if="ws.currentProject && ws.projects.length > 1"
        class="rounded-xl border border-rose-200 dark:border-rose-900/60 bg-rose-50/40 dark:bg-rose-950/20 p-5 flex flex-wrap items-center justify-between gap-3"
      >
        <div>
          <h3 class="text-sm font-bold text-rose-700 dark:text-rose-400">{{ prefs.t.settings.dangerZone }}</h3>
          <p class="text-rose-600/80 dark:text-rose-300/80 mt-0.5">{{ prefs.t.settings.deleteProjectHint }}</p>
        </div>

        <button
          v-if="!confirmProjectDelete"
          type="button"
          class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-rose-600 hover:bg-rose-700 text-white font-semibold"
          @click="confirmProjectDelete = true"
        >
          <Trash2 class="w-3.5 h-3.5" aria-hidden="true" />
          <span>{{ prefs.t.settings.deleteProject }}</span>
        </button>
        <button
          v-else
          type="button"
          class="px-3.5 py-1.5 rounded-lg bg-rose-700 text-white font-bold"
          @click="ws.deleteProject(ws.currentProject.id)"
        >
          Confirm Delete {{ ws.currentProject.key }}?
        </button>
      </section>
    </div>
  </div>
</template>
