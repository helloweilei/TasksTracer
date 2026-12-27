<script setup lang="ts">
import { computed } from 'vue';
import { User } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import type { Member } from '@/types/domain';

const props = withDefaults(
  defineProps<{
    member?: Member | null;
    size?: 'xs' | 'sm' | 'md';
    showName?: boolean;
  }>(),
  {
    member: null,
    size: 'sm',
    showName: false,
  },
);

const prefs = usePreferencesStore();

const initials = computed(() => {
  if (!props.member?.name) return '';
  const cleaned = props.member.name.replace(/\(.*?\)/g, '').trim();
  if (/[\u4e00-\u9fa5]/.test(cleaned)) {
    return cleaned[0];
  }
  const parts = cleaned.split(/\s+/);
  return parts
    .slice(0, 2)
    .map((p) => p[0]?.toUpperCase() || '')
    .join('');
});

const sizeCls = computed(() => {
  switch (props.size) {
    case 'xs':
      return 'w-5 h-5 text-[10px]';
    case 'md':
      return 'w-8 h-8 text-xs';
    default:
      return 'w-6 h-6 text-[11px]';
  }
});
</script>

<template>
  <span class="inline-flex items-center gap-1.5 min-w-0">
    <span
      v-if="member"
      :title="`${member.name} (${prefs.roleLabel(member.role)})`"
      :style="{ backgroundColor: member.avatarColor }"
      :class="[
        'inline-flex items-center justify-center rounded-full font-semibold text-white shrink-0 select-none',
        sizeCls,
      ]"
    >
      {{ initials }}
    </span>
    <span
      v-else
      :class="[
        'inline-flex items-center justify-center rounded-full border border-dashed border-slate-300 dark:border-slate-700 text-slate-400 dark:text-slate-500 shrink-0',
        sizeCls,
      ]"
    >
      <User class="w-3 h-3" aria-hidden="true" />
    </span>
    <span v-if="showName && member" class="truncate text-xs text-slate-700 dark:text-slate-200">
      {{ member.name }}
    </span>
  </span>
</template>
