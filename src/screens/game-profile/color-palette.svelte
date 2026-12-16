<script lang="ts">
  // Palette of 20 colors (docs/design.md 8.14 "Profile color palette"): 32 px swatches in the "d"
  // shade, the chosen one with a --text ring and a check mark, the description underneath ("Coral ·
  // picked from the game icon"). Wide: 10 in a row, in a narrow card 7 (rows 7/7/6). Arrows move
  // around the grid. Used in the game profile and in the person editor.
  import Icon from '../../lib/ui/icon.svelte';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';
  import { t } from '../../lib/texts';
  import type { ColorName } from '../../lib/contract';

  interface Props {
    value: ColorName;
    /** Color picked from the game icon (a hint in the description). */
    fromIcon?: ColorName | null;
    /** Group name for screen readers. */
    label: string;
    onchange?: (color: ColorName) => void;
  }
  let { value, fromIcon = null, label, onchange }: Props = $props();
  const id = $props.id();

  let grid: HTMLDivElement;
  // the choice shows at once, before the core sends the new state
  let selected = $derived(value);
  const colors = $derived(core.statics.palette);
  const index = $derived(Math.max(0, colors.findIndex((k) => k.name === selected)));
  const description = $derived(
    !fromIcon
      ? selected
      : fromIcon === selected
        ? `${selected} ${t('color.from-icon')}`
        : `${selected} ${t('color.manual', { kolor: fromIcon })}`,
  );

  function choose(i: number) {
    const k = colors[i];
    if (!k || k.name === selected) return;
    selected = k.name;
    onchange?.(k.name);
  }

  function onKey(e: KeyboardEvent) {
    const buttons = [...grid.querySelectorAll<HTMLElement>('[role="radio"]')];
    const top = buttons[0]?.offsetTop ?? 0;
    const columns = Math.max(1, buttons.filter((p) => p.offsetTop === top).length);
    const step: Record<string, number> = {
      ArrowRight: 1, ArrowLeft: -1, ArrowDown: columns, ArrowUp: -columns,
      Home: -index, End: colors.length - 1 - index,
    };
    if (!(e.key in step)) return;
    e.preventDefault();
    const next = Math.min(colors.length - 1, Math.max(0, index + step[e.key]));
    choose(next);
    buttons[next]?.focus();
  }
</script>

<div class="palette">
  <div class="grid" role="radiogroup" aria-label={label} aria-describedby="{id}-description" bind:this={grid}>
    {#each colors as k, i (k.name)}
      <button
        type="button"
        role="radio"
        class="swatch"
        aria-checked={i === index}
        aria-label={t('color.swatch', { kolor: k.name })}
        title={k.name}
        tabindex={i === index ? 0 : -1}
        style:background={swatch(k.name, colors)}
        onclick={() => choose(i)}
        onkeydown={onKey}
      >
        {#if i === index}<Icon name="check" size={14} />{/if}
      </button>
    {/each}
  </div>
  <p class="description one-line" id="{id}-description" title={description}>{description}</p>
</div>

<style>
  .palette {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    min-width: 0;
    container-type: inline-size;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(10, 32px);
    gap: 10px;
    padding-block: 5px;        /* room for the ring of the chosen swatch (sideways it fits in the card padding) */
  }
  @container (max-width: 420px) {
    .grid { grid-template-columns: repeat(7, 32px); }
  }
  .swatch {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--r-round);
    /* mark on a swatch in the "d" shade: dark in both themes (design.md 8.14) */
    color: #0f1f1a;
  }
  .swatch[aria-checked='true'] { box-shadow: 0 0 0 2px var(--surface), 0 0 0 5px var(--text); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
