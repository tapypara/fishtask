export type SlotStatus = 'upcoming' | 'active' | 'done' | 'missed';
export type ViewRange = 'day' | 'week' | 'month';
export type OceanThemeId = 'reef' | 'coral' | 'deep' | 'night' | 'sunset' | 'clear';
export type FishShape = 'round' | 'tropical' | 'long';
export type RecurrenceKind = 'none' | 'daily' | 'weekdays' | 'weekly' | 'monthly';

export interface RecurrenceRule {
  kind: RecurrenceKind;
  daysOfWeek: number[]; // 1=Mon .. 7=Sun
  until: string | null; // "YYYY-MM-DD"
}

export interface TaskSlot {
  id: string;
  taskId: string;
  startAt: string; // "YYYY-MM-DDTHH:MM"
  endAt: string;   // "YYYY-MM-DDTHH:MM"
  status: SlotStatus;
  completedAt: string | null;
}

export interface ShortcutItem {
  id: string;
  taskId: string;
  label: string;
  targetPath: string;
  kind: 'file' | 'folder';
}

export type CriterionDataType = 'number' | 'duration' | 'boolean';

export interface Criterion {
  id: string;
  name: string;
  dataType: CriterionDataType;
  minVal: number;
  maxVal: number;
  unit: string;
  isDefault: boolean;
}

export interface CreateCriterionInput {
  name: string;
  dataType: CriterionDataType;
  minVal: number;
  maxVal: number;
  unit: string;
}

export interface CustomFish {
  id: string;
  name: string;
  imageData: string; // PNG data URL
  createdAt: string;
}

export interface BadgeItem {
  taskId: string;
  title: string;
  shortName: string;
  fishColor: number;
  fishShape: FishShape;
  customFishImage: string | null;
  completedCount: number;
  lastCompletedAt: string | null;
}

export interface TaskLink {
  id: string;
  fromTaskId: string;
  toTaskId: string;
  label: string;
}

export interface TaskBrief {
  id: string;
  title: string;
  shortName: string;
  fishColor: number;
  fishShape: FishShape;
  customFishImage: string | null;
}

export interface TaskItem {
  id: string;
  title: string;
  shortName: string;
  notes: string;
  fishColor: number;
  fishShape: FishShape;
  customFishId: string | null;
  customFishImage: string | null;
  recurrence: RecurrenceRule | null;
  activeSlot: TaskSlot;
  slots: TaskSlot[];
  shortcuts: ShortcutItem[];
  criteriaValues: Record<string, number>;
  pomodoroCount: number;
}

export interface HistoryEntry {
  slotId: string;
  taskId: string;
  title: string;
  shortName: string;
  fishColor: number;
  date: string;
  startAt: string;
  endAt: string;
  status: SlotStatus;
  completedAt: string | null;
}

export interface DueReminder {
  slotId: string;
  taskId: string;
  title: string;
  shortName: string;
  startAt: string;
  endAt: string;
}

export interface CreateTaskInput {
  title: string;
  shortName: string;
  notes: string;
  fishColor: number;
  fishShape: FishShape;
  customFishId: string | null;
  startAt: string;
  endAt: string;
  recurrence: RecurrenceRule | null;
}

export interface UpdateTaskInput {
  id: string;
  title: string;
  shortName: string;
  notes: string;
  fishColor: number;
  fishShape: FishShape;
  customFishId: string | null;
}

export const FISH_COLORS: { name: string; hex: string; value: number }[] = [
  { name: 'Sunny Orange', hex: '#ff9f43', value: 0xff9f43 },
  { name: 'Lemon Gold',   hex: '#ffe047', value: 0xffe047 },
  { name: 'Mint Lime',    hex: '#69f08c', value: 0x69f08c },
  { name: 'Aqua Splash',  hex: '#4ef2e4', value: 0x4ef2e4 },
  { name: 'Sky Bubble',   hex: '#57b2ff', value: 0x57b2ff },
  { name: 'Lilac Dream',  hex: '#c9a6ff', value: 0xc9a6ff },
  { name: 'Candy Pink',   hex: '#ff75a0', value: 0xff75a0 },
  { name: 'Berry Coral',  hex: '#ff6b6b', value: 0xff6b6b },
];
