<script setup lang="ts">
import { computed } from 'vue';
import { CheckCircle2, Clock, Layers, TrendingDown, Activity } from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { useWorkspaceStore } from '@/stores/workspace';
import MemberAvatar from '@/components/common/MemberAvatar.vue';
import type { IssuePriority, IssueStatus, IssueType } from '@/types/domain';

const prefs = usePreferencesStore();
const ws = useWorkspaceStore();

const kpis = computed(() => {
  const all = ws.projectIssues;
  const total = all.length;
  const done = all.filter((i) => i.status === 'done').length;
  const rate = total > 0 ? Math.round((done / total) * 100) : 0;

  const totalSp = all.reduce((s, i) => s + (i.storyPoints || 0), 0);
  const doneSp = all.filter((i) => i.status === 'done').reduce((s, i) => s + (i.storyPoints || 0), 0);

  const logged = Math.round(all.reduce((s, i) => s + i.loggedHours, 0) * 10) / 10;
  const estimated = Math.round(all.reduce((s, i) => s + i.estimatedHours, 0) * 10) / 10;

  return { total, done, rate, totalSp, doneSp, logged, estimated };
});

// SVG Burndown Chart calculation for Active Sprint (or all project stories if no active sprint)
const burndown = computed(() => {
  const sp = ws.activeSprint;
  const pool = sp
    ? ws.projectIssues.filter((i) => i.sprintId === sp.id && i.issueType !== 'subtask')
    : ws.projectIssues.filter((i) => i.issueType !== 'epic' && i.issueType !== 'subtask');

  const totalPoints = Math.max(
    1,
    pool.reduce((s, i) => s + (i.storyPoints ?? 2), 0),
  );

  const startStr = sp?.startDate || '2026-12-11';
  const endStr = sp?.endDate || '2026-12-25';
  const startMs = Date.parse(`${startStr}T00:00:00Z`) || Date.now() - 10 * 86400000;
  const endMs = Math.max(startMs + 86400000 * 5, Date.parse(`${endStr}T00:00:00Z`) || Date.now() + 4 * 86400000);
  const daysCount = Math.min(21, Math.max(6, Math.round((endMs - startMs) / 86400000) + 1));

  const labels: string[] = [];
  const idealPts: number[] = [];
  const actualPts: number[] = [];
  const todayIso = new Date().toISOString().slice(0, 10);

  for (let d = 0; d < daysCount; d++) {
    const dayDate = new Date(startMs + d * 86400000);
    const isoDay = dayDate.toISOString().slice(0, 10);
    labels.push(isoDay.slice(5)); // MM-DD
    const ideal = Math.max(0, Math.round((totalPoints * (1 - d / (daysCount - 1))) * 10) / 10);
    idealPts.push(ideal);

    if (isoDay <= todayIso || d === 0) {
      const completedByDay = pool
        .filter((iss) => iss.status === 'done' && iss.updatedAt.slice(0, 10) <= isoDay)
        .reduce((s, iss) => s + (iss.storyPoints ?? 2), 0);
      actualPts.push(Math.max(0, totalPoints - completedByDay));
    }
  }

  // Ensure at least current snapshot point if system clock is after/before sprint dates
  if (actualPts.length <= 1) {
    const doneNow = pool.filter((i) => i.status === 'done').reduce((s, i) => s + (i.storyPoints ?? 2), 0);
    actualPts.push(Math.max(0, totalPoints - Math.round(doneNow * 0.5)));
    actualPts.push(Math.max(0, totalPoints - doneNow));
  }

  const W = 560;
  const H = 200;
  const padL = 38;
  const padR = 16;
  const padT = 16;
  const padB = 28;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const toX = (idx: number) => padL + (idx / Math.max(1, daysCount - 1)) * plotW;
  const toY = (val: number) => padT + (1 - val / totalPoints) * plotH;

  const idealPath = idealPts.map((v, idx) => `${idx === 0 ? 'M' : 'L'} ${toX(idx).toFixed(1)} ${toY(v).toFixed(1)}`).join(' ');
  const actualPath = actualPts
    .map((v, idx) => `${idx === 0 ? 'M' : 'L'} ${toX(idx).toFixed(1)} ${toY(v).toFixed(1)}`)
    .join(' ');
  const actualDots = actualPts.map((v, idx) => ({
    x: toX(idx),
    y: toY(v),
    val: v,
    label: labels[idx] || '',
  }));

  return {
    sprintName: sp?.name || prefs.t.filters.allProjectIssues,
    totalPoints,
    W,
    H,
    padL,
    padB,
    labels,
    toX,
    toY,
    idealPath,
    actualPath,
    actualDots,
  };
});

