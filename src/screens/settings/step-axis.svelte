<script lang="ts">
  // Gamepad step axis (StepLadder, docs/design.md 8.14): height 96, step segments from one
  // threshold deflection to the next, threshold handles to drag, "35%" above the axis, speeds
  // under it, a triangle for the current stick position. Neutral (Settings has no accent): the
  // segments get darker. Arrows ±1%, Tab moves to the next threshold. The change goes to the core
  // when the handle is released.
  import type { PadStep } from '../../lib/contract';

  interface Props {
    steps: PadStep[];
    /** Speed labels under the thresholds (the first one is the released stick). */
    speeds: string[];
    /** Stick deflection 0..1, or null when the gamepad is not seen. */
    stick: number | null;
    minGap: number;
    label: string;
    stepLabel: (index: number, percent: number) => string;
    onthreshold: (index: number, percent: number) => void;
  }
  let { steps, speeds, stick, minGap, label, stepLabel, onthreshold }: Props = $props();

  let track: HTMLDivElement;
  let dragged = $state<{ i: number; at: number } | null>(null);
  const thresholds = $derived(steps.map(([at], i) => (dragged?.i === i ? dragged.at : at)));
  const count = $derived(thresholds.length);

  function limits(i: number): [number, number] {
    const low = (thresholds[i - 1] ?? 0) + minGap;
    const high = i === count - 1 ? 100 : thresholds[i + 1] - minGap;
    return [low, high];
  }
  const clamp = (i: number, v: number) => {
    const [low, high] = limits(i);
    return Math.round(Math.min(high, Math.max(low, v)));
  };

  function fromPointer(i: number, e: PointerEvent) {
    const r = track.getBoundingClientRect();
    return clamp(i, ((e.clientX - r.left) / r.width) * 100);
  }
  function grab(i: number, e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragged = { i, at: thresholds[i] };
  }
  function drag(i: number, e: PointerEvent) {
    if (dragged?.i === i) dragged = { i, at: fromPointer(i, e) };
  }
  function drop(i: number) {
    if (dragged?.i !== i) return;
    const at = dragged.at;
    dragged = null;
    if (at !== steps[i][0]) onthreshold(i, at);
  }
  function onKey(i: number, e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 5, PageDown: -5 }[e.key];
    if (!step) return;
    e.preventDefault();
    const at = clamp(i, thresholds[i] + step);
    if (at !== thresholds[i]) onthreshold(i, at);
  }

  /** A label at the edge does not leave the axis: 0% aligns left, 100% aligns right. */
  const anchor = (at: number) => (at <= 4 ? '0%' : at >= 96 ? '-100%' : '-50%');

  // Thresholds can be 5% apart: a label that would overlap the previous visible one is hidden
  // (the values are also in the speed rows under the axis). Widths are measured, not guessed.
  let trackWidth = $state(0);
  const percentWidths = $state<number[]>([]);
  const speedWidths = $state<number[]>([]);
  function visible(widths: number[]): boolean[] {
    let right = -Infinity;
    return thresholds.map((at, i) => {
      const x = (at / 100) * trackWidth;
      const w = widths[i] ?? 0;
      const k = anchor(at);
      const left = k === '0%' ? x : k === '-100%' ? x - w : x - w / 2;
      const ok = i === 0 || left >= right + 6;
      if (ok) right = left + w;
      return ok;
    });
  }
  const showPercent = $derived(visible(percentWidths));
  const showSpeed = $derived(visible(speedWidths));
</script>

<div class="axis" role="group" aria-label={label}>
  <div class="track" bind:this={track} bind:clientWidth={trackWidth}>
    {#each thresholds as at, i (i)}
      {@const end = thresholds[i + 1] ?? 100}
      <span
        class="segment"
        style:left="{at}%"
        style:width="calc({end - at}% - 2px)"
        style:opacity={0.3 + (0.7 * i) / Math.max(1, count - 1)}
      ></span>
    {/each}
    {#each thresholds as at, i (i)}
      <span
        class="percent num"
        class:hidden={!showPercent[i]}
        style:left="{at}%"
        style:translate="{anchor(at)} 0"
        bind:offsetWidth={percentWidths[i]}>{at}%</span
      >
      <span
        class="speed num one-line"
        class:hidden={!showSpeed[i]}
        style:left="{at}%"
        style:translate="{anchor(at)} 0"
        bind:offsetWidth={speedWidths[i]}>{speeds[i] ?? ''}</span
      >
      {#if i > 0}
        <button
          type="button"
          class="handle"
          class:dragged={dragged?.i === i}
          style:left="{at}%"
          role="slider"
          aria-label={stepLabel(i, at)}
          aria-valuemin={limits(i)[0]}
          aria-valuemax={limits(i)[1]}
          aria-valuenow={at}
          aria-valuetext="{at}%"
          onpointerdown={(e) => grab(i, e)}
          onpointermove={(e) => drag(i, e)}
          onpointerup={() => drop(i)}
          onpointercancel={() => drop(i)}
          onkeydown={(e) => onKey(i, e)}
        ><span class="knob"></span></button>
      {/if}
    {/each}
    {#if stick !== null}
      <!-- telemetry 10-20 Hz: transform only (track width = 100cqw of the axis - 2 x 18 px) -->
      <span
        class="stick"
        aria-hidden="true"
        style:transform="translateX(calc((100cqw - 36px) * {Math.min(1, Math.max(0, stick))} - 6px))"
      ></span>
    {/if}
  </div>
</div>

<style>
  .axis {
    position: relative;
    height: 96px;
    padding-inline: 18px;
    container-type: inline-size;
  }
  .track {
    position: absolute;
    inset-inline: 18px;
    top: 38px;
    height: 14px;
  }
  .segment {
    position: absolute;
    top: 0;
    height: 14px;
    margin-inline-start: 1px;
    border-radius: 4px;
    background: var(--text);
  }
  .percent,
  .speed {
    position: absolute;
    font-size: var(--fs-cap);
    line-height: 1;
    white-space: nowrap;
  }
  .percent { top: -24px; color: var(--text-2); font-weight: var(--fw-regular); }
  .speed { top: 30px; max-width: 96px; color: var(--text); }
  .handle {
    position: absolute;
    top: 50%;
    display: grid;
    place-items: center;
    width: 32px;
    height: 44px;
    translate: -50% -50%;
    border-radius: var(--r-md);
    cursor: ew-resize;
    touch-action: none;
  }
  .knob {
    width: 18px;
    height: 18px;
    border: 2px solid var(--text);
    border-radius: var(--r-round);
    background: var(--surface);
    transition: transform var(--t-color) linear;
  }
  .handle:hover .knob,
  .dragged .knob { transform: scale(1.15); }
  .hidden { visibility: hidden; }
  .stick {
    position: absolute;
    top: 18px;
    left: 0;
    width: 0;
    height: 0;
    border-inline: 6px solid transparent;
    border-bottom: 8px solid var(--text);
    transition: transform var(--t-color) linear;
  }
</style>
