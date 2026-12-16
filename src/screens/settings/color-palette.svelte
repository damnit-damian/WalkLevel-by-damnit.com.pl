<script lang="ts">
  // Profile color palette (docs/design.md 8.14): 32 px swatches in a wrapping grid, the selected
  // one with a --text ring and a check mark; below, the name and where the color comes from. The
  // swatches are data (profile colors), not the accent. Arrow keys move through the grid.
  import Icon from '../../lib/ui/icon.svelte';
  import { t } from '../../lib/texts';
  import type { ColorName, PaletteColor } from '../../lib/contract';

  interface Props {
    palette: PaletteColor[];
    selected: ColorName;
    fromIcon: ColorName | null;
    label: string;
    onselect: (color: ColorName) => void;
  }
  let { palette, selected, fromIcon, label, onselect }: Props = $props();
  let grid: HTMLDivElement;

  const description = $derived(
    fromIcon === selected
      ? `${selected} ${t('color.from-icon')}`
      : fromIcon
        ? `${selected} ${t('color.manual', { color: fromIcon })}`
        : selected,
  );
  const index = $derived(Math.max(0, palette.findIndex((k) => k.name === selected)));

  function onKey(e: KeyboardEvent) {
    const columns = Math.max(1, Math.floor((grid.clientWidth + 6) / 38));
    const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: columns, ArrowUp: -columns }[e.key];
    if (!step) return;
    e.preventDefault();
    const next = Math.min(palette.length - 1, Math.max(0, index + step));
    onselect(palette[next].name);
    grid.querySelectorAll<HTMLElement>('[role="radio"]')[next]?.focus();
  }
</script>

<div class="palette">
  <div class="grid" role="radiogroup" aria-label={label} bind:this={grid}>
    {#each palette as k, i (k.name)}
      <button
        type="button"
        role="radio"
        class="swatch"
        aria-checked={k.name === selected}
        aria-label={t('color.swatch', { color: k.name })}
        title={k.name}
        tabindex={i === index ? 0 : -1}
        style:background={k.dark}
        onclick={() => k.name !== selected && onselect(k.name)}
        onkeydown={onKey}
      >
        {#if k.name === selected}<Icon name="check" size={14} />{/if}
      </button>
    {/each}
  </div>
  <p class="description">{description}</p>
</div>

<style>
  .palette { display: flex; flex-direction: column; gap: var(--sp-2); min-width: 0; }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, 32px);
    gap: 6px;
    padding: 5px;
    margin-inline-start: -5px; /* swatches in line with the text; room for the ring stays */
  }
  .swatch {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--r-round);
    color: var(--on-rarity);
  }
  .swatch[aria-checked='true']::after {
    content: '';
    position: absolute;
    inset: -5px;
    border: 3px solid var(--text);
    border-radius: var(--r-round);
  }
  .description { font-size: var(--fs-sm); color: var(--text-2); }
</style>
