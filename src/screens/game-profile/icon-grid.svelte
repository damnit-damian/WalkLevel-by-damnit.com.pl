<script lang="ts">
  // Profile icon grid (docs/design.md 8.14): 12 glyphs in 48 x 48 cells, 2 rows of 6 (in a
  // container narrower than 6 cells, 3 rows of 4). Chosen: a 2 px --ink border and a --surface-2
  // background (neutral, design.md 3). An icon from the game means nothing is chosen. Arrows, Home
  // and End move around the grid.
  import Icon from '../../lib/ui/icon.svelte';
  import { core } from '../../lib/state.svelte';
  import { isTextKey, t } from '../../lib/texts';

  interface Props {
    /** The chosen glyph (null: the icon from the game file). */
    value: string | null;
    label: string;
    onchange?: (glyph: string) => void;
  }
  let { value, label, onchange }: Props = $props();

  let grid: HTMLDivElement;
  let selected = $derived(value);
  const glyphs = $derived(core.statics.glyphs);
  const index = $derived(glyphs.findIndex((g) => g.code === selected));

  /** Name of an icon on screen: "fire" -> profile.icon.fire (docs/texts.md 11). */
  function iconName(n: string): string {
    const key = `profile.icon.${n}`;
    return isTextKey(key) ? t(key) : n;
  }

  function choose(i: number) {
    const g = glyphs[i];
    if (!g || g.code === selected) return;
    selected = g.code;
    onchange?.(g.code);
  }

  function onKey(e: KeyboardEvent) {
    const buttons = [...grid.querySelectorAll<HTMLElement>('[role="radio"]')];
    // from the focused cell: with an icon from the game nothing is chosen and focus is on the first one
    const current = Math.max(0, buttons.indexOf(e.currentTarget as HTMLElement));
    const top = buttons[0]?.offsetTop ?? 0;
    const columns = Math.max(1, buttons.filter((p) => p.offsetTop === top).length);
    const step: Record<string, number> = {
      ArrowRight: 1, ArrowLeft: -1, ArrowDown: columns, ArrowUp: -columns,
      Home: -current, End: glyphs.length - 1 - current,
    };
    if (!(e.key in step)) return;
    e.preventDefault();
    const next = Math.min(glyphs.length - 1, Math.max(0, current + step[e.key]));
    choose(next);
    buttons[next]?.focus();
  }
</script>

<div class="container">
  <div class="grid" role="radiogroup" aria-label={label} bind:this={grid}>
    {#each glyphs as g, i (g.code)}
      <button
        type="button"
        role="radio"
        class="cell"
        aria-checked={i === index}
        aria-label={t('profile.icon-aria', { nazwa: iconName(g.name) })}
        title={iconName(g.name)}
        tabindex={i === index || (index < 0 && i === 0) ? 0 : -1}
        onclick={() => choose(i)}
        onkeydown={onKey}
      >
        <Icon glyph={g.code} size={20} />
      </button>
    {/each}
  </div>
</div>

<style>
  .container { min-width: 0; container-type: inline-size; }
  .grid {
    display: grid;
    grid-template-columns: repeat(6, 48px);
    gap: var(--sp-2);
  }
  /* 6 x 48 + 5 gaps = 328 px; a narrower container (design.md 7.1: 320) gets 4 in a row */
  @container (max-width: 327px) {
    .grid { grid-template-columns: repeat(4, 48px); }
  }
  .cell {
    display: grid;
    place-items: center;
    width: 48px;
    height: 48px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    color: var(--text-2);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear,
      color var(--t-color) linear;
  }
  .cell:hover { background: var(--surface-2); color: var(--text); }
  .cell[aria-checked='true'] {
    border: 2px solid var(--ink);
    background: var(--surface-2);
    color: var(--text);
  }
</style>
