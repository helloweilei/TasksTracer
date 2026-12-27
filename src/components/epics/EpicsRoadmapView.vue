<script setup lang="ts">
import { computed } from 'vue';
import { Plus, Zap, Calendar, Clock, FileText, FilePlus2 } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import IssueBadges from '@/components/common/IssueBadges.vue';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import { getDocumentSummaryMeta } from '@/utils/documentMarkdown';
import { richTextToPlainText } from '@/utils/richText';
import type { Issue } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const epicCards = computed(() => {
  return ws.projectEpics.map((epic) => {
    const children = ws.projectIssues.filter((i) => i.parentId === epic.id);
    const doneCount = children.filter((c) => c.status === 'done').length;
    const pct = children.length > 0 ? Math.round((doneCount / children.length) * 100) : epic.status === 'done' ? 100 : 0;
    const totalPoints = children.reduce((s, c) => s + (c.storyPoints || 0), 0);
    const donePoints = children.filter((c) => c.status === 'done').reduce((s, c) => s + (c.storyPoints || 0), 0);
    const loggedHours = children.reduce((s, c) => s + c.loggedHours, 0) + epic.loggedHours;
    const epicKey = epic.key.toUpperCase();
    const linkedDocs = ws.documents.filter(
      (doc) =>
        doc.projectId === epic.projectId &&
        (doc.epicId === epic.id || getDocumentSummaryMeta(doc).mentionedKeys.includes(epicKey)),
    );
    return {
      epic,
      children,
      linkedDocs,
      doneCount,
      pct,
      totalPoints,
      donePoints,
      loggedHours: Math.round(loggedHours * 10) / 10,
    };
  });
});

function createDocForEpic(epic: Issue) {
  const childLines = ws.projectIssues
    .filter((i) => i.parentId === epic.id)
    .map((child) => `- [${ws.isDoneStatus(child.status) ? 'x' : ' '}] #${child.key}`)
    .join('\n');
  ws.startLinkedProjectDocument({
    projectId: epic.projectId,
    category: 'technical_design',
    title: `${epic.key} ${epic.title}`,
    epicId: epic.id,
    initialContent: `## 史诗背景与目标\n\n关联史诗：#${epic.key}\n\n## 核心技术方案\n\n\n## 关联交付项\n\n${childLines || `- #${epic.key}`}\n`,
  });
}

function addChildToEpic(epic: Issue) {
  ws.openCreateIssueModal({
    issueType: 'story',
    parentId: epic.id,
    sprintId: ws.activeSprint?.id || null,
    status: 'todo',
  });
}
</script>

