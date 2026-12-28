<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, useId, watch } from 'vue';
import { Check, ChevronDown, Plus, Tag, X } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';

const props = withDefaults(
  defineProps<{
    modelValue: string[];
    options?: readonly string[];
    inputId?: string;
    disabled?: boolean;
  }>(),
  {
    options: () => [],
    inputId: undefined,
    disabled: false,
  },
);

const emit = defineEmits<{
  'update:modelValue': [value: string[]];
}>();

const prefs = usePreferencesStore();
const uid = useId();
const resolvedInputId = computed(() => props.inputId || `label-tag-input-${uid}`);
const listboxId = `label-tag-listbox-${uid}`;

const containerRef = ref<HTMLDivElement | null>(null);
const dropdownRef = ref<HTMLDivElement | null>(null);
const inputRef = ref<HTMLInputElement | null>(null);

const isOpen = ref(false);
const query = ref('');
const activeIndex = ref(-1);
const customCreated = ref<string[]>([]);
const dropdownStyle = ref<Record<string, string>>({});

const allOptions = computed<string[]>(() => {
  const seen = new Set<string>();
  const list: string[] = [];
  const pushUnique = (raw: string) => {
    const trimmed = raw.trim();
    if (!trimmed) return;
    const key = trimmed.toLowerCase();
    if (seen.has(key)) return;
    seen.add(key);
    list.push(trimmed);
  };
  for (const opt of props.options) pushUnique(opt);
  for (const opt of customCreated.value) pushUnique(opt);
  for (const opt of props.modelValue) pushUnique(opt);
  return list;
});

const filteredOptions = computed<string[]>(() => {
  const q = query.value.trim().toLowerCase();
  if (!q) return allOptions.value;
  return allOptions.value.filter((opt) => opt.toLowerCase().includes(q));
});

const creatableTag = computed<string | null>(() => {
  const cleaned = query.value
    .trim()
    .replace(/^[,，]+|[,，]+$/g, '')
    .trim();
  if (!cleaned) return null;
  const exists = allOptions.value.some((opt) => opt.toLowerCase() === cleaned.toLowerCase());
  return exists ? null : cleaned;
});

const totalNavigableCount = computed(
  () => filteredOptions.value.length + (creatableTag.value ? 1 : 0),
);

const activeOptionId = computed<string | undefined>(() => {
  if (!isOpen.value || activeIndex.value < 0 || activeIndex.value >= totalNavigableCount.value) {
    return undefined;
  }
  return `${listboxId}-opt-${activeIndex.value}`;
});

const inputPlaceholder = computed(() =>
  props.modelValue.length === 0
    ? prefs.t.issue.labelsPlaceholder
    : prefs.t.issue.labelsAddMorePlaceholder,
);

function isSelected(tag: string): boolean {
  const target = tag.toLowerCase();
  return props.modelValue.some((item) => item.toLowerCase() === target);
}

function updateDropdownPosition() {
  const el = containerRef.value;
  if (!el || !isOpen.value) return;
  const rect = el.getBoundingClientRect();
  const viewportHeight = window.innerHeight;
  const spaceBelow = viewportHeight - rect.bottom - 12;
  const spaceAbove = rect.top - 12;
  const openUpward = spaceBelow < 210 && spaceAbove > spaceBelow;

  const style: Record<string, string> = {
    left: `${Math.max(8, rect.left)}px`,
    width: `${rect.width}px`,
  };
  if (openUpward) {
    style.bottom = `${viewportHeight - rect.top + 6}px`;
    style.maxHeight = `${Math.min(232, Math.max(120, spaceAbove))}px`;
  } else {
    style.top = `${rect.bottom + 6}px`;
    style.maxHeight = `${Math.min(232, Math.max(120, spaceBelow))}px`;
  }
  dropdownStyle.value = style;
}

function openDropdown() {
  if (props.disabled) return;
  if (!isOpen.value) {
    isOpen.value = true;
  }
  void nextTick(updateDropdownPosition);
}

function closeDropdown() {
  if (!isOpen.value) return;
  isOpen.value = false;
  activeIndex.value = -1;
  query.value = '';
}

