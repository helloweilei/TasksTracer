<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Search, UserMinus, Save, Trash2 } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import MemberAvatar from '@/components/common/MemberAvatar.vue';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const projName = ref<string>('');
const projCategory = ref<string>('Software');
const projLead = ref<string>('');
const projDesc = ref<string>('');

const confirmProjectDelete = ref<boolean>(false);
const projectMemberSearch = ref('');
const projectMembers = computed(() => {
  const memberIds = new Set(ws.currentProject?.memberIds || []);
  return ws.members.filter((member) => memberIds.has(member.id));
});
const matchingMembers = computed(() => {
  const query = projectMemberSearch.value.trim().toLocaleLowerCase();
  return ws.members.filter((member) => {
    const alreadyAdded = ws.currentProject?.memberIds.includes(member.id);
    const matchesQuery =
      !query ||
      [member.name, member.email, member.role, prefs.roleLabel(member.role)].some((value) =>
        value.toLocaleLowerCase().includes(query),
      );
    return !alreadyAdded && matchesQuery;
  });
});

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

async function addProjectMember(memberId: string) {
  const projectId = ws.currentProject?.id;
  if (!projectId) return;
  if (await ws.addProjectMember(projectId, memberId)) projectMemberSearch.value = '';
}

async function removeProjectMember(memberId: string) {
  const projectId = ws.currentProject?.id;
  if (!projectId) return;
  await ws.removeProjectMember(projectId, memberId);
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
              <option value="">{{ prefs.t.issue.none }}</option>
              <option v-for="m in projectMembers" :key="m.id" :value="m.id">{{ m.name }}</option>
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

      <!-- Team Members Management -->
      <section class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-5 space-y-4">
        <div class="flex items-center justify-between gap-3">
          <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.settings.teamMembers }}</h2>
          <span class="text-[11px] text-slate-500">{{ projectMembers.length }}</span>
        </div>

        <div class="relative">
          <Search
            class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400"
            aria-hidden="true"
          />
          <input
            v-model="projectMemberSearch"
            type="search"
            :placeholder="prefs.t.settings.searchProjectMember"
            class="w-full rounded-lg border border-slate-200 bg-slate-50 py-2 pl-8 pr-3 text-xs dark:border-slate-700 dark:bg-slate-900"
          />
          <div
            v-if="projectMemberSearch.trim()"
            class="absolute left-0 right-0 top-full z-10 mt-1 max-h-56 overflow-y-auto rounded-lg border border-slate-200 bg-white p-1 shadow-xl dark:border-slate-700 dark:bg-[#14192D]"
          >
            <button
              v-for="member in matchingMembers"
              :key="member.id"
              type="button"
              class="flex w-full items-center gap-2 rounded-md px-2 py-2 text-left hover:bg-slate-100 dark:hover:bg-slate-800"
              @click="addProjectMember(member.id)"
            >
              <MemberAvatar :member="member" size="sm" />
              <span class="min-w-0 flex-1">
                <span class="block truncate font-medium text-slate-800 dark:text-slate-100">
                  {{ member.name }}
                </span>
                <span class="block truncate text-[10px] text-slate-500">{{ member.email }} · {{ prefs.roleLabel(member.role) }}</span>
              </span>
            </button>
            <p
              v-if="matchingMembers.length === 0"
              class="px-3 py-2 text-[11px] text-slate-500"
            >
              {{ prefs.t.settings.noAvailableProjectMembers }}
            </p>
          </div>
        </div>

        <p
          v-if="projectMembers.length === 0"
          class="rounded-lg border border-dashed border-slate-300 p-5 text-center text-xs text-slate-500 dark:border-slate-700"
        >
          {{ prefs.t.settings.noProjectMembers }}
        </p>
        <div v-else class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 md:grid-cols-3">
          <div
            v-for="member in projectMembers"
            :key="member.id"
            class="flex items-center gap-2.5 p-2.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50/50 dark:bg-[#11162A]"
          >
            <MemberAvatar :member="member" size="md" />
            <div class="min-w-0 flex-1">
              <div class="font-semibold text-slate-900 dark:text-slate-100 truncate">{{ member.name }}</div>
              <div class="text-[11px] text-slate-500 truncate">{{ prefs.roleLabel(member.role) }} · {{ member.email }}</div>
            </div>
            <button
              type="button"
              :aria-label="`${prefs.t.settings.removeProjectMember}: ${member.name}`"
              :title="prefs.t.settings.removeProjectMember"
              class="shrink-0 rounded-md p-1.5 text-slate-400 hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-950/40"
              @click="removeProjectMember(member.id)"
            >
              <UserMinus class="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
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
