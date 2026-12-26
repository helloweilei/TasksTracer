<script setup lang="ts">
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  Bold,
  BookOpen,
  Clock3,
  Code,
  FilePlus2,
  FileText,
  Heading1,
  ImagePlus,
  Italic,
  Link,
  List,
  ListOrdered,
  Pencil,
  Quote,
  Search,
  Strikethrough,
  Trash2,
  X,
} from 'lucide-vue-next';
import { marked } from 'marked';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import type { ProjectDocument, ProjectDocumentCategory } from '@/types/domain';
import { richTextToMarkdown, richTextToPlainText, sanitizeRichText } from '@/utils/richText';
import { PRESET_EMOJIS } from './costants';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();
const MarkdownEditor = defineAsyncComponent(() => import('@/components/documents/MarkdownEditor.vue'));

interface MarkdownEditorHandle {
  insertText(before: string, after?: string, emptySelectionText?: string): void;
  prefixLines(prefix: string): void;
  focus(): void;
}

const categories: ProjectDocumentCategory[] = [
  'project_info',
  'requirement',
  'technical_design',
  'iteration_plan',
  'tech_share',
  'other',
];

const selectedDocumentId = ref<string | null>(null);
const titleEditor = ref<HTMLElement | null>(null);
const markdownEditor = ref<MarkdownEditorHandle | null>(null);
const markdownImageInput = ref<HTMLInputElement | null>(null);
const markdownToolbarContainer = ref<HTMLElement | null>(null);
const emojiButton = ref<HTMLButtonElement | null>(null);
const emojiPicker = ref<HTMLElement | null>(null);
const emojiPickerLeft = ref(0);
const title = ref('');
const category = ref<ProjectDocumentCategory>('project_info');
const content = ref('');
const searchQuery = ref('');
const categoryFilter = ref<ProjectDocumentCategory | 'all'>('all');
const isNewDocument = ref(false);
const isEditing = ref(false);
const isSaving = ref(false);
const confirmDelete = ref(false);
const emojiPickerOpen = ref(false);
const savedSnapshot = ref('');

const quickEmojis = PRESET_EMOJIS.map((emoji) => emoji.detail);
const legacyHtmlPattern = /^\s*<(?:a|b|blockquote|br|code|del|div|em|h[1-3]|hr|i|li|ol|p|pre|s|strong|table|ul|img)\b/i;

const projectDocuments = computed(() =>
  ws.documents.filter((document) => document.projectId === ws.currentProjectId),
);
const selectedDocument = computed(
  () => projectDocuments.value.find((document) => document.id === selectedDocumentId.value) || null,
);
const currentSnapshot = computed(() => JSON.stringify([title.value, category.value, content.value]));
const isDirty = computed(() => currentSnapshot.value !== savedSnapshot.value);
savedSnapshot.value = currentSnapshot.value;
const previewContent = computed(() => renderDocumentContent(selectedDocument.value?.content || ''));
const canSave = computed(
  () => Boolean(title.value.trim()) && !isSaving.value && (isNewDocument.value || isDirty.value),
);
const filteredDocuments = computed(() => {
  const query = searchQuery.value.trim().toLocaleLowerCase();
  return projectDocuments.value.filter((document) => {
    const matchesCategory = categoryFilter.value === 'all' || document.category === categoryFilter.value;
    const matchesQuery = !query || document.title.toLocaleLowerCase().includes(query);
    return matchesCategory && matchesQuery;
  });
});

function categoryLabel(value: ProjectDocumentCategory): string {
  return prefs.t.documents.categories[value];
}

function resetDraft() {
  selectedDocumentId.value = null;
  title.value = '';
  category.value = 'project_info';
  content.value = '';
  savedSnapshot.value = currentSnapshot.value;
  isNewDocument.value = false;
  isEditing.value = false;
  confirmDelete.value = false;
}

function openDocument(document: ProjectDocument) {
  selectedDocumentId.value = document.id;
  title.value = document.title;
  category.value = document.category;
  content.value = richTextToMarkdown(document.content);
  savedSnapshot.value = currentSnapshot.value;
  isNewDocument.value = false;
  isEditing.value = false;
  confirmDelete.value = false;
}

