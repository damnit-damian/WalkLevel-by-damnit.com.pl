<script lang="ts" module>
  import type { Rarity } from '../contract';

  /** Hexagon pointing up, starting at the top vertex, clockwise. */
  function hexagon(r: number): string {
    const p = Array.from({ length: 6 }, (_, i) => {
      const a = ((-90 + 60 * i) * Math.PI) / 180;
      return `${(r * Math.cos(a)).toFixed(4)} ${(r * Math.sin(a)).toFixed(4)}`;
    });
    return `M${p.join('L')}Z`;
  }
  const OUTER = hexagon(0.8);
  const INNER = hexagon(0.8 * 0.82);

  /** Level -> rarity of the level badge (rank_rarity from 0.5.x). */
  export function levelRarity(level: number): Rarity {
    return level < 10 ? 'pospolite' : level < 25 ? 'rzadkie' : level < 50 ? 'epickie' : level < 80 ? 'heroiczne' : 'legendarne';
  }
</script>

<script lang="ts">
  // Rarity badge, a hexagon (docs/design.md 8.8): flat fill in the rarity color, a light outline
  // and a decorative inner line; the mark or number in --on-rarity. Locked: dark, with progress as
  // a stroke around the edge. No gradient, glow or shadow (design.md 1, 8.8, 10).
  import { glyphSvg } from './badge-glyphs';

  interface Props {
    rarity: Rarity;
    /** Glyph name from the achievement definitions (stopy, korona, wieniec42…). */
    mark?: string;
    /** A number instead of a glyph (level). */
    number?: number | string;
    size?: 34 | 40 | 44 | 58 | 62 | 64 | 70 | number;
    locked?: boolean;
    /** 0..1, progress of a locked badge. */
    progress?: number;
    /** Name for screen readers, e.g. "Epic, earned"; without it the badge is decorative. */
    label?: string;
  }
  let { rarity, mark, number, size = 58, locked = false, progress = 0, label }: Props = $props();

  const numberText = $derived(number === undefined ? '' : String(number));
  const progressWidth = $derived(Math.max(4 / size, 0.1));
  const lockedStroke = $derived(Math.max(3 / size, 0.07));
  const glyph = $derived(mark && !numberText ? glyphSvg(mark) : '');
</script>

<svg
  class="rarity-badge"
  class:locked
  viewBox="-1 -1 2 2"
  width={size}
  height={size}
  role={label ? 'img' : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : 'true'}
  style:--r="var(--rarity-{rarity})"
  style:--rt="var(--rarity-{rarity}-text)"
>
  {#if locked}
    <path class="bg" d={OUTER} stroke-width={lockedStroke} />
    {#if progress > 0}
      <path class="progress" d={OUTER} pathLength="1" stroke-dasharray="{Math.min(1, progress)} 1" stroke-width={progressWidth} />
    {/if}
  {:else}
    <path class="bg" d={OUTER} />
    <path class="inlay" d={INNER} />
  {/if}
  {#if numberText}
    <text class="badge-number" x="0" y="0.03" font-size={numberText.length < 3 ? 0.76 : 0.6} text-anchor="middle" dominant-baseline="central">{numberText}</text>
  {:else if glyph}
    <g class="glyph" transform="scale(0.416)">{@html glyph}</g>
  {/if}
</svg>

<style>
  .rarity-badge {
    flex: none;
    overflow: visible;
    --badge-fill: var(--r);
    --badge-ink: var(--on-rarity);
  }
  .bg { fill: var(--r); stroke: color-mix(in srgb, var(--r) 65%, white); stroke-width: 0.05; }
  :global([data-theme='light']) .bg { stroke: var(--rt); }
  .inlay { fill: none; stroke: rgb(255 255 255 / 0.28); stroke-width: 1px; vector-effect: non-scaling-stroke; }

  .locked { --badge-fill: var(--surface-2); --badge-ink: var(--text-2); }
  .locked .bg,
  :global([data-theme='light']) .locked .bg { fill: var(--surface-2); stroke: var(--control); }
  .locked .glyph,
  .locked .badge-number { opacity: 0.6; }
  .progress { fill: none; stroke: var(--r); stroke-linecap: round; stroke-linejoin: round; }

  .badge-number {
    fill: var(--badge-ink);
    font-family: var(--font-num);
    font-weight: var(--fw-bold);
    font-variant-numeric: tabular-nums;
  }

  /* Glyphs from badge-glyphs.ts (inserted as SVG) */
  .glyph {
    color: var(--badge-ink);
    fill: none;
    stroke: currentColor;
    stroke-width: 0.16;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .glyph :global(.f) { fill: currentColor; stroke: none; }
  .glyph :global(.fs) { fill: currentColor; }
  .glyph :global(.d) { fill: var(--badge-fill); stroke: none; }
  .glyph :global(.dl) { stroke: var(--badge-fill); stroke-width: 0.08; }
  .glyph :global(.c) { stroke-width: 0.1; }
  .glyph :global(.gr) { stroke-width: 0.22; }
  .glyph :global(.dashes) { stroke-width: 0.14; stroke-dasharray: 0.25 0.22; }
  .glyph :global(.lava) { fill: #ff6a2a; stroke: none; }
  .glyph :global(.tx) { fill: currentColor; stroke: none; font-family: var(--font-num); font-weight: var(--fw-bold); }
</style>
