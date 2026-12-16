<script lang="ts" module>
  export interface SegmentOption<W> {
    value: W;
    label: string;
    /** "Active mode" dot before the label. */
    active?: boolean;
    title?: string;
  }
</script>

<script lang="ts" generics="T extends string | number">
  // Segmented control (docs/design.md 8.3): equal-width segments, a neutral indicator moved with
  // a transform. Too narrow for one row: 4 options -> 2 x 2, 3+ -> a column, 2 options always in
  // a row. The height does not depend on the selected value.
  import { onMount } from 'svelte';
  import { revertOnFailure } from './control-result';

  interface Props {
    options: SegmentOption<T>[];
    value: T;
    /** Group name for screen readers. */
    label: string;
    disabled?: boolean;
    /** Returning a promise that resolves to `false` (failed command) selects the previous value again. */
    onchange?: (value: T) => unknown;
  }
  let { options, value = $bindable(), label, disabled = false, onchange }: Props = $props();

  let track: HTMLDivElement;
  let columns = $state(0);
  const count = $derived(options.length);
  const k = $derived(columns || count);
  const index = $derived(Math.max(0, options.findIndex((o) => o.value === value)));

  // The indicator slides only after the user picks a value. A layout change (a hidden tab has
  // zero width, columns recalculated, first render) places it at once; before, it "floated in" from the side.
  let moving = $state(false);

  function fit() {
    if (!track || track.clientWidth === 0) return;
    const labels = [...track.querySelectorAll<HTMLElement>('.label')];
    const needed = Math.max(0, ...labels.map((n) => n.scrollWidth)) + 20 + (options.some((o) => o.active) ? 12 : 0);
    const width = track.clientWidth - 6;
    const cell = (width - (count - 1) * 2) / count;
    columns = cell >= needed || count <= 2 ? count : count === 4 ? 2 : 1;
  }

  onMount(() => {
    // in the next frame: changing the column count resizes the track, and doing it in the same
    // frame ended in "ResizeObserver loop completed with undelivered notifications"
    const ro = new ResizeObserver(() => requestAnimationFrame(fit));
    ro.observe(track);
    document.fonts?.ready.then(fit);
    return () => ro.disconnect();
  });
  $effect(() => {
    void options.map((o) => o.label).join();
    fit();
  });

  function select(i: number) {
    if (disabled) return;
    const o = options[i];
    if (!o || o.value === value) return;
    moving = true;
    const before = value;
    value = o.value;
    revertOnFailure(onchange?.(o.value), () => {
      if (value === o.value) value = before;
    });
  }

  function onKey(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const next = (index + step + count) % count;
    select(next);
    track.querySelectorAll<HTMLElement>('[role="radio"]')[next]?.focus();
  }
</script>

<div
  class="track"
  role="radiogroup"
  aria-label={label}
  aria-disabled={disabled || undefined}
  bind:this={track}
  style:--columns={k}
>
  <span
    class="indicator"
    class:moving
    aria-hidden="true"
    ontransitionend={() => (moving = false)}
    style:transform="translate(calc({index % k} * (100% + 2px)), calc({Math.floor(index / k)} * (100% + 2px)))"
  ></span>
  {#each options as o, i (o.value)}
    <button
      type="button"
      role="radio"
      class="segment"
      aria-checked={i === index}
      tabindex={i === index ? 0 : -1}
      title={o.title ?? o.label}
      {disabled}
      onclick={() => select(i)}
      onkeydown={onKey}
    >
      {#if o.active}<span class="dot" aria-hidden="true"></span>{/if}
      <span class="label one-line">{o.label}</span>
    </button>
  {/each}
</div>

<style>
  .track {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    gap: 2px;
    min-height: var(--control-h);
    padding: 3px;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--bg);
  }
  .indicator {
    position: absolute;
    top: 3px;
    left: 3px;
    width: calc((100% - 6px - (var(--columns) - 1) * 2px) / var(--columns));
    height: var(--segment-h);
    border: 1px solid var(--sel-border);
    border-radius: var(--r-seg);
    background: var(--sel-bg);
    pointer-events: none;
  }
  .indicator.moving { transition: transform var(--t-slide) var(--ease-smooth); }
  .segment {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 0;
    height: var(--segment-h);
    padding: 0 10px;
    border-radius: var(--r-seg);
    color: var(--text-2);
    font-size: var(--fs-md);
    font-weight: var(--fw-semibold);
    transition: color var(--t-color) linear;
  }
  .segment:hover:not(:disabled),
  .segment[aria-checked='true'] { color: var(--text); }
  .segment:disabled { cursor: default; }
  .dot {
    width: 6px;
    height: 6px;
    flex: none;
    border-radius: var(--r-round);
    background: var(--text);
  }
</style>
