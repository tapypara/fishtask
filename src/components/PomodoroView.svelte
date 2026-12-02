<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { openMiniTank, recordPomodoroSession } from '../lib/api';
  import { getPresetFishDataUrl } from '../lib/aquarium/fishTexture';
  import { getRemainingSeconds, loadPomoState, savePomoState } from '../lib/pomodoroSync';
  import type { TaskItem } from '../lib/types';

  interface Props {
    tasks: TaskItem[];
    initialTaskId?: string | null;
    onClose: () => void;
    onRecorded: () => void;
  }

  let { tasks, initialTaskId = null, onClose, onRecorded }: Props = $props();

  let selectedTaskId = $state('');
  let workMin = $state(25);
  let breakMin = $state(5);
  let phase = $state<'work' | 'break'>('work');
  let secondsLeft = $state(25 * 60);
  let running = $state(false);
  let endAtMs = $state<number | null>(null);
  let sessionNote = $state('');
  let timer: ReturnType<typeof setInterval> | null = null;

  function persist() {
    savePomoState({
      taskId: selectedTaskId,
      phase,
      workMin,
      breakMin,
      running,
      endAtMs,
      pausedSec: secondsLeft,
    });
  }

  onMount(() => {
    const saved = loadPomoState();
    if (saved) {
      workMin = saved.workMin;
      breakMin = saved.breakMin;
      phase = saved.phase;
      selectedTaskId =
        initialTaskId && tasks.some((t) => t.id === initialTaskId)
          ? initialTaskId
          : saved.taskId && tasks.some((t) => t.id === saved.taskId)
            ? saved.taskId
            : (tasks[0]?.id ?? '');
      secondsLeft = getRemainingSeconds(saved);
      if (saved.running && secondsLeft > 0) {
        endAtMs = saved.endAtMs;
        startTicking();
      }
    } else {
      selectedTaskId =
        initialTaskId && tasks.some((t) => t.id === initialTaskId)
          ? initialTaskId
          : (tasks[0]?.id ?? '');
    }
  });

  const activeTask = $derived(tasks.find((t) => t.id === selectedTaskId) ?? null);

  function formatMMSS(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function playChime() {
    try {
      const ctx = new AudioContext();
      [523, 659, 784].forEach((freq, i) => {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(freq, ctx.currentTime + i * 0.14);
        gain.gain.setValueAtTime(0.14, ctx.currentTime + i * 0.14);
        gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + i * 0.14 + 0.35);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(ctx.currentTime + i * 0.14);
        osc.stop(ctx.currentTime + i * 0.14 + 0.38);
      });
    } catch {
      // ignore
    }
  }

  async function finishPhase() {
    stopTimer(false);
    playChime();
    if (phase === 'work') {
      if (activeTask) {
        try {
          const total = await recordPomodoroSession(activeTask.id, activeTask.activeSlot.id, workMin);
          sessionNote = `🍅 Session saved! (${activeTask.shortName}: ×${total})`;
          onRecorded();
        } catch (err) {
          sessionNote = String(err);
        }
      }
      phase = 'break';
      secondsLeft = breakMin * 60;
    } else {
      sessionNote = 'Break complete! Ready for the next focus round.';
      phase = 'work';
      secondsLeft = workMin * 60;
    }
    endAtMs = null;
    persist();
  }

  function startTicking() {
    running = true;
    if (timer) clearInterval(timer);
    timer = setInterval(() => {
      if (!endAtMs) return;
      const rem = Math.max(0, Math.ceil((endAtMs - Date.now()) / 1000));
      secondsLeft = rem;
      if (rem <= 0) {
        finishPhase();
      }
    }, 500);
  }

  function startTimer() {
    if (running) return;
    sessionNote = '';
    endAtMs = Date.now() + secondsLeft * 1000;
    startTicking();
    persist();
  }

  function stopTimer(shouldPersist = true) {
    running = false;
    endAtMs = null;
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
    if (shouldPersist) persist();
  }

  function resetTimer() {
    stopTimer(false);
    secondsLeft = (phase === 'work' ? workMin : breakMin) * 60;
    persist();
  }

  function applyMinutes() {
    stopTimer(false);
    secondsLeft = (phase === 'work' ? workMin : breakMin) * 60;
    persist();
  }

  async function shrinkToMini() {
    persist();
    await openMiniTank();
  }

  onDestroy(() => {
    if (timer) clearInterval(timer);
  });
