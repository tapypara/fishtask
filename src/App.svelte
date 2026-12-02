<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import AddTaskModal from './components/AddTaskModal.svelte';
  import BadgesView from './components/BadgesView.svelte';
  import FishEditor from './components/FishEditor.svelte';
  import FishMapView from './components/FishMapView.svelte';
  import HistoryView from './components/HistoryView.svelte';
  import MiniTank from './components/MiniTank.svelte';
  import ModesView from './components/ModesView.svelte';
  import PomodoroView from './components/PomodoroView.svelte';
  import TaskDrawer from './components/TaskDrawer.svelte';
  import {
    getSetting,
    listAllTasksBrief,
    listCriteria,
    listCustomFishes,
    listTaskLinks,
    listTasksForRange,
    openMiniTank,
    saveSetting,
  } from './lib/api';
  import { TankEngine } from './lib/aquarium/TankEngine';
  import type { Criterion, CustomFish, OceanThemeId, TaskBrief, TaskItem, TaskLink, ViewRange } from './lib/types';

  const isMiniMode = (() => {
    try {
      return getCurrentWindow().label === 'mini';
    } catch {
      return window.location.hash === '#mini';
    }
  })();

  let tankHost = $state<HTMLDivElement | null>(null);
  let engine: TankEngine | null = null;

  function toIsoDate(d: Date): string {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  function parseIsoDate(iso: string): Date {
    const [y, m, d] = iso.split('-').map(Number);
    return new Date(y, m - 1, d);
  }

  let currentDate = $state(toIsoDate(new Date()));
  let viewRange: ViewRange = $state('day');
  let oceanTheme: OceanThemeId = $state('reef');
  let tasks: TaskItem[] = $state([]);
  let allTasks: TaskBrief[] = $state([]);
  let taskLinks: TaskLink[] = $state([]);
  let criteria: Criterion[] = $state([]);
  let customFishes: CustomFish[] = $state([]);
  let selectedTask: TaskItem | null = $state(null);
  let showAddModal = $state(false);
  let showHistory = $state(false);
  let showModes = $state(false);
  let showPomodoro = $state(false);
  let showFishEditor = $state(false);
  let showBadges = $state(false);
  let showMap = $state(false);
  let hideHud = $state(false);
  let pomodoroTaskId = $state<string | null>(null);
  let nowText = $state('');
  let statusError = $state('');

  function getRangeBounds(iso: string, range: ViewRange): { start: string; end: string; label: string } {
    const dt = parseIsoDate(iso);
    if (range === 'day') {
      const label = dt.toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: '2-digit' });
      return { start: iso, end: iso, label };
    }
    if (range === 'week') {
      const dow = (dt.getDay() + 6) % 7;
      const mon = new Date(dt.getFullYear(), dt.getMonth(), dt.getDate() - dow);
      const sun = new Date(mon.getFullYear(), mon.getMonth(), mon.getDate() + 6);
      const sLabel = mon.toLocaleDateString('en-US', { month: 'short', day: '2-digit' });
      const eLabel = sun.toLocaleDateString('en-US', { month: 'short', day: '2-digit' });
      return { start: toIsoDate(mon), end: toIsoDate(sun), label: `${sLabel} – ${eLabel}` };
    }
    const first = new Date(dt.getFullYear(), dt.getMonth(), 1);
    const last = new Date(dt.getFullYear(), dt.getMonth() + 1, 0);
    const label = first.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
    return { start: toIsoDate(first), end: toIsoDate(last), label };
  }

  const rangeInfo = $derived(getRangeBounds(currentDate, viewRange));

  function shiftPeriod(delta: number) {
    const dt = parseIsoDate(currentDate);
    if (viewRange === 'day') {
      dt.setDate(dt.getDate() + delta);
    } else if (viewRange === 'week') {
      dt.setDate(dt.getDate() + delta * 7);
    } else {
      dt.setMonth(dt.getMonth() + delta);
    }
    currentDate = toIsoDate(dt);
    loadTasks();
  }

  function setRange(r: ViewRange) {
    viewRange = r;
    loadTasks();
  }

  function goToday() {
    currentDate = toIsoDate(new Date());
    loadTasks();
  }

  async function loadGraphData() {
    try {
      const [briefs, links] = await Promise.all([listAllTasksBrief(), listTaskLinks()]);
      allTasks = briefs;
      taskLinks = links;
    } catch {
      // ignore
    }
  }

  async function jumpToTask(taskId: string) {
    showMap = false;
    const found = tasks.find((t) => t.id === taskId);
    if (found) {
      selectedTask = found;
      return;
    }
    // If target fish is on another day, switch to month view so we can open it
    viewRange = 'month';
    await loadTasks(taskId);
  }

  async function loadTasks(keepSelectedId?: string) {
    statusError = '';
    const { start, end } = getRangeBounds(currentDate, viewRange);
    const onlyUnfinished = viewRange !== 'day';
    try {
      const list = await listTasksForRange(start, end, onlyUnfinished);
      tasks = list;
      engine?.setTasks(list);
      loadGraphData();
      if (keepSelectedId) {
        selectedTask = list.find((t) => t.id === keepSelectedId) ?? null;
      } else if (selectedTask) {
        selectedTask = list.find((t) => t.id === selectedTask?.id) ?? null;
      }
    } catch (err) {
      statusError = String(err);
    }
  }

  function updateClock() {
    const d = new Date();
    nowText = d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  }

  async function cycleTheme() {
    const order: OceanThemeId[] = ['reef', 'coral', 'deep', 'night', 'sunset', 'clear'];
    oceanTheme = order[(order.indexOf(oceanTheme) + 1) % order.length];
    engine?.setTheme(oceanTheme);
    try {
      await saveSetting('ocean_theme', oceanTheme);
    } catch {
      // ignore
    }
  }

  async function loadCriteria() {
    try {
      criteria = await listCriteria();
    } catch {
      // ignore
    }
  }

  async function loadCustomFishes() {
    try {
      customFishes = await listCustomFishes();
    } catch {
      // ignore
    }
  }

  function startPomodoroFor(task: TaskItem) {
    showModes = false;
    selectedTask = null;
    pomodoroTaskId = task.id;
    showPomodoro = true;
  }

  async function handleMiniTank() {
    try {
      await openMiniTank();
    } catch (err) {
      statusError = String(err);
    }
  }

  onMount(() => {
    if (isMiniMode) return;

    updateClock();
    const timer = setInterval(updateClock, 10000);
    let unlistenUpdate: (() => void) | null = null;
    let unlistenOpen: (() => void) | null = null;

    (async () => {
      try {
        const savedTheme = await getSetting('ocean_theme');
        if (savedTheme === 'reef' || savedTheme === 'coral' || savedTheme === 'deep' || savedTheme === 'night' || savedTheme === 'sunset' || savedTheme === 'clear') {
          oceanTheme = savedTheme;
        }
      } catch {
        // ignore
      }

      engine = new TankEngine((task) => {
        selectedTask = task;
      });
      if (tankHost) {
        await engine.mount(tankHost, [], oceanTheme);
      }
      await loadCriteria();
      await loadCustomFishes();
      await loadTasks();

      unlistenUpdate = await listen('tasks-updated', () => {
        loadTasks();
      });
      unlistenOpen = await listen<string>('open-task', (ev) => {
        currentDate = toIsoDate(new Date());
        viewRange = 'day';
        loadTasks(ev.payload);
      });
    })();

    return () => {
      clearInterval(timer);
      unlistenUpdate?.();
      unlistenOpen?.();
      engine?.destroy();
    };
  });
