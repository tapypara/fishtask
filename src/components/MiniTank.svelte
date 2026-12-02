<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import {
    getSetting,
    listTasksForDay,
    pickPath,
    readImageDataUrl,
    recordPomodoroSession,
    restoreMainTank,
    saveSetting,
    testReminder,
  } from '../lib/api';
  import { TankEngine } from '../lib/aquarium/TankEngine';
  import { getRemainingSeconds, loadPomoState, savePomoState } from '../lib/pomodoroSync';
  import type { DueReminder, TaskItem } from '../lib/types';

  const STATIC_BGS = [
    { id: 'sky',   css: 'linear-gradient(180deg, #88d4f2 0%, #3b98c7 100%)' },
    { id: 'mint',  css: 'linear-gradient(180deg, #a8e6cf 0%, #3d9970 100%)' },
    { id: 'slate', css: 'linear-gradient(180deg, #33415c 0%, #1b263b 100%)' },
    { id: 'clear', css: 'transparent' },
  ];

  let tankHost = $state<HTMLDivElement | null>(null);
  let engine: TankEngine | null = null;

  let bgIndex = $state(0);
  let customBgUrl = $state<string | null>(null);
  let tasks = $state<TaskItem[]>([]);
  let activeReminder = $state<DueReminder | null>(null);
  let reminderTimeout: ReturnType<typeof setTimeout> | null = null;

  // Mini Pomodoro state (synced with PomodoroView)
  let showPomo = $state(false);
  let pomoTaskId = $state('');
  let pomoPhase = $state<'work' | 'break'>('work');
  let pomoWorkMin = $state(25);
  let pomoBreakMin = $state(5);
  let pomoRunning = $state(false);
  let pomoEndAtMs = $state<number | null>(null);
  let pomoSecLeft = $state(25 * 60);
  let pomoInterval: ReturnType<typeof setInterval> | null = null;

  const pomoTask = $derived(tasks.find((t) => t.id === pomoTaskId) ?? tasks[0] ?? null);

  $effect(() => {
    const hl = activeReminder?.taskId ?? (showPomo && pomoRunning ? (pomoTask?.id ?? null) : null);
    engine?.setHighlightTask(hl);
  });

  function todayIso(): string {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  }

  function timePart(iso: string): string {
    return iso.split('T')[1] ?? iso;
  }

  function formatMMSS(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function playBloop() {
    try {
      const ctx = new AudioContext();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(520, ctx.currentTime);
      osc.frequency.exponentialRampToValueAtTime(880, ctx.currentTime + 0.14);
      gain.gain.setValueAtTime(0.12, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.22);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.24);
    } catch {
      // ignore
    }
  }

  function showSpeech(r: DueReminder) {
    activeReminder = r;
    playBloop();
    if (reminderTimeout) clearTimeout(reminderTimeout);
    reminderTimeout = setTimeout(() => {
      activeReminder = null;
    }, 15000);
  }

  function persistPomo() {
    savePomoState({
      taskId: pomoTask?.id ?? pomoTaskId,
      phase: pomoPhase,
      workMin: pomoWorkMin,
      breakMin: pomoBreakMin,
      running: pomoRunning,
      endAtMs: pomoEndAtMs,
      pausedSec: pomoSecLeft,
    });
  }

  function startPomoTick() {
    pomoRunning = true;
    if (pomoInterval) clearInterval(pomoInterval);
    pomoInterval = setInterval(() => {
      if (!pomoEndAtMs) return;
      const rem = Math.max(0, Math.ceil((pomoEndAtMs - Date.now()) / 1000));
      pomoSecLeft = rem;
      if (rem <= 0) {
        finishPomoPhase();
      }
    }, 500);
  }

  async function finishPomoPhase() {
    pausePomo(false);
    const target = pomoTask;
    if (pomoPhase === 'work') {
      if (target) {
        try {
          const total = await recordPomodoroSession(target.id, target.activeSlot.id, pomoWorkMin);
          showSpeech({
            slotId: 'pomo',
            taskId: target.id,
            title: target.title,
            shortName: `${target.shortName} 🍅×${total}`,
            startAt: `T${pomoWorkMin}m done`,
            endAt: `T${pomoBreakMin}m break`,
          });
        } catch {
          // ignore
        }
      }
      pomoPhase = 'break';
      pomoSecLeft = pomoBreakMin * 60;
    } else {
      pomoPhase = 'work';
      pomoSecLeft = pomoWorkMin * 60;
      playBloop();
    }
    pomoEndAtMs = null;
    persistPomo();
  }

  function togglePomoRun() {
    if (pomoRunning) {
      pausePomo(true);
    } else {
      pomoEndAtMs = Date.now() + pomoSecLeft * 1000;
      startPomoTick();
      persistPomo();
    }
  }

  function pausePomo(shouldPersist = true) {
    pomoRunning = false;
    pomoEndAtMs = null;
    if (pomoInterval) {
      clearInterval(pomoInterval);
      pomoInterval = null;
    }
    if (shouldPersist) persistPomo();
  }

  function resetPomo() {
    pausePomo(false);
    pomoSecLeft = (pomoPhase === 'work' ? pomoWorkMin : pomoBreakMin) * 60;
    persistPomo();
  }

  function cyclePomoFish() {
    if (tasks.length <= 1) return;
    const idx = tasks.findIndex((t) => t.id === (pomoTask?.id ?? ''));
    const next = tasks[(idx + 1) % tasks.length];
    pomoTaskId = next.id;
    persistPomo();
  }

  async function loadTodayFish() {
    try {
      const list = await listTasksForDay(todayIso());
      tasks = list;
      await engine?.setTasks(list);
      if (!pomoTaskId && list.length > 0) {
        pomoTaskId = list[0].id;
      }
    } catch {
      // ignore
    }
  }

  async function cycleStaticBg() {
    customBgUrl = null;
    bgIndex = (bgIndex + 1) % STATIC_BGS.length;
    await saveSetting('mini_bg_mode', STATIC_BGS[bgIndex].id);
    await saveSetting('mini_bg_path', '');
  }

  async function pickStaticImage() {
    try {
      const p = await pickPath('image');
      if (!p) return;
      const dataUrl = await readImageDataUrl(p);
      customBgUrl = dataUrl;
      await saveSetting('mini_bg_path', p);
    } catch {
      // ignore
    }
  }

  async function handleStartDrag() {
    try {
      await getCurrentWindow().startDragging();
    } catch {
      // ignore
    }
  }

  async function triggerDemoSpeech() {
    const first = tasks[0];
    if (!first) return;
    await testReminder(
      first.id,
      first.title,
      first.shortName,
      first.activeSlot.startAt,
      first.activeSlot.endAt,
    );
  }

  onMount(() => {
    let unlistenUpdate: (() => void) | null = null;
    let unlistenRemind: (() => void) | null = null;

    const savedPomo = loadPomoState();
    if (savedPomo) {
      pomoTaskId = savedPomo.taskId;
      pomoPhase = savedPomo.phase;
      pomoWorkMin = savedPomo.workMin;
      pomoBreakMin = savedPomo.breakMin;
      pomoSecLeft = getRemainingSeconds(savedPomo);
      if (savedPomo.running && pomoSecLeft > 0) {
        pomoEndAtMs = savedPomo.endAtMs;
        showPomo = true;
        startPomoTick();
      }
    }

    (async () => {
      try {
        const savedPath = await getSetting('mini_bg_path');
        if (savedPath) {
          customBgUrl = await readImageDataUrl(savedPath);
        } else {
          const savedMode = await getSetting('mini_bg_mode');
          const idx = STATIC_BGS.findIndex((b) => b.id === savedMode);
          if (idx >= 0) bgIndex = idx;
        }
      } catch {
        // ignore
      }

      engine = new TankEngine((task) => {
        restoreMainTank(task.id);
      });
      if (tankHost) {
        await engine.mount(tankHost, [], 'coral', { miniMode: true });
      }
      await loadTodayFish();

      unlistenUpdate = await listen('tasks-updated', () => {
        loadTodayFish();
      });
      unlistenRemind = await listen<DueReminder>('fish-remind', (ev) => {
        showSpeech(ev.payload);
      });
    })();

    return () => {
      if (reminderTimeout) clearTimeout(reminderTimeout);
      if (pomoInterval) clearInterval(pomoInterval);
      unlistenUpdate?.();
      unlistenRemind?.();
      engine?.destroy();
    };
  });
