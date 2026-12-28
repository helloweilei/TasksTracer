<script setup lang="ts">
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  ArrowUpDown,
  Bold,
  BookOpen,
  Calendar,
  CheckSquare,
  Clock3,
  Code,
  Columns2,
  FileCode,
  FilePlus2,
  FileText,
  Hash,
  Heading1,
  Heading2,
  Heading3,
  ImagePlus,
  Italic,
  Link,
  List,
  ListOrdered,
  ListTree,
  Maximize2,
  Minimize2,
  PanelLeftClose,
  PanelLeftOpen,
  Pencil,
  Pin,
  Quote,
  Search,
  Smile,
  Strikethrough,
  Trash2,
  X,
  Zap,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { Issue, PendingDocumentDraft, ProjectDocument, ProjectDocumentCategory } from '@/types/domain';
import { richTextToMarkdown } from '@/utils/richText';
import { openExternalLink } from '@/utils/openExternalLink';
import {
  buildSearchSnippet,
  countReadableUnits,
  getDocumentSummaryMeta,
  renderProjectDocument,
  stripMarkdownFast,
} from '@/utils/documentMarkdown';
import { PRESET_EMOJIS } from './costants';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();
const MarkdownEditor = defineAsyncComponent(() => import('@/components/documents/MarkdownEditor.vue'));

interface MarkdownEditorHandle {
  insertText(before: string, after?: string, emptySelectionText?: string): void;
  prefixLines(prefix: string): void;
  focus(): void;
}

type DocumentSortMode = 'updated' | 'created' | 'title';

const categories: ProjectDocumentCategory[] = [
  'project_info',
  'requirement',
  'technical_design',
  'iteration_plan',
  'tech_share',
  'other',
];

const categoryBadgeStyles: Record<ProjectDocumentCategory, { dot: string; badge: string }> = {
  project_info: {
    dot: 'bg-sky-500',
    badge: 'bg-sky-50 text-sky-700 border-sky-200 dark:bg-sky-950/50 dark:text-sky-300 dark:border-sky-800/60',
  },
  requirement: {
    dot: 'bg-emerald-500',
    badge: 'bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-800/60',
  },
  technical_design: {
    dot: 'bg-violet-500',
    badge: 'bg-violet-50 text-violet-700 border-violet-200 dark:bg-violet-950/50 dark:text-violet-300 dark:border-violet-800/60',
  },
  iteration_plan: {
    dot: 'bg-amber-500',
    badge: 'bg-amber-50 text-amber-700 border-amber-200 dark:bg-amber-950/50 dark:text-amber-300 dark:border-amber-800/60',
  },
  tech_share: {
    dot: 'bg-blue-500',
    badge: 'bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/50 dark:text-blue-300 dark:border-blue-800/60',
  },
  other: {
    dot: 'bg-slate-400',
    badge: 'bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:border-slate-700',
  },
};

const selectedDocumentId = ref<string | null>(null);
const titleEditor = ref<HTMLTextAreaElement | null>(null);
const markdownEditor = ref<MarkdownEditorHandle | null>(null);
const markdownImageInput = ref<HTMLInputElement | null>(null);
const markdownToolbarContainer = ref<HTMLElement | null>(null);
const docScrollContainer = ref<HTMLElement | null>(null);
const emojiButton = ref<HTMLButtonElement | null>(null);
const emojiPicker = ref<HTMLElement | null>(null);
const issueRefButton = ref<HTMLButtonElement | null>(null);
const issueRefPicker = ref<HTMLElement | null>(null);
const issueRefSearchInput = ref<HTMLInputElement | null>(null);
const emojiPickerLeft = ref(0);
const issuePickerLeft = ref(0);

// Document draft fields
const title = ref('');
const category = ref<ProjectDocumentCategory>('project_info');
const content = ref('');
const epicId = ref<string>('');
const sprintId = ref<string>('');
const isPinned = ref(false);

// List search / filter / sort
const searchQuery = ref('');
const categoryFilter = ref<ProjectDocumentCategory | 'all'>('all');
const sortMode = ref<DocumentSortMode>('updated');

// Layout & reading states
const sidebarCollapsed = ref(localStorage.getItem('taskstracer.docs.sidebarCollapsed') === '1');
const wideLayout = ref(localStorage.getItem('taskstracer.docs.wideLayout') === '1');
const showToc = ref(localStorage.getItem('taskstracer.docs.showToc') !== '0');
const immersiveMode = ref(false);
const splitPreview = ref(false);
const activeHeadingId = ref<string>('');

// Editor / action states
const isNewDocument = ref(false);
const isEditing = ref(false);
const isSaving = ref(false);
const confirmDelete = ref(false);
const emojiPickerOpen = ref(false);
const issuePickerOpen = ref(false);
const issuePickerQuery = ref('');
const savedSnapshot = ref('');

// Zoomable image preview lightbox
const previewImage = ref<{ src: string; alt: string } | null>(null);
const previewCloseButton = ref<HTMLButtonElement | null>(null);
const imageZoom = ref(1);
const imageOffsetX = ref(0);
const imageOffsetY = ref(0);
const imageTransform = computed(
  () => `translate3d(${imageOffsetX.value}px, ${imageOffsetY.value}px, 0) scale(${imageZoom.value})`,
);

const quickEmojis = PRESET_EMOJIS.map((emoji) => emoji.detail || '').filter(Boolean);

const projectDocuments = computed(() =>
  ws.documents.filter((document) => document.projectId === ws.currentProjectId),
);

const selectedDocument = computed(
  () => projectDocuments.value.find((document) => document.id === selectedDocumentId.value) || null,
);

const epicMap = computed<Record<string, Issue>>(() => {
  const map: Record<string, Issue> = {};
  for (const epic of ws.projectEpics) map[epic.id] = epic;
  return map;
});

const sprintMap = computed(() => {
  const map: Record<string, (typeof ws.projectSprints)[number]> = {};
  for (const sp of ws.projectSprints) map[sp.id] = sp;
  return map;
});

const workspaceIssueByKey = computed(() => {
  const map = new Map<string, Issue>();
  for (const iss of ws.issues) {
    map.set(iss.key.toUpperCase(), iss);
  }
  return map;
});

const editorIssueCompletions = computed(() =>
  ws.projectIssues.map((iss) => ({
    key: iss.key,
    title: iss.title,
    statusLabel: ws.statusLabel(iss.status),
  })),
);

const filteredPickerIssues = computed(() => {
  const q = issuePickerQuery.value.trim().toLowerCase();
  return ws.projectIssues
    .filter(
      (iss) =>
        !q ||
        iss.key.toLowerCase().includes(q) ||
        iss.title.toLowerCase().includes(q) ||
        iss.component.toLowerCase().includes(q),
    )
    .slice(0, 20);
});

const currentSnapshot = computed(() =>
  JSON.stringify([title.value, category.value, content.value, epicId.value, sprintId.value]),
);
const isDirty = computed(() => currentSnapshot.value !== savedSnapshot.value);
savedSnapshot.value = currentSnapshot.value;

const activeMarkdownSource = computed(() =>
  isEditing.value ? content.value : selectedDocument.value?.content || '',
);

const renderedDocument = computed(() =>
  renderProjectDocument(activeMarkdownSource.value, {
    issueByKey: workspaceIssueByKey.value,
    statusLabel: (status) => ws.statusLabel(status),
    isDoneStatus: (status) => ws.isDoneStatus(status),
    copyCodeLabel: prefs.t.documents.copyCode,
  }),
);

