import type { Criterion, TaskItem } from '../types';

export interface RankedTask {
  task: TaskItem;
  badge: string;
  score: number;
}

export interface ModeGroup {
  id: string;
  title: string;
  accent: string;
  items: RankedTask[];
}

export interface ModeResult {
  layout: 'list' | 'quadrants';
  groups: ModeGroup[];
}

export interface ModeContext {
  tasks: TaskItem[];
  criteria: Criterion[];
  weights: Record<string, number>;
}

/**
 * Plugin interface for extensible Time Management Modes.
 * To add a new mode later, implement this interface and register it in registry.ts.
 */
export interface ManagementMode {
  id: string;
  name: string;
  icon: string;
  description: string;
  supportsWeights?: boolean;
  evaluate(ctx: ModeContext): ModeResult;
}
