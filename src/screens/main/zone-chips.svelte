<script lang="ts">
  // Slot under the gauge with a fixed height of 56 in every mode (docs/design.md 8.14, note f):
  // zone chips (Keyboard, Gamepad, Treadmill - information only) or the Training bar (4 levels
  // + Stop). Neutral selection: a square in the zone color, a border, bold text, no fills.
  import * as api from '../../lib/api';
  import { num } from '../../lib/format';
  import { core, attempt } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import type { Chip } from './zones';

  interface Props {
    training: boolean;
    chips: Chip[];
    /** Active zone (chips), from telemetry. */
    active: number;
  }
  let { training, chips, active }: Props = $props();

  const LEVELS = [0, 1, 2, 3] as const;
  const levels = $derived(
    LEVELS.map((i) => {
      const kmh = num(core.settings.trainingLevels[i], 1);
      const [label, speed = ''] = t('main.training.level', { poziom: i + 1, kmh }).split('\n');
      // the unit separately: in a narrow bar only the number stays (km/h is under the gauge number)
      const cut = speed.indexOf(kmh) + kmh.length;
      return { i, label, number: speed.slice(0, cut), unit: speed.slice(cut), description: t('main.training.level-aria', { poziom: i + 1, kmh }) };
    }),
  );
  const selected = $derived(core.control.enabled ? core.settings.trainingLevel : -1);
</script>

<div class="slot">
  {#if training}
    <div class="training">
      {#each levels as p (p.i)}
        <button
          type="button"
          class="level"
          aria-pressed={p.i === selected}
          aria-label={p.description}
          title={p.description}
          onclick={() => attempt(api.trainingLevelSet(p.i))}
        >
          <span class="level-label num">{p.label}</span>
          <span class="speed one-line">{p.number}<span class="unit">{p.unit}</span></span>
        </button>
      {/each}
      <button
        type="button"
        class="stop"
        aria-label={t('main.training.stop-aria')}
        title={t('main.training.stop-aria')}
        onclick={() => attempt(api.trainingStop())}
      >
        <span class="one-line">{t('main.training.stop')}</span>
      </button>
    </div>
  {:else}
    <ul class="chips" style:--n={chips.length}>
      {#each chips as z, i (i)}
        <li class="chip c-{z.color}" class:active={i === active} title="{z.name}: {z.value}">
          <span class="name one-line">
            {#if i === active}<span class="square" aria-hidden="true"></span>{/if}{z.name}
          </span>
          <span class="value one-line">{z.value}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .slot { height: var(--row-h); min-width: 0; container-type: inline-size; }

  .chips {
    display: grid;
    grid-template-columns: repeat(var(--n, 3), minmax(0, 1fr));
    gap: 6px;
    height: 100%;
  }
  .chip {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 1px;
    min-width: 0;
    padding: 0 6px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    color: var(--text-2);
    font-size: var(--fs-sm);
    line-height: var(--lh-tight);
    text-align: center;
  }
  .name { max-width: 100%; font-weight: var(--fw-semibold); }
  .value { max-width: 100%; font-variant-numeric: tabular-nums; }
  .active { border-color: var(--control); color: var(--text); }
  .active .name,
  .active .value { font-weight: var(--fw-bold); }
  .square {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-inline-end: 6px;
    vertical-align: 0.05em;
    background: var(--color);
  }
  .c-stop { --color: var(--zone-stop); }
  .c-walk { --color: var(--zone-walk); }
  .c-run { --color: var(--zone-run); }

  .training {
    display: grid;
    grid-template-columns: repeat(4, minmax(52px, 1fr)) minmax(72px, auto);
    gap: 6px;
    height: 100%;
  }
  .level,
  .stop {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    min-width: 0;
    padding: 0 6px;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--surface);
    color: var(--text);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear,
      color var(--t-color) linear;
  }
  .level:hover { background: var(--surface-2); }
  .level:active { background: var(--surface-3); transition-duration: var(--t-press); }
  .level[aria-pressed='true'] {
    background: var(--sel-bg);
    border-color: var(--ink);
    box-shadow: inset 0 0 0 1px var(--ink); /* a 2 px border without moving the content */
  }
  .level-label { font-size: var(--fs-base); line-height: 1.1; }
  .speed { max-width: 100%; font-size: var(--fs-sm); color: var(--text-2); font-variant-numeric: tabular-nums; line-height: var(--lh-tight); }
  .level[aria-pressed='true'] .speed { color: var(--text); }
  @container (max-width: 419px) {
    .unit { display: none; }
  }
  .stop {
    padding: 0 12px;
    border-color: var(--danger);
    color: var(--danger);
    font-weight: var(--fw-bold);
  }
  .stop > span { max-width: 100%; }
  .stop:hover { background: var(--danger); color: var(--bg); }
  .stop:active { background: color-mix(in srgb, var(--danger) 80%, var(--text)); color: var(--bg); }
</style>