const readingStats = computed(() => {
  const plain = stripMarkdownFast(`${title.value} ${activeMarkdownSource.value}`);
  const units = countReadableUnits(plain);
  const minutes = Math.max(1, Math.ceil(units / 320));
  return { units, minutes };
});

const activeEpic = computed<Issue | null>(() => {
  const id = isEditing.value ? epicId.value : selectedDocument.value?.epicId || '';
  if (!id) return null;
  return epicMap.value[id] || ws.issues.find((i) => i.id === id) || null;
});

const activeEpicProgress = computed(() => {
  if (!activeEpic.value) return null;
  const children = ws.projectIssues.filter((i) => i.parentId === activeEpic.value?.id);
  if (children.length === 0) return null;
  const done = children.filter((c) => ws.isDoneStatus(c.status)).length;
  return `${done}/${children.length}`;
});

const activeSprint = computed(() => {
  const id = isEditing.value ? sprintId.value : selectedDocument.value?.sprintId || '';
  if (!id) return null;
  return sprintMap.value[id] || ws.sprints.find((s) => s.id === id) || null;
});

const allLinkedWorkItems = computed<Issue[]>(() => {
  const map = new Map<string, Issue>();
  if (activeEpic.value) {
    map.set(activeEpic.value.id, activeEpic.value);
  }
  for (const iss of renderedDocument.value.referencedIssues) {
    map.set(iss.id, iss);
  }
  return Array.from(map.values());
});

const canSave = computed(
  () => Boolean(title.value.trim()) && !isSaving.value && (isNewDocument.value || isDirty.value),
);

interface DocumentListEntry {
  doc: ProjectDocument;
  preview: string;
  bodyMatchSnippet: string | null;
  epicKey: string | null;
  sprintName: string | null;
}

const filteredDocumentEntries = computed<DocumentListEntry[]>(() => {
  const query = searchQuery.value.trim().toLocaleLowerCase();
  const entries: DocumentListEntry[] = [];

  for (const doc of projectDocuments.value) {
    if (categoryFilter.value !== 'all' && doc.category !== categoryFilter.value) {
      continue;
    }
    const meta = getDocumentSummaryMeta(doc);
    const linkedEpic = doc.epicId ? epicMap.value[doc.epicId] : null;
    const linkedSprint = doc.sprintId ? sprintMap.value[doc.sprintId] : null;
    const epicSearch = linkedEpic ? `${linkedEpic.key} ${linkedEpic.title}`.toLocaleLowerCase() : '';
    const sprintSearch = linkedSprint ? linkedSprint.name.toLocaleLowerCase() : '';

    if (query) {
      const matched =
        meta.searchText.includes(query) ||
        epicSearch.includes(query) ||
        sprintSearch.includes(query);
      if (!matched) continue;
    }

    const titleHit = !query || doc.title.toLocaleLowerCase().includes(query);
    const bodyMatchSnippet = !titleHit ? buildSearchSnippet(doc.content, query, 28) : null;

    entries.push({
      doc,
      preview: meta.preview,
      bodyMatchSnippet,
      epicKey: linkedEpic?.key || null,
      sprintName: linkedSprint?.name || null,
    });
  }

  entries.sort((a, b) => {
    if (a.doc.isPinned !== b.doc.isPinned) {
      return a.doc.isPinned ? -1 : 1;
    }
    if (sortMode.value === 'created') {
      return b.doc.createdAt.localeCompare(a.doc.createdAt);
    }
    if (sortMode.value === 'title') {
      return a.doc.title.localeCompare(b.doc.title, prefs.locale);
    }
    return b.doc.updatedAt.localeCompare(a.doc.updatedAt);
  });

  return entries;
});

const isLeftSidebarVisible = computed(() => !sidebarCollapsed.value && !immersiveMode.value);
const isRightTocVisible = computed(
  () => showToc.value && !immersiveMode.value && !splitPreview.value && renderedDocument.value.toc.length > 0,
);

function categoryLabel(value: ProjectDocumentCategory): string {
  return prefs.t.documents.categories[value];
}

function toggleLeftSidebar() {
  if (immersiveMode.value) {
    immersiveMode.value = false;
    sidebarCollapsed.value = false;
  } else {
    sidebarCollapsed.value = !sidebarCollapsed.value;
  }
  localStorage.setItem('taskstracer.docs.sidebarCollapsed', sidebarCollapsed.value ? '1' : '0');
}

function toggleWideLayout() {
  wideLayout.value = !wideLayout.value;
  localStorage.setItem('taskstracer.docs.wideLayout', wideLayout.value ? '1' : '0');
}

function toggleTocPanel() {
  if (immersiveMode.value) immersiveMode.value = false;
  showToc.value = !showToc.value;
  localStorage.setItem('taskstracer.docs.showToc', showToc.value ? '1' : '0');
}

function toggleImmersiveMode() {
  immersiveMode.value = !immersiveMode.value;
}

function resetDraft() {
  selectedDocumentId.value = null;
  title.value = '';
  category.value = 'project_info';
  content.value = '';
  epicId.value = '';
  sprintId.value = '';
  isPinned.value = false;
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
  epicId.value = document.epicId || '';
  sprintId.value = document.sprintId || '';
  isPinned.value = document.isPinned;
  savedSnapshot.value = currentSnapshot.value;
  isNewDocument.value = false;
  isEditing.value = false;
  confirmDelete.value = false;
  if (docScrollContainer.value) {
    docScrollContainer.value.scrollTop = 0;
  }
  void nextTick(() => updateActiveHeadingOnScroll());
}

function syncTitleHeight() {
  const editor = titleEditor.value;
  if (!editor) return;
  editor.style.height = 'auto';
  editor.style.height = `${editor.scrollHeight}px`;
}

async function focusTitleEditor() {
  await nextTick();
  const editor = titleEditor.value;
  if (!editor) return;
  syncTitleHeight();
  editor.focus();
  const end = editor.value.length;
  editor.setSelectionRange(end, end);
}

function handleTitleInput(event: Event) {
  const editor = event.currentTarget as HTMLTextAreaElement;
  if ((event as InputEvent).isComposing) {
    syncTitleHeight();
    return;
  }
  const rawValue = editor.value;
  if (/[\r\n]/.test(rawValue)) {
    const selectionStart = editor.selectionStart ?? rawValue.length;
    const beforeCursor = rawValue.slice(0, selectionStart).replace(/\r\n?|\n/g, ' ');
    const sanitized = rawValue.replace(/\r\n?|\n/g, ' ');
    editor.value = sanitized;
    title.value = sanitized;
    editor.setSelectionRange(beforeCursor.length, beforeCursor.length);
  }
  syncTitleHeight();
}

function handleTitleKeydown(event: KeyboardEvent) {
  if (event.isComposing || event.keyCode === 229) return;
  if (event.key === 'Enter') {
    event.preventDefault();
    markdownEditor.value?.focus();
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
    event.preventDefault();
    if (canSave.value) void saveDocument();
  }
}

async function beginEditing() {
  isEditing.value = true;
  await focusTitleEditor();
}

function insertMarkdown(before: string, after = '', placeholder = '') {
  markdownEditor.value?.insertText(before, after, placeholder);
}

function prefixMarkdownLines(prefix: string) {
  markdownEditor.value?.prefixLines(prefix);
}

