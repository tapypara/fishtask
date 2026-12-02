import type { TaskItem } from '../types';
import type { ManagementMode, RankedTask } from './types';

function slotDurationMinutes(task: TaskItem): number {
  const custom = task.criteriaValues['duration'];
  if (typeof custom === 'number' && custom > 0) return custom;
  const start = new Date(task.activeSlot.startAt).getTime();
  const end = new Date(task.activeSlot.endAt).getTime();
  const mins = Math.round((end - start) / 60000);
  return mins > 0 ? mins : 30;
}

function activeTasksOnly(tasks: TaskItem[]): TaskItem[] {
  return tasks.filter((t) => t.activeSlot.status !== 'done' && t.activeSlot.status !== 'missed');
}

export const deadlineMode: ManagementMode = {
  id: 'deadline',
  name: 'Deadline First',
  icon: '⏳',
  description: 'Prioritize fish whose time slot ends soonest.',
  evaluate({ tasks }) {
    const sorted = [...activeTasksOnly(tasks)].sort((a, b) =>
      a.activeSlot.endAt.localeCompare(b.activeSlot.endAt),
    );
    const items: RankedTask[] = sorted.map((task, idx) => ({
      task,
      score: sorted.length - idx,
      badge: `Ends ${task.activeSlot.endAt.replace('T', ' ')}`,
    }));
    return {
      layout: 'list',
      groups: [{ id: 'all', title: 'Soonest Deadlines First', accent: '#56c2ff', items }],
    };
  },
};

export const eisenhowerMode: ManagementMode = {
  id: 'eisenhower',
  name: 'Eisenhower Matrix',
  icon: '▦',
  description: 'Split fish into 4 quadrants by Importance (≥4) × Urgency (≥4).',
  evaluate({ tasks }) {
    const active = activeTasksOnly(tasks);
    const q1: RankedTask[] = [];
    const q2: RankedTask[] = [];
    const q3: RankedTask[] = [];
    const q4: RankedTask[] = [];

    for (const task of active) {
      const imp = task.criteriaValues['importance'] ?? 3;
      const urg = task.criteriaValues['urgency'] ?? 3;
      const entry: RankedTask = { task, score: imp + urg, badge: `★${imp} · ⚡${urg}` };
      if (imp >= 4 && urg >= 4) q1.push(entry);
      else if (imp >= 4) q2.push(entry);
      else if (urg >= 4) q3.push(entry);
      else q4.push(entry);
    }

    return {
      layout: 'quadrants',
      groups: [
        { id: 'q1', title: '🔥 Do First (Important & Urgent)', accent: '#ff6b7a', items: q1 },
        { id: 'q2', title: '📌 Schedule (Important)', accent: '#56c2ff', items: q2 },
        { id: 'q3', title: '⚡ Quick Handle (Urgent)', accent: '#ffca57', items: q3 },
        { id: 'q4', title: '🌿 Later (Low Priority)', accent: '#69d87c', items: q4 },
      ],
    };
  },
};

export const quickWinsMode: ManagementMode = {
  id: 'quick_wins',
  name: 'Quick Wins',
  icon: '⚡',
  description: 'Knock out shortest tasks first to build momentum.',
  evaluate({ tasks }) {
    const items: RankedTask[] = activeTasksOnly(tasks)
      .map((task) => {
        const mins = slotDurationMinutes(task);
        return { task, score: -mins, badge: `${mins} min` };
      })
      .sort((a, b) => b.score - a.score);

    return {
      layout: 'list',
      groups: [{ id: 'quick', title: 'Shortest Duration First', accent: '#69d87c', items }],
    };
  },
};

export const weightedScoreMode: ManagementMode = {
  id: 'weighted',
  name: 'Weighted Score',
  icon: '⚖',
  description: 'Combine all your custom criteria using adjustable weights.',
  supportsWeights: true,
  evaluate({ tasks, criteria, weights }) {
    const active = activeTasksOnly(tasks);
    const totalWeight = criteria.reduce((acc, c) => acc + Math.max(0, weights[c.id] ?? 1), 0) || 1;

    const items: RankedTask[] = active
      .map((task) => {
        let sum = 0;
        for (const c of criteria) {
          const w = Math.max(0, weights[c.id] ?? 1);
          if (w === 0) continue;
          const raw =
            c.id === 'duration'
              ? slotDurationMinutes(task)
              : (task.criteriaValues[c.id] ?? (c.dataType === 'boolean' ? 0 : (c.minVal + c.maxVal) / 2));
          const span = Math.max(1, c.maxVal - c.minVal);
          let norm = Math.max(0, Math.min(1, (raw - c.minVal) / span));
          // For duration, shorter tasks score higher
          if (c.dataType === 'duration') norm = 1 - norm;
          sum += norm * w;
        }
        const pct = Math.round((sum / totalWeight) * 100);
        return { task, score: pct, badge: `Score ${pct}/100` };
      })
      .sort((a, b) => b.score - a.score);

    return {
      layout: 'list',
      groups: [{ id: 'weighted', title: 'Ranked by Weighted Score', accent: '#b28dff', items }],
    };
  },
};

export const MANAGEMENT_MODES: ManagementMode[] = [
  deadlineMode,
  eisenhowerMode,
  quickWinsMode,
  weightedScoreMode,
];
