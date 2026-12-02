export interface SharedPomodoroState {
  taskId: string;
  phase: 'work' | 'break';
  workMin: number;
  breakMin: number;
  running: boolean;
  endAtMs: number | null; // timestamp when running
  pausedSec: number;      // remaining seconds when paused
}

const KEY = 'fishtask_pomo_state';

export function loadPomoState(): SharedPomodoroState | null {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return null;
    return JSON.parse(raw) as SharedPomodoroState;
  } catch {
    return null;
  }
}

export function savePomoState(state: SharedPomodoroState): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(state));
  } catch {
    // ignore
  }
}

export function getRemainingSeconds(state: SharedPomodoroState): number {
  if (state.running && state.endAtMs) {
    return Math.max(0, Math.ceil((state.endAtMs - Date.now()) / 1000));
  }
  return Math.max(0, state.pausedSec);
}