function computePopoverLeft(button: HTMLElement | null, picker: HTMLElement | null): number {
  const container = markdownToolbarContainer.value;
  if (!container || !button || !picker) return 0;
  const containerRect = container.getBoundingClientRect();
  const buttonRect = button.getBoundingClientRect();
  const minLeft = 8 - containerRect.left;
  const maxLeft = window.innerWidth - picker.offsetWidth - 8 - containerRect.left;
  const leftAligned = buttonRect.left - containerRect.left;
  const rightAligned = buttonRect.right - containerRect.left - picker.offsetWidth;
  const preferred =
    buttonRect.left + picker.offsetWidth > window.innerWidth - 8 ? rightAligned : leftAligned;
  return Math.max(minLeft, Math.min(preferred, maxLeft));
}

async function toggleEmojiPicker() {
  issuePickerOpen.value = false;
  emojiPickerOpen.value = !emojiPickerOpen.value;
  if (!emojiPickerOpen.value) return;
  await nextTick();
  emojiPickerLeft.value = computePopoverLeft(emojiButton.value, emojiPicker.value);
}

async function toggleIssuePicker() {
  emojiPickerOpen.value = false;
  issuePickerOpen.value = !issuePickerOpen.value;
  if (!issuePickerOpen.value) return;
  issuePickerQuery.value = '';
  await nextTick();
  issuePickerLeft.value = computePopoverLeft(issueRefButton.value, issueRefPicker.value);
  issueRefSearchInput.value?.focus();
}

function insertIssueReference(issueKey: string) {
  insertMarkdown('', ' ', `#${issueKey}`);
  issuePickerOpen.value = false;
}

function closePopoversOnOutsidePointer(event: PointerEvent) {
  if (!(event.target instanceof Node)) return;
  if (
    emojiPickerOpen.value &&
    !emojiButton.value?.contains(event.target) &&
    !emojiPicker.value?.contains(event.target)
  ) {
    emojiPickerOpen.value = false;
  }
  if (
    issuePickerOpen.value &&
    !issueRefButton.value?.contains(event.target) &&
    !issueRefPicker.value?.contains(event.target)
  ) {
    issuePickerOpen.value = false;
  }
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
    const first = projectDocuments.value[0];
    if (first) openDocument(first);
    else resetDraft();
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
        epicId: epicId.value || null,
        sprintId: sprintId.value || null,
        isPinned: isPinned.value,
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
        epicId: epicId.value,
        sprintId: sprintId.value,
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
  if (document.id === selectedDocumentId.value && !isNewDocument.value) return;
  if (isDirty.value && Boolean(title.value.trim()) && !(await saveDocument())) return;
  openDocument(document);
}

async function startNewDocument(draft?: PendingDocumentDraft) {
  if (isDirty.value && Boolean(title.value.trim()) && !(await saveDocument())) return;
  selectedDocumentId.value = null;
  title.value = draft?.title || '';
  category.value = draft?.category || 'project_info';
  content.value = draft?.initialContent || '';
  epicId.value = draft?.epicId || '';
  sprintId.value = draft?.sprintId || '';
  isPinned.value = false;
  savedSnapshot.value = currentSnapshot.value;
  isNewDocument.value = true;
  isEditing.value = true;
  confirmDelete.value = false;
  await focusTitleEditor();
}

async function handlePinToggle(doc: ProjectDocument, event?: Event) {
  event?.stopPropagation();
  const updated = await ws.togglePinProjectDocument(doc.id);
  if (updated && selectedDocumentId.value === updated.id) {
    isPinned.value = updated.isPinned;
  }
}

async function deleteCurrentDocument() {
  if (!selectedDocumentId.value) return;
  const deleted = await ws.deleteProjectDocument(selectedDocumentId.value);
  if (deleted) {
    const next = projectDocuments.value[0];
    if (next) openDocument(next);
    else resetDraft();
  }
}

function scrollToHeading(headingId: string) {
  const container = docScrollContainer.value;
  if (!container) return;
  const target = container.querySelector<HTMLElement>(`#${CSS.escape(headingId)}`);
  if (!target) return;
  activeHeadingId.value = headingId;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  target.scrollIntoView({ behavior: reducedMotion ? 'auto' : 'smooth', block: 'start' });
}

function updateActiveHeadingOnScroll() {
  const container = docScrollContainer.value;
  const tocItems = renderedDocument.value.toc;
  if (!container || tocItems.length === 0) {
    activeHeadingId.value = '';
    return;
  }

  const containerTop = container.getBoundingClientRect().top;
  let currentId = tocItems[0].id;
  for (const item of tocItems) {
    const el = container.querySelector<HTMLElement>(`#${CSS.escape(item.id)}`);
    if (!el) continue;
    const offset = el.getBoundingClientRect().top - containerTop;
    if (offset <= 76) {
      currentId = item.id;
    } else {
      break;
    }
  }
  activeHeadingId.value = currentId;
}

function handleArticleClick(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  if (!target) return;

  // 0. Links -> system browser (external) or in-page heading scroll (#anchor)
  const anchor = target.closest<HTMLAnchorElement>('a[href]');
  if (anchor) {
    const href = anchor.getAttribute('href') || '';
    event.preventDefault();
    if (href.startsWith('#')) {
      const id = decodeURIComponent(href.slice(1));
      const container = anchor.closest('article') || docScrollContainer.value;
      const headingEl = id ? container?.querySelector<HTMLElement>(`#${CSS.escape(id)}`) : null;
      headingEl?.scrollIntoView({
        behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth',
        block: 'start',
      });
      return;
    }
    void openExternalLink(href).catch((err) => {
      console.error('Failed to open external link:', err);
      ws.pushToast(prefs.t.issue.richTextLinkOpenError, 'error');
    });
    return;
  }

  // 1. Inline #Issue pill -> open IssueDetailDrawer
  const issueButton = target.closest<HTMLElement>('[data-issue-id]');
  if (issueButton?.dataset.issueId) {
    event.preventDefault();
    void ws.openIssueDetail(issueButton.dataset.issueId);
    return;
  }

  // 2. Code block copy button
  const copyButton = target.closest<HTMLButtonElement>('[data-copy-code]');
  if (copyButton) {
    event.preventDefault();
    const codeText = copyButton.closest('.doc-code-block')?.querySelector('pre code')?.textContent || '';
    void navigator.clipboard?.writeText(codeText).then(() => {
      copyButton.textContent = prefs.t.documents.codeCopied;
      copyButton.classList.add('is-copied');
      window.setTimeout(() => {
        copyButton.textContent = prefs.t.documents.copyCode;
        copyButton.classList.remove('is-copied');
      }, 1500);
    });
    return;
  }

  // 3. Zoomable image -> open Lightbox
  if (target instanceof HTMLImageElement && target.classList.contains('doc-zoomable-image')) {
    event.preventDefault();
    resetImageZoom();
    previewImage.value = { src: target.currentSrc || target.src, alt: target.alt };
  }
}

function resetImageZoom() {
  imageZoom.value = 1;
  imageOffsetX.value = 0;
  imageOffsetY.value = 0;
}

function zoomPreviewImage(event: WheelEvent) {
  const viewport = event.currentTarget;
  if (!(viewport instanceof HTMLElement)) return;
  const nextZoom = Math.min(5, Math.max(1, imageZoom.value * Math.exp(-event.deltaY * 0.0015)));
  if (nextZoom === imageZoom.value) return;
  const bounds = viewport.getBoundingClientRect();
  const cursorX = event.clientX - (bounds.left + bounds.width / 2);
  const cursorY = event.clientY - (bounds.top + bounds.height / 2);
  const zoomRatio = nextZoom / imageZoom.value;
  imageOffsetX.value = cursorX + (imageOffsetX.value - cursorX) * zoomRatio;
  imageOffsetY.value = cursorY + (imageOffsetY.value - cursorY) * zoomRatio;
  imageZoom.value = nextZoom;
}