</script>

<div
  class="mini-shell"
  class:clear-shell={!customBgUrl && STATIC_BGS[bgIndex].id === 'clear'}
  style={customBgUrl
    ? `background-image: url('${customBgUrl}'); background-size: cover; background-position: center;`
    : `background: ${STATIC_BGS[bgIndex].css};`}
>
  <!-- Static simple sand strip (hidden in transparent mode) -->
  {#if customBgUrl || STATIC_BGS[bgIndex].id !== 'clear'}
    <div class="static-sand"></div>
  {/if}

  <!-- PixiJS Fish Layer (exact same undulating + train-car U-turn fish as main tank, over static background!) -->
  <div class="mini-canvas" bind:this={tankHost}></div>

  <!-- Draggable hover bar -->
  <div class="drag-bar" role="presentation" onmousedown={handleStartDrag}>
    <span class="drag-label">⠿ FishTask Mini</span>
    <div class="bar-btns" role="presentation" onmousedown={(e) => e.stopPropagation()}>
      <button
        class="mini-btn"
        class:active-btn={showPomo}
        onclick={() => (showPomo = !showPomo)}
        title="Toggle Pomodoro timer"
      >
        🍅
      </button>
      <button class="mini-btn" onclick={cycleStaticBg} title="Switch static background">🎨</button>
      <button class="mini-btn" onclick={pickStaticImage} title="Choose custom static image (PNG/JPG)">🖼</button>
      <button class="mini-btn" onclick={triggerDemoSpeech} title="Test fish reminder">🔔</button>
      <button class="mini-btn" onclick={() => restoreMainTank()} title="Expand to full tank">⤢</button>
    </div>
  </div>

  <!-- Speech Bubble when a fish reminds -->
  {#if activeReminder}
    <button
      class="speech-bubble"
      onclick={() => restoreMainTank(activeReminder?.taskId)}
      title="Click to open task"
    >
      🐟 <strong>{activeReminder.shortName}</strong>: {timePart(activeReminder.startAt)}–{timePart(activeReminder.endAt)}
    </button>
  {/if}

  {#if tasks.length === 0}
    <div class="mini-empty">No fish today 🐟</div>
  {/if}

  <!-- Compact Pomodoro Bar inside Mini Tank -->
  {#if showPomo}
    <div class="pomo-bar">
      <button class="pomo-fish" onclick={cyclePomoFish} title="Click to switch focus fish">
        {pomoPhase === 'work' ? '🍅' : '☕'} {pomoTask ? pomoTask.shortName : 'Focus'}
      </button>
      <span class="pomo-time">{formatMMSS(pomoSecLeft)}</span>
      <div class="pomo-btns">
        <button class="mini-btn" onclick={togglePomoRun} title={pomoRunning ? 'Pause' : 'Start'}>
          {pomoRunning ? '⏸' : '▶'}
        </button>
        <button class="mini-btn" onclick={resetPomo} title="Reset">↺</button>
        <button class="mini-btn" onclick={finishPomoPhase} title="Complete phase">⏭</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .mini-shell {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border: 3px solid #0a0f18;
    box-shadow: inset 0 0 0 2px rgba(255, 255, 255, 0.25);
  }
  .mini-shell.clear-shell {
    border-color: transparent;
    box-shadow: none;
  }
  .mini-shell.clear-shell:hover {
    border-color: rgba(255, 255, 255, 0.45);
  }
  .mini-canvas {
    position: absolute;
    inset: 0;
    z-index: 10;
  }
  .drag-bar {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 28px;
    background: rgba(10, 15, 24, 0.72);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 6px;
    cursor: move;
    z-index: 20;
    opacity: 0.28;
    transition: opacity 0.15s ease;
  }
  .mini-shell:hover .drag-bar {
    opacity: 1;
  }
  .drag-label {
    font-size: 12px;
    color: #eef6ff;
  }
  .bar-btns,
  .pomo-btns {
    display: flex;
    gap: 3px;
  }
  .mini-btn {
    background: rgba(255, 255, 255, 0.16);
    border: 1px solid rgba(255, 255, 255, 0.35);
    color: #fff;
    font-size: 12px;
    padding: 1px 5px;
    cursor: pointer;
    font-family: var(--font-pixel);
  }
  .mini-btn:hover,
  .mini-btn.active-btn {
    background: #2374ab;
  }
  .static-sand {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 14px;
    background: rgba(217, 190, 130, 0.85);
    border-top: 2px solid rgba(255, 255, 255, 0.25);
    z-index: 5;
  }
  .speech-bubble {
    position: absolute;
    top: 32px;
    left: 50%;
    transform: translateX(-50%);
    max-width: 92%;
    background: #ffffff;
    color: #0a0f18;
    border: 3px solid #0a0f18;
    padding: 4px 8px;
    font-family: var(--font-pixel);
    font-size: 12px;
    z-index: 25;
    cursor: pointer;
    box-shadow: 0 3px 0 rgba(0, 0, 0, 0.35);
  }
  .mini-empty {
    position: absolute;
    top: 48%;
    left: 50%;
    transform: translate(-50%, -50%);
    font-size: 13px;
    background: rgba(10, 15, 24, 0.55);
    padding: 4px 10px;
    z-index: 15;
    pointer-events: none;
  }
  .pomo-bar {
    position: absolute;
    left: 6px;
    right: 6px;
    bottom: 6px;
    background: rgba(10, 15, 24, 0.88);
    border: 2px solid #0a0f18;
    padding: 4px 6px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    z-index: 24;
  }
  .pomo-fish {
    background: transparent;
    border: none;
    color: #56c2ff;
    font-family: var(--font-pixel);
    font-size: 12px;
    cursor: pointer;
    padding: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 110px;
  }
  .pomo-time {
    font-size: 16px;
    font-weight: 700;
    letter-spacing: 1px;
    color: #ffffff;
  }
</style>