function toggleDropdown() {
  if (isOpen.value) {
    closeDropdown();
  } else {
    inputRef.value?.focus();
    openDropdown();
  }
}

function handleContainerClick() {
  if (props.disabled) return;
  inputRef.value?.focus();
  openDropdown();
}

function toggleOption(tag: string) {
  if (props.disabled) return;
  const lower = tag.toLowerCase();
  if (isSelected(tag)) {
    emit(
      'update:modelValue',
      props.modelValue.filter((item) => item.toLowerCase() !== lower),
    );
  } else {
    emit('update:modelValue', [...props.modelValue, tag]);
  }
  inputRef.value?.focus();
  void nextTick(updateDropdownPosition);
}

function handleOptionSelect(tag: string) {
  const hadQuery = Boolean(query.value.trim());
  const wasSelected = isSelected(tag);
  if (hadQuery && !wasSelected) {
    emit('update:modelValue', [...props.modelValue, tag]);
    query.value = '';
    activeIndex.value = -1;
    inputRef.value?.focus();
    void nextTick(updateDropdownPosition);
    return;
  }
  toggleOption(tag);
}

function removeTag(tag: string) {
  if (props.disabled) return;
  emit(
    'update:modelValue',
    props.modelValue.filter((item) => item !== tag),
  );
  if (isOpen.value) {
    void nextTick(updateDropdownPosition);
  }
}

function commitInputTag(rawValue?: string) {
  if (props.disabled) return;
  const source = rawValue ?? query.value;
  const segments = source
    .split(/[,，]/)
    .map((s) => s.trim())
    .filter(Boolean);
  if (segments.length === 0) return;

  const nextSelected = [...props.modelValue];
  const nextCustom = [...customCreated.value];

  for (const segment of segments) {
    const lower = segment.toLowerCase();
    if (nextSelected.some((item) => item.toLowerCase() === lower)) {
      continue;
    }
    const matchedExisting = allOptions.value.find((opt) => opt.toLowerCase() === lower);
    const valueToAdd = matchedExisting ?? segment;
    nextSelected.push(valueToAdd);
    if (!matchedExisting && !nextCustom.some((item) => item.toLowerCase() === lower)) {
      nextCustom.push(valueToAdd);
    }
  }

  customCreated.value = nextCustom;
  emit('update:modelValue', nextSelected);
  query.value = '';
  activeIndex.value = -1;
  openDropdown();
  inputRef.value?.focus();
}

function scrollActiveIntoView() {
  void nextTick(() => {
    const id = activeOptionId.value;
    if (!id || !dropdownRef.value) return;
    const target = dropdownRef.value.querySelector<HTMLElement>(`#${CSS.escape(id)}`);
    target?.scrollIntoView({ block: 'nearest' });
  });
}

function handleInputKeydown(event: KeyboardEvent) {
  if (props.disabled || event.isComposing || event.keyCode === 229) return;

  if (event.key === 'Enter') {
    event.preventDefault();
    event.stopPropagation();

    if (isOpen.value && activeIndex.value >= 0 && activeIndex.value < totalNavigableCount.value) {
      if (activeIndex.value < filteredOptions.value.length) {
        const target = filteredOptions.value[activeIndex.value];
        if (!isSelected(target) || !query.value.trim()) {
          toggleOption(target);
        }
        query.value = '';
        activeIndex.value = -1;
      } else if (creatableTag.value) {
        commitInputTag(creatableTag.value);
      }
      return;
    }

    if (query.value.trim()) {
      commitInputTag();
    } else if (!isOpen.value) {
      openDropdown();
    }
    return;
  }

  if (event.key === 'ArrowDown') {
    event.preventDefault();
    if (!isOpen.value) {
      openDropdown();
      activeIndex.value = totalNavigableCount.value > 0 ? 0 : -1;
    } else if (totalNavigableCount.value > 0) {
      activeIndex.value = (activeIndex.value + 1) % totalNavigableCount.value;
    }
    scrollActiveIntoView();
    return;
  }

  if (event.key === 'ArrowUp') {
    event.preventDefault();
    if (!isOpen.value) {
      openDropdown();
      activeIndex.value = totalNavigableCount.value > 0 ? totalNavigableCount.value - 1 : -1;
    } else if (totalNavigableCount.value > 0) {
      activeIndex.value =
        activeIndex.value <= 0 ? totalNavigableCount.value - 1 : activeIndex.value - 1;
    }
    scrollActiveIntoView();
    return;
  }

  if (event.key === 'Backspace' && query.value === '' && props.modelValue.length > 0) {
    removeTag(props.modelValue[props.modelValue.length - 1]);
    return;
  }

  if (event.key === 'Tab') {
    closeDropdown();
  }
}

