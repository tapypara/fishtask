import { invoke } from '@tauri-apps/api/core';
import type {
  BadgeItem,
  CreateCriterionInput,
  CreateTaskInput,
  Criterion,
  CustomFish,
  HistoryEntry,
  ShortcutItem,
  SlotStatus,
  TaskBrief,
  TaskItem,
  TaskLink,
  TaskSlot,
  UpdateTaskInput,
} from './types';

export async function listTasksForDay(date: string): Promise<TaskItem[]> {
  return invoke<TaskItem[]>('list_tasks_for_day', { date });
}

export async function listTasksForRange(
  startDate: string,
  endDate: string,
  onlyUnfinished: boolean,
): Promise<TaskItem[]> {
  return invoke<TaskItem[]>('list_tasks_for_range', { startDate, endDate, onlyUnfinished });
}

export async function listHistory(limit = 200): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>('list_history', { limit });
}

export async function createTask(input: CreateTaskInput): Promise<string> {
  return invoke<string>('create_task', { input });
}

export async function updateTask(input: UpdateTaskInput): Promise<void> {
  return invoke<void>('update_task', { input });
}

export async function deleteTask(taskId: string): Promise<void> {
  return invoke<void>('delete_task', { taskId });
}

export async function addSlot(taskId: string, startAt: string, endAt: string): Promise<TaskSlot> {
  return invoke<TaskSlot>('add_slot', { taskId, startAt, endAt });
}

export async function deleteSlot(slotId: string): Promise<void> {
  return invoke<void>('delete_slot', { slotId });
}

export async function setSlotStatus(slotId: string, status: SlotStatus): Promise<void> {
  return invoke<void>('set_slot_status', { slotId, status });
}

export async function addShortcut(
  taskId: string,
  label: string,
  targetPath: string,
  kind: 'file' | 'folder',
): Promise<ShortcutItem> {
  return invoke<ShortcutItem>('add_shortcut', { taskId, label, targetPath, kind });
}

export async function deleteShortcut(shortcutId: string): Promise<void> {
  return invoke<void>('delete_shortcut', { shortcutId });
}

export async function openShortcut(targetPath: string): Promise<void> {
  return invoke<void>('open_shortcut', { targetPath });
}

export async function pickPath(kind: 'file' | 'folder' | 'image'): Promise<string | null> {
  return invoke<string | null>('pick_path', { kind });
}

export async function readImageDataUrl(path: string): Promise<string> {
  return invoke<string>('read_image_data_url', { path });
}

export async function getSetting(key: string): Promise<string | null> {
  return invoke<string | null>('get_setting', { key });
}

export async function saveSetting(key: string, value: string): Promise<void> {
  return invoke<void>('save_setting', { key, value });
}

export async function listCriteria(): Promise<Criterion[]> {
  return invoke<Criterion[]>('list_criteria');
}

export async function createCriterion(input: CreateCriterionInput): Promise<Criterion> {
  return invoke<Criterion>('create_criterion', { input });
}

export async function deleteCriterion(criterionId: string): Promise<void> {
  return invoke<void>('delete_criterion', { criterionId });
}

export async function setTaskCriterion(taskId: string, criterionId: string, valueNum: number): Promise<void> {
  return invoke<void>('set_task_criterion', { taskId, criterionId, valueNum });
}

export async function recordPomodoroSession(
  taskId: string,
  slotId: string | null,
  durationMin: number,
): Promise<number> {
  return invoke<number>('record_pomodoro_session', { taskId, slotId, durationMin });
}

export async function listCustomFishes(): Promise<CustomFish[]> {
  return invoke<CustomFish[]>('list_custom_fishes');
}

export async function saveCustomFish(
  id: string | null,
  name: string,
  imageData: string,
): Promise<CustomFish> {
  return invoke<CustomFish>('save_custom_fish', { id, name, imageData });
}

export async function deleteCustomFish(fishId: string): Promise<void> {
  return invoke<void>('delete_custom_fish', { fishId });
}

export async function listBadges(): Promise<BadgeItem[]> {
  return invoke<BadgeItem[]>('list_badges');
}

export async function listAllTasksBrief(): Promise<TaskBrief[]> {
  return invoke<TaskBrief[]>('list_all_tasks_brief');
}

export async function listTaskLinks(): Promise<TaskLink[]> {
  return invoke<TaskLink[]>('list_task_links');
}

export async function addTaskLink(fromTaskId: string, toTaskId: string, label: string): Promise<TaskLink> {
  return invoke<TaskLink>('add_task_link', { fromTaskId, toTaskId, label });
}

export async function deleteTaskLink(linkId: string): Promise<void> {
  return invoke<void>('delete_task_link', { linkId });
}

export async function openMiniTank(): Promise<void> {
  return invoke<void>('open_mini_tank');
}

export async function restoreMainTank(selectTaskId?: string): Promise<void> {
  return invoke<void>('restore_main_tank', { selectTaskId: selectTaskId ?? null });
}

export async function testReminder(
  taskId: string,
  title: string,
  shortName: string,
  startAt: string,
  endAt: string,
): Promise<void> {
  return invoke<void>('test_reminder', { taskId, title, shortName, startAt, endAt });
}