const statusDist = computed(() => {
  const defaultColors: Record<string, string> = {
    done: 'bg-emerald-500',
    in_review: 'bg-violet-500',
    in_progress: 'bg-blue-500',
    todo: 'bg-slate-500',
  };
  const customColors = ['bg-cyan-500', 'bg-amber-500', 'bg-pink-500', 'bg-indigo-500'];
  const statuses: { key: IssueStatus; color: string }[] = [
    ...ws.projectBoardColumns.map((column, index) => ({
      key: column.status,
      color: defaultColors[column.status] || customColors[index % customColors.length],
    })),
    { key: 'backlog', color: 'bg-slate-300 dark:bg-slate-700' },
  ];
  const total = Math.max(1, ws.projectIssues.length);
  return statuses.map((s) => {
    const count = ws.projectIssues.filter((i) => i.status === s.key).length;
    return {
      ...s,
      label: ws.statusLabel(s.key),
      count,
      pct: Math.round((count / total) * 100),
    };
  });
});

const priorityDist = computed(() => {
  const items: { key: IssuePriority; color: string }[] = [
    { key: 'highest', color: 'bg-red-500' },
    { key: 'high', color: 'bg-orange-500' },
    { key: 'medium', color: 'bg-amber-500' },
    { key: 'low', color: 'bg-sky-500' },
    { key: 'lowest', color: 'bg-slate-400' },
  ];
  const total = Math.max(1, ws.projectIssues.length);
  return items.map((p) => {
    const count = ws.projectIssues.filter((i) => i.priority === p.key).length;
    return {
      ...p,
      label: prefs.t.priority[p.key],
      count,
      pct: Math.round((count / total) * 100),
    };
  });
});

const typeDist = computed(() => {
  const types: { key: IssueType; color: string }[] = [
    { key: 'epic', color: 'bg-purple-500' },
    { key: 'story', color: 'bg-emerald-500' },
    { key: 'task', color: 'bg-blue-500' },
    { key: 'bug', color: 'bg-rose-500' },
    { key: 'subtask', color: 'bg-cyan-500' },
  ];
  return types.map((tp) => ({
    ...tp,
    label: prefs.t.type[tp.key],
    count: ws.projectIssues.filter((i) => i.issueType === tp.key).length,
  }));
});

const memberWorkload = computed(() => {
  return ws.members.map((m) => {
    const assigned = ws.projectIssues.filter((i) => i.assigneeId === m.id);
    const open = assigned.filter((i) => i.status !== 'done').length;
    const done = assigned.filter((i) => i.status === 'done').length;
    const est = Math.round(assigned.reduce((s, i) => s + i.estimatedHours, 0) * 10) / 10;
    const logged = Math.round(assigned.reduce((s, i) => s + i.loggedHours, 0) * 10) / 10;
    return { member: m, open, done, total: assigned.length, est, logged };
  });
});

const projectActivities = computed(() => {
  const pid = ws.currentProject?.id;
  return ws.recentActivities.filter((a) => !pid || a.projectId === pid).slice(0, 14);
});

function formatAction(action: string): string {
  const dict = prefs.t.activityAction as Record<string, string>;
  return dict[action] || action;
}
</script>