function handleDocumentMouseDown(event: MouseEvent) {
  const target = event.target as Node | null;
  if (!target) return;
  if (containerRef.value?.contains(target) || dropdownRef.value?.contains(target)) return;
  closeDropdown();
}

function handleGlobalKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && isOpen.value) {
    event.preventDefault();
    event.stopPropagation();
    closeDropdown();
  }
}

watch(query, () => {
  activeIndex.value = -1;
  if (!isOpen.value && query.value.trim()) {
    openDropdown();
  } else if (isOpen.value) {
    void nextTick(updateDropdownPosition);
  }
});

watch(
  () => props.modelValue.length,
  () => {
    if (isOpen.value) void nextTick(updateDropdownPosition);
  },
);

watch(
  () => props.disabled,
  (disabled) => {
    if (disabled) closeDropdown();
  },
);

watch(isOpen, (open) => {
  if (open) {
    updateDropdownPosition();
    document.addEventListener('mousedown', handleDocumentMouseDown);
    window.addEventListener('resize', updateDropdownPosition);
    window.addEventListener('scroll', updateDropdownPosition, true);
    window.addEventListener('keydown', handleGlobalKeydown, true);
  } else {
    document.removeEventListener('mousedown', handleDocumentMouseDown);
    window.removeEventListener('resize', updateDropdownPosition);
    window.removeEventListener('scroll', updateDropdownPosition, true);
    window.removeEventListener('keydown', handleGlobalKeydown, true);
  }
});

onUnmounted(() => {
  document.removeEventListener('mousedown', handleDocumentMouseDown);
  window.removeEventListener('resize', updateDropdownPosition);
  window.removeEventListener('scroll', updateDropdownPosition, true);
  window.removeEventListener('keydown', handleGlobalKeydown, true);
});
</script>

