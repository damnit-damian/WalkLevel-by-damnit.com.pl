<script lang="ts">
  // Speed gauge (docs/design.md 8.14): a 240° arc in an SVG of fixed size 280 x 186, zone bands
  // on the outside, threshold ticks and labels, the Bahnschrift number in the middle. Telemetry
  // (10-20 Hz) only changes the number and the length of the value arc (stroke-dasharray); the
  // value reaches its target in 420 ms in requestAnimationFrame (the exception from 6.2: drawing
  // inside an element of fixed size).
  import { onDestroy, untrack } from 'svelte';
  import type { GaugeMode } from '../../lib/contract';
  import { num } from '../../lib/format';
  import { t } from '../../lib/texts';
  import type { ZoneLayout } from './zones';

  interface Props {
    layout: ZoneLayout;
    /** Belt speed from telemetry (km/h). */
    speed: number;
    mode: GaugeMode;
    /** Index of the active zone (-1 none). */
    active: number;
    /** Caption under the gauge, for the screen reader description. */
    caption: string;
  }
  let { layout, speed, mode, active, caption }: Props = $props();

  const START = 210;
  const SWEEP = 240;
  const R = 78;
  const CX = 140;
  const CY = 124;

  const angle = (v: number) => START - SWEEP * Math.max(0, Math.min(1, v / layout.vmax));
  const point = (r: number, deg: number) => {
    const a = (deg * Math.PI) / 180;
    return [CX + r * Math.cos(a), CY - r * Math.sin(a)] as const;
  };
  /** Clockwise arc from angle a1 to a2 (a1 > a2). */
  function arc(r: number, a1: number, a2: number): string {
    const [x1, y1] = point(r, a1);
    const [x2, y2] = point(r, a2);
    const large = a1 - a2 > 180 ? 1 : 0;
    return `M${x1.toFixed(2)} ${y1.toFixed(2)}A${r} ${r} 0 ${large} 1 ${x2.toFixed(2)} ${y2.toFixed(2)}`;
  }

  const TRACK = arc(R, START, START - SWEEP);
  const bands = $derived(
    layout.zones.map((z, i) => ({ d: arc(R + 14, angle(z.from) - (i ? 1.5 : 0), angle(z.to)), color: z.color })),
  );
  const ticks = $derived(
    layout.thresholds.map((p) => {
      const a = angle(p.v);
      const [x1, y1] = point(R + 20, a);
      const [x2, y2] = point(R + 27, a);
      const [tx, ty] = point(R + 40, a);
      return { ...p, x1, y1, x2, y2, tx, ty };
    }),
  );

  // --- value animated in rAF ---
  let value = $state(0);
  let from = 0;
  let target = 0;
  let startedAt = 0;
  let frame = 0;
  const DURATION = 420;
  const reducedMotion = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  // approximation of --ease-enter (fast start, gentle finish)
  const ease = (x: number) => 1 - Math.pow(1 - x, 3);

  function step(now: number) {
    const x = Math.min(1, (now - startedAt) / DURATION);
    value = from + (target - from) * ease(x);
    frame = x < 1 ? requestAnimationFrame(step) : 0;
  }

  $effect(() => {
    const next = mode === 'offline' ? 0 : Math.max(0, speed);
    if (Math.abs(next - target) < 0.05 && (next !== 0 || target === 0)) return;
    target = next;
    if (reducedMotion) {
      value = next;
      return;
    }
    from = untrack(() => value);
    startedAt = performance.now();
    if (!frame) frame = requestAnimationFrame(step);
  });
  onDestroy(() => cancelAnimationFrame(frame));

  const offline = $derived(mode === 'offline');
  const fraction = $derived(Math.max(0, Math.min(1, value / layout.vmax)));
  const valueColor = $derived(layout.zones[active]?.color ?? 'stop');
  const description = $derived(t('main.gauge.about-aria', { kmh: num(offline ? 0 : speed, 1), podpis: caption }));
</script>

<svg class="gauge" class:offline viewBox="0 0 280 186" role="img" aria-label={description}>
  <title>{t('main.gauge.aria')}</title>
  <path class="track" d={TRACK} />
  {#each bands as b, i (i)}
    <path class="band c-{b.color}" class:active={i === active} d={b.d} />
  {/each}
  {#if !offline && value > 0.05}
    <path class="value c-{valueColor}" d={TRACK} pathLength="1" stroke-dasharray="{fraction} 2" />
  {/if}
  {#each ticks as p (p.zone)}
    <line class="tick" class:active={p.zone === active} x1={p.x1} y1={p.y1} x2={p.x2} y2={p.y2} />
    <text
      class="label c-{layout.zones[p.zone]?.color ?? 'stop'}"
      class:active={p.zone === active}
      x={p.tx}
      y={p.ty}
      text-anchor="middle"
      dominant-baseline="central">{p.text}</text>
  {/each}
  <text class="gauge-number" x={CX} y={CY - 4} text-anchor="middle" dominant-baseline="central">{num(value, 1)}</text>
  <text class="unit" x={CX} y={CY + 30} text-anchor="middle" dominant-baseline="central">{t('main.gauge.unit')}</text>
</svg>

<style>
  .gauge {
    width: 100%;
    min-width: 0;
    height: 186px;
    overflow: visible;
  }
  /* without a connection the gauge is grey: bands without the zone colors */
  .offline {
    --zone-walk: var(--text-2);
    --zone-run: var(--text-2);
  }
  .c-stop { --color: var(--zone-stop); }
  .c-walk { --color: var(--zone-walk); }
  .c-run { --color: var(--zone-run); }

  .track { fill: none; stroke: var(--surface-2); stroke-width: 14; }
  .band { fill: none; stroke: var(--color); stroke-width: 5; opacity: 0.32; }
  .band.active { opacity: 1; }
  .value { fill: none; stroke: var(--color); stroke-width: 14; stroke-linecap: round; }
  .tick { stroke: var(--text-2); stroke-width: 1.5; }
  .tick.active { stroke: var(--text); }
  .label { fill: var(--text-2); font-size: 12px; font-family: var(--font-ui); }
  .label.active { fill: var(--color); font-weight: var(--fw-bold); }
  .gauge-number {
    fill: var(--text);
    font-family: var(--font-num);
    font-size: 44px;
    font-weight: var(--fw-bold);
    font-variant-numeric: tabular-nums;
  }
  .offline .gauge-number { fill: var(--text-2); }
  .unit { fill: var(--text-2); font-size: 13px; font-family: var(--font-ui); }
</style>
