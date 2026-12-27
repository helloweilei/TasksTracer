<script setup lang="ts">
import { computed, watch } from 'vue';
import { ChevronLeft, ChevronRight, MoreHorizontal } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';

type PageToken = { key: string; page: number | null };

const props = withDefaults(
  defineProps<{
    total: number;
    page: number;
    pageSize: number;
    pageSizeOptions?: number[];
    showSizeChanger?: boolean;
  }>(),
  {
    pageSizeOptions: () => [10, 20, 50, 100],
    showSizeChanger: true,
  },
);

const emit = defineEmits<{
  'update:page': [value: number];
  'update:pageSize': [value: number];
}>();

const prefs = usePreferencesStore();

const totalPages = computed(() => Math.max(1, Math.ceil(props.total / Math.max(1, props.pageSize))));
const currentPage = computed(() => Math.min(Math.max(1, props.page), totalPages.value));

const rangeStart = computed(() =>
  props.total === 0 ? 0 : (currentPage.value - 1) * props.pageSize + 1,
);
const rangeEnd = computed(() => Math.min(props.total, currentPage.value * props.pageSize));

const summaryText = computed(() => {
  if (props.total === 0) return prefs.t.pagination.emptySummary;
  return prefs.t.pagination.rangeSummary
    .replace('{start}', String(rangeStart.value))
    .replace('{end}', String(rangeEnd.value))
    .replace('{total}', String(props.total));
});

const pageTokens = computed<PageToken[]>(() => {
  const last = totalPages.value;
  const cur = currentPage.value;
  if (last <= 7) {
    return Array.from({ length: last }, (_, idx) => {
      const p = idx + 1;
      return { key: String(p), page: p };
    });
  }

  const pages = new Set<number>([1, last, cur - 1, cur, cur + 1]);
  const sorted = Array.from(pages)
    .filter((p) => p >= 1 && p <= last)
    .sort((a, b) => a - b);

  const tokens: PageToken[] = [];
  let prev = 0;
  for (const p of sorted) {
    if (prev && p - prev > 1) {
      tokens.push({ key: `ellipsis-${prev}`, page: null });
    }
    tokens.push({ key: String(p), page: p });
    prev = p;
  }
  return tokens;
});

function goToPage(target: number) {
  const next = Math.min(Math.max(1, target), totalPages.value);
  if (next !== props.page) {
    emit('update:page', next);
  }
}

function handlePageSizeChange(event: Event) {
  const size = Number((event.target as HTMLSelectElement).value);
  if (!Number.isFinite(size) || size <= 0 || size === props.pageSize) return;
  emit('update:pageSize', size);
  emit('update:page', 1);
}

// Keep controlled page valid when data shrinks or page size changes externally.
watch(
  () => [props.page, props.pageSize, props.total] as const,
  () => {
    if (props.page > totalPages.value || props.page < 1) {
      emit('update:page', currentPage.value);
    }
  },
);
</script>

<template>
  <div
    class="flex flex-wrap items-center justify-between gap-3 px-3.5 py-2.5 text-xs text-slate-600 dark:text-slate-300"
    role="navigation"
    :aria-label="prefs.t.pagination.pageLabel.replace('{page}', String(currentPage))"
  >
    <div class="text-slate-500 dark:text-slate-400 whitespace-nowrap">{{ summaryText }}</div>

    <div class="flex flex-wrap items-center gap-2">
      <label v-if="showSizeChanger" class="flex items-center gap-1.5 whitespace-nowrap">
        <span class="sr-only">{{ prefs.t.pagination.rowsPerPage }}</span>
        <select
          :value="pageSize"
          :aria-label="prefs.t.pagination.rowsPerPage"
          class="px-2 py-1 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-xs text-slate-700 dark:text-slate-200 focus:outline-none focus:border-blue-500"
          @change="handlePageSizeChange"
        >
          <option v-for="opt in pageSizeOptions" :key="opt" :value="opt">
            {{ opt }} {{ prefs.t.pagination.perPageUnit }}
          </option>
        </select>
      </label>

      <div class="flex items-center gap-1">
        <button
          type="button"
          :disabled="currentPage <= 1"
          :aria-label="prefs.t.pagination.prevPage"
          :title="prefs.t.pagination.prevPage"
          class="inline-flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
          @click="goToPage(currentPage - 1)"
        >
          <ChevronLeft class="w-4 h-4" aria-hidden="true" />
        </button>

        <template v-for="token in pageTokens" :key="token.key">
          <button
            v-if="token.page !== null"
            type="button"
            :aria-label="prefs.t.pagination.goToPage.replace('{page}', String(token.page))"
            :aria-current="token.page === currentPage ? 'page' : undefined"
            class="inline-flex h-7 min-w-7 items-center justify-center rounded-md px-2 font-medium transition-colors"
            :class="
              token.page === currentPage
                ? 'bg-blue-600 text-white border border-blue-600'
                : 'border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800'
            "
            @click="goToPage(token.page)"
          >
            {{ token.page }}
          </button>
          <span
            v-else
            class="inline-flex h-7 w-6 items-center justify-center text-slate-400"
            aria-hidden="true"
          >
            <MoreHorizontal class="w-4 h-4" />
          </span>
        </template>

        <button
          type="button"
          :disabled="currentPage >= totalPages"
          :aria-label="prefs.t.pagination.nextPage"
          :title="prefs.t.pagination.nextPage"
          class="inline-flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
          @click="goToPage(currentPage + 1)"
        >
          <ChevronRight class="w-4 h-4" aria-hidden="true" />
        </button>
      </div>
    </div>
  </div>
</template>
