<script lang="ts">
  import { onMount } from 'svelte';
  import { listBadges } from '../lib/api';
  import { getPresetFishDataUrl } from '../lib/aquarium/fishTexture';
  import type { BadgeItem } from '../lib/types';

  interface Props {
    onClose: () => void;
  }

  let { onClose }: Props = $props();

  let badges = $state<BadgeItem[]>([]);
  let loading = $state(true);
  let errorMsg = $state('');

  const totalCompleted = $derived(badges.reduce((acc, b) => acc + b.completedCount, 0));

  function formatDate(iso: string | null): string {
    if (!iso) return '';
    return iso.slice(0, 10);
  }

  onMount(async () => {
    try {
      badges = await listBadges();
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
      <div>
        <div class="heading">🏅 Fish Badge Collection</div>
        <div class="sub">Complete tasks to collect your fish as badges! Total completed: <strong>{totalCompleted}</strong></div>
      </div>
      <button class="px-btn" onclick={onClose}>← Back</button>
    </div>

    {#if errorMsg}
      <div class="px-error">{errorMsg}</div>
    {/if}

    <div class="body">
      {#if loading}
        <div class="muted">Loading badges...</div>
      {:else if badges.length === 0}
        <div class="empty-box">
          <div class="big-emoji">🐟</div>
          <div>No fish badges yet!</div>
          <div class="muted">Mark any task slot as <strong>Done</strong> to earn its fish badge.</div>
        </div>
      {:else}
        <div class="badge-grid">
          {#each badges as b}
            <div class="badge-card">
              <div class="count-pill">×{b.completedCount}</div>
              <div class="medal-ring">
                <img
                  src={b.customFishImage ?? getPresetFishDataUrl(b.fishColor, b.fishShape)}
                  alt={b.shortName}
                />
              </div>
              <div class="b-title">{b.title}</div>
              {#if b.lastCompletedAt}
                <div class="b-date">Last: {formatDate(b.lastCompletedAt)}</div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </section>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(6, 10, 18, 0.74);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 42;
  }
  .panel {
    width: 780px;
    max-width: 94vw;
    height: 82vh;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
  }
  .heading {
    font-size: 20px;
    font-weight: 700;
  }
  .sub,
  .muted {
    font-size: 13px;
    color: var(--px-muted);
  }
  .body {
    flex: 1;
    overflow-y: auto;
  }
  .empty-box {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    text-align: center;
  }
  .big-emoji {
    font-size: 48px;
  }
  .badge-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(175px, 1fr));
    gap: 12px;
  }
  .badge-card {
    position: relative;
    background: linear-gradient(180deg, #ffffff, #e8f5ff);
    border: 3px solid var(--px-border);
    box-shadow: inset 2px 2px 0 rgba(255, 210, 63, 0.35);
    padding: 14px 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    text-align: center;
  }
  .count-pill {
    position: absolute;
    top: 8px;
    right: 8px;
    background: var(--px-amber);
    color: #0a0f18;
    border: 2px solid #0a0f18;
    font-size: 13px;
    font-weight: 700;
    padding: 1px 7px;
  }
  .medal-ring {
    width: 112px;
    height: 76px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: radial-gradient(circle, rgba(255, 224, 130, 0.2), transparent 72%);
  }
  .medal-ring img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    filter: drop-shadow(0 3px 4px rgba(0, 0, 0, 0.45));
  }
  .b-title {
    font-size: 14px;
    font-weight: 700;
  }
  .b-date {
    font-size: 11px;
    color: var(--px-muted);
  }
</style>
