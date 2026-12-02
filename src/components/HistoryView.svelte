<script lang="ts">
  import { onMount } from 'svelte';
  import { listHistory } from '../lib/api';
  import type { HistoryEntry } from '../lib/types';

  interface Props {
    onClose: () => void;
  }

  let { onClose }: Props = $props();

  let entries = $state<HistoryEntry[]>([]);
  let search = $state('');
  let statusFilter = $state<'all' | 'ongoing' | 'done' | 'missed'>('all');
  let loading = $state(true);
  let errorMsg = $state('');

  function hexColor(n: number): string {
    return '#' + n.toString(16).padStart(6, '0');
  }

  function formatDateHeader(iso: string): string {
    const [y, m, d] = iso.split('-').map(Number);
    const dt = new Date(y, m - 1, d);
    return dt.toLocaleDateString('en-US', { weekday: 'long', year: 'numeric', month: 'short', day: '2-digit' });
  }

  function timePart(iso: string): string {
    return iso.split('T')[1] ?? iso;
  }

  function isOngoing(status: string): boolean {
    return status === 'upcoming' || status === 'active';
  }

  const filtered = $derived(
    entries.filter((e) => {
      if (statusFilter === 'ongoing' && !isOngoing(e.status)) return false;
      if (statusFilter === 'done' && e.status !== 'done') return false;
      if (statusFilter === 'missed' && e.status !== 'missed') return false;
      if (search.trim()) {
        const q = search.trim().toLowerCase();
        if (!e.title.toLowerCase().includes(q) && !e.shortName.toLowerCase().includes(q)) return false;
      }
      return true;
    }),
  );

  const grouped = $derived.by(() => {
    const map = new Map<string, HistoryEntry[]>();
    for (const item of filtered) {
      const list = map.get(item.date) ?? [];
      list.push(item);
      map.set(item.date, list);
    }
    return Array.from(map.entries());
  });

  const ongoingCount = $derived(filtered.filter((e) => isOngoing(e.status)).length);
  const doneCount = $derived(filtered.filter((e) => e.status === 'done').length);
  const missedCount = $derived(filtered.filter((e) => e.status === 'missed').length);

  onMount(async () => {
    try {
      entries = await listHistory(300);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      loading = false;
    }
  });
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
      <div class="heading">📜 History Log (Today & Past)</div>
      <div class="summary">
        <span class="chip ongoing">⏳ Ongoing: {ongoingCount}</span>
        <span class="chip done">✓ Done: {doneCount}</span>
        <span class="chip missed">✕ Missed: {missedCount}</span>
        <button class="px-btn" onclick={onClose}>← Back</button>
      </div>
    </div>

    <div class="controls">
      <input class="px-input search" bind:value={search} placeholder="🔎 Search task name..." />
      <div class="filters">
        {#each (['all', 'ongoing', 'done', 'missed'] as const) as f}
          <button
            class="px-btn"
            class:active={statusFilter === f}
            onclick={() => (statusFilter = f)}
          >
            {f.toUpperCase()}
          </button>
        {/each}
      </div>
    </div>

    {#if errorMsg}
      <div class="px-error">{errorMsg}</div>
    {/if}

    <div class="body">
      {#if loading}
        <div class="muted">Loading history...</div>
      {:else if grouped.length === 0}
        <div class="muted">No matching tasks found for today or past days.</div>
      {:else}
        {#each grouped as [date, items]}
          <div class="day-group">
            <div class="day-title">{formatDateHeader(date)}</div>
            {#each items as item}
              <div class="entry" class:missed={item.status === 'missed'}>
                <span class="dot" style="background: {hexColor(item.fishColor)}"></span>
                <div class="info">
                  <div class="name">{item.title}</div>
                  <div class="time">{timePart(item.startAt)} – {timePart(item.endAt)}</div>
                </div>
                <span
                  class="status-tag"
                  class:done={item.status === 'done'}
                  class:missed={item.status === 'missed'}
                  class:ongoing={isOngoing(item.status)}
                >
                  {item.status.toUpperCase()}
                </span>
              </div>
            {/each}
          </div>
        {/each}
      {/if}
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
    width: 740px;
    max-width: 94vw;
    height: 82vh;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
  }
  .summary {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip {
    font-size: 12px;
    padding: 4px 8px;
    border: 2px solid var(--px-border);
  }
  .chip.ongoing {
    background: rgba(86, 194, 255, 0.18);
    color: var(--px-accent);
  }
  .chip.done {
    background: rgba(105, 216, 124, 0.2);
    color: var(--px-green);
  }
  .chip.missed {
    background: rgba(255, 107, 122, 0.2);
    color: var(--px-red);
  }
  .controls {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }
  .search {
    flex: 1;
    min-width: 180px;
  }
  .filters {
    display: flex;
    gap: 4px;
  }
  .body {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding-right: 4px;
  }
  .day-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .day-title {
    font-size: 14px;
    color: var(--px-accent);
    border-bottom: 2px solid var(--px-highlight);
    padding-bottom: 3px;
  }
  .entry {
    display: flex;
    align-items: center;
    gap: 10px;
    background: #ffffff;
    border: 2px solid var(--px-border);
    padding: 8px 10px;
  }
  .entry.missed {
    border-color: var(--px-red);
    background: #fff3f5;
  }
  .dot {
    width: 14px;
    height: 14px;
    border: 2px solid var(--px-border);
    flex-shrink: 0;
  }
  .info {
    flex: 1;
  }
  .name {
    font-size: 15px;
    font-weight: 600;
  }
  .time,
  .muted {
    font-size: 12px;
    color: var(--px-muted);
  }
  .status-tag {
    font-size: 12px;
    padding: 2px 8px;
    border: 2px solid var(--px-border);
  }
  .status-tag.ongoing {
    color: var(--px-accent);
    background: rgba(86, 194, 255, 0.15);
  }
  .status-tag.done {
    color: var(--px-green);
    background: rgba(105, 216, 124, 0.15);
  }
  .status-tag.missed {
    color: var(--px-red);
    background: rgba(255, 107, 122, 0.15);
  }
</style>
