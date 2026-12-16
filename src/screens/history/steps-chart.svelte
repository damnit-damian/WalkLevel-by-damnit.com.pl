<script lang="ts" module>
  /** Round Y axis scale (1, 2, 5 × 10^n), at most 5 intervals, top at least 100 (axis_step from 0.5.x). */
  export function axisScale(peak: number): { step: number; count: number } {
    const p = Math.max(peak, 100);
    for (let base = 1; ; base *= 10) {
      for (const m of [1, 2, 5]) {
        const step = m * base;
        const count = Math.ceil(p / step);
        if (count <= 5) return { step, count: Math.max(count, 2) };
      }
    }
  }
</script>

<script lang="ts">
  // "Steps during the day" / "Steps per day" chart (docs/design.md 8.15): SVG as wide as the
  // container with a fixed height of 190, bars stacked from parts in the profile or person colors
  // (data, not the accent), a wrapping legend underneath. Redrawn only when the width or the data
  // change; the bars grow from the axis only the first time they are shown.
  import type { HistoryChart } from '../../lib/contract';
  import { t } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { core } from '../../lib/state.svelte';

  interface Props {
    chart: HistoryChart;
    /** When the data was fetched: the current hour ("now") on the hourly chart. */
    now: Date;
  }
  let { chart, now }: Props = $props();

  const HEIGHT = 190;
  const TOP = 8;
  const BOTTOM = 22;
  const BARS_HEIGHT = HEIGHT - TOP - BOTTOM;

  let width = $state(0);
  let box: HTMLDivElement;
  /** Axis font size in px (grows with "Large text"). */
  let fontSize = $state(11);
  $effect(() => {
    void width;
    void core.settings.largeText;
    fontSize = parseFloat(getComputedStyle(box).fontSize) || 11;
  });
  /** Approximate width of an axis label (no DOM measuring on every change). */
  const textWidth = (s: string) => s.length * fontSize * 0.6;

  const sums = $derived(chart.bars.map((b) => b.parts.reduce((a, p) => a + p.steps, 0)));
  const axis = $derived(axisScale(Math.max(1, ...sums)));
  const top = $derived(axis.step * axis.count);

  function axisLabel(v: number): string {
    if (v === 0) return '0';
    if (v < 1000) return num(v);
    return t('history.chart.thousands', { liczba: v % 1000 === 0 ? num(v / 1000) : num(v / 1000, 1) });
  }
  const lines = $derived(
    Array.from({ length: axis.count + 1 }, (_, i) => {
      const v = axis.step * i;
      return { v, y: TOP + BARS_HEIGHT * (1 - v / top), text: axisLabel(v) };
    }),
  );
  const left = $derived(Math.max(46, Math.ceil(Math.max(...lines.map((l) => textWidth(l.text)))) + 10));
  const count = $derived(chart.bars.length);
  const slot = $derived(count ? Math.max(0, width - left) / count : 0);
  const thickness = $derived(Math.min(30, slot * 0.6));

  const WEEKDAYS = $derived(t('history.chart.weekdays').split(' '));
  const currentHour = $derived(now.getHours());

  /** Date of a daily bar as "d.m" from the 'YYYY-MM-DD' label. */
  function dayMonth(label: string): string {
    const [, m, d] = label.split('-');
    return `${Number(d)}.${Number(m)}`;
  }
  /** The "today" daily bar by date (0.6.2: this week and month are calendar ranges, days after
   *  today are empty, so today does not have to be the last one). */
  const todayIso = $derived(
    `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`,
  );
  const isToday = (i: number) => (chart.hourly ? i === currentHour : chart.bars[i]?.label === todayIso);
  const when = (i: number) =>
    chart.hourly ? `${Number(chart.bars[i].label)}:00` : dayMonth(chart.bars[i].label);

  interface Label { i: number; text: string; x: number; anchor: 'start' | 'middle' | 'end'; today: boolean }
  /** Center of an X axis label (for the overlap check). */
  const labelCenter = (x: number, anchor: Label['anchor'], w: number) =>
    anchor === 'end' ? x - w / 2 : anchor === 'start' ? x + w / 2 : x;

  const labels = $derived.by((): Label[] => {
    if (!slot) return [];
    const candidates: Array<{ i: number; text: string }> = [];
    const every = count <= 14 ? 1 : Math.max(1, Math.floor(count / 7));
    chart.bars.forEach((b, i) => {
      if (isToday(i)) candidates.push({ i, text: chart.hourly ? t('history.chart.now') : t('history.chart.today') });
      else if (chart.hourly) {
        if (i % 3 === 0 && Math.abs(i - currentHour) > 1) candidates.push({ i, text: 3 * slot < 34 ? String(i) : `${i}:00` });
      } else if (i % every === 0) {
        candidates.push({ i, text: count <= 7 && b.weekday !== null ? (WEEKDAYS[b.weekday] ?? '') : dayMonth(b.label) });
      }
    });
    // "today"/"now" first; a label overlapping one already placed is dropped
    candidates.sort((a, b) => Number(isToday(b.i)) - Number(isToday(a.i)));
    const placed: Label[] = [];
    for (const c of candidates) {
      const w = textWidth(c.text);
      let x = left + slot * (c.i + 0.5);
      let anchor: Label['anchor'] = 'middle';
      // at the edges the label stays inside the chart; on the left it may go under the Y axis
      // column (the Y axis labels end at the 0 line, higher up), otherwise the second label would drop
      if (x + w / 2 > width) {
        x = width;
        anchor = 'end';
      } else if (x - w / 2 < 0) {
        x = 0;
        anchor = 'start';
      }
      const center = labelCenter(x, anchor, w);
      const overlaps = placed.some((p) => {
        const wp = textWidth(p.text);
        return Math.abs(labelCenter(p.x, p.anchor, wp) - center) < (w + wp) / 2 + 4;
      });
      if (!overlaps) placed.push({ ...c, x, anchor, today: isToday(c.i) });
    }
    return placed;
  });

  const bars = $derived(
    chart.bars.map((b, i) => {
      const x = left + slot * i + (slot - thickness) / 2;
      let y = TOP + BARS_HEIGHT;
      const parts = [...b.parts]
        .sort((a, c) => c.steps - a.steps)
        .map((p) => {
          const h = (BARS_HEIGHT * p.steps) / top;
          y -= h;
          return { name: p.name, y, h: Math.max(1, h - 1.5), color: chart.colors[p.name] };
        });
      return { i, x, parts, tooltip: t('history.chart.column', { kiedy: when(i), kroki: sums[i] }) };
    }),
  );

  const busiest = $derived(sums.indexOf(Math.max(...sums)));
  const description = $derived(
    t('history.chart.about', { kroki: sums.reduce((a, s) => a + s, 0), kiedy: busiest >= 0 ? when(busiest) : '' }),
  );

  /** Name in the legend: at most 14 characters + "…" (the full one in title). */
  const shorten = (s: string) => (s.length > 15 ? s.slice(0, 14) + '…' : s);