<template>
  <div class="h-full overflow-y-auto p-5 space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-sm font-bold text-slate-900 dark:text-slate-100">{{ prefs.t.epics.title }}</h2>
      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-purple-600 hover:bg-purple-700 text-white text-xs font-semibold transition-colors"
        @click="ws.openCreateIssueModal({ issueType: 'epic', status: 'in_progress' })"
      >
        <Zap class="w-3.5 h-3.5" aria-hidden="true" />
        <span>{{ prefs.t.epics.createEpic }}</span>
      </button>
    </div>

    <div
      v-if="epicCards.length === 0"
      class="p-12 text-center rounded-xl border border-dashed border-slate-300 dark:border-slate-800 text-xs text-slate-500"
    >
      {{ prefs.t.epics.noEpics }}
    </div>

    <div class="grid grid-cols-1 xl:grid-cols-2 gap-4">
      <section
        v-for="card in epicCards"
        :key="card.epic.id"
        class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4 space-y-3.5"
      >
        <!-- Epic Header -->
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0 cursor-pointer" @click="ws.openIssueDetail(card.epic.id)">
            <div class="flex items-center gap-2 mb-1">
              <IssueBadges kind="type" value="epic" />
              <span class="font-mono text-xs font-bold text-purple-600 dark:text-purple-400">
                {{ card.epic.key }}
              </span>
              <IssueBadges kind="status" :value="card.epic.status" compact />
              <IssueBadges kind="priority" :value="card.epic.priority" compact />
            </div>
            <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100 hover:text-blue-600 transition-colors">
              {{ card.epic.title }}
            </h3>
            <p v-if="card.epic.description" class="text-xs text-slate-500 dark:text-slate-400 mt-1 line-clamp-2">
              {{ richTextToPlainText(card.epic.description) }}
            </p>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <button
              type="button"
              :title="prefs.t.documents.createLinkedDocument"
              class="inline-flex items-center gap-1 px-2 py-1 rounded-md border border-slate-200 dark:border-slate-700 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800"
              @click="createDocForEpic(card.epic)"
            >
              <FilePlus2 class="w-3.5 h-3.5 text-blue-500" aria-hidden="true" />
            </button>
            <button
              type="button"
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-700 text-xs font-medium hover:bg-slate-50 dark:hover:bg-slate-800"
              @click="addChildToEpic(card.epic)"
            >
              <Plus class="w-3.5 h-3.5" aria-hidden="true" />
              <span>Story</span>
            </button>
          </div>
        </div>

        <!-- Linked Documents Chips -->
        <div v-if="card.linkedDocs.length > 0" class="flex flex-wrap items-center gap-1.5">
          <button
            v-for="doc in card.linkedDocs"
            :key="doc.id"
            type="button"
            class="inline-flex max-w-full items-center gap-1.5 rounded-lg border border-blue-200/80 bg-blue-50/70 px-2.5 py-1 text-[11px] font-medium text-blue-700 transition-colors hover:bg-blue-100 dark:border-blue-900/70 dark:bg-blue-950/40 dark:text-blue-300 dark:hover:bg-blue-900/50"
            @click="ws.openProjectDocument(doc.id)"
          >
            <FileText class="h-3 w-3 shrink-0" aria-hidden="true" />
            <span class="truncate">{{ doc.title }}</span>
          </button>
        </div>

        <!-- Progress Bar & Metrics -->
        <div class="space-y-1.5">
          <div class="flex items-center justify-between text-xs">
            <span class="font-medium text-slate-600 dark:text-slate-300">
              {{ prefs.t.epics.progress }}: {{ card.doneCount }}/{{ card.children.length }} ({{ card.pct }}%)
            </span>
            <div class="flex items-center gap-3 text-[11px] text-slate-500 dark:text-slate-400">
              <span>{{ card.donePoints }}/{{ card.totalPoints }} SP</span>
              <span class="inline-flex items-center gap-1">
                <Clock class="w-3 h-3" aria-hidden="true" />
                {{ card.loggedHours }}h
              </span>
              <span v-if="card.epic.dueDate" class="inline-flex items-center gap-1">
                <Calendar class="w-3 h-3" aria-hidden="true" />
                {{ card.epic.dueDate }}
              </span>
            </div>
          </div>
          <div class="h-2 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
            <div
              class="h-full rounded-full bg-purple-600 dark:bg-purple-500 transition-all duration-300"
              :style="{ width: `${card.pct}%` }"
            />
          </div>
        </div>

        <!-- Linked Child Issues -->
        <div v-if="card.children.length > 0" class="border-t border-slate-100 dark:border-slate-800 pt-2.5 space-y-1.5">
          <div
            v-for="child in card.children"
            :key="child.id"
            class="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg hover:bg-slate-50 dark:hover:bg-slate-800/50 cursor-pointer text-xs"
            @click="ws.openIssueDetail(child.id)"
          >
            <div class="flex items-center gap-2 min-w-0">
              <IssueBadges kind="type" :value="child.issueType" compact />
              <span class="font-mono text-[11px] text-slate-500 shrink-0">{{ child.key }}</span>
              <span
                :class="[
                  'truncate',
                  child.status === 'done'
                    ? 'line-through text-slate-400'
                    : 'text-slate-800 dark:text-slate-200',
                ]"
              >
                {{ child.title }}
              </span>
            </div>
            <div class="flex items-center gap-2 shrink-0">
              <IssueBadges kind="status" :value="child.status" compact />
              <MemberAvatar :member="child.assigneeId ? ws.memberMap[child.assigneeId] : null" size="xs" />
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
