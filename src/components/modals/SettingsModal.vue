<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import {
  Database,
  Download,
  FolderOpen,
  Pencil,
  Search,
  Trash2,
  Upload,
  UserRound,
  X,
} from 'lucide-vue-next';
import { open, save } from '@tauri-apps/plugin-dialog';
import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs';
import { api, isTauriRuntime } from '@/services/api';
import { DEFAULT_MEMBER_ROLE, PRESET_MEMBER_ROLES } from '@/constants/presets';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { Member } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const activeTab = ref<'data' | 'members'>('data');
const fileInputRef = ref<HTMLInputElement | null>(null);
const isDesktopRuntime = isTauriRuntime();
const currentDatabasePath = ref('');
const isLoadingDatabasePath = ref(false);
const databasePathLoadFailed = ref(false);
const pendingStorageDirectory = ref<string | null>(null);
const isMigratingStorage = ref(false);
const tabs = computed(() => [
  { id: 'data' as const, label: prefs.t.settings.dataTab, icon: Database },
  { id: 'members' as const, label: prefs.t.settings.membersTab, icon: UserRound },
]);
const memberSearch = ref('');
const memberName = ref('');
const memberEmail = ref('');
const memberRole = ref<string>(DEFAULT_MEMBER_ROLE);
const memberColor = ref('#2563EB');
const editingMemberId = ref<string | null>(null);
const pendingDeleteMemberId = ref<string | null>(null);
const roleOptions = computed<string[]>(() => {
  const options: string[] = [...PRESET_MEMBER_ROLES];
  const current = memberRole.value.trim();
  if (current && !options.includes(current)) {
    options.push(current);
  }
  return options;
});
const filteredMembers = computed(() => {
  const query = memberSearch.value.trim().toLocaleLowerCase();
  if (!query) return ws.members;
  return ws.members.filter((member) =>
    [member.name, member.email, member.role, prefs.roleLabel(member.role)].some((value) =>
      value.toLocaleLowerCase().includes(query),
    ),
  );
});

watch(
  () => ws.showSettingsModal,
  async (isOpen) => {
    if (!isOpen || !isDesktopRuntime) return;
    isLoadingDatabasePath.value = true;
    databasePathLoadFailed.value = false;
    try {
      currentDatabasePath.value = await api.getDatabaseLocation();
    } catch (error) {
      databasePathLoadFailed.value = true;
      ws.pushToast(String(error), 'error');
    } finally {
      isLoadingDatabasePath.value = false;
    }
  },
);

async function chooseStorageDirectory() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: prefs.t.settings.chooseStorageDirectory,
    });
    if (typeof selected === 'string' && selected) {
      pendingStorageDirectory.value = selected;
    }
  } catch (error) {
    ws.pushToast(String(error), 'error');
  }
}