function renderDocumentContent(value: string): string {
  if (!value) return '';
  if (legacyHtmlPattern.test(value)) return sanitizeRichText(value);
  return sanitizeRichText(marked.parse(value, { async: false, gfm: true }));
}

function updateTitle(event: Event) {
  title.value = (event.currentTarget as HTMLElement).innerText.replace(/\n/g, ' ');
}

async function beginEditing() {
  isEditing.value = true;
  await nextTick();
  titleEditor.value?.focus();
}

function insertMarkdown(before: string, after = '', placeholder = '') {
  markdownEditor.value?.insertText(before, after, placeholder);
}

function prefixMarkdownLines(prefix: string) {
  markdownEditor.value?.prefixLines(prefix);
}

async function toggleEmojiPicker() {
  emojiPickerOpen.value = !emojiPickerOpen.value;
  if (!emojiPickerOpen.value) return;

  await nextTick();
  const container = markdownToolbarContainer.value;
  const button = emojiButton.value;
  const picker = emojiPicker.value;
  if (!container || !button || !picker) return;

  const containerRect = container.getBoundingClientRect();
  const buttonRect = button.getBoundingClientRect();
  const minLeft = 8 - containerRect.left;
  const maxLeft = window.innerWidth - picker.offsetWidth - 8 - containerRect.left;
  const leftAlignedPosition = buttonRect.left - containerRect.left;
  const rightAlignedPosition = buttonRect.right - containerRect.left - picker.offsetWidth;
  const preferredPosition =
    buttonRect.left + picker.offsetWidth > window.innerWidth - 8
      ? rightAlignedPosition
      : leftAlignedPosition;
  emojiPickerLeft.value = Math.max(minLeft, Math.min(preferredPosition, maxLeft));
}

function closeEmojiPickerOnOutsidePointer(event: PointerEvent) {
  if (!emojiPickerOpen.value || !(event.target instanceof Node)) return;
  if (emojiButton.value?.contains(event.target) || emojiPicker.value?.contains(event.target)) return;
  emojiPickerOpen.value = false;
}

function insertImageFromFile(event: Event) {
  const input = event.currentTarget as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  if (!['image/png', 'image/jpeg', 'image/webp', 'image/gif'].includes(file.type)) {
    ws.pushToast(prefs.t.issue.richTextUnsupportedImage, 'error');
    return;
  }
  if (file.size > 1024 * 1024) {
    ws.pushToast(prefs.t.issue.richTextImageLimit, 'error');
    return;
  }

  const reader = new FileReader();
  reader.onload = () => {
    if (typeof reader.result !== 'string') {
      ws.pushToast(prefs.t.issue.richTextImageReadError, 'error');
      return;
    }
    const alt = file.name.replace(/[\[\]\\]/g, '');
    insertMarkdown(`![${alt}](`, ')', reader.result);
  };
  reader.onerror = () => ws.pushToast(prefs.t.issue.richTextImageReadError, 'error');
  reader.readAsDataURL(file);
}

function cancelEditing() {
  if (isNewDocument.value) {
    resetDraft();
  } else if (selectedDocument.value) {
    openDocument(selectedDocument.value);
  } else {
    resetDraft();
  }
}

async function saveDocument(): Promise<boolean> {
  if (!title.value.trim()) {
    ws.pushToast(prefs.t.documents.titlePlaceholder, 'error');
    return false;
  }

  isSaving.value = true;
  try {
    if (isNewDocument.value) {
      const created = await ws.createProjectDocument({
        projectId: ws.currentProjectId,
        title: title.value,
        category: category.value,
        content: content.value,
        authorId: prefs.currentUserId,
      });
      if (!created) return false;
      selectedDocumentId.value = created.id;
      isNewDocument.value = false;
    } else if (selectedDocumentId.value) {
      const updated = await ws.updateProjectDocument({
        id: selectedDocumentId.value,
        title: title.value,
        category: category.value,
        content: content.value,
      });
      if (!updated) return false;
    }
    savedSnapshot.value = currentSnapshot.value;
    isEditing.value = false;
    return true;
  } finally {
    isSaving.value = false;
  }
}

async function selectDocument(document: ProjectDocument) {
  if (document.id === selectedDocumentId.value) return;
  if (isDirty.value && !(await saveDocument())) return;
  openDocument(document);
}

