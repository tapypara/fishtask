<script lang="ts">
  import { createCriterion, deleteCriterion } from '../lib/api';
  import { MANAGEMENT_MODES } from '../lib/modes/registry';
  import type { Criterion, CriterionDataType, TaskItem } from '../lib/types';

  interface Props {
    tasks: TaskItem[];
    criteria: Criterion[];
    onClose: () => void;
    onSelectTask: (task: TaskItem) => void;
    onStartPomodoro: (task: TaskItem) => void;
    onCriteriaChanged: () => void;
  }

  let { tasks, criteria, onClose, onSelectTask, onStartPomodoro, onCriteriaChanged }: Props = $props();

  let selectedModeId = $state(MANAGEMENT_MODES[0].id);
  let showCriteriaMgr = $state(false);
  let weights = $state<Record<string, number>>({ importance: 5, urgency: 4, duration: 2 });

  // New criterion form
  let newName = $state('');
  let newType = $state<CriterionDataType>('number');
  let newMin = $state(1);
  let newMax = $state(5);
  let newUnit = $state('');
  let critError = $state('');

  const activeMode = $derived(
    MANAGEMENT_MODES.find((m) => m.id === selectedModeId) ?? MANAGEMENT_MODES[0],
  );

  const result = $derived(
    activeMode.evaluate({ tasks, criteria, weights }),
  );

  function hexColor(n: number): string {
    return '#' + n.toString(16).padStart(6, '0');
  }

  async function handleAddCriterion(e: SubmitEvent) {
    e.preventDefault();
    critError = '';
    try {
      await createCriterion({
        name: newName,
        dataType: newType,
        minVal: newType === 'boolean' ? 0 : Number(newMin),
        maxVal: newType === 'boolean' ? 1 : Number(newMax),
        unit: newUnit,
      });
      newName = '';
      newUnit = '';
      onCriteriaChanged();
    } catch (err) {
      critError = String(err);
    }
  }

  async function handleDeleteCriterion(id: string) {
    critError = '';
    try {
      await deleteCriterion(id);
      onCriteriaChanged();
    } catch (err) {
      critError = String(err);
    }
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
>
  <section class="px-box panel">
    <div class="head">
      <div class="heading">🧭 Time Management Modes</div>
      <div class="row">
        <button
          class="px-btn"
          class:active={showCriteriaMgr}
          onclick={() => (showCriteriaMgr = !showCriteriaMgr)}
        >
          ⚙ Custom Criteria ({criteria.length})
        </button>
        <button class="px-btn" onclick={onClose}>← Back</button>
      </div>
    </div>

    <div class="layout">
      <!-- Left: Mode Selector -->
      <aside class="sidebar">
        <div class="lbl">SELECT MODE</div>
        {#each MANAGEMENT_MODES as mode}
          <button
            class="px-btn mode-btn"
            class:active={selectedModeId === mode.id && !showCriteriaMgr}
            onclick={() => {
              selectedModeId = mode.id;
              showCriteriaMgr = false;
            }}
          >
            <span>{mode.icon} {mode.name}</span>
          </button>
        {/each}
        <div class="mode-desc">{activeMode.description}</div>

        {#if activeMode.supportsWeights && !showCriteriaMgr}
          <div class="weights-box">
            <div class="lbl">WEIGHTS (0–10)</div>
            {#each criteria as c}
              <label class="w-row">
                <span>{c.name}: <strong>{weights[c.id] ?? 1}</strong></span>
                <input
                  type="range"
                  min="0"
                  max="10"
                  value={weights[c.id] ?? 1}
                  oninput={(e) => {
                    weights = { ...weights, [c.id]: Number((e.currentTarget as HTMLInputElement).value) };
                  }}
                />
              </label>
            {/each}
          </div>
        {/if}
      </aside>

      <!-- Right: Content -->
      <div class="content">
        {#if showCriteriaMgr}
          <div class="crit-mgr">
            <div class="lbl">YOUR CRITERIA</div>
            {#if critError}
              <div class="px-error">{critError}</div>
            {/if}
            <div class="crit-list">
              {#each criteria as c}
                <div class="crit-row">
                  <div>
                    <strong>{c.name}</strong>
                    <span class="muted">
                      ({c.dataType}{c.dataType !== 'boolean' ? `, ${c.minVal}–${c.maxVal} ${c.unit}` : ''})
                    </span>
                  </div>
                  {#if c.isDefault}
                    <span class="muted">Default</span>
                  {:else}
                    <button class="px-btn sm danger" onclick={() => handleDeleteCriterion(c.id)}>✕</button>
                  {/if}
                </div>
              {/each}
            </div>

            <form class="add-crit" onsubmit={handleAddCriterion}>
              <div class="lbl">+ CREATE NEW CRITERION</div>
              <div class="grid2">
                <input class="px-input" bind:value={newName} placeholder="Name (e.g. Difficulty, Energy)" required />
                <select class="px-input" bind:value={newType}>
                  <option value="number">Number / Scale</option>
                  <option value="duration">Duration (min)</option>
                  <option value="boolean">Yes / No</option>
                </select>
                {#if newType !== 'boolean'}
                  <input type="number" class="px-input" bind:value={newMin} placeholder="Min" />
                  <input type="number" class="px-input" bind:value={newMax} placeholder="Max" />
                  <input class="px-input" bind:value={newUnit} placeholder="Unit (e.g. pts, ★, min)" />
                {/if}
              </div>
              <button type="submit" class="px-btn primary">+ Add Criterion</button>
            </form>
          </div>
        {:else if result.layout === 'quadrants'}
          <div class="quad-grid">
            {#each result.groups as g}
              <div class="quad" style="border-color: {g.accent}">
                <div class="quad-title" style="color: {g.accent}">{g.title} ({g.items.length})</div>
                <div class="quad-items">
                  {#if g.items.length === 0}
                    <div class="muted">Empty</div>
                  {:else}
                    {#each g.items as item}
                      <div class="fish-card">
                        <button class="fish-main" onclick={() => onSelectTask(item.task)}>
                          <span class="dot" style="background: {hexColor(item.task.fishColor)}"></span>
                          <span class="fname">{item.task.title}</span>
                          <span class="fbadge">{item.badge}</span>
                        </button>
                        <button class="px-btn sm" onclick={() => onStartPomodoro(item.task)} title="Focus with Pomodoro">🍅</button>
                      </div>
                    {/each}
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        {:else}
          {#each result.groups as g}
            <div class="list-group">
              <div class="quad-title" style="color: {g.accent}">{g.title} ({g.items.length})</div>
              {#if g.items.length === 0}
                <div class="muted">No unfinished fish in the current view range.</div>
              {:else}
                {#each g.items as item, idx}
                  <div class="fish-card">
                    <span class="rank">#{idx + 1}</span>
                    <button class="fish-main" onclick={() => onSelectTask(item.task)}>
                      <span class="dot" style="background: {hexColor(item.task.fishColor)}"></span>
                      <span class="fname">{item.task.title}</span>
                      <span class="fbadge">{item.badge}</span>
                    </button>
                    <button class="px-btn sm" onclick={() => onStartPomodoro(item.task)} title="Focus with Pomodoro">🍅</button>
                  </div>
                {/each}
              {/if}
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </section>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(6, 10, 18, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 40;
  }
  .panel {
    width: 880px;
    max-width: 95vw;
    height: 84vh;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head,
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
  }
  .layout {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 14px;
  }
  .sidebar {
    width: 220px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow-y: auto;
  }
  .mode-btn {
    text-align: left;
  }
  .mode-desc {
    font-size: 12px;
    color: var(--px-muted);
    padding: 6px 4px;
  }
  .weights-box {
    background: #eaf6ff;
    border: 2px solid var(--px-border);
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .w-row {
    display: flex;
    flex-direction: column;
    font-size: 12px;
  }
  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
  }
  .lbl {
    font-size: 12px;
    color: var(--px-accent);
  }
  .muted {
    font-size: 12px;
    color: var(--px-muted);
  }
  .quad-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-template-rows: 1fr 1fr;
    gap: 10px;
    height: 100%;
  }
  .quad {
    background: #f8fcff;
    border: 2px solid var(--px-border);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow-y: auto;
  }
  .quad-title {
    font-size: 14px;
    font-weight: 700;
    margin-bottom: 4px;
  }
  .quad-items,
  .list-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .fish-card {
    display: flex;
    align-items: center;
    gap: 8px;
    background: #ffffff;
    border: 2px solid var(--px-border);
    padding: 6px 8px;
  }
  .rank {
    font-size: 13px;
    color: var(--px-accent);
    width: 24px;
  }
  .fish-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    background: transparent;
    border: none;
    color: var(--px-text);
    font-family: var(--font-pixel);
    cursor: pointer;
    text-align: left;
    padding: 0;
  }
  .fish-main:hover .fname {
    color: var(--px-accent);
  }
  .dot {
    width: 12px;
    height: 12px;
    border: 2px solid var(--px-border);
    flex-shrink: 0;
  }
  .fname {
    flex: 1;
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fbadge {
    font-size: 12px;
    color: var(--px-amber);
    white-space: nowrap;
  }
  .px-btn.sm {
    padding: 3px 8px;
    font-size: 12px;
  }
  .crit-mgr {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .crit-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .crit-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    background: #ffffff;
    border: 2px solid var(--px-border);
    padding: 8px 10px;
    font-size: 14px;
  }
  .add-crit {
    background: #eaf6ff;
    border: 2px dashed var(--px-accent);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
</style>
