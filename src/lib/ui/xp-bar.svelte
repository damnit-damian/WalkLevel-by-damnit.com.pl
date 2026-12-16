<script lang="ts">
  // XP / progress bar (docs/design.md 8.9): flat scaleX fill, 10 tick segments (gaps in the track
  // color), no gloss or gradient. Color: --ink (level card) or the rarity.
  interface Props {
    /** 0..1 */
    value: number;
    height?: 8 | 12;
    /** Number of tick segments (0 - no ticks). */
    segments?: number;
    /** Fill color (CSS), --ink by default. */
    color?: string;
    /** Text for screen readers, e.g. "1,250 of 2,000 XP". */
    label: string;
  }
  let { value, height = 12, segments = 10, color = 'var(--ink)', label }: Props = $props();
  const v = $derived(Math.min(1, Math.max(0, Number.isFinite(value) ? value : 0)));
</script>

<div
  class="bar"
  style:height="{height}px"
  role="progressbar"
  aria-valuemin={0}
  aria-valuemax={100}
  aria-valuenow={Math.round(v * 100)}
  aria-valuetext={label}
>
  <span class="fill" style:background={color} style:transform="scaleX({v})"></span>
  {#if segments > 1}
    <span class="ticks" aria-hidden="true" style:--segments={segments}>
      {#each { length: segments - 1 } as _, i (i)}<span></span>{/each}
    </span>
  {/if}
</div>

<style>
  .bar {
    position: relative;
    min-width: 0;
    border: 1px solid var(--control);
    border-radius: var(--r-xs);
    background: var(--bg);
    overflow: hidden;
  }
  .fill {
    position: absolute;
    inset: 0;
    transform-origin: left;
    transition: transform var(--t-gauge) var(--ease-enter);
  }
  .ticks {
    position: absolute;
    inset: 0;
    display: flex;
    justify-content: space-evenly;
  }
  .ticks > span { width: 2px; background: var(--bg); }
</style>
