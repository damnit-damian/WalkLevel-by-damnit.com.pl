<script lang="ts">
  // Trail row (docs/design.md 8.10): km | rail with a node | panel. The rail already walked is in
  // --text, the one ahead in --control; a passed node is a hexagon in the rarity color, a future one
  // is empty, "you are here" is an accent dot with a ring (the only accent on the screen, no glow).
  import type { Snippet } from 'svelte';
  import type { Rarity } from '../../lib/contract';

  type Segment = 'none' | 'passed' | 'ahead';

  interface Props {
    /** Text of the km column ("1 257 km"). */
    km: string;
    node: 'passed' | 'ahead' | 'here';
    /** Color of a passed node. */
    rarity?: Rarity;
    /** Rail segment above the node: none (the first row), passed or ahead. */
    above: Segment;
    below: Segment;
    children: Snippet;
  }
  let { km, node, rarity, above, below, children }: Props = $props();
</script>

<li class="row" class:here={node === 'here'}>
  <span class="km" class:ahead={node === 'ahead'}>{km}</span>
  <span class="rail" aria-hidden="true">
    {#if above !== 'none'}<span class="segment above {above}"></span>{/if}
    {#if below !== 'none'}<span class="segment below {below}"></span>{/if}
    {#if node === 'here'}
      <span class="dot"></span>
    {:else}
      <svg class="hex {node}" viewBox="-1 -1 2 2" width="14" height="14" style:--r="var(--rarity-{rarity ?? 'pospolite'})">
        <path d="M0 -0.86L0.745 -0.43L0.745 0.43L0 0.86L-0.745 0.43L-0.745 -0.43Z" />
      </svg>
    {/if}
  </span>
  <div class="panel">{@render children()}</div>
</li>

<style>
  .row {
    display: grid;
    grid-template-columns: 64px 26px minmax(0, 1fr);
    gap: 10px;
    align-items: center;
    min-height: 52px;
  }
  .km {
    font-family: var(--font-num);
    font-size: var(--fs-md);
    font-weight: var(--fw-bold);
    font-variant-numeric: tabular-nums;
    text-align: end;
    white-space: nowrap;
    color: var(--text);
  }
  .km.ahead { color: var(--text-2); }

  /* Rail: the full row height plus half the gap between rows (4 px) on each side */
  .rail { position: relative; align-self: stretch; display: grid; place-items: center; }
  .segment {
    position: absolute;
    left: 50%;
    width: 3px;
    margin-left: -1.5px;
  }
  .above { top: -2px; bottom: 50%; }
  .below { top: 50%; bottom: -2px; }
  .segment.passed { background: var(--text); }
  .segment.ahead { background: var(--control); }
  /* at "you are here" the line ends at the ring */
  .here .above { bottom: calc(50% + 10px); }
  .here .below { top: calc(50% + 10px); }

  .hex { position: relative; overflow: visible; }
  .hex path { stroke-width: 2px; vector-effect: non-scaling-stroke; stroke-linejoin: round; }
  .hex.passed path { fill: var(--r); stroke: var(--r); }
  .hex.ahead path { fill: var(--surface-2); stroke: var(--control); }

  .dot {
    position: relative;
    width: 10px;
    height: 10px;
    border-radius: var(--r-round);
    background: var(--accent);
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }

  .panel {
    min-width: 0;
    padding: 6px 12px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
  }
  .here .panel { background: var(--surface-2); }
</style>