async function startNewDocument() {
  if (isDirty.value && !(await saveDocument())) return;
  selectedDocumentId.value = null;
  title.value = '';
  category.value = 'project_info';
  content.value = '';
  savedSnapshot.value = currentSnapshot.value;
  isNewDocument.value = true;
  isEditing.value = true;
  confirmDelete.value = false;
  await nextTick();
  titleEditor.value?.focus();
}

async function deleteCurrentDocument() {
  if (!selectedDocumentId.value) return;
  const deleted = await ws.deleteProjectDocument(selectedDocumentId.value);
  if (deleted) resetDraft();
}

function formatDate(value: string): string {
  return new Date(value).toLocaleString(prefs.locale, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function contentPreview(value: string): string {
  return richTextToPlainText(renderDocumentContent(value));
}

watch(
  () => ws.currentProjectId,
  () => {
    searchQuery.value = '';
    categoryFilter.value = 'all';
    resetDraft();
  },
);

watch(
  () => ws.activeView,
  (view) => {
    if (view !== 'documents' || selectedDocumentId.value) return;
    const firstDocument = projectDocuments.value[0];
    if (firstDocument) openDocument(firstDocument);
  },
  { immediate: true },
);

watch(isEditing, (editing) => {
  if (!editing) emojiPickerOpen.value = false;
});

onMounted(() => document.addEventListener('pointerdown', closeEmojiPickerOnOutsidePointer));
onBeforeUnmount(() => document.removeEventListener('pointerdown', closeEmojiPickerOnOutsidePointer));
</script>

<template>
  <div class="flex h-full min-h-0 bg-white dark:bg-[#080C19]">
    <aside class="flex w-72 shrink-0 flex-col border-r border-slate-200 bg-white dark:border-slate-800 dark:bg-[#0E1223]">
      <div class="border-b border-slate-200 p-4 dark:border-slate-800">
        <div class="flex items-start justify-between gap-2">
          <div class="min-w-0">
            <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.documents.title }}</h2>
            <p class="mt-1 text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
              {{ projectDocuments.length }} · {{ prefs.t.documents.allDocuments }}
            </p>
          </div>
          <button
            type="button"
            :aria-label="prefs.t.documents.newDocument"
            :title="prefs.t.documents.newDocument"
            class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-blue-600 text-white transition-colors hover:bg-blue-700"
            @click="startNewDocument"
          >
            <FilePlus2 class="h-4 w-4" aria-hidden="true" />
          </button>
        </div>

        <label class="relative mt-3 block">
          <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" aria-hidden="true" />
          <input
            v-model="searchQuery"
            type="search"
            :aria-label="prefs.t.documents.search"
            :placeholder="prefs.t.documents.search"
            class="w-full rounded-lg border border-slate-200 bg-slate-50 py-2 pl-8 pr-3 text-xs text-slate-800 outline-none focus:border-blue-500 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
          />
        </label>

        <label class="mt-2 block">
          <span class="sr-only">{{ prefs.t.documents.category }}</span>
          <select
            v-model="categoryFilter"
            class="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-2 text-xs text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
          >
            <option value="all">{{ prefs.t.documents.categories.all }}</option>
            <option v-for="item in categories" :key="item" :value="item">{{ categoryLabel(item) }}</option>
          </select>
        </label>
      </div>

      <div class="min-h-0 flex-1 overflow-y-auto p-2">
        <button
          v-for="document in filteredDocuments"
          :key="document.id"
          type="button"
          :aria-current="selectedDocumentId === document.id ? 'page' : undefined"
          :class="[
            'mb-1 w-full rounded-lg border p-3 text-left transition-colors',
            selectedDocumentId === document.id
              ? 'border-blue-200 bg-blue-50 dark:border-blue-900/70 dark:bg-blue-950/40'
              : 'border-transparent hover:bg-slate-50 dark:hover:bg-slate-800/60',
          ]"
          @click="selectDocument(document)"
        >
          <span class="flex items-center gap-2">
            <FileText class="h-4 w-4 shrink-0 text-blue-500" aria-hidden="true" />
            <span class="truncate text-xs font-semibold text-slate-800 dark:text-slate-100">
              {{ document.title }}
            </span>
            <span v-if="document.id === selectedDocumentId && isDirty" class="h-1.5 w-1.5 shrink-0 rounded-full bg-amber-500" />
          </span>
          <span class="mt-1.5 block pl-6 text-[10px] font-medium text-slate-500 dark:text-slate-400">
            {{ categoryLabel(document.category) }}
          </span>
          <span class="mt-1 block truncate pl-6 text-[11px] text-slate-400">
            {{ contentPreview(document.content) || prefs.t.documents.untitled }}
          </span>
        </button>

        <div
          v-if="projectDocuments.length === 0 && !isNewDocument"
          class="px-4 py-10 text-center"
        >
          <BookOpen class="mx-auto h-7 w-7 text-slate-300 dark:text-slate-600" aria-hidden="true" />
          <p class="mt-3 text-xs font-semibold text-slate-700 dark:text-slate-200">
            {{ prefs.t.documents.noDocumentsTitle }}
          </p>
          <p class="mt-1 text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
            {{ prefs.t.documents.noDocumentsDescription }}
          </p>
        </div>
        <p
          v-else-if="filteredDocuments.length === 0 && !isNewDocument"
          class="px-4 py-8 text-center text-xs text-slate-500 dark:text-slate-400"
        >
          {{ prefs.t.documents.noResults }}
        </p>
      </div>
    </aside>

    <section class="flex min-w-0 flex-1 flex-col bg-white dark:bg-[#080C19]">
      <template v-if="selectedDocument || isNewDocument">
        <header class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-6 py-3 dark:border-slate-800 dark:bg-[#0E1223]">
          <div class="flex min-w-0 items-center gap-2 text-[11px] text-slate-500 dark:text-slate-400">
            <span>{{ ws.currentProject?.key }}</span>
            <span aria-hidden="true">/</span>
            <span>{{ prefs.t.documents.title }}</span>
            <span aria-hidden="true">/</span>
            <span class="truncate">{{ title || prefs.t.documents.untitled }}</span>
            <span v-if="isDirty" class="ml-1 rounded-full bg-amber-100 px-2 py-0.5 font-medium text-amber-700 dark:bg-amber-950/50 dark:text-amber-300">
              {{ prefs.t.documents.unsaved }}
            </span>
          </div>
          <div class="flex items-center gap-2">
            <template v-if="confirmDelete">
              <span role="alert" class="text-xs text-rose-600 dark:text-rose-400">
                {{ prefs.t.documents.confirmDelete }}
              </span>
              <button
                type="button"
                class="rounded-lg border border-slate-200 px-3 py-2 text-xs dark:border-slate-700"
                @click="confirmDelete = false"
              >
                {{ prefs.t.documents.cancel }}
              </button>
              <button
                type="button"
                class="rounded-lg bg-rose-600 px-3 py-2 text-xs font-semibold text-white hover:bg-rose-700"
                @click="deleteCurrentDocument"
              >
                {{ prefs.t.documents.confirm }}
              </button>
            </template>
            <template v-else>
              <button
                v-if="selectedDocument"
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium text-rose-600 transition-colors hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/30"
                @click="confirmDelete = true"
              >
                <Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.delete }}
              </button>
              <button
                v-if="selectedDocument && !isEditing"
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
                @click="beginEditing"
              >
                <Pencil class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.edit }}
              </button>
              <button
                v-if="isEditing"
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium text-slate-600 transition-colors hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                @click="cancelEditing"
              >
                <X class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.cancelEditing }}
              </button>
              <button
                v-if="isEditing"
                type="button"
                :disabled="!canSave"
                class="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white transition-colors hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
                @click="saveDocument"
              >
                {{ isSaving ? prefs.t.settings.storageMigrationInProgress : prefs.t.documents.save }}
              </button>
            </template>
          </div>
        </header>

        <div class="min-h-0 flex-1 overflow-y-auto px-6 py-7">
          <div class="mx-auto flex w-full max-w-4xl flex-col gap-5">
            <h1
              ref="titleEditor"
              class="document-title rich-text-content w-fit max-w-full text-3xl font-bold tracking-tight text-slate-900 dark:text-slate-100"
              :contenteditable="isEditing ? 'plaintext-only' : 'false'"
              :aria-label="isEditing ? prefs.t.documents.titlePlaceholder : undefined"
              aria-multiline="false"
              :data-placeholder="isEditing ? prefs.t.documents.titlePlaceholder : undefined"
              @input="updateTitle"
              @keydown.enter.prevent
            >
              {{ title }}
            </h1>
            <div class="flex flex-wrap items-center gap-x-5 gap-y-2 border-b border-slate-200 pb-4 text-[11px] text-slate-500 dark:border-slate-800 dark:text-slate-400">
              <label v-if="isEditing" class="flex items-center gap-2">
                <span class="font-medium">{{ prefs.t.documents.category }}</span>
                <select
                  v-model="category"
                  class="rounded-md border-0 bg-transparent px-2.5 py-1.5 text-xs text-slate-700 focus-visible:outline-2 focus-visible:outline-blue-500 dark:text-slate-200"
                >
                  <option v-for="item in categories" :key="item" :value="item">{{ categoryLabel(item) }}</option>
                </select>
              </label>
              <span v-else class="rounded-full bg-slate-100 px-2.5 py-1 font-medium text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                {{ categoryLabel(category) }}
              </span>
              <span v-if="selectedDocument" class="inline-flex items-center gap-1.5">
                <Clock3 class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.updatedAt }} {{ formatDate(selectedDocument.updatedAt) }}
              </span>
              <span v-if="selectedDocument?.authorId">
                {{ prefs.t.documents.author }}: {{ ws.memberMap[selectedDocument.authorId]?.name || selectedDocument.authorId }}
              </span>
            </div>
            <div v-if="isEditing" class="contents">
              <div
                ref="markdownToolbarContainer"
                class="sticky top-0 z-10 order-first -mx-6 border-b border-slate-200 bg-white dark:border-slate-700 dark:bg-[#080C19]"
              >
                <div
                  class="flex flex-nowrap items-center gap-1 overflow-x-auto px-6 py-1"
                  role="toolbar"
                  :aria-label="prefs.t.documents.markdownToolbar"
                >
                  <span class="mr-2 shrink-0 px-2 text-[10px] font-semibold uppercase tracking-wider text-slate-400">
                    {{ prefs.t.documents.markdownMode }}
                  </span>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.heading"
                    :title="prefs.t.documents.heading"
                    @click="prefixMarkdownLines('# ')"
                  >
                    <Heading1 class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.bold"
                    :title="prefs.t.documents.bold"
                    @click="insertMarkdown('**', '**', prefs.t.documents.boldPlaceholder)"
                  >
                    <Bold class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.italic"
                    :title="prefs.t.documents.italic"
                    @click="insertMarkdown('*', '*', prefs.t.documents.italicPlaceholder)"
                  >
                    <Italic class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.strikethrough"
                    :title="prefs.t.documents.strikethrough"
                    @click="insertMarkdown('~~', '~~', prefs.t.documents.boldPlaceholder)"
                  >
                    <Strikethrough class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.inlineCode"
                    :title="prefs.t.documents.inlineCode"
                    @click="insertMarkdown('`', '`', 'code')"
                  >
                    <Code class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.bulletedList"
                    :title="prefs.t.documents.bulletedList"
                    @click="prefixMarkdownLines('- ')"
                  >
                    <List class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.numberedList"
                    :title="prefs.t.documents.numberedList"
                    @click="prefixMarkdownLines('1. ')"
                  >
                    <ListOrdered class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.quote"
                    :title="prefs.t.documents.quote"
                    @click="prefixMarkdownLines('> ')"
                  >
                    <Quote class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.link"
                    :title="prefs.t.documents.link"
                    @click="insertMarkdown('[', '](https://)', prefs.t.documents.linkTextPlaceholder)"
                  >
                    <Link class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    ref="emojiButton"
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.emoji"
                    :title="prefs.t.documents.emoji"
                    :aria-expanded="emojiPickerOpen"
                    aria-controls="document-emoji-picker"
                    @click="toggleEmojiPicker"
                  >
                    <span aria-hidden="true">😊</span>
                  </button>
                  <button
                    type="button"
                    class="markdown-toolbar-button"
                    :aria-label="prefs.t.documents.image"
                    :title="prefs.t.documents.image"
                    @click="markdownImageInput?.click()"
                  >
                    <ImagePlus class="h-4 w-4" aria-hidden="true" />
                  </button>
                  <input
                    ref="markdownImageInput"
                    type="file"
                    accept="image/png,image/jpeg,image/gif,image/webp"
                    class="hidden"
                    aria-hidden="true"
                    tabindex="-1"
                    @change="insertImageFromFile"
                  />
                </div>
                <div
                  v-if="emojiPickerOpen"
                  id="document-emoji-picker"
                  ref="emojiPicker"
                  role="group"
                  class="absolute top-full z-20 mt-2 grid w-max max-w-[calc(100vw-1rem)] grid-cols-6 gap-1 rounded-xl border border-slate-200 bg-white p-2 shadow-xl dark:border-slate-700 dark:bg-slate-900"
                  :style="{ left: `${emojiPickerLeft}px` }"
                  :aria-label="prefs.t.documents.emoji"
                >
                  <button
                    v-for="emoji in quickEmojis"
                    :key="emoji"
                    type="button"
                    class="flex h-9 w-9 items-center justify-center rounded-lg text-lg hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-blue-500 dark:hover:bg-slate-800"
                    :aria-label="`${prefs.t.documents.emoji} ${emoji}`"
                    @click="insertMarkdown('', '', emoji); emojiPickerOpen = false"
                  >
                    {{ emoji }}
                  </button>
                </div>
              </div>
              <MarkdownEditor
                ref="markdownEditor"
                v-model="content"
                class="order-last min-h-[55vh] w-full"
                :label="prefs.t.documents.markdownEditorLabel"
                :placeholder="prefs.t.documents.contentPlaceholder"
                @save="saveDocument"
              />
              <p class="order-last mt-0 border-t border-slate-200 pt-3 text-[11px] text-slate-400 dark:border-slate-800 dark:text-slate-500">
                {{ prefs.t.documents.markdownHint }}
              </p>
            </div>
            <article
              v-else-if="previewContent"
              class="rich-text-content min-h-40 text-base leading-7 text-slate-700 dark:text-slate-200"
              v-html="previewContent"
            />
            <p v-else class="min-h-40 text-sm leading-7 text-slate-400 dark:text-slate-500">
              {{ prefs.t.documents.contentPlaceholder }}
            </p>
          </div>
        </div>
      </template>

      <div v-else class="flex flex-1 flex-col items-center justify-center p-8 text-center">
        <div class="flex h-14 w-14 items-center justify-center rounded-2xl bg-blue-50 dark:bg-blue-950/40">
          <BookOpen class="h-7 w-7 text-blue-600 dark:text-blue-400" aria-hidden="true" />
        </div>
        <p class="mt-4 text-sm font-semibold text-slate-800 dark:text-slate-100">
          {{ prefs.t.documents.selectDocument }}
        </p>
        <p class="mt-2 max-w-md text-xs leading-relaxed text-slate-500 dark:text-slate-400">
          {{ prefs.t.documents.subtitle }}
        </p>
        <button
          type="button"
          class="mt-5 inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2.5 text-xs font-semibold text-white hover:bg-blue-700"
          @click="startNewDocument"
        >
          <FilePlus2 class="h-4 w-4" aria-hidden="true" />
          {{ prefs.t.documents.newDocument }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.document-title:empty::before {
  color: #94a3b8;
  content: attr(data-placeholder);
  pointer-events: none;
}

.document-title:focus-visible {
  outline: none;
}

.document-title,
.markdown-editor {
  caret-color: #2563eb;
}

.document-title:focus-visible,
.markdown-editor .cm-content:focus-visible {
  outline: none;
}

.dark .document-title:empty::before {
  color: #64748b;
}

.markdown-toolbar-button {
  display: inline-flex;
  width: 2.25rem;
  height: 2.25rem;
  align-items: center;
  justify-content: center;
  border-radius: 0.5rem;
  color: #475569;
  transition: background-color 120ms ease, color 120ms ease;
}

.markdown-toolbar-button:hover {
  background: #f1f5f9;
  color: #0f172a;
}

.markdown-toolbar-button:focus-visible {
  outline: 2px solid #3b82f6;
  outline-offset: 2px;
}

.dark .markdown-toolbar-button {
  color: #cbd5e1;
}

.dark .markdown-toolbar-button:hover {
  background: #1e293b;
  color: #f8fafc;
}
</style>