<template>
  <div class="h-full overflow-y-auto p-5 space-y-5">
    <!-- Top 4 KPI Metric Cards -->
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
      <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4">
        <div class="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
          <span>{{ prefs.t.reports.totalIssues }}</span>
          <Layers class="w-4 h-4 text-blue-500" aria-hidden="true" />
        </div>
        <div class="mt-2 flex items-baseline gap-2">
          <span class="text-2xl font-bold text-slate-900 dark:text-slate-100">{{ kpis.total }}</span>
          <span class="text-xs text-emerald-600 dark:text-emerald-400 font-medium">
            {{ kpis.done }} {{ ws.statusLabel('done') }}
          </span>
        </div>
      </div>

      <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4">
        <div class="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
          <span>{{ prefs.t.reports.completionRate }}</span>
          <CheckCircle2 class="w-4 h-4 text-emerald-500" aria-hidden="true" />
        </div>
        <div class="mt-2 flex items-baseline gap-2">
          <span class="text-2xl font-bold text-slate-900 dark:text-slate-100">{{ kpis.rate }}%</span>
        </div>
        <div class="mt-2 h-1.5 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
          <div class="h-full bg-emerald-500 rounded-full" :style="{ width: `${kpis.rate}%` }" />
        </div>
      </div>

      <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4">
        <div class="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
          <span>{{ prefs.t.reports.storyPointsDone }}</span>
          <TrendingDown class="w-4 h-4 text-violet-500" aria-hidden="true" />
        </div>
        <div class="mt-2 flex items-baseline gap-1.5">
          <span class="text-2xl font-bold text-slate-900 dark:text-slate-100">{{ kpis.doneSp }}</span>
          <span class="text-xs text-slate-500">/ {{ kpis.totalSp }} SP</span>
        </div>
      </div>

      <div class="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4">
        <div class="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
          <span>{{ prefs.t.reports.hoursLoggedTotal }}</span>
          <Clock class="w-4 h-4 text-amber-500" aria-hidden="true" />
        </div>
        <div class="mt-2 flex items-baseline gap-1.5">
          <span class="text-2xl font-bold text-slate-900 dark:text-slate-100">{{ kpis.logged }}h</span>
          <span class="text-xs text-slate-500">/ {{ kpis.estimated }}h {{ prefs.t.reports.estimated }}</span>
        </div>
      </div>
    </div>

    <!-- Row 2: Sprint Burndown Chart + Status & Priority Breakdown -->
    <div class="grid grid-cols-1 xl:grid-cols-12 gap-4">
      <!-- SVG Sprint Burndown (7 cols) -->
      <section class="xl:col-span-7 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4 space-y-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
              {{ prefs.t.reports.burndownTitle }}
            </h3>
            <p class="text-[11px] text-slate-500 dark:text-slate-400">{{ burndown.sprintName }}</p>
          </div>
          <div class="flex items-center gap-4 text-[11px]">
            <span class="inline-flex items-center gap-1.5 text-slate-500">
              <span class="w-4 border-t-2 border-dashed border-slate-400" />
              {{ prefs.t.reports.idealLine }}
            </span>
            <span class="inline-flex items-center gap-1.5 text-blue-600 dark:text-blue-400 font-semibold">
              <span class="w-3 h-0.5 bg-blue-600 dark:bg-blue-400" />
              {{ prefs.t.reports.actualLine }}
            </span>
          </div>
        </div>

        <svg
          :viewBox="`0 0 ${burndown.W} ${burndown.H}`"
          class="w-full h-52 overflow-visible"
          role="img"
          :aria-label="prefs.t.reports.burndownTitle"
        >
          <!-- Horizontal Gridlines -->
          <g v-for="frac in [0, 0.25, 0.5, 0.75, 1]" :key="frac">
            <line
              :x1="burndown.padL"
              :x2="burndown.W - 16"
              :y1="burndown.toY(burndown.totalPoints * frac)"
              :y2="burndown.toY(burndown.totalPoints * frac)"
              class="stroke-slate-200 dark:stroke-slate-800"
              stroke-width="1"
            />
            <text
              :x="burndown.padL - 8"
              :y="burndown.toY(burndown.totalPoints * frac) + 3"
              text-anchor="end"
              class="fill-slate-400 text-[10px]"
            >
              {{ Math.round(burndown.totalPoints * frac) }}
            </text>
          </g>

          <!-- X-axis Date Ticks -->
          <g v-for="(lbl, idx) in burndown.labels" :key="idx">
            <text
              v-if="idx === 0 || idx === burndown.labels.length - 1 || idx % 3 === 0"
              :x="burndown.toX(idx)"
              :y="burndown.H - 6"
              text-anchor="middle"
              class="fill-slate-400 text-[10px]"
            >
              {{ lbl }}
            </text>
          </g>

          <!-- Ideal Dashed Line -->
          <path
            :d="burndown.idealPath"
            fill="none"
            class="stroke-slate-400 dark:stroke-slate-600"
            stroke-width="1.75"
            stroke-dasharray="5 4"
          />

          <!-- Actual Remaining SP Line -->
          <path
            :d="burndown.actualPath"
            fill="none"
            class="stroke-blue-600 dark:stroke-blue-400"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          />

          <!-- Data Dots -->
          <g v-for="(pt, idx) in burndown.actualDots" :key="idx">
            <circle
              :cx="pt.x"
              :cy="pt.y"
              r="3.5"
              class="fill-white dark:fill-slate-900 stroke-blue-600 dark:stroke-blue-400"
              stroke-width="2"
            >
              <title>{{ pt.label }}: {{ pt.val }} SP</title>
            </circle>
          </g>
        </svg>
      </section>

      <!-- Status & Priority Distributions (5 cols) -->
      <section class="xl:col-span-5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4 space-y-5">
        <div class="space-y-2.5">
          <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
            {{ prefs.t.reports.statusDistTitle }}
          </h3>
          <div v-for="st in statusDist" :key="st.key" class="space-y-1">
            <div class="flex items-center justify-between text-xs">
              <span class="font-medium text-slate-700 dark:text-slate-300">{{ st.label }}</span>
              <span class="text-slate-500 dark:text-slate-400 font-mono">{{ st.count }} ({{ st.pct }}%)</span>
            </div>
            <div class="h-2 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
              <div :class="['h-full rounded-full', st.color]" :style="{ width: `${st.pct}%` }" />
            </div>
          </div>
        </div>

        <div class="pt-3 border-t border-slate-100 dark:border-slate-800 space-y-2">
          <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
            {{ prefs.t.reports.priorityDistTitle }} & {{ prefs.t.reports.typeBreakdownTitle }}
          </h3>
          <div class="flex flex-wrap gap-2">
            <span
              v-for="p in priorityDist"
              :key="p.key"
              class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-slate-200 dark:border-slate-800 text-xs"
            >
              <span :class="['w-2 h-2 rounded-full', p.color]" aria-hidden="true" />
              <span>{{ p.label }}:</span>
              <strong>{{ p.count }}</strong>
            </span>
          </div>
          <div class="flex flex-wrap gap-2 pt-1">
            <span
              v-for="tp in typeDist"
              :key="tp.key"
              class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-slate-50 dark:bg-slate-900 text-xs"
            >
              <span :class="['w-2 h-2 rounded-sm', tp.color]" aria-hidden="true" />
              <span>{{ tp.label }}:</span>
              <strong>{{ tp.count }}</strong>
            </span>
          </div>
        </div>
      </section>
    </div>

    <!-- Row 3: Team Workload & Live Audit Trail -->
    <div class="grid grid-cols-1 xl:grid-cols-12 gap-4">
      <!-- Team Member Workload (7 cols) -->
      <section class="xl:col-span-7 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4 space-y-3">
        <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
          {{ prefs.t.reports.workloadTitle }}
        </h3>

        <div class="divide-y divide-slate-100 dark:divide-slate-800">
          <div
            v-for="row in memberWorkload"
            :key="row.member.id"
            class="py-2.5 flex flex-wrap items-center justify-between gap-3 text-xs"
          >
            <div class="flex items-center gap-2.5 min-w-48">
              <MemberAvatar :member="row.member" size="md" />
              <div>
                <div class="font-semibold text-slate-900 dark:text-slate-100">{{ row.member.name }}</div>
                <div class="text-[11px] text-slate-500">{{ prefs.roleLabel(row.member.role) }}</div>
              </div>
            </div>

            <div class="flex items-center gap-4">
              <div class="text-right">
                <div class="font-semibold text-slate-800 dark:text-slate-200">
                  {{ row.done }} {{ prefs.t.reports.doneTasks }} / {{ row.open }} {{ prefs.t.reports.openTasks }}
                </div>
                <div class="text-[11px] text-slate-500">
                  {{ prefs.t.reports.logged }}: <strong>{{ row.logged }}h</strong> / {{ row.est }}h
                </div>
              </div>

              <div class="w-28 h-2 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
                <div
                  class="h-full bg-blue-600 rounded-full"
                  :style="{ width: `${row.est > 0 ? Math.min(100, Math.round((row.logged / row.est) * 100)) : 0}%` }"
                />
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Live Audit Stream (5 cols) -->
      <section class="xl:col-span-5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0E1223] p-4 space-y-3">
        <div class="flex items-center gap-2">
          <Activity class="w-4 h-4 text-emerald-500" aria-hidden="true" />
          <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
            {{ prefs.t.reports.recentAuditTitle }}
          </h3>
        </div>

        <div class="space-y-2.5 max-h-72 overflow-y-auto pr-1">
          <div
            v-for="act in projectActivities"
            :key="act.id"
            class="flex items-start justify-between gap-2 text-xs pb-2 border-b border-slate-100 dark:border-slate-800/70"
          >
            <div class="flex items-center gap-1.5 flex-wrap">
              <MemberAvatar :member="ws.memberMap[act.actorId]" size="xs" />
              <span class="font-medium text-slate-800 dark:text-slate-200">
                {{ ws.memberMap[act.actorId]?.name.split(' ')[0] || act.actorId }}
              </span>
              <span class="text-slate-500">{{ formatAction(act.action) }}</span>
              <button
                v-if="act.issueId && act.issueKey"
                type="button"
                class="font-mono font-semibold text-blue-600 dark:text-blue-400 hover:underline"
                @click="ws.openIssueDetail(act.issueId)"
              >
                {{ act.issueKey }}
              </button>
              <span
                v-if="act.newValue"
                class="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-[11px] text-slate-700 dark:text-slate-300 truncate max-w-40"
              >
                {{ act.newValue }}
              </span>
            </div>
            <span class="text-[10px] text-slate-400 shrink-0">{{ act.createdAt.slice(5, 16).replace('T', ' ') }}</span>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