</script>

<div class="box" bind:this={box} bind:clientWidth={width}>
  {#if chart.empty}
    <p class="empty">{t('history.empty')}</p>
  {:else if width > 0}
    <svg {width} height={HEIGHT} viewBox="0 0 {width} {HEIGHT}" role="img" aria-label={description}>
      {#each lines as l (l.v)}
        <line class="grid" x1={left} x2={width} y1={l.y} y2={l.y} />
        <text class="axis" x={left - 8} y={l.y} text-anchor="end" dominant-baseline="central">{l.text}</text>
      {/each}
      <g class="bars" style:transform-origin="0 {TOP + BARS_HEIGHT}px">
        {#each bars as s (s.i)}
          <g>
            <title>{s.tooltip}</title>
            <rect class="hit" x={left + slot * s.i} y={TOP} width={slot} height={BARS_HEIGHT} />
            {#each s.parts as c (c.name)}
              <rect x={s.x} y={c.y} width={thickness} height={c.h} rx="2" style:fill={c.color ?? 'var(--text-2)'} />
            {/each}
          </g>
        {/each}
      </g>
      {#each labels as e (e.i)}
        <text class="axis" class:today={e.today} x={e.x} y={HEIGHT - 6} text-anchor={e.anchor}>{e.text}</text>
      {/each}
    </svg>
    <table class="sr-only">
      <tbody>
        {#each bars as s (s.i)}<tr><td>{s.tooltip}</td></tr>{/each}
      </tbody>
    </table>
  {/if}
</div>

{#if !chart.empty && chart.legend.length}
  <ul class="legend">
    {#each chart.legend as name (name)}
      <li class="item" title={name}>
        <span class="dot" style:background={chart.colors[name] ?? 'var(--text-2)'}></span>
        <span class="name wrap-anywhere">{shorten(name)}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .box {
    position: relative;
    height: 190px;
    min-width: 0;
    font-size: var(--fs-cap);
  }
  .empty {
    display: grid;
    place-items: center;
    height: 100%;
    padding-inline: var(--sp-4);
    color: var(--text-2);
    font-size: var(--fs-md);
    text-align: center;
  }
  .grid { stroke: var(--line); stroke-width: 1; shape-rendering: crispEdges; }
  .axis { fill: var(--text-2); font-size: var(--fs-cap); font-variant-numeric: tabular-nums; }
  .axis.today { fill: var(--text); font-weight: var(--fw-semibold); }
  .hit { fill: transparent; }
  .bars {
    transform-box: view-box;
    animation: grow var(--t-morph) var(--ease-enter);
  }
  @keyframes grow {
    from { transform: scaleY(0); }
    to { transform: none; }
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    min-width: 0;
  }
  .item { display: flex; align-items: center; gap: 6px; min-width: 0; max-width: 100%; }
  .dot { width: 10px; height: 10px; flex: none; border-radius: var(--r-round); }
  .name { min-width: 0; font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
</style>
