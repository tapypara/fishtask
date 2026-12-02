<script lang="ts">
  import {
    addShortcut,
    addSlot,
    addTaskLink,
    deleteShortcut,
    deleteSlot,
    deleteTask,
    deleteTaskLink,
    openShortcut,
    pickPath,
    setSlotStatus,
    setTaskCriterion,
    testReminder,
    updateTask,
  } from '../lib/api';
  import { getPresetFishDataUrl } from '../lib/aquarium/fishTexture';
  import {
    FISH_COLORS,
    type Criterion,
    type CustomFish,
    type FishShape,
    type TaskBrief,
    type TaskItem,
    type TaskLink,
    type TaskSlot,
  } from '../lib/types';

  interface Props {
    task: TaskItem;
    allTasks: TaskBrief[];
    taskLinks: TaskLink[];
    criteria: Criterion[];
    customFishes: CustomFish[];
    defaultDate: string;
    onClose: () => void;
    onChanged: (keepTaskId?: string) => void;
    onJumpToTask: (taskId: string) => void;
    onStartPomodoro: (task: TaskItem) => void;
  }

  let {
    task,
    allTasks,
    taskLinks,
    criteria,
    customFishes,
    defaultDate,
    onClose,
    onChanged,
    onJumpToTask,
    onStartPomodoro,
  }: Props = $props();

  let title = $state('');
  let shortName = $state('');
  let notes = $state('');
  let fishColor = $state(0xff9f43);
  let fishShape = $state<FishShape>('round');
  let customFishId = $state<string | null>(null);

  let newStartDate = $state('');
  let newStartTime = $state('16:00');
  let newEndDate = $state('');
  let newEndTime = $state('17:00');

  let linkTargetId = $state('');
  let linkLabel = $state('');

  let errorMsg = $state('');
  let slotError = $state('');
  let shortcutError = $state('');
  let linkError = $state('');
  let savedToast = $state('');

  $effect(() => {
    title = task.title;
    shortName = task.shortName;
    notes = task.notes;
    fishColor = task.fishColor;
    fishShape = task.fishShape;
    customFishId = task.customFishId;
    newStartDate = defaultDate;
    newEndDate = defaultDate;
    errorMsg = '';
    slotError = '';
    shortcutError = '';
    linkError = '';
  });

  const relatedLinks = $derived(
    taskLinks
      .filter((l) => l.fromTaskId === task.id || l.toTaskId === task.id)
      .map((l) => {
        const otherId = l.fromTaskId === task.id ? l.toTaskId : l.fromTaskId;
        const other = allTasks.find((t) => t.id === otherId);
        return { link: l, other };
      })
      .filter((x) => x.other !== undefined),
  );

  const linkableTasks = $derived(
    allTasks.filter(
      (t) =>
        t.id !== task.id &&
        !relatedLinks.some((r) => r.other?.id === t.id),
    ),
  );

  const previewImg = $derived(
    customFishId
      ? (customFishes.find((f) => f.id === customFishId)?.imageData ?? getPresetFishDataUrl(fishColor, fishShape))
      : getPresetFishDataUrl(fishColor, fishShape),
  );

  async function handleSaveInfo() {
    errorMsg = '';
    try {
      await updateTask({
        id: task.id,
        title,
        shortName,
        notes,
        fishColor,
        fishShape,
        customFishId,
      });
      savedToast = 'Saved!';
      setTimeout(() => (savedToast = ''), 1500);
      onChanged(task.id);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleAddSlot() {
    slotError = '';
    try {
      await addSlot(task.id, `${newStartDate}T${newStartTime}`, `${newEndDate}T${newEndTime}`);
      onChanged(task.id);
    } catch (err) {
      slotError = String(err);
    }
  }

  async function handleToggleSlot(slot: TaskSlot) {
    errorMsg = '';
    try {
      const next = slot.status === 'done' ? 'upcoming' : 'done';
      await setSlotStatus(slot.id, next);
      onChanged(task.id);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleDeleteSlot(slotId: string) {
    errorMsg = '';
    try {
      await deleteSlot(slotId);
      onChanged(task.id);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handlePickShortcut(kind: 'file' | 'folder') {
    shortcutError = '';
    try {
      const picked = await pickPath(kind);
      if (!picked) return;
      await addShortcut(task.id, '', picked, kind);
      onChanged(task.id);
    } catch (err) {
      shortcutError = String(err);
    }
  }

  async function handleOpenShortcut(path: string) {
    shortcutError = '';
    try {
      await openShortcut(path);
    } catch (err) {
      shortcutError = String(err);
    }
  }

  async function handleDeleteShortcut(id: string) {
    shortcutError = '';
    try {
      await deleteShortcut(id);
      onChanged(task.id);
    } catch (err) {
      shortcutError = String(err);
    }
  }

  async function handleAddLink() {
    linkError = '';
    if (!linkTargetId) return;
    try {
      await addTaskLink(task.id, linkTargetId, linkLabel || 'Related');
      linkTargetId = '';
      linkLabel = '';
      onChanged(task.id);
    } catch (err) {
      linkError = String(err);
    }
  }

  async function handleDeleteLink(id: string) {
    linkError = '';
    try {
      await deleteTaskLink(id);
      onChanged(task.id);
    } catch (err) {
      linkError = String(err);
    }
  }

  async function handleCriterionChange(criterionId: string, val: number) {
    try {
      await setTaskCriterion(task.id, criterionId, val);
      onChanged(task.id);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleTestReminder() {
    try {
      await testReminder(
        task.id,
        task.title,
        task.shortName,
        task.activeSlot.startAt,
        task.activeSlot.endAt,
      );
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleDeleteTask() {
    errorMsg = '';
    try {
      await deleteTask(task.id);
      onClose();
      onChanged();
    } catch (err) {
      errorMsg = String(err);
    }
  }

  function formatSlot(s: TaskSlot): string {
    const [sd, st] = s.startAt.split('T');
    const [ed, et] = s.endAt.split('T');
    return sd === ed ? `${sd} · ${st}–${et}` : `${sd} ${st} → ${ed} ${et}`;
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
>
  <section class="px-box modal">
    <div class="head">
      <div class="head-left">
        <img class="fish-hero" src={previewImg} alt={shortName} />
        <div>
          <div class="drawer-title">{title || 'Fish Details'}</div>
          <div class="muted">Label: {shortName} · 🍅 ×{task.pomodoroCount}</div>
        </div>
      </div>
      <div class="row">
        <button class="px-btn primary" onclick={handleSaveInfo}>💾 Save</button>
        <button class="px-btn" onclick={() => onStartPomodoro(task)}>🍅 Focus</button>
        <button class="px-btn" onclick={handleTestReminder} title="Test Windows notification">🔔</button>
        {#if savedToast}<span class="saved">{savedToast}</span>{/if}
        <button class="px-btn" onclick={onClose}>✕</button>
      </div>
    </div>

    {#if errorMsg}
      <div class="px-error">{errorMsg}</div>
    {/if}

    <div class="cols">
      <!-- LEFT COLUMN: Info, Appearance, Criteria -->
      <div class="col">
        <div class="section">
          <label for="d-title">TASK TITLE</label>
          <input id="d-title" class="px-input" bind:value={title} />
        </div>

        <div class="section">
          <label for="d-short">SHORT LABEL</label>
          <input id="d-short" class="px-input" bind:value={shortName} maxlength="16" />
        </div>

        <div class="section">
          <label for="d-notes">NOTES</label>
          <textarea id="d-notes" class="px-input" rows="3" bind:value={notes} placeholder="Write notes or checklist..."></textarea>
        </div>

        <div class="section">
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
              <option value="">🐟 Preset Fish</option>
              {#each customFishes as cf}
                <option value={cf.id}>🎨 Custom: {cf.name}</option>
              {/each}
            </select>
          {/if}
          {#if !customFishId}
            <div class="row">
              {#each (['round', 'tropical', 'long'] as FishShape[]) as s}
                <button type="button" class="px-btn sm" class:active={fishShape === s} onclick={() => (fishShape = s)}>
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

        <div class="section">
          <div class="lbl">CRITERIA (for Modes)</div>
          <div class="slot-list">
            {#each criteria as c}
              {@const cur = task.criteriaValues[c.id] ?? (c.dataType === 'boolean' ? 0 : c.id === 'duration' ? 30 : 3)}
              <div class="slot-row">
                <span class="slot-time">{c.name}</span>
                {#if c.dataType === 'boolean'}
                  <button
                    class="px-btn sm"
                    class:active={cur >= 1}
                    onclick={() => handleCriterionChange(c.id, cur >= 1 ? 0 : 1)}
                  >
                    {cur >= 1 ? 'YES' : 'NO'}
                  </button>
                {:else}
                  <div class="row">
                    <input
                      type="number"
                      class="px-input crit-num"
                      min={c.minVal}
                      max={c.maxVal}
                      value={cur}
                      onchange={(e) => handleCriterionChange(c.id, Number((e.currentTarget as HTMLInputElement).value))}
                    />
                    <span class="muted">{c.unit}</span>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        </div>
      </div>

      <!-- RIGHT COLUMN: Shortcuts, Linked Fish, Time Slots -->
      <div class="col">
        <!-- Linked Fish References -->
        <div class="section">
          <div class="lbl">🔗 LINKED FISH ({relatedLinks.length})</div>
          {#if linkError}<div class="px-error">{linkError}</div>{/if}
          {#if relatedLinks.length === 0}
            <div class="muted">Connect this fish to related fish (shows on Mind Map!).</div>
          {:else}
            <div class="slot-list">
              {#each relatedLinks as item}
                {#if item.other}
                  <div class="slot-row">
                    <button class="sc-open" onclick={() => item.other && onJumpToTask(item.other.id)}>
                      <span class="sc-label">🐟 {item.other.title}</span>
                      {#if item.link.label}
                        <span class="sc-path">Relation: {item.link.label}</span>
                      {/if}
                    </button>
                    <button class="px-btn sm danger" onclick={() => handleDeleteLink(item.link.id)} title="Unlink">✕</button>
                  </div>
                {/if}
              {/each}
            </div>
          {/if}
          {#if linkableTasks.length > 0}
            <div class="link-add">
              <select class="px-input" bind:value={linkTargetId}>
                <option value="">-- Pick another fish --</option>
                {#each linkableTasks as other}
                  <option value={other.id}>🐟 {other.title}</option>
                {/each}
              </select>
              <input class="px-input" bind:value={linkLabel} placeholder="Relation (e.g. Next step)" />
              <button class="px-btn sm primary" onclick={handleAddLink} disabled={!linkTargetId}>+ Link</button>
            </div>
          {/if}
        </div>

        <!-- Local File/Folder Shortcuts -->
        <div class="section">
          <div class="row-between">
            <div class="lbl">📁 SHORTCUTS ({task.shortcuts.length})</div>
            <div class="row">
              <button class="px-btn sm" onclick={() => handlePickShortcut('file')}>+ File</button>
              <button class="px-btn sm" onclick={() => handlePickShortcut('folder')}>+ Folder</button>
            </div>
          </div>
          {#if shortcutError}<div class="px-error">{shortcutError}</div>{/if}
          {#if task.shortcuts.length === 0}
            <div class="muted">Link local files or folders to open in 1 click.</div>
          {:else}
            <div class="slot-list">
              {#each task.shortcuts as sc}
                <div class="slot-row">
                  <button class="sc-open" onclick={() => handleOpenShortcut(sc.targetPath)} title={sc.targetPath}>
                    <span class="sc-label">{sc.kind === 'folder' ? '📁' : '📄'} {sc.label}</span>
                    <span class="sc-path">{sc.targetPath}</span>
                  </button>
                  <button class="px-btn sm danger" onclick={() => handleDeleteShortcut(sc.id)}>✕</button>
                </div>
              {/each}
            </div>
          {/if}
        </div>

        <!-- Time Slots -->
        <div class="section">
          <div class="lbl">⏰ TIME SLOTS ({task.slots.length})</div>
          <div class="slot-list">
            {#each task.slots as slot}
              <div class="slot-row" class:done={slot.status === 'done'} class:missed={slot.status === 'missed'}>
                <div class="slot-info">
                  <div class="slot-time">{formatSlot(slot)}</div>
                  <div class="slot-status">{slot.status.toUpperCase()}</div>
                </div>
                <div class="slot-btns">
                  <button
                    class="px-btn sm"
                    class:primary={slot.status !== 'done'}
                    onclick={() => handleToggleSlot(slot)}
                    title="Toggle Done"
                  >
                    {slot.status === 'done' ? '↩' : '✓'}
                  </button>
                  {#if task.slots.length > 1}
                    <button class="px-btn sm danger" onclick={() => handleDeleteSlot(slot.id)}>✕</button>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </div>

        <div class="section add-slot-box">
          <div class="lbl">+ ADD ANOTHER TIME SLOT (no overlap)</div>
          {#if slotError}<div class="px-error">{slotError}</div>{/if}
          <div class="grid2">
            <input type="date" class="px-input" bind:value={newStartDate} />
            <input type="time" class="px-input" bind:value={newStartTime} />
            <input type="date" class="px-input" bind:value={newEndDate} />
            <input type="time" class="px-input" bind:value={newEndTime} />
          </div>
          <button class="px-btn" onclick={handleAddSlot}>+ Add Slot</button>
        </div>

        <div class="footer">
          <button class="px-btn danger" onclick={handleDeleteTask}>🗑 Delete Fish</button>
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    background: rgba(12, 28, 48, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 40;
  }
  .modal {
    width: 820px;
    max-width: 95vw;
    max-height: 88vh;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow: hidden;
  }
  .head,
  .row-between {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .head-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .fish-hero {
    width: 82px;
    height: 54px;
    object-fit: contain;
    background: #e6f5ff;
    border: 2px solid var(--px-border);
    padding: 4px;
  }
  .drawer-title {
    font-size: 22px;
    font-weight: 700;
  }
  .cols {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 18px;
    overflow-y: auto;
    padding-right: 4px;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .section {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  label,
  .lbl {
    font-size: 13px;
    font-weight: 700;
    color: var(--px-accent);
  }
  .muted {
    font-size: 13px;
    color: var(--px-muted);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .px-btn.sm {
    padding: 4px 10px;
    font-size: 13px;
  }
  .swatches {
    display: flex;
    gap: 7px;
    flex-wrap: wrap;
    margin-top: 4px;
  }
  .swatch {
    width: 28px;
    height: 28px;
    border: 2px solid var(--px-border);
    cursor: pointer;
  }
  .swatch.picked {
    outline: 3px solid var(--px-accent);
  }
  .saved {
    font-size: 14px;
    font-weight: 700;
    color: var(--px-green);
  }
  .slot-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .slot-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    background: #ffffff;
    border: 2px solid var(--px-border);
    padding: 7px 10px;
  }
  .slot-row.done {
    opacity: 0.65;
    background: #edf7f0;
  }
  .slot-row.missed {
    border-color: var(--px-red);
    background: #fff2f4;
  }
  .sc-open {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    color: var(--px-text);
    font-family: var(--font-pixel);
    text-align: left;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0;
  }
  .sc-open:hover .sc-label {
    color: var(--px-accent);
  }
  .sc-label {
    font-size: 14px;
    font-weight: 600;
  }
  .sc-path {
    font-size: 12px;
    color: var(--px-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .slot-time {
    font-size: 14px;
    font-weight: 600;
  }
  .slot-status {
    font-size: 11px;
    color: var(--px-muted);
  }
  .slot-btns {
    display: flex;
    gap: 4px;
  }
  .link-add {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    gap: 6px;
    align-items: center;
  }
  .add-slot-box {
    background: #e9f6ff;
    border: 2px dashed var(--px-accent);
    padding: 10px;
    gap: 6px;
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .crit-num {
    width: 72px;
    padding: 4px 6px;
    text-align: center;
  }
  .footer {
    margin-top: auto;
    padding-top: 6px;
    display: flex;
    justify-content: flex-end;
  }
</style>