<template>
  <div
    ref="containerRef"
    :class="[
      'flex min-h-8 w-full items-center gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 transition-colors dark:border-slate-700 dark:bg-slate-900',
      disabled
        ? 'cursor-not-allowed opacity-60'
        : 'cursor-text focus-within:border-blue-500 focus-within:ring-2 focus-within:ring-blue-500/20 dark:focus-within:border-blue-400',
    ]"
    @click="handleContainerClick"
  >
    <div class="flex min-w-0 flex-1 flex-wrap items-center gap-1.5">
      <span
        v-for="tag in modelValue"
        :key="tag"
        class="inline-flex max-w-full items-center gap-1 rounded-md border border-blue-200 bg-blue-50 px-2 py-0.5 text-[11px] font-medium text-blue-700 dark:border-blue-800/80 dark:bg-blue-950/70 dark:text-blue-300"
      >
        <Tag class="h-2.5 w-2.5 shrink-0 opacity-75" aria-hidden="true" />
        <span class="max-w-40 truncate">{{ tag }}</span>
        <button
          v-if="!disabled"
          type="button"
          :aria-label="`${prefs.t.issue.removeLabel}: ${tag}`"
          class="ml-0.5 inline-flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-sm text-blue-500 transition-colors hover:bg-blue-200/70 hover:text-blue-800 dark:text-blue-300 dark:hover:bg-blue-800/60 dark:hover:text-blue-100"
          @mousedown.prevent
          @click.stop="removeTag(tag)"
        >
          <X class="h-2.5 w-2.5" aria-hidden="true" />
        </button>
      </span>

      <input
        :id="resolvedInputId"
        ref="inputRef"
        v-model="query"
        type="text"
        role="combobox"
        :disabled="disabled"
        :readonly="disabled"
        autocomplete="off"
        aria-autocomplete="list"
        :aria-expanded="isOpen"
        :aria-controls="listboxId"
        :aria-activedescendant="activeOptionId"
        :placeholder="inputPlaceholder"
        class="min-w-27.5 flex-1 bg-transparent py-0.5 text-xs text-slate-900 outline-none placeholder:text-slate-400 dark:text-slate-100 dark:placeholder:text-slate-500"
        @focus="openDropdown"
        @keydown="handleInputKeydown"
      />
    </div>

    <button
      type="button"
      tabindex="-1"
      :disabled="disabled"
      :aria-label="prefs.t.issue.toggleLabelsDropdown"
      class="shrink-0 rounded p-0.5 text-slate-400 transition-colors hover:bg-slate-200/70 hover:text-slate-600 dark:hover:bg-slate-800 dark:hover:text-slate-200"
      @mousedown.prevent="toggleDropdown"
      @click.stop
    >
      <ChevronDown
        class="h-3.5 w-3.5 transition-transform duration-150"
        :class="isOpen ? 'rotate-180' : ''"
        aria-hidden="true"
      />
    </button>

    <Teleport to="body">
      <div
        v-if="isOpen"
        :id="listboxId"
        ref="dropdownRef"
        role="listbox"
        aria-multiselectable="true"
        :style="dropdownStyle"
        class="fixed z-70 overflow-y-auto rounded-lg border border-slate-200 bg-white p-1 text-xs shadow-xl dark:border-slate-700 dark:bg-[#14192D]"
      >
        <div
          v-for="(opt, idx) in filteredOptions"
          :id="`${listboxId}-opt-${idx}`"
          :key="opt"
          role="option"
          :aria-selected="isSelected(opt)"
          :class="[
            'flex cursor-pointer items-center justify-between gap-2 rounded-md px-2.5 py-1.5 transition-colors select-none',
            activeIndex === idx
              ? 'bg-slate-100 dark:bg-slate-800'
              : 'hover:bg-slate-50 dark:hover:bg-slate-800/60',
            isSelected(opt)
              ? 'font-medium text-blue-700 dark:text-blue-300'
              : 'text-slate-700 dark:text-slate-200',
          ]"
          @mouseenter="activeIndex = idx"
          @mousedown.prevent="handleOptionSelect(opt)"
        >
          <span class="flex min-w-0 items-center gap-2">
            <Tag
              class="h-3 w-3 shrink-0"
              :class="
                isSelected(opt)
                  ? 'text-blue-600 dark:text-blue-400'
                  : 'text-slate-400 dark:text-slate-500'
              "
              aria-hidden="true"
            />
            <span class="truncate">{{ opt }}</span>
          </span>
          <Check
            v-if="isSelected(opt)"
            class="h-3.5 w-3.5 shrink-0 text-blue-600 dark:text-blue-400"
            aria-hidden="true"
          />
        </div>

        <div
          v-if="creatableTag"
          :id="`${listboxId}-opt-${filteredOptions.length}`"
          role="option"
          :aria-selected="false"
          :class="[
            'flex cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 font-medium text-blue-600 transition-colors select-none dark:text-blue-400',
            filteredOptions.length > 0
              ? 'mt-0.5 border-t border-slate-100 dark:border-slate-800'
              : '',
            activeIndex === filteredOptions.length
              ? 'bg-blue-50 dark:bg-blue-950/60'
              : 'hover:bg-blue-50/70 dark:hover:bg-blue-950/40',
          ]"
          @mouseenter="activeIndex = filteredOptions.length"
          @mousedown.prevent="commitInputTag(creatableTag)"
        >
          <Plus class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
          <span class="truncate">
            {{ prefs.t.issue.createLabelOption.replace('{tag}', creatableTag) }}
          </span>
        </div>

        <p
          v-if="filteredOptions.length === 0 && !creatableTag"
          class="px-2.5 py-2 text-[11px] text-slate-400 dark:text-slate-500"
        >
          {{ prefs.t.issue.noMatchingLabels }}
        </p>
      </div>
    </Teleport>
  </div>
</template>
