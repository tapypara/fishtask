<script lang="ts">
  import { createTask } from '../lib/api';
  import { FISH_COLORS, type CustomFish, type FishShape, type RecurrenceKind } from '../lib/types';

  interface Props {
    defaultDate: string;
    customFishes: CustomFish[];
    onClose: () => void;
    onCreated: () => void;
  }

  let { defaultDate, customFishes, onClose, onCreated }: Props = $props();

  let title = $state('');
  let shortName = $state('');
  let notes = $state('');
  let fishColor = $state(FISH_COLORS[0].value);
  let fishShape = $state<FishShape>('round');
  let customFishId = $state<string | null>(null);
  let startDate = $state('');
  let startTime = $state('14:00');
  let endDate = $state('');
  let endTime = $state('15:00');

  let recurrenceKind = $state<RecurrenceKind>('none');
  let daysOfWeek = $state<number[]>([1, 3, 5]);
  let untilDate = $state('');

  let errorMsg = $state('');
  let saving = $state(false);

  const WEEKDAYS = [
    { d: 1, label: 'Mon' },
    { d: 2, label: 'Tue' },
    { d: 3, label: 'Wed' },
    { d: 4, label: 'Thu' },
    { d: 5, label: 'Fri' },
    { d: 6, label: 'Sat' },
    { d: 7, label: 'Sun' },
  ];

  $effect(() => {
    if (!startDate) startDate = defaultDate;
    if (!endDate) endDate = defaultDate;
  });

  function toggleWeekday(d: number) {
    if (daysOfWeek.includes(d)) {
      daysOfWeek = daysOfWeek.filter((x) => x !== d);
    } else {
      daysOfWeek = [...daysOfWeek, d].sort((a, b) => a - b);
    }
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    errorMsg = '';
    saving = true;
    try {
      await createTask({
        title,
        shortName,
        notes,
        fishColor,
        fishShape,
        customFishId,
        startAt: `${startDate}T${startTime}`,
        endAt: `${endDate}T${endTime}`,
        recurrence:
          recurrenceKind === 'none'
            ? null
            : {
                kind: recurrenceKind,
                daysOfWeek,
                until: untilDate.trim() ? untilDate.trim() : null,
              },
      });
      onCreated();
      onClose();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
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
  <form class="px-box modal" onsubmit={handleSubmit}>
    <div class="head">
      <div class="heading">🐟 New Fish Task</div>
      <button type="button" class="px-btn" onclick={onClose}>✕</button>
    </div>

    {#if errorMsg}
      <div class="px-error">{errorMsg}</div>
    {/if}

    <div class="field">
      <label for="f-title">TASK TITLE *</label>
      <input id="f-title" class="px-input" bind:value={title} placeholder="e.g. Math Homework Chapter 4" required />
    </div>

    <div class="field">
      <label for="f-short">SHORT LABEL (shown under fish)</label>
      <input id="f-short" class="px-input" bind:value={shortName} placeholder="e.g. Math" maxlength="16" />
    </div>

    <div class="grid2">
      <div class="field">
        <label for="f-sd">START DATE</label>
        <input id="f-sd" type="date" class="px-input" bind:value={startDate} required />
      </div>
      <div class="field">
        <label for="f-st">START TIME</label>
        <input id="f-st" type="time" class="px-input" bind:value={startTime} required />
      </div>
      <div class="field">
        <label for="f-ed">END DATE</label>
        <input id="f-ed" type="date" class="px-input" bind:value={endDate} required />
      </div>
      <div class="field">
        <label for="f-et">END TIME</label>
        <input id="f-et" type="time" class="px-input" bind:value={endTime} required />
      </div>
    </div>

    <div class="field">
      <label for="f-rec">REPEAT SCHEDULE</label>
      <select id="f-rec" class="px-input" bind:value={recurrenceKind}>
        <option value="none">One-time (no repeat)</option>
        <option value="daily">Daily</option>
        <option value="weekdays">Specific weekdays</option>
        <option value="weekly">Weekly</option>
        <option value="monthly">Monthly</option>
      </select>
    </div>

    {#if recurrenceKind === 'weekdays'}
      <div class="field">
        <span class="lbl">DAYS OF WEEK</span>
        <div class="row wrap">
          {#each WEEKDAYS as w}
            <button
              type="button"
              class="px-btn sm"
              class:active={daysOfWeek.includes(w.d)}
              onclick={() => toggleWeekday(w.d)}
            >
              {w.label}
            </button>
          {/each}
        </div>
      </div>
    {/if}

    {#if recurrenceKind !== 'none'}
      <div class="field">
        <label for="f-until">REPEAT UNTIL (optional, defaults to +60 days)</label>
        <input id="f-until" type="date" class="px-input" bind:value={untilDate} />
      </div>
    {/if}

    <div class="field">
      <span class="lbl">FISH APPEARANCE</span>
      {#if customFishes.length > 0}
        <select
          class="px-input"
          value={customFishId ?? ''}
          onchange={(e) => {
            const v = (e.currentTarget as HTMLSelectElement).value;
            customFishId = v ? v : null;
          }}
        >
          <option value="">🐟 Preset Fish (choose shape & color below)</option>
          {#each customFishes as cf}
            <option value={cf.id}>🎨 Custom: {cf.name}</option>
          {/each}
        </select>
      {/if}
      {#if !customFishId}
        <div class="row">
          {#each (['round', 'tropical', 'long'] as FishShape[]) as s}
            <button
              type="button"
              class="px-btn sm"
              class:active={fishShape === s}
              onclick={() => (fishShape = s)}
            >
              {s.toUpperCase()}
            </button>
          {/each}
        </div>
        <div class="swatches">
          {#each FISH_COLORS as c}
            <button
              type="button"
              class="swatch"
              class:picked={fishColor === c.value}
              style="background: {c.hex}"
              title={c.name}
              onclick={() => (fishColor = c.value)}
            ></button>
          {/each}
        </div>
      {/if}
    </div>

    <div class="field">
      <label for="f-notes">NOTES</label>
      <textarea id="f-notes" class="px-input" rows="2" bind:value={notes} placeholder="Optional details..."></textarea>
    </div>

    <div class="actions">
      <button type="button" class="px-btn" onclick={onClose}>Cancel</button>
      <button type="submit" class="px-btn primary" disabled={saving}>
        {saving ? 'Saving...' : 'Create Fish'}
      </button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(6, 10, 18, 0.65);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 40;
  }
  .modal {
    width: 450px;
    max-width: 92vw;
    max-height: 90vh;
    overflow-y: auto;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .heading {
    font-size: 18px;
    font-weight: 700;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  label,
  .lbl {
    font-size: 12px;
    color: var(--px-accent);
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 6px;
  }
  .row.wrap {
    flex-wrap: wrap;
  }
  .px-btn.sm {
    padding: 4px 8px;
    font-size: 12px;
  }
  .swatches {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 4px;
  }
  .swatch {
    width: 26px;
    height: 26px;
    border: 3px solid var(--px-border);
    cursor: pointer;
  }
  .swatch.picked {
    outline: 3px solid #ffffff;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }
</style>
