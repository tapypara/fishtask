<script lang="ts">
  import { addTaskLink, deleteTaskLink } from '../lib/api';
  import { getPresetFishDataUrl } from '../lib/aquarium/fishTexture';
  import type { TaskBrief, TaskLink } from '../lib/types';

  interface Props {
    allTasks: TaskBrief[];
    taskLinks: TaskLink[];
    onClose: () => void;
    onJumpToTask: (taskId: string) => void;
    onChanged: () => void;
  }

  let { allTasks, taskLinks, onClose, onJumpToTask, onChanged }: Props = $props();

  interface NodePos {
    x: number;
    y: number;
  }

  let positions = $state<Record<string, NodePos>>({});
  let draggingId = $state<string | null>(null);
  let dragOffset = { x: 0, y: 0 };
  let boardEl = $state<HTMLDivElement | null>(null);

  let fromId = $state('');
  let toId = $state('');
  let label = $state('');
  let errMsg = $state('');

  // Auto-arrange new nodes in a clean circle/mind-map layout
  $effect(() => {
    const next = { ...positions };
    let changed = false;
    const n = Math.max(1, allTasks.length);
    const cx = 390;
    const cy = 230;
    const rx = Math.min(280, 120 + n * 24);
    const ry = Math.min(175, 95 + n * 14);
    allTasks.forEach((t, idx) => {
      if (!next[t.id]) {
        const angle = (idx / n) * Math.PI * 2 - Math.PI / 2;
        next[t.id] = {
          x: n === 1 ? cx : Math.round(cx + Math.cos(angle) * rx),
          y: n === 1 ? cy : Math.round(cy + Math.sin(angle) * ry),
        };
        changed = true;
      }
    });
    if (changed) positions = next;
  });

  function startDrag(e: PointerEvent, id: string) {
    if (!boardEl) return;
    const rect = boardEl.getBoundingClientRect();
    const pos = positions[id] ?? { x: 200, y: 200 };
    draggingId = id;
    dragOffset = {
      x: e.clientX - rect.left - pos.x,
      y: e.clientY - rect.top - pos.y,
    };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function onDragMove(e: PointerEvent) {
    if (!draggingId || !boardEl) return;
    const rect = boardEl.getBoundingClientRect();
    const nx = Math.max(70, Math.min(rect.width - 70, e.clientX - rect.left - dragOffset.x));
    const ny = Math.max(46, Math.min(rect.height - 46, e.clientY - rect.top - dragOffset.y));
    positions = { ...positions, [draggingId]: { x: nx, y: ny } };
  }

  function endDrag() {
    draggingId = null;
  }

  async function handleConnect(e: SubmitEvent) {
    e.preventDefault();
    errMsg = '';
    if (!fromId || !toId) return;
    try {
      await addTaskLink(fromId, toId, label || 'Related');
      label = '';
      onChanged();
    } catch (err) {
      errMsg = String(err);
    }
  }

  async function handleRemoveLink(id: string) {
    errMsg = '';
    try {
      await deleteTaskLink(id);
      onChanged();
    } catch (err) {
      errMsg = String(err);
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
      <div>
        <div class="heading">🗺 Fish Mind Map</div>
        <div class="muted">Drag fish to arrange your map · Double-click any fish to open its details</div>
      </div>
      <button class="px-btn" onclick={onClose}>← Back</button>
    </div>

    <form class="connect-bar" onsubmit={handleConnect}>
      <select class="px-input" bind:value={fromId} required>
        <option value="">From fish...</option>
        {#each allTasks as t}
          <option value={t.id}>🐟 {t.shortName} — {t.title}</option>
        {/each}
      </select>
      <span class="arrow">➔</span>
      <select class="px-input" bind:value={toId} required>
        <option value="">To fish...</option>
        {#each allTasks as t}
          <option value={t.id}>🐟 {t.shortName} — {t.title}</option>
        {/each}
      </select>
      <input class="px-input" bind:value={label} placeholder="Relation label (optional)" />
      <button type="submit" class="px-btn primary">+ Connect</button>
    </form>

    {#if errMsg}
      <div class="px-error">{errMsg}</div>
    {/if}

    <div
      class="board"
      role="application"
      aria-label="Fish Mind Map"
      bind:this={boardEl}
      onpointermove={onDragMove}
      onpointerup={endDrag}
      onpointercancel={endDrag}
    >
      <!-- SVG Connection Lines -->
      <svg class="lines-svg">
        <defs>
          <marker id="arrowhead" markerWidth="10" markerHeight="7" refX="9" refY="3.5" orient="auto">
            <polygon points="0 0, 10 3.5, 0 7" fill="#0f7cc9" />
          </marker>
        </defs>
        {#each taskLinks as link}
          {@const a = positions[link.fromTaskId]}
          {@const b = positions[link.toTaskId]}
          {#if a && b}
            <line
              x1={a.x}
              y1={a.y}
              x2={b.x}
              y2={b.y}
              stroke="#0f7cc9"
              stroke-width="3"
              stroke-dasharray="6 4"
              marker-end="url(#arrowhead)"
            />
          {/if}
        {/each}
      </svg>

      <!-- Clickable Relation Labels (click to delete link) -->
      {#each taskLinks as link}
        {@const a = positions[link.fromTaskId]}
        {@const b = positions[link.toTaskId]}
        {#if a && b}
          <button
            class="edge-pill"
            style="left: {(a.x + b.x) / 2}px; top: {(a.y + b.y) / 2}px;"
            onclick={() => handleRemoveLink(link.id)}
            title="Click to remove this link"
          >
            {link.label || 'linked'} ✕
          </button>
        {/if}
      {/each}

      <!-- Draggable Fish Nodes -->
      {#each allTasks as t (t.id)}
        {@const pos = positions[t.id] ?? { x: 200, y: 200 }}
        <div
          class="node"
          role="button"
          tabindex="0"
          style="left: {pos.x}px; top: {pos.y}px;"
          onpointerdown={(e) => startDrag(e, t.id)}
          ondblclick={() => onJumpToTask(t.id)}
          title={`${t.title} — Drag to move, double-click to open`}
        >
          <img
            src={t.customFishImage ?? getPresetFishDataUrl(t.fishColor, t.fishShape)}
            alt={t.shortName}
            draggable="false"
          />
          <div class="node-name">{t.shortName}</div>
        </div>
      {/each}

      {#if allTasks.length === 0}
        <div class="empty-msg">No fish yet! Add some fish first to build your mind map.</div>
      {/if}
    </div>
  </section>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(12, 28, 48, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 42;
  }
  .panel {
    width: 920px;
    max-width: 96vw;
    height: 86vh;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
  }
  .muted {
    font-size: 13px;
    color: var(--px-muted);
  }
  .connect-bar {
    display: grid;
    grid-template-columns: 1fr auto 1fr 1fr auto;
    gap: 6px;
    align-items: center;
  }
  .arrow {
    font-size: 18px;
    color: var(--px-accent);
  }
  .board {
    position: relative;
    flex: 1;
    overflow: hidden;
    background-color: #f0f9ff;
    background-image: radial-gradient(#b8ddf5 1.5px, transparent 1.5px);
    background-size: 24px 24px;
    border: 3px solid var(--px-border);
  }
  .lines-svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .edge-pill {
    position: absolute;
    transform: translate(-50%, -50%);
    background: #ffffff;
    border: 2px solid var(--px-accent);
    color: var(--px-text);
    font-family: var(--font-pixel);
    font-size: 11px;
    padding: 2px 7px;
    cursor: pointer;
    z-index: 6;
  }
  .edge-pill:hover {
    background: #ffe3e7;
    border-color: var(--px-red);
  }
  .node {
    position: absolute;
    transform: translate(-50%, -50%);
    background: #ffffff;
    border: 3px solid var(--px-border);
    box-shadow: 0 4px 0 rgba(27, 53, 84, 0.22);
    padding: 6px 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    cursor: grab;
    z-index: 10;
    min-width: 96px;
  }
  .node:active {
    cursor: grabbing;
    z-index: 15;
  }
  .node img {
    width: 68px;
    height: 44px;
    object-fit: contain;
    pointer-events: none;
  }
  .node-name {
    font-size: 13px;
    font-weight: 700;
    color: var(--px-text);
    white-space: nowrap;
  }
  .empty-msg {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    color: var(--px-muted);
    font-size: 15px;
  }
</style>
