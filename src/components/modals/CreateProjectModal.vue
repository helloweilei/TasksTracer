<script setup lang="ts">
import { ref, watch } from 'vue';
import { X } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const name = ref<string>('');
const key = ref<string>('');
const category = ref<string>('Software');
const leadId = ref<string>('u-1');
const description = ref<string>('');

watch(name, (val) => {
  if (!key.value) {
    const words = val
      .trim()
      .replace(/[^a-zA-Z0-9\s]/g, '')
      .split(/\s+/)
      .filter(Boolean);
    if (words.length >= 2) {
      key.value = words
        .slice(0, 4)
        .map((w) => w[0].toUpperCase())
        .join('');
    } else if (words.length === 1 && words[0].length >= 2) {
      key.value = words[0].slice(0, 4).toUpperCase();
    }
  }
});

async function handleSubmit() {
  const cleanKey = key.value.trim().toUpperCase().replace(/[^A-Z0-9]/g, '');
  if (!name.value.trim() || cleanKey.length < 2) return;
  const created = await ws.createProject({
    key: cleanKey,
    name: name.value.trim(),
    category: category.value,
    leadId: leadId.value || null,
    description: description.value.trim(),
  });
  if (created) {
    name.value = '';
    key.value = '';
    description.value = '';
    ws.showCreateProjectModal = false;
  }
}
</script>

<template>
  <Transition name="dialog">
    <div
      v-if="ws.showCreateProjectModal"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/60 p-4"
    >
      <form
        role="dialog"
        aria-modal="true"
        class="dialog-surface w-full max-w-md rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-[#11162A] p-5 space-y-4 text-xs shadow-2xl"
        @submit.prevent="handleSubmit"
      >
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.app.createProject }}</h2>
          <button type="button" @click="ws.showCreateProjectModal = false">
            <X class="w-4 h-4 text-slate-400" aria-hidden="true" />
          </button>
        </div>

      <div>
        <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
          {{ prefs.t.settings.projectName }} *
        </label>
        <input
          v-model="name"
          type="text"
          required
          placeholder="Mobile Client App"
          class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
        />
      </div>

      <div class="grid grid-cols-2 gap-3">
        <div>
          <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
            {{ prefs.t.settings.projectKey }} (2-8) *
          </label>
          <input
            v-model="key"
            type="text"
            required
            maxlength="8"
            placeholder="MOB"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 uppercase font-mono font-bold"
          />
        </div>
        <div>
          <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
            {{ prefs.t.settings.projectCategory }}
          </label>
          <select
            v-model="category"
            class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
          >
            <option value="Software">Software</option>
            <option value="Product">Product</option>
            <option value="Infrastructure">Infrastructure</option>
          </select>
        </div>
      </div>

      <div>
        <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
          {{ prefs.t.settings.projectLead }}
        </label>
        <select
          v-model="leadId"
          class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
        >
          <option v-for="m in ws.members" :key="m.id" :value="m.id">{{ m.name }}</option>
        </select>
      </div>

      <div>
        <label class="block font-medium text-slate-600 dark:text-slate-300 mb-1">
          {{ prefs.t.settings.projectDesc }}
        </label>
        <textarea
          v-model="description"
          rows="2"
          class="w-full px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-900"
        />
      </div>

        <div class="flex justify-end gap-2 pt-2">
          <button
            type="button"
            class="px-3 py-1.5 rounded-lg border border-slate-200 dark:border-slate-700 font-medium"
            @click="ws.showCreateProjectModal = false"
          >
            {{ prefs.t.issue.cancel }}
          </button>
          <button
            type="submit"
            class="px-3.5 py-1.5 rounded-lg bg-blue-600 hover:bg-blue-700 text-white font-semibold"
          >
            {{ prefs.t.issue.create }}
          </button>
        </div>
      </form>
    </div>
  </Transition>
</template>