async function confirmStorageMigration() {
  const directory = pendingStorageDirectory.value;
  if (!directory || isMigratingStorage.value) return;

  isMigratingStorage.value = true;
  try {
    const newPath = await api.migrateDatabaseStorage(directory);
    pendingStorageDirectory.value = null;
    if (newPath === currentDatabasePath.value) {
      ws.pushToast(prefs.t.settings.storageSameLocation);
    } else {
      currentDatabasePath.value = newPath;
      ws.pushToast(prefs.t.settings.storageMigrationSuccess);
    }
  } catch (error) {
    ws.pushToast(String(error), 'error');
  } finally {
    isMigratingStorage.value = false;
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

function resetMemberForm() {
  memberName.value = '';
  memberEmail.value = '';
  memberRole.value = DEFAULT_MEMBER_ROLE;
  memberColor.value = '#2563EB';
  editingMemberId.value = null;
}

function startEditingMember(member: Member) {
  memberName.value = member.name;
  memberEmail.value = member.email;
  memberRole.value = member.role;
  memberColor.value = member.avatarColor;
  editingMemberId.value = member.id;
  pendingDeleteMemberId.value = null;
}

async function handleMemberSubmit() {
  const input = {
    name: memberName.value.trim(),
    email: memberEmail.value.trim(),
    role: memberRole.value.trim(),
    avatarColor: memberColor.value,
  };
  if (!input.name || !input.role) return;

  const saved = editingMemberId.value
    ? await ws.updateMember({ id: editingMemberId.value, ...input })
    : await ws.createMember(input);
  if (saved) resetMemberForm();
}

async function confirmMemberDelete(memberId: string) {
  const deleted = await ws.deleteMember(memberId);
  if (deleted) {
    pendingDeleteMemberId.value = null;
    if (editingMemberId.value === memberId) resetMemberForm();
  }
}

async function deletePendingMember() {
  if (pendingDeleteMemberId.value) await confirmMemberDelete(pendingDeleteMemberId.value);
}
</script>

<template>
  <Transition name="dialog">
    <div
      v-if="ws.showSettingsModal"
      class="fixed inset-0 z-60 flex items-center justify-center bg-slate-950/60 p-4"
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-modal-title"
        class="dialog-surface flex h-[min(620px,calc(100vh-2rem))] w-full max-w-4xl flex-col overflow-hidden rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] shadow-2xl"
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
            v-if="activeTab === 'data'"
            id="settings-panel-data"
            role="tabpanel"
            aria-labelledby="settings-tab-data"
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

            <section class="space-y-3 border-t border-slate-200 pt-4 dark:border-slate-800">
              <div class="flex items-center gap-2">
                <Database class="h-4 w-4 text-blue-500" aria-hidden="true" />
                <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">
                  {{ prefs.t.settings.dataStorageTitle }}
                </h3>
              </div>
              <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                {{ prefs.t.settings.dataStorageDesc }}
              </p>

              <template v-if="isDesktopRuntime">
                <div class="space-y-1">
                  <span class="text-xs font-medium text-slate-600 dark:text-slate-300">
                    {{ prefs.t.settings.currentStoragePath }}
                  </span>
                  <code
                    class="block break-all rounded-md bg-slate-100 px-3 py-2 text-xs text-slate-700 dark:bg-slate-900 dark:text-slate-300"
                  >
                    {{
                      isLoadingDatabasePath
                        ? prefs.t.settings.loadingStoragePath
                        : databasePathLoadFailed || !currentDatabasePath
                          ? prefs.t.settings.storagePathLoadError
                          : currentDatabasePath
                    }}
                  </code>
                </div>

                <div
                  v-if="pendingStorageDirectory"
                  class="space-y-3 rounded-lg border border-amber-300 bg-amber-50 p-3 dark:border-amber-900/70 dark:bg-amber-950/30"
                  role="group"
                  :aria-label="prefs.t.settings.confirmStorageMigrationTitle"
                >
                  <div>
                    <h4 class="text-xs font-bold text-amber-900 dark:text-amber-200">
                      {{ prefs.t.settings.confirmStorageMigrationTitle }}
                    </h4>
                    <p class="mt-1 text-xs leading-relaxed text-amber-800 dark:text-amber-300">
                      {{ prefs.t.settings.confirmStorageMigrationDesc }}
                    </p>
                  </div>
                  <code class="block break-all rounded-md bg-white/70 px-3 py-2 text-xs text-slate-700 dark:bg-slate-900/70 dark:text-slate-300">
                    {{ pendingStorageDirectory }}
                  </code>
                  <div class="flex justify-end gap-2">
                    <button
                      type="button"
                      :disabled="isMigratingStorage"
                      class="rounded-md border border-slate-300 px-3 py-1.5 text-xs font-medium disabled:opacity-50 dark:border-slate-700"
                      @click="pendingStorageDirectory = null"
                    >
                      {{ prefs.t.settings.cancelStorageMigration }}
                    </button>
                    <button
                      type="button"
                      :disabled="isMigratingStorage"
                      class="inline-flex items-center gap-1.5 rounded-md bg-blue-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-700 disabled:cursor-wait disabled:opacity-60"
                      @click="confirmStorageMigration"
                    >
                      {{
                        isMigratingStorage
                          ? prefs.t.settings.storageMigrationInProgress
                          : prefs.t.settings.confirmStorageMigration
                      }}
                    </button>
                  </div>
                </div>

                <button
                  type="button"
                  :disabled="isLoadingDatabasePath || isMigratingStorage"
                  class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 px-3.5 py-2 text-xs font-semibold transition-colors hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-50 dark:border-slate-700 dark:hover:bg-slate-800"
                  @click="chooseStorageDirectory"
                >
                  <FolderOpen class="h-4 w-4" aria-hidden="true" />
                  <span>{{ prefs.t.settings.chooseStorageDirectory }}</span>
                </button>
              </template>
              <p
                v-else
                class="rounded-lg border border-dashed border-slate-300 p-3 text-xs leading-relaxed text-slate-500 dark:border-slate-700 dark:text-slate-400"
              >
                {{ prefs.t.settings.browserStorageLocation }}
              </p>
            </section>
          </section>

          <section
            v-else-if="activeTab === 'members'"
            id="settings-panel-members"
            role="tabpanel"
            aria-labelledby="settings-tab-members"
            class="space-y-4"
          >
            <div class="flex items-center gap-2">
              <UserRound class="h-4 w-4 text-blue-500" aria-hidden="true" />
              <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100">
                {{ prefs.t.settings.teamMembers }}
              </h3>
            </div>

            <form
              class="grid grid-cols-1 gap-2 rounded-lg border border-slate-200 dark:border-slate-800 p-3 sm:grid-cols-2"
              @submit.prevent="handleMemberSubmit"
            >
              <input
                v-model="memberName"
                type="text"
                required
                :placeholder="prefs.t.settings.memberName"
                class="rounded-md border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                v-model="memberEmail"
                type="email"
                :placeholder="prefs.t.settings.memberEmail"
                class="rounded-md border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                v-model="memberRole"
                required
                :aria-label="prefs.t.settings.memberRole"
                class="rounded-md border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                <option v-for="role in roleOptions" :key="role" :value="role">
                  {{ prefs.roleLabel(role) }}
                </option>
              </select>
              <div class="flex items-center gap-2">
                <input
                  v-model="memberColor"
                  type="color"
                  :aria-label="prefs.t.settings.memberColor"
                  class="h-8 w-10 rounded border border-slate-200 bg-transparent p-0.5 dark:border-slate-700"
                />
                <button
                  type="submit"
                  class="flex-1 rounded-md bg-blue-600 px-3 py-2 text-xs font-semibold text-white hover:bg-blue-700"
                >
                  {{ editingMemberId ? prefs.t.settings.updateMember : prefs.t.settings.addMember }}
                </button>
                <button
                  v-if="editingMemberId"
                  type="button"
                  class="rounded-md border border-slate-200 px-3 py-2 text-xs dark:border-slate-700"
                  @click="resetMemberForm"
                >
                  {{ prefs.t.settings.cancelMemberEdit }}
                </button>
              </div>
            </form>

            <div class="relative">
              <Search
                class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400"
                aria-hidden="true"
              />
              <input
                v-model="memberSearch"
                type="search"
                :placeholder="prefs.t.settings.searchMembers"
                class="w-full rounded-md border border-slate-200 bg-white py-2 pl-9 pr-3 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
            </div>

            <div
              v-if="pendingDeleteMemberId"
              class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-rose-200 bg-rose-50 p-3 text-xs text-rose-800 dark:border-rose-900/60 dark:bg-rose-950/30 dark:text-rose-200"
              role="alert"
            >
              <span>{{ prefs.t.settings.confirmDeleteMember }}</span>
              <div class="flex gap-2">
                <button
                  type="button"
                  class="rounded-md bg-rose-600 px-3 py-1.5 font-semibold text-white hover:bg-rose-700"
                  @click="deletePendingMember"
                >
                  {{ prefs.t.settings.deleteMember }}
                </button>
                <button
                  type="button"
                  class="rounded-md border border-rose-300 px-3 py-1.5 dark:border-rose-800"
                  @click="pendingDeleteMemberId = null"
                >
                  {{ prefs.t.issue.cancel }}
                </button>
              </div>
            </div>

            <div v-if="filteredMembers.length" class="space-y-2">
              <article
                v-for="member in filteredMembers"
                :key="member.id"
                class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-slate-200 dark:border-slate-800 p-3"
              >
                <div class="flex min-w-0 items-center gap-3">
                  <MemberAvatar :member="member" size="md" />
                  <div class="min-w-0">
                    <div class="truncate text-xs font-semibold text-slate-900 dark:text-slate-100">
                      {{ member.name }}
                    </div>
                    <div class="truncate text-[11px] text-slate-500">
                      {{ prefs.roleLabel(member.role) }} · {{ member.email }}
                    </div>
                  </div>
                </div>
                <div class="flex shrink-0 gap-1">
                  <button
                    type="button"
                    :aria-label="`${prefs.t.settings.editMember}: ${member.name}`"
                    class="rounded-md p-2 text-slate-500 hover:bg-slate-100 hover:text-blue-600 dark:hover:bg-slate-800"
                    @click="startEditingMember(member)"
                  >
                    <Pencil class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    :aria-label="`${prefs.t.settings.deleteMember}: ${member.name}`"
                    :title="ws.members.length <= 1 ? prefs.t.settings.atLeastOneMember : undefined"
                    :disabled="ws.members.length <= 1"
                    class="rounded-md p-2 text-slate-500 hover:bg-rose-50 hover:text-rose-600 disabled:cursor-not-allowed disabled:opacity-40 dark:hover:bg-rose-950/40"
                    @click="pendingDeleteMemberId = member.id"
                  >
                    <Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                </div>
              </article>
            </div>
            <p v-else class="rounded-lg border border-dashed border-slate-300 p-6 text-center text-xs text-slate-500 dark:border-slate-700">
              {{ prefs.t.settings.noMembersFound }}
            </p>
          </section>
        </main>
      </div>
      </section>
    </div>
  </Transition>
</template>