</script>

<div class="focus-overlay">
  <div class="top-row">
    <div class="px-box pill">🍅 Pomodoro Focus Mode</div>
    <div class="top-actions">
      <button class="px-btn" onclick={shrinkToMini} title="Keep timer running in Mini Tank">
        🗗 Mini Tank
      </button>
      <button class="px-btn" onclick={onClose}>← Exit Focus</button>
    </div>
  </div>

  <div class="center-box">
    {#if activeTask}
      <div class="big-fish">
        <img
          src={activeTask.customFishImage ?? getPresetFishDataUrl(activeTask.fishColor, activeTask.fishShape)}
          alt={activeTask.shortName}
          width="172"
          height="112"
          style="object-fit: contain; filter: drop-shadow(0 6px 12px rgba(0,0,0,0.45));"
        />
      </div>
    {/if}

    <div class="px-box timer-card">
      <div class="phase-tag" class:break={phase === 'break'}>
        {phase === 'work' ? 'FOCUS SESSION' : 'SHORT BREAK'}
      </div>

      <select
        class="px-input task-pick"
        bind:value={selectedTaskId}
        onchange={persist}
        disabled={running}
      >
        {#if tasks.length === 0}
          <option value="">No fish available</option>
        {:else}
          {#each tasks as t}
            <option value={t.id}>🐟 {t.title} (🍅 ×{t.pomodoroCount})</option>
          {/each}
        {/if}
      </select>

      <div class="clock-big">{formatMMSS(secondsLeft)}</div>

      <div class="controls">
        {#if !running}
          <button class="px-btn primary" onclick={startTimer}>▶ Start</button>
        {:else}
          <button class="px-btn" onclick={() => stopTimer(true)}>⏸ Pause</button>
        {/if}
        <button class="px-btn" onclick={resetTimer}>↺ Reset</button>
        <button class="px-btn" onclick={finishPhase} title="Complete current phase now">⏭ Complete</button>
      </div>

      <div class="dur-row">
        <label>
          Work (min)
          <input type="number" class="px-input num" min="1" max="120" bind:value={workMin} onchange={applyMinutes} disabled={running} />
        </label>
        <label>
          Break (min)
          <input type="number" class="px-input num" min="1" max="60" bind:value={breakMin} onchange={applyMinutes} disabled={running} />
        </label>
      </div>

      {#if sessionNote}
        <div class="note">{sessionNote}</div>
      {/if}
    </div>
  </div>
</div>

<style>
  .focus-overlay {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle at 50% 35%, rgba(18, 42, 74, 0.94), rgba(5, 9, 20, 0.97));
    display: flex;
    flex-direction: column;
    padding: 16px;
    z-index: 45;
  }
  .top-row,
  .top-actions {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .pill {
    padding: 6px 12px;
    font-size: 16px;
    font-weight: 700;
  }
  .center-box {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
  }
  .big-fish {
    animation: bob 2.6s ease-in-out infinite alternate;
  }
  @keyframes bob {
    from { transform: translateY(0); }
    to { transform: translateY(-10px); }
  }
  .timer-card {
    width: 400px;
    max-width: 92vw;
    padding: 20px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }
  .phase-tag {
    font-size: 13px;
    padding: 3px 10px;
    border: 2px solid var(--px-border);
    background: rgba(86, 194, 255, 0.2);
    color: var(--px-accent);
  }
  .phase-tag.break {
    background: rgba(105, 216, 124, 0.2);
    color: var(--px-green);
  }
  .task-pick {
    text-align: center;
  }
  .clock-big {
    font-size: 64px;
    font-weight: 700;
    letter-spacing: 3px;
    line-height: 1;
  }
  .controls {
    display: flex;
    gap: 8px;
  }
  .dur-row {
    display: flex;
    gap: 14px;
    font-size: 12px;
    color: var(--px-muted);
  }
  .dur-row label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .num {
    width: 64px;
    text-align: center;
  }
  .note {
    font-size: 13px;
    color: var(--px-green);
    text-align: center;
  }
</style>