function closeImagePreview() {
  previewImage.value = null;
  resetImageZoom();
}

function handlePreviewKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    closeImagePreview();
  }
}

watch(previewImage, async (image) => {
  if (image) {
    window.addEventListener('keydown', handlePreviewKeydown, true);
    await nextTick();
    previewCloseButton.value?.focus();
  } else {
    window.removeEventListener('keydown', handlePreviewKeydown, true);
  }
});

function formatDate(value: string): string {
  return new Date(value).toLocaleString(prefs.locale, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function formatShortDate(value: string): string {
  return new Date(value).toLocaleDateString(prefs.locale, {
    month: 'short',
    day: 'numeric',
  });
}

watch(
  () => ws.currentProjectId,
  () => {
    searchQuery.value = '';
    categoryFilter.value = 'all';
    if (ws.targetDocumentId || ws.pendingDocumentDraft) return;
    const first = projectDocuments.value[0];
    if (first) openDocument(first);
    else resetDraft();
  },
);

watch(
  () => [ws.activeView, ws.targetDocumentId, ws.pendingDocumentDraft] as const,
  ([view, targetId, draft]) => {
    if (view !== 'documents') return;

    if (draft) {
      const captured = { ...draft };
      ws.pendingDocumentDraft = null;
      void startNewDocument(captured);
      return;
    }

    if (targetId) {
      ws.targetDocumentId = null;
      const targetDoc = projectDocuments.value.find((d) => d.id === targetId);
      if (targetDoc) {
        openDocument(targetDoc);
        return;
      }
    }

    if (!selectedDocumentId.value && !isNewDocument.value) {
      const firstDocument = projectDocuments.value[0];
      if (firstDocument) openDocument(firstDocument);
    }
  },
  { immediate: true },
);

watch(
  () => renderedDocument.value.toc,
  () => {
    void nextTick(() => updateActiveHeadingOnScroll());
  },
);

let titleResizeObserver: ResizeObserver | null = null;

watch(
  [title, isEditing],
  ([, editing]) => {
    if (!editing) {
      emojiPickerOpen.value = false;
      issuePickerOpen.value = false;
    } else {
      syncTitleHeight();
    }
  },
  { flush: 'post' },
);

watch(titleEditor, (editor) => {
  titleResizeObserver?.disconnect();
  titleResizeObserver = null;
  if (!editor || typeof ResizeObserver === 'undefined') return;
  titleResizeObserver = new ResizeObserver(() => syncTitleHeight());
  titleResizeObserver.observe(editor);
});

onMounted(() => document.addEventListener('pointerdown', closePopoversOnOutsidePointer));
onBeforeUnmount(() => {
  titleResizeObserver?.disconnect();
  window.removeEventListener('keydown', handlePreviewKeydown, true);
  document.removeEventListener('pointerdown', closePopoversOnOutsidePointer);
});
</script>

<template>
  <div class="flex h-full min-h-0 bg-white dark:bg-[#080C19]">
    <!-- Left Document List Sidebar (Collapsible for Immersive Layout) -->
    <aside
      v-if="isLeftSidebarVisible"
      class="flex w-76 shrink-0 flex-col border-r border-slate-200 bg-white dark:border-slate-800 dark:bg-[#0E1223]"
    >
      <div class="border-b border-slate-200 p-3.5 dark:border-slate-800">
        <div class="flex items-center justify-between gap-2">
          <div class="min-w-0">
            <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.documents.title }}</h2>
            <p class="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
              {{ filteredDocumentEntries.length }}/{{ projectDocuments.length }} · {{ prefs.t.documents.allDocuments }}
            </p>
          </div>
          <div class="flex items-center gap-1.5 shrink-0">
            <button
              type="button"
              :aria-label="prefs.t.documents.collapseSidebar"
              :title="prefs.t.documents.collapseSidebar"
              class="inline-flex h-8 w-8 items-center justify-center rounded-lg border border-slate-200 text-slate-500 transition-colors hover:bg-slate-100 hover:text-slate-800 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-100"
              @click="toggleLeftSidebar"
            >
              <PanelLeftClose class="h-4 w-4" aria-hidden="true" />
            </button>
            <button
              type="button"
              :aria-label="prefs.t.documents.newDocument"
              :title="prefs.t.documents.newDocument"
              class="inline-flex h-8 w-8 items-center justify-center rounded-lg bg-blue-600 text-white transition-colors hover:bg-blue-700"
              @click="startNewDocument()"
            >
              <FilePlus2 class="h-4 w-4" aria-hidden="true" />
            </button>
          </div>
        </div>

        <!-- Full-text Search Input -->
        <label class="relative mt-3 block">
          <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" aria-hidden="true" />
          <input
            v-model="searchQuery"
            type="search"
            :aria-label="prefs.t.documents.search"
            :placeholder="prefs.t.documents.search"
            class="w-full rounded-lg border border-slate-200 bg-slate-50 py-1.5 pl-8 pr-3 text-xs text-slate-800 outline-none transition-colors focus:border-blue-500 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100"
          />
        </label>

        <!-- Category Filter & Sort Row -->
        <div class="mt-2 grid grid-cols-2 gap-1.5">
          <label class="block min-w-0">
            <span class="sr-only">{{ prefs.t.documents.category }}</span>
            <select
              v-model="categoryFilter"
              class="w-full truncate rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-[11px] text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="all">{{ prefs.t.documents.categories.all }}</option>
              <option v-for="item in categories" :key="item" :value="item">{{ categoryLabel(item) }}</option>
            </select>
          </label>
          <label class="relative block min-w-0">
            <span class="sr-only">{{ prefs.t.documents.sortBy }}</span>
            <ArrowUpDown class="pointer-events-none absolute left-2 top-1/2 h-3 w-3 -translate-y-1/2 text-slate-400" aria-hidden="true" />
            <select
              v-model="sortMode"
              class="w-full truncate rounded-lg border border-slate-200 bg-white py-1.5 pl-6 pr-2 text-[11px] text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <option value="updated">{{ prefs.t.documents.sortUpdated }}</option>
              <option value="created">{{ prefs.t.documents.sortCreated }}</option>
              <option value="title">{{ prefs.t.documents.sortTitle }}</option>
            </select>
          </label>
        </div>
      </div>

      <!-- Memoized High-Performance Document List -->
      <div class="min-h-0 flex-1 overflow-y-auto p-2">
        <div
          v-for="entry in filteredDocumentEntries"
          :key="entry.doc.id"
          v-memo="[
            entry.doc.id,
            entry.doc.updatedAt,
            entry.doc.isPinned,
            entry.doc.category,
            entry.epicKey,
            entry.sprintName,
            entry.bodyMatchSnippet,
            selectedDocumentId === entry.doc.id,
            selectedDocumentId === entry.doc.id && isDirty,
          ]"
          role="button"
          tabindex="0"
          :aria-current="selectedDocumentId === entry.doc.id ? 'page' : undefined"
          :class="[
            'group mb-1 w-full cursor-pointer rounded-lg border p-2.5 text-left transition-colors',
            selectedDocumentId === entry.doc.id
              ? 'border-blue-200 bg-blue-50/90 dark:border-blue-900/70 dark:bg-blue-950/40'
              : 'border-transparent hover:bg-slate-50 dark:hover:bg-slate-800/60',
          ]"
          @click="selectDocument(entry.doc)"
          @keydown.enter.prevent="selectDocument(entry.doc)"
          @keydown.space.prevent="selectDocument(entry.doc)"
        >
          <div class="flex items-center justify-between gap-1.5">
            <div class="flex min-w-0 items-center gap-1.5">
              <FileText class="h-3.5 w-3.5 shrink-0 text-blue-500" aria-hidden="true" />
              <span class="truncate text-xs font-semibold text-slate-800 dark:text-slate-100">
                {{ entry.doc.title }}
              </span>
              <span
                v-if="entry.doc.id === selectedDocumentId && isDirty"
                class="h-1.5 w-1.5 shrink-0 rounded-full bg-amber-500"
                :title="prefs.t.documents.unsaved"
              />
            </div>
            <button
              type="button"
              :aria-label="entry.doc.isPinned ? prefs.t.documents.unpinDocument : prefs.t.documents.pinDocument"
              :title="entry.doc.isPinned ? prefs.t.documents.unpinDocument : prefs.t.documents.pinDocument"
              :class="[
                'inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-md transition-opacity',
                entry.doc.isPinned
                  ? 'text-amber-500 opacity-100 hover:bg-amber-100/70 dark:hover:bg-amber-950/50'
                  : 'text-slate-400 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 hover:bg-slate-200/70 dark:hover:bg-slate-700',
              ]"
              @click="handlePinToggle(entry.doc, $event)"
            >
              <Pin class="h-3 w-3" aria-hidden="true" />
            </button>
          </div>

          <div class="mt-1.5 flex flex-wrap items-center gap-1.5 pl-5 text-[10px]">
            <span class="inline-flex items-center gap-1 font-medium text-slate-500 dark:text-slate-400">
              <span class="h-1.5 w-1.5 rounded-full" :class="categoryBadgeStyles[entry.doc.category].dot" />
              {{ categoryLabel(entry.doc.category) }}
            </span>
            <span class="text-slate-300 dark:text-slate-600">·</span>
            <span class="text-slate-400 dark:text-slate-500">{{ formatShortDate(entry.doc.updatedAt) }}</span>
            <span
              v-if="entry.epicKey"
              class="rounded bg-purple-50 px-1.5 py-0.2 font-mono font-semibold text-purple-700 dark:bg-purple-950/60 dark:text-purple-300"
            >
              {{ entry.epicKey }}
            </span>
            <span
              v-if="entry.sprintName"
              class="max-w-24 truncate rounded bg-blue-50 px-1.5 py-0.2 font-medium text-blue-700 dark:bg-blue-950/60 dark:text-blue-300"
            >
              {{ entry.sprintName }}
            </span>
          </div>

          <p v-if="entry.bodyMatchSnippet" class="mt-1 line-clamp-2 pl-5 text-[11px] text-blue-600 dark:text-blue-400">
            <span class="mr-1 rounded bg-blue-100 px-1 py-0.2 text-[9px] font-semibold dark:bg-blue-950">
              {{ prefs.t.documents.bodyMatched }}
            </span>
            {{ entry.bodyMatchSnippet }}
          </p>
          <p v-else class="mt-1 truncate pl-5 text-[11px] text-slate-400 dark:text-slate-500">
            {{ entry.preview || prefs.t.documents.untitled }}
          </p>
        </div>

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
          v-else-if="filteredDocumentEntries.length === 0 && !isNewDocument"
          class="px-4 py-8 text-center text-xs text-slate-500 dark:text-slate-400"
        >
          {{ prefs.t.documents.noResults }}
        </p>
      </div>
    </aside>

    <!-- Center Document Workspace + Right Floating TOC -->
    <section class="flex min-w-0 flex-1 flex-col bg-white dark:bg-[#080C19]">
      <template v-if="selectedDocument || isNewDocument">
        <!-- Document Top Bar -->
        <header class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-5 py-2.5 dark:border-slate-800 dark:bg-[#0E1223]">
          <div class="flex min-w-0 items-center gap-2 text-[11px] text-slate-500 dark:text-slate-400">
            <button
              v-if="!isLeftSidebarVisible"
              type="button"
              :aria-label="prefs.t.documents.expandSidebar"
              :title="prefs.t.documents.expandSidebar"
              class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-slate-200 text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
              @click="toggleLeftSidebar"
            >
              <PanelLeftOpen class="h-3.5 w-3.5" aria-hidden="true" />
            </button>
            <span class="font-mono font-semibold text-slate-600 dark:text-slate-300">{{ ws.currentProject?.key }}</span>
            <span aria-hidden="true">/</span>
            <span>{{ prefs.t.documents.title }}</span>
            <span aria-hidden="true">/</span>
            <span class="truncate font-medium text-slate-700 dark:text-slate-200">
              {{ title || prefs.t.documents.untitled }}
            </span>
            <span
              v-if="isDirty"
              class="ml-1 shrink-0 rounded-full bg-amber-100 px-2 py-0.5 font-medium text-amber-700 dark:bg-amber-950/50 dark:text-amber-300"
            >
              {{ prefs.t.documents.unsaved }}
            </span>
          </div>

          <div class="flex items-center gap-1.5">
            <!-- Layout & Reading Controls -->
            <button
              v-if="selectedDocument && !isEditing"
              type="button"
              :aria-label="selectedDocument.isPinned ? prefs.t.documents.unpinDocument : prefs.t.documents.pinDocument"
              :title="selectedDocument.isPinned ? prefs.t.documents.unpinDocument : prefs.t.documents.pinDocument"
              :class="[
                'inline-flex h-8 w-8 items-center justify-center rounded-lg border transition-colors',
                selectedDocument.isPinned
                  ? 'border-amber-200 bg-amber-50 text-amber-600 dark:border-amber-800/70 dark:bg-amber-950/40 dark:text-amber-400'
                  : 'border-slate-200 text-slate-500 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800',
              ]"
              @click="handlePinToggle(selectedDocument)"
            >
              <Pin class="h-3.5 w-3.5" aria-hidden="true" />
            </button>

            <button
              v-if="isEditing"
              type="button"
              :aria-label="splitPreview ? prefs.t.documents.closeSplitPreview : prefs.t.documents.splitPreview"
              :title="splitPreview ? prefs.t.documents.closeSplitPreview : prefs.t.documents.splitPreview"
              :aria-pressed="splitPreview"
              :class="[
                'inline-flex h-8 items-center gap-1.5 rounded-lg border px-2.5 text-xs font-medium transition-colors',
                splitPreview
                  ? 'border-blue-200 bg-blue-50 text-blue-700 dark:border-blue-800 dark:bg-blue-950/50 dark:text-blue-300'
                  : 'border-slate-200 text-slate-600 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800',
              ]"
              @click="splitPreview = !splitPreview"
            >
              <Columns2 class="h-3.5 w-3.5" aria-hidden="true" />
              <span class="hidden sm:inline">{{ prefs.t.documents.splitPreview }}</span>
            </button>

            <button
              v-if="!splitPreview && renderedDocument.toc.length > 0"
              type="button"
              :aria-label="prefs.t.documents.toggleToc"
              :title="prefs.t.documents.toggleToc"
              :aria-pressed="isRightTocVisible"
              :class="[
                'hidden xl:inline-flex h-8 w-8 items-center justify-center rounded-lg border transition-colors',
                isRightTocVisible
                  ? 'border-blue-200 bg-blue-50 text-blue-600 dark:border-blue-800 dark:bg-blue-950/50 dark:text-blue-400'
                  : 'border-slate-200 text-slate-500 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800',
              ]"
              @click="toggleTocPanel"
            >
              <ListTree class="h-3.5 w-3.5" aria-hidden="true" />
            </button>

            <button
              type="button"
              :aria-label="wideLayout ? prefs.t.documents.standardLayout : prefs.t.documents.wideLayout"
              :title="wideLayout ? prefs.t.documents.standardLayout : prefs.t.documents.wideLayout"
              :aria-pressed="wideLayout"
              :class="[
                'hidden lg:inline-flex h-8 px-2 items-center justify-center rounded-lg border text-[11px] font-semibold transition-colors',
                wideLayout
                  ? 'border-blue-200 bg-blue-50 text-blue-600 dark:border-blue-800 dark:bg-blue-950/50 dark:text-blue-300'
                  : 'border-slate-200 text-slate-500 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800',
              ]"
              @click="toggleWideLayout"
            >
              {{ wideLayout ? 'W+' : 'W' }}
            </button>

            <button
              type="button"
              :aria-label="immersiveMode ? prefs.t.documents.exitImmersive : prefs.t.documents.enterImmersive"
              :title="immersiveMode ? prefs.t.documents.exitImmersive : prefs.t.documents.enterImmersive"
              :aria-pressed="immersiveMode"
              :class="[
                'inline-flex h-8 w-8 items-center justify-center rounded-lg border transition-colors',
                immersiveMode
                  ? 'border-blue-200 bg-blue-50 text-blue-600 dark:border-blue-800 dark:bg-blue-950/50 dark:text-blue-400'
                  : 'border-slate-200 text-slate-500 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800',
              ]"
              @click="toggleImmersiveMode"
            >
              <Minimize2 v-if="immersiveMode" class="h-3.5 w-3.5" aria-hidden="true" />
              <Maximize2 v-else class="h-3.5 w-3.5" aria-hidden="true" />
            </button>

            <span class="mx-0.5 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />

            <!-- Document CRUD Actions -->
            <template v-if="confirmDelete">
              <span role="alert" class="text-xs text-rose-600 dark:text-rose-400">
                {{ prefs.t.documents.confirmDelete }}
              </span>
              <button
                type="button"
                class="rounded-lg border border-slate-200 px-3 py-1.5 text-xs dark:border-slate-700"
                @click="confirmDelete = false"
              >
                {{ prefs.t.documents.cancel }}
              </button>
              <button
                type="button"
                class="rounded-lg bg-rose-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-700"
                @click="deleteCurrentDocument"
              >
                {{ prefs.t.documents.confirm }}
              </button>
            </template>
            <template v-else>
              <button
                v-if="selectedDocument"
                type="button"
                class="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-rose-600 transition-colors hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/30"
                @click="confirmDelete = true"
              >
                <Trash2 class="h-3.5 w-3.5" aria-hidden="true" />
                <span class="hidden sm:inline">{{ prefs.t.documents.delete }}</span>
              </button>
              <button
                v-if="selectedDocument && !isEditing"
                type="button"
                class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
                @click="beginEditing"
              >
                <Pencil class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.edit }}
              </button>
              <button
                v-if="isEditing"
                type="button"
                class="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 transition-colors hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                @click="cancelEditing"
              >
                <X class="h-3.5 w-3.5" aria-hidden="true" />
                {{ prefs.t.documents.cancelEditing }}
              </button>
              <button
                v-if="isEditing"
                type="button"
                :disabled="!canSave"
                class="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-blue-700 disabled:cursor-not-allowed disabled:opacity-50"
                @click="saveDocument"
              >
                {{ isSaving ? prefs.t.documents.saving : prefs.t.documents.save }}
              </button>
            </template>
          </div>
        </header>

        <!-- Main Body + Right Sticky TOC Rail -->
        <div class="flex min-h-0 flex-1 overflow-hidden">
          <div
            ref="docScrollContainer"
            class="min-h-0 flex-1 overflow-y-auto px-6 py-7"
            @scroll.passive="updateActiveHeadingOnScroll"
          >
            <div
              :class="[
                'mx-auto flex w-full flex-col gap-5 transition-[max-width] duration-200',
                splitPreview && isEditing
                  ? 'max-w-7xl'
                  : wideLayout || immersiveMode
                    ? 'max-w-6xl'
                    : 'max-w-4xl',
              ]"
            >
              <!-- Document Title -->
              <textarea
                v-if="isEditing"
                ref="titleEditor"
                v-model="title"
                rows="1"
                :aria-label="prefs.t.documents.titlePlaceholder"
                :placeholder="prefs.t.documents.titlePlaceholder"
                class="document-title block w-full resize-none overflow-hidden border-0 bg-transparent p-0 text-3xl font-bold tracking-tight text-slate-900 placeholder:text-slate-400 focus:outline-none dark:text-slate-100 dark:placeholder:text-slate-500"
                @input="handleTitleInput"
                @keydown="handleTitleKeydown"
              />
              <h1
                v-else
                class="document-title w-full text-3xl font-bold tracking-tight text-slate-900 dark:text-slate-100"
                @dblclick="beginEditing"
              >
                {{ title || prefs.t.documents.untitled }}
              </h1>

              <!-- Metadata & Agile Linkage Bar (Category + Epic + Sprint + Stats) -->
              <div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-slate-200 pb-4 text-[11px] text-slate-500 dark:border-slate-800 dark:text-slate-400">
                <template v-if="isEditing">
                  <label class="inline-flex items-center gap-1.5">
                    <span class="font-medium">{{ prefs.t.documents.category }}</span>
                    <select
                      v-model="category"
                      class="rounded-md border border-slate-200 bg-slate-50 px-2 py-1 text-xs text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                    >
                      <option v-for="item in categories" :key="item" :value="item">{{ categoryLabel(item) }}</option>
                    </select>
                  </label>

                  <label class="inline-flex items-center gap-1.5">
                    <Zap class="h-3.5 w-3.5 text-purple-500" aria-hidden="true" />
                    <span class="font-medium">{{ prefs.t.documents.linkedEpic }}</span>
                    <select
                      v-model="epicId"
                      class="max-w-52 truncate rounded-md border border-slate-200 bg-slate-50 px-2 py-1 text-xs text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                    >
                      <option value="">{{ prefs.t.documents.noLinkedEpic }}</option>
                      <option v-for="ep in ws.projectEpics" :key="ep.id" :value="ep.id">
                        {{ ep.key }} · {{ ep.title }}
                      </option>
                    </select>
                  </label>

                  <label class="inline-flex items-center gap-1.5">
                    <Calendar class="h-3.5 w-3.5 text-blue-500" aria-hidden="true" />
                    <span class="font-medium">{{ prefs.t.documents.linkedSprint }}</span>
                    <select
                      v-model="sprintId"
                      class="max-w-52 truncate rounded-md border border-slate-200 bg-slate-50 px-2 py-1 text-xs text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
                    >
                      <option value="">{{ prefs.t.documents.noLinkedSprint }}</option>
                      <option v-for="sp in ws.projectSprints" :key="sp.id" :value="sp.id">
                        {{ sp.name }} ({{ prefs.t.sprintStatus[sp.status] }})
                      </option>
                    </select>
                  </label>
                </template>

                <template v-else>
                  <span
                    class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 font-medium"
                    :class="categoryBadgeStyles[category].badge"
                  >
                    <span class="h-1.5 w-1.5 rounded-full" :class="categoryBadgeStyles[category].dot" />
                    {{ categoryLabel(category) }}
                  </span>

                  <!-- Interactive Linked Epic Badge -->
                  <button
                    v-if="activeEpic"
                    type="button"
                    class="inline-flex max-w-xs items-center gap-1.5 rounded-full border border-purple-200 bg-purple-50 px-2.5 py-0.5 font-medium text-purple-800 transition-colors hover:bg-purple-100 dark:border-purple-800/70 dark:bg-purple-950/50 dark:text-purple-300 dark:hover:bg-purple-900/50"
                    @click="ws.openIssueDetail(activeEpic.id)"
                  >
                    <Zap class="h-3 w-3 shrink-0 text-purple-600 dark:text-purple-400" aria-hidden="true" />
                    <span class="font-mono font-bold">{{ activeEpic.key }}</span>
                    <span class="truncate">{{ activeEpic.title }}</span>
                    <span
                      v-if="activeEpicProgress"
                      class="rounded bg-purple-200/70 px-1 text-[10px] font-semibold dark:bg-purple-900"
                    >
                      {{ activeEpicProgress }}
                    </span>
                  </button>

                  <!-- Interactive Linked Sprint Badge -->
                  <button
                    v-if="activeSprint"
                    type="button"
                    class="inline-flex max-w-xs items-center gap-1.5 rounded-full border border-blue-200 bg-blue-50 px-2.5 py-0.5 font-medium text-blue-800 transition-colors hover:bg-blue-100 dark:border-blue-800/70 dark:bg-blue-950/50 dark:text-blue-300 dark:hover:bg-blue-900/50"
                    @click="ws.activeView = 'backlog'"
                  >
                    <Calendar class="h-3 w-3 shrink-0 text-blue-600 dark:text-blue-400" aria-hidden="true" />
                    <span class="truncate">{{ activeSprint.name }}</span>
                    <span class="rounded bg-blue-200/70 px-1 text-[10px] font-semibold dark:bg-blue-900">
                      {{ prefs.t.sprintStatus[activeSprint.status] }}
                    </span>
                  </button>
                </template>

                <span v-if="selectedDocument" class="inline-flex items-center gap-1.5">
                  <Clock3 class="h-3.5 w-3.5" aria-hidden="true" />
                  {{ prefs.t.documents.updatedAt }} {{ formatDate(selectedDocument.updatedAt) }}
                </span>
                <span v-if="selectedDocument?.authorId">
                  {{ prefs.t.documents.author }}: {{ ws.memberMap[selectedDocument.authorId]?.name || selectedDocument.authorId }}
                </span>
                <span>
                  {{ readingStats.units }}{{ prefs.t.documents.charsUnit }} · {{ readingStats.minutes }} {{ prefs.t.documents.minutesRead }}
                </span>
              </div>

              <!-- Editing Mode: Sticky Body Toolbar + Editor (+ Optional Live Split Preview) -->
              <template v-if="isEditing">
                <div
                  ref="markdownToolbarContainer"
                  class="sticky -top-7 z-10 -mx-6 border-b border-slate-200 bg-white/95 backdrop-blur-xs dark:border-slate-700 dark:bg-[#080C19]/95"
                >
                  <div
                    class="flex flex-nowrap items-center gap-1 overflow-x-auto px-6 py-1.5"
                    role="toolbar"
                    :aria-label="prefs.t.documents.markdownToolbar"
                  >
                    <span class="mr-1.5 shrink-0 px-1.5 text-[10px] font-semibold uppercase tracking-wider text-slate-400">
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
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.heading2"
                      :title="prefs.t.documents.heading2"
                      @click="prefixMarkdownLines('## ')"
                    >
                      <Heading2 class="h-4 w-4" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.heading3"
                      :title="prefs.t.documents.heading3"
                      @click="prefixMarkdownLines('### ')"
                    >
                      <Heading3 class="h-4 w-4" aria-hidden="true" />
                    </button>
                    <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.bold"
                      :title="`${prefs.t.documents.bold} (Ctrl/⌘+B)`"
                      @click="insertMarkdown('**', '**', prefs.t.documents.boldPlaceholder)"
                    >
                      <Bold class="h-4 w-4" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.italic"
                      :title="`${prefs.t.documents.italic} (Ctrl/⌘+I)`"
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
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.codeBlock"
                      :title="prefs.t.documents.codeBlock"
                      @click="insertMarkdown('\n```\n', '\n```\n', 'code')"
                    >
                      <FileCode class="h-4 w-4" aria-hidden="true" />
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
                      :aria-label="prefs.t.documents.taskList"
                      :title="prefs.t.documents.taskList"
                      @click="prefixMarkdownLines('- [ ] ')"
                    >
                      <CheckSquare class="h-4 w-4" aria-hidden="true" />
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
                    <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
                    <button
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.link"
                      :title="`${prefs.t.documents.link} (Ctrl/⌘+K)`"
                      @click="insertMarkdown('[', '](https://)', prefs.t.documents.linkTextPlaceholder)"
                    >
                      <Link class="h-4 w-4" aria-hidden="true" />
                    </button>
                    <button
                      ref="issueRefButton"
                      type="button"
                      class="markdown-toolbar-button"
                      :aria-label="prefs.t.documents.insertIssueRef"
                      :title="prefs.t.documents.insertIssueRef"
                      :aria-expanded="issuePickerOpen"
                      aria-controls="document-issue-picker"
                      @click="toggleIssuePicker"
                    >
                      <Hash class="h-4 w-4" aria-hidden="true" />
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
                      <Smile class="h-4 w-4" aria-hidden="true" />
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

                  <!-- Quick #Issue Picker Popover -->
                  <div
                    v-if="issuePickerOpen"
                    id="document-issue-picker"
                    ref="issueRefPicker"
                    class="absolute top-full z-20 mt-2 w-80 max-w-[calc(100vw-1rem)] rounded-xl border border-slate-200 bg-white p-2 shadow-xl dark:border-slate-700 dark:bg-slate-900"
                    :style="{ left: `${issuePickerLeft}px` }"
                  >
                    <input
                      ref="issueRefSearchInput"
                      v-model="issuePickerQuery"
                      type="search"
                      :placeholder="prefs.t.documents.searchIssuesToInsert"
                      class="mb-2 w-full rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs outline-none focus:border-blue-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100"
                    />
                    <div class="max-h-56 overflow-y-auto space-y-0.5">
                      <button
                        v-for="iss in filteredPickerIssues"
                        :key="iss.id"
                        type="button"
                        class="flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left text-xs hover:bg-slate-100 dark:hover:bg-slate-800"
                        @click="insertIssueReference(iss.key)"
                      >
                        <span class="flex min-w-0 items-center gap-1.5">
                          <IssueBadges kind="type" :value="iss.issueType" compact />
                          <span class="font-mono font-bold text-blue-600 dark:text-blue-400 shrink-0">{{ iss.key }}</span>
                          <span class="truncate text-slate-700 dark:text-slate-200">{{ iss.title }}</span>
                        </span>
                        <IssueBadges kind="status" :value="iss.status" compact />
                      </button>
                      <p v-if="filteredPickerIssues.length === 0" class="py-4 text-center text-xs text-slate-400">
                        {{ prefs.t.command.noResults }}
                      </p>
                    </div>
                  </div>

                  <!-- Emoji Picker Popover -->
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

                <div :class="splitPreview ? 'grid grid-cols-1 lg:grid-cols-2 gap-6 items-start' : 'block'">
                  <MarkdownEditor
                    ref="markdownEditor"
                    v-model="content"
                    class="min-h-[55vh] w-full"
                    :label="prefs.t.documents.markdownEditorLabel"
                    :placeholder="prefs.t.documents.contentPlaceholder"
                    :issues="editorIssueCompletions"
                    @save="saveDocument"
                  />
                  <div
                    v-if="splitPreview"
                    class="min-h-[55vh] rounded-xl border border-slate-200 bg-slate-50/50 p-5 dark:border-slate-800 dark:bg-[#0E1223]/60"
                  >
                    <article
                      v-if="renderedDocument.html"
                      class="document-prose"
                      @click="handleArticleClick"
                      v-html="renderedDocument.html"
                    />
                    <p v-else class="text-sm text-slate-400 dark:text-slate-500">
                      {{ prefs.t.documents.contentPlaceholder }}
                    </p>
                  </div>
                </div>

                <p class="border-t border-slate-200 pt-3 text-[11px] text-slate-400 dark:border-slate-800 dark:text-slate-500">
                  {{ prefs.t.documents.markdownHint }}
                </p>
              </template>

              <!-- Reading Mode: Long-form Prose + Referenced Work Items Footer -->
              <template v-else>
                <article
                  v-if="renderedDocument.html"
                  class="document-prose min-h-40"
                  @click="handleArticleClick"
                  v-html="renderedDocument.html"
                />
                <p
                  v-else
                  class="min-h-40 cursor-pointer text-sm leading-7 text-slate-400 dark:text-slate-500"
                  @dblclick="beginEditing"
                >
                  {{ prefs.t.documents.contentPlaceholder }}
                </p>

                <!-- Referenced Work Items Summary Panel -->
                <section
                  v-if="allLinkedWorkItems.length > 0"
                  class="mt-6 rounded-xl border border-slate-200 bg-slate-50/70 p-4 dark:border-slate-800 dark:bg-[#0E1223]"
                >
                  <div class="mb-2.5 flex items-center justify-between">
                    <h3 class="text-xs font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                      {{ prefs.t.documents.referencedWorkItems }} ({{ allLinkedWorkItems.length }})
                    </h3>
                  </div>
                  <div class="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                    <button
                      v-for="item in allLinkedWorkItems"
                      :key="item.id"
                      type="button"
                      class="flex items-center justify-between gap-2 rounded-lg border border-slate-200/80 bg-white px-3 py-2 text-left text-xs transition-colors hover:border-blue-300 hover:bg-blue-50/40 dark:border-slate-800 dark:bg-[#14192D] dark:hover:border-blue-800"
                      @click="ws.openIssueDetail(item.id)"
                    >
                      <span class="flex min-w-0 items-center gap-2">
                        <IssueBadges kind="type" :value="item.issueType" compact />
                        <span class="font-mono font-bold text-blue-600 dark:text-blue-400 shrink-0">{{ item.key }}</span>
                        <span
                          :class="[
                            'truncate',
                            ws.isDoneStatus(item.status)
                              ? 'line-through text-slate-400'
                              : 'font-medium text-slate-800 dark:text-slate-100',
                          ]"
                        >
                          {{ item.title }}
                        </span>
                      </span>
                      <span class="flex shrink-0 items-center gap-1.5">
                        <IssueBadges kind="status" :value="item.status" compact />
                        <MemberAvatar :member="item.assigneeId ? ws.memberMap[item.assigneeId] : null" size="xs" />
                      </span>
                    </button>
                  </div>
                </section>
              </template>
            </div>
          </div>

          <!-- Right Floating Outline / Table of Contents -->
          <aside
            v-if="isRightTocVisible"
            class="hidden xl:flex w-56 shrink-0 flex-col border-l border-slate-200/80 bg-slate-50/40 px-4 py-6 dark:border-slate-800/80 dark:bg-[#0B0F1E]/60"
          >
            <div class="mb-3 flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              <ListTree class="h-3.5 w-3.5 text-blue-500" aria-hidden="true" />
              <span>{{ prefs.t.documents.tocTitle }}</span>
            </div>
            <nav :aria-label="prefs.t.documents.tocTitle" class="min-h-0 flex-1 overflow-y-auto pr-1">
              <ul class="space-y-1 border-l border-slate-200 dark:border-slate-800">
                <li v-for="heading in renderedDocument.toc" :key="heading.id">
                  <button
                    type="button"
                    :class="[
                      '-ml-px block w-full truncate border-l-2 py-1 pr-2 text-left text-xs transition-colors',
                      heading.level === 1 ? 'pl-3 font-semibold' : heading.level === 2 ? 'pl-5' : 'pl-7 text-[11px]',
                      activeHeadingId === heading.id
                        ? 'border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400'
                        : 'border-transparent text-slate-500 hover:border-slate-300 hover:text-slate-800 dark:text-slate-400 dark:hover:border-slate-600 dark:hover:text-slate-200',
                    ]"
                    :title="heading.text"
                    @click="scrollToHeading(heading.id)"
                  >
                    {{ heading.text }}
                  </button>
                </li>
              </ul>
            </nav>
          </aside>
        </div>
      </template>

      <!-- Empty Selection State -->
      <div v-else class="flex flex-1 flex-col items-center justify-center p-8 text-center">
        <div v-if="!isLeftSidebarVisible" class="mb-4">
          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-1.5 text-xs text-slate-600 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
            @click="toggleLeftSidebar"
          >
            <PanelLeftOpen class="h-3.5 w-3.5" aria-hidden="true" />
            {{ prefs.t.documents.expandSidebar }}
          </button>
        </div>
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
          @click="startNewDocument()"
        >
          <FilePlus2 class="h-4 w-4" aria-hidden="true" />
          {{ prefs.t.documents.newDocument }}
        </button>
      </div>
    </section>

    <!-- Zoomable Image Preview Lightbox -->
    <Teleport to="body">
      <Transition name="dialog">
        <div
          v-if="previewImage"
          role="dialog"
          aria-modal="true"
          :aria-label="prefs.t.issue.imagePreview"
          class="fixed inset-0 z-100 flex items-center justify-center bg-slate-950/90 p-4 backdrop-blur-sm"
          @click.self="closeImagePreview"
          @wheel.prevent="zoomPreviewImage"
        >
          <button
            ref="previewCloseButton"
            type="button"
            :aria-label="prefs.t.issue.closeImagePreview"
            class="absolute right-4 top-4 flex h-11 w-11 items-center justify-center rounded-full bg-white/10 text-white transition-colors hover:bg-white/20 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white"
            @click="closeImagePreview"
          >
            <X class="h-5 w-5" aria-hidden="true" />
          </button>
          <div class="dialog-surface flex items-center justify-center">
            <img
              :src="previewImage.src"
              :alt="previewImage.alt"
              :style="{ transform: imageTransform }"
              class="max-h-[85vh] max-w-[90vw] rounded-lg object-contain shadow-2xl"
              @click.stop
            />
          </div>
          <div
            class="absolute bottom-4 left-1/2 flex -translate-x-1/2 items-center gap-3 rounded-full bg-white/10 px-3 py-2 text-xs text-white backdrop-blur-sm"
          >
            <span>{{ prefs.t.issue.imageZoomHint }} · {{ Math.round(imageZoom * 100) }}%</span>
            <button
              v-if="imageZoom !== 1"
              type="button"
              class="font-semibold underline underline-offset-2 hover:text-blue-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white"
              @click="resetImageZoom"
            >
              {{ prefs.t.issue.resetImageZoom }}
            </button>
          </div>
        </div>
      </Transition>
    </Teleport>
  </div>
</template>

<style scoped>
.document-title {
  overflow-wrap: anywhere;
  line-height: 1.35;
}

.document-title,
.markdown-editor {
  caret-color: #2563eb;
}

.dark .document-title {
  caret-color: #60a5fa;
}

.document-title:focus-visible,
.markdown-editor .cm-content:focus-visible {
  outline: none;
}

.markdown-toolbar-button {
  display: inline-flex;
  width: 2.125rem;
  height: 2.125rem;
  flex-shrink: 0;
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
