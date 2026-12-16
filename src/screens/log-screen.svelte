<script lang="ts">
  // Screen: Event log (route 'log'), docs/texts.md 18.2. Live entries from ui.log (core: the
  // wl:log event, at most the last 500 lines). A limit instead of virtual scrolling: a keyed list
  // (a new entry is one new row, the oldest disappears), a panel with `contain`, so a new entry
  // does not recompute the layout of the rest of the screen. The list sticks to the bottom until
  // someone scrolls up. The panel fills the rest of the window height (measured on resize).
  import { onMount, tick } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Button from '../lib/ui/button.svelte';
  import * as api from '../lib/api';
  import { t } from '../lib/texts';
  import { showToast, core, ui, attempt, type ScreenProps } from '../lib/state.svelte';

  let { active }: ScreenProps = $props();

  interface Entry {
    id: number;
    time: string;
    text: string;
  }

  // --- keyed entries: appended lines get new ids, the rest stay ---
  let nextId = 0;
  let previousLines: readonly string[] = [];
  let previousEntries: Entry[] = [];

  function parse(line: string): Entry {
    const m = /^(\d\d:\d\d:\d\d) {1,2}(.*)$/s.exec(line);
    return { id: nextId++, time: m?.[1] ?? '', text: m ? m[2] : line };
  }

  /** How many lines were appended at the end (the oldest cut from the start); null: the list was replaced. */
  function appended(old: readonly string[], lines: readonly string[]): number | null {
    for (let d = 0; d <= lines.length; d++) {
      const kept = lines.length - d;
      if (kept > old.length) continue;
      const from = old.length - kept;
      let same = true;
      for (let i = kept - 1; i >= 0 && same; i--) same = lines[i] === old[from + i];
      if (same) return d;
    }
    return null;
  }

  const entries = $derived.by(() => {
    const lines = ui.log;
    const d = appended(previousLines, lines);
    const result =
      d === null
        ? lines.map(parse)
        : [...previousEntries.slice(previousEntries.length - (lines.length - d)), ...lines.slice(lines.length - d).map(parse)];
    previousLines = lines;
    previousEntries = result;
    return result;
  });

  // --- sticking to the bottom: while the list is scrolled to the end, new entries move it ---
  let panel: HTMLDivElement;
  let atBottom = true;

  function scrollToBottom() {
    if (panel && atBottom) panel.scrollTop = panel.scrollHeight;
  }
  function onScroll() {
    atBottom = panel.scrollHeight - panel.scrollTop - panel.clientHeight < 24;
  }

  $effect(() => {
    void entries;
    scrollToBottom();
  });

  $effect(() => {
    if (active) tick().then(scrollToBottom);
  });

  // --- panel height: what is left of the window after the description, buttons and report state ---
  let block: HTMLDivElement;
  let height = $state(320);

  onMount(() => {
    // .page-scroll > .content (Page) > .log (block) > [.top, .panel, .bottom]
    const scroller = panel.closest<HTMLElement>('.page-scroll');
    const column = block.parentElement;
    if (!scroller || !column) return;
    const fit = () => {
      const s = getComputedStyle(column);
      const rest = block.offsetHeight - panel.offsetHeight + parseFloat(s.paddingTop) + parseFloat(s.paddingBottom);
      height = Math.max(240, Math.floor(scroller.clientHeight - rest));
      tick().then(scrollToBottom);
    };
    const ro = new ResizeObserver(() => requestAnimationFrame(fit)); // no observer loop
    ro.observe(scroller);
    for (const el of block.children) if (el !== panel) ro.observe(el);
    return () => ro.disconnect();
  });

  // --- actions ---
  const diagnostics = $derived(core.device.diagnostics);

  async function copy() {
    try {
      await navigator.clipboard.writeText(ui.log.join('\n'));
      showToast(t('log.copied'));
    } catch {
      showToast(t('log.copy-error'), 'error');
    }
  }
</script>

<Page title={t('log.title')} subtitle={entries.length ? t('log.caption', { liczba: entries.length }) : ''}>
  <div class="log" bind:this={block}>
    <div class="top">
      <p class="description">{t('log.about')}</p>
      <div class="actions">
        <Button text={t('log.copy')} disabled={!entries.length} onclick={copy} />
        <Button text={t('log.folder')} onclick={() => attempt(api.openFolder('logs'))} />
      </div>
    </div>

    <!-- a scrolling panel has to be scrollable from the keyboard (arrows, PageUp/PageDown) -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      class="panel"
      bind:this={panel}
      style:height="{height}px"
      onscroll={onScroll}
      tabindex="0"
      role="log"
      aria-live="off"
      aria-label={t('log.aria')}
    >
      {#each entries as w (w.id)}
        <div class="row">
          {#if w.time}<span class="time">{w.time}</span>{/if}
          <span class="text" class:no-time={!w.time}>{w.text}</span>
        </div>
      {:else}
        <p class="empty">{t('log.empty')}</p>
      {/each}
    </div>

    <div class="bottom">
      <Button
        text={t('log.report')}
        disabled={diagnostics.running}
        onclick={() => attempt(api.diagnosticsRun())}
      />
      <p class="report-state" role="status" aria-live="polite">{diagnostics.text}</p>
    </div>
  </div>
</Page>

<style>
  .log {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
  }
  .top { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .description { color: var(--text-2); font-size: var(--fs-md); }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
    min-width: 0;
  }
  /* width from the label: too narrow for one row, the button moves down instead of cutting its label */
  .actions > :global(*) { flex: 1 1 auto; }
  .bottom {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  /* fixed height of two lines: a change of the report state does not change the panel height */
  .report-state {
    flex: 1 1 220px;
    min-width: 0;
    height: calc(2 * var(--lh-body) * var(--fs-sm));
    overflow: hidden;
    font-size: var(--fs-sm);
    color: var(--text-2);
  }

  .panel {
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    overscroll-behavior: contain;
    contain: strict;
    padding: 6px 0;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--bg);
    font-family: var(--font-mono);
    font-size: var(--fs-sm);
    line-height: 1.5;
  }
  .row {
    display: grid;
    grid-template-columns: 8ch minmax(0, 1fr);
    gap: 1.5ch;
    padding: 1px 12px;
  }
  .time { color: var(--text-2); font-variant-numeric: tabular-nums; }
  .text { min-width: 0; overflow-wrap: anywhere; white-space: pre-wrap; }
  .no-time { grid-column: 1 / -1; }
  .empty {
    padding: var(--sp-4);
    font-family: var(--font-ui);
    color: var(--text-2);
    text-align: center;
  }
</style>