</script>

{#if isMiniMode}
  <MiniTank />
{:else}
  <main class="stage">
    <div class="tank-canvas" bind:this={tankHost}></div>

    <!-- Top HUD (translucent glass, can be hidden!) -->
    {#if !hideHud}
      <header class="top-bar">
        <div class="group">
          <div class="px-glass title-pill">🐟 FishTask</div>
          <div class="date-nav">
            <button class="px-btn glass" onclick={() => shiftPeriod(-1)} title="Previous">◀</button>
            <div class="px-glass date-pill">{rangeInfo.label}</div>
            <button class="px-btn glass" onclick={() => shiftPeriod(1)} title="Next">▶</button>
            <button class="px-btn glass" onclick={goToday}>Today</button>
          </div>
          <div class="range-group">
            {#each (['day', 'week', 'month'] as ViewRange[]) as r}
              <button
                class="px-btn glass"
                class:active={viewRange === r}
                onclick={() => setRange(r)}
              >
                {r.toUpperCase()}
              </button>
            {/each}
          </div>
        </div>

        <div class="group">
          <button class="px-btn glass" onclick={cycleTheme}>🌊 {oceanTheme.toUpperCase()}</button>
          <div class="px-glass clock">{nowText}</div>
          <button class="px-btn glass" onclick={() => (hideHud = true)} title="Hide buttons to enjoy the aquarium">
            👁 Hide
          </button>
        </div>
      </header>
    {:else}
      <button
        class="px-btn glass show-hud-btn"
        onclick={() => (hideHud = false)}
        title="Show controls"
      >
        👁 Show UI
      </button>
    {/if}

    {#if statusError}
      <div class="px-error floating-err">{statusError}</div>
    {/if}

    {#if tasks.length === 0 && !statusError && !hideHud}
      <div class="px-box empty-hint">
        No {viewRange === 'day' ? '' : 'unfinished '}fish for {rangeInfo.label}. Click <strong>+ Add Fish</strong> below!
      </div>
    {/if}

    <!-- Bottom HUD (translucent glass, hides with hideHud) -->
    {#if !hideHud}
      <nav class="bottom-bar">
        <button class="px-btn primary" onclick={() => (showAddModal = true)}>+ Add Fish</button>
        <button class="px-btn glass" onclick={() => (showModes = true)}>🧭 Modes</button>
        <button
          class="px-btn glass"
          onclick={() => {
            pomodoroTaskId = selectedTask?.id ?? null;
            showPomodoro = true;
          }}
        >
          🍅 Pomodoro
        </button>
        <button class="px-btn glass" onclick={() => (showHistory = true)}>📜 History</button>
        <button class="px-btn glass" onclick={() => (showMap = true)}>🗺 Map</button>
        <button class="px-btn glass" onclick={handleMiniTank}>🗗 Mini Tank</button>
        <button class="px-btn glass" onclick={() => (showFishEditor = true)}>🎨 Draw Fish</button>
        <button class="px-btn glass" onclick={() => (showBadges = true)}>🏅 Badges</button>
      </nav>
    {/if}

    <!-- Task Detail Modal (2-column wide) -->
    {#if selectedTask}
      <TaskDrawer
        task={selectedTask}
        {allTasks}
        {taskLinks}
        {criteria}
        {customFishes}
        defaultDate={currentDate}
        onClose={() => (selectedTask = null)}
        onChanged={(keepId) => loadTasks(keepId)}
        onJumpToTask={jumpToTask}
        onStartPomodoro={startPomodoroFor}
      />
    {/if}

    <!-- Fish Mind Map Modal -->
    {#if showMap}
      <FishMapView
        {allTasks}
        {taskLinks}
        onClose={() => (showMap = false)}
        onJumpToTask={jumpToTask}
        onChanged={() => loadGraphData()}
      />
    {/if}

    <!-- Add Fish Modal -->
    {#if showAddModal}
      <AddTaskModal
        defaultDate={currentDate}
        {customFishes}
        onClose={() => (showAddModal = false)}
        onCreated={() => loadTasks()}
      />
    {/if}

    <!-- History Modal -->
    {#if showHistory}
      <HistoryView onClose={() => (showHistory = false)} />
    {/if}

    <!-- Fish Studio Modal -->
    {#if showFishEditor}
      <FishEditor
        {customFishes}
        onClose={() => (showFishEditor = false)}
        onChanged={() => {
          loadCustomFishes();
          loadTasks();
        }}
      />
    {/if}

    <!-- Fish Badges Modal -->
    {#if showBadges}
      <BadgesView onClose={() => (showBadges = false)} />
    {/if}

    <!-- Modes Modal -->
    {#if showModes}
      <ModesView
        {tasks}
        {criteria}
        onClose={() => (showModes = false)}
        onSelectTask={(t) => {
          showModes = false;
          selectedTask = t;
        }}
        onStartPomodoro={startPomodoroFor}
        onCriteriaChanged={loadCriteria}
      />
    {/if}

    <!-- Pomodoro Focus Overlay -->
    {#if showPomodoro}
      <PomodoroView
        {tasks}
        initialTaskId={pomodoroTaskId}
        onClose={() => (showPomodoro = false)}
        onRecorded={() => loadTasks()}
      />
    {/if}
  </main>
{/if}

<style>
  .stage {
    position: relative;
    width: 100%;
    height: 100%;
  }
  .tank-canvas {
    position: absolute;
    inset: 0;
  }
  .top-bar {
    position: absolute;
    top: 12px;
    left: 12px;
    right: 12px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    pointer-events: none;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 8px;
    pointer-events: auto;
  }
  .date-nav,
  .range-group {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .title-pill,
  .date-pill,
  .clock {
    padding: 6px 12px;
    font-size: 15px;
    font-weight: 600;
  }
  .bottom-bar {
    position: absolute;
    bottom: 14px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    justify-content: center;
  }
  .bottom-bar button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .empty-hint {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    padding: 14px 20px;
    font-size: 15px;
    text-align: center;
    pointer-events: none;
  }
  .floating-err {
    position: absolute;
    top: 66px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 35;
  }
  .show-hud-btn {
    position: absolute;
    top: 12px;
    right: 12px;
    opacity: 0.4;
    z-index: 25;
  }
  .show-hud-btn:hover {
    opacity: 1;
  }
</style>
