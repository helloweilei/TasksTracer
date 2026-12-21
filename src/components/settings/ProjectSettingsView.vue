<script setup lang="ts">
import { ref, watch } from 'vue';
import { UserPlus, Trash2, Save } from 'lucide-vue-next';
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
