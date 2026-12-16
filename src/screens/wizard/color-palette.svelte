<script lang="ts">
  // Palette of 20 colors (docs/design.md 8.14): 32 px swatches in a 2 × 10 grid or 4 × 5 (narrow),
  // the chosen one with a --text ring and a check mark; the description underneath. Arrows move around the grid.
  import Icon from '../../lib/ui/icon.svelte';
  import { t } from '../../lib/texts';
  import type { ColorName, PaletteColor } from '../../lib/contract';

  interface Props {
    palette: PaletteColor[];
    value: ColorName;
    /** Group name for screen readers. */
    label: string;
    /** Addition to the description under the palette (e.g. "· picked from the game icon"). */
    note?: string;
    onchange: (color: ColorName) => void;
  }
  let { palette, value, label, note = '', onchange }: Props = $props();

  let grid: HTMLDivElement;

  function onKey(e: KeyboardEvent, i: number) {
    const buttons = [...grid.querySelectorAll<HTMLButtonElement>('button')];
    const perRow = Math.max(1, buttons.filter((p) => p.offsetTop === buttons[0].offsetTop).length);
    const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: perRow, ArrowUp: -perRow }[e.key];
    if (!step) return;
    e.preventDefault();
    const next = Math.min(buttons.length - 1, Math.max(0, i + step));
    onchange(palette[next].name);
    buttons[next].focus();
  }
</script>

<div class="palette">
  <div class="grid" role="radiogroup" aria-label={label} bind:this={grid}>
    {#each palette as k, i (k.name)}
      <button
        type="button"
        role="radio"
        class="swatch"
        aria-checked={k.name === value}
        aria-label={t('color.swatch', { kolor: k.name })}
        title={k.name}
        tabindex={k.name === value ? 0 : -1}
        style:--swatch={k.dark}
        onclick={() => onchange(k.name)}
        onkeydown={(e) => onKey(e, i)}
      >
        {#if k.name === value}<Icon name="check" size={14} />{/if}
      </button>
    {/each}
  </div>
  <p class="description">{value}{note ? ` ${note}` : ''}</p>
</div>

<style>
  .palette {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    min-width: 0;
    container: palette / inline-size;
  }
  /* even rows instead of 9 + 9 + 2: 2 × 10 when it fits, otherwise 4 × 5 */
  .grid {
    display: grid;
    grid-template-columns: repeat(5, 32px);
    gap: 6px;
    padding: 3px;               /* room for the ring of the chosen swatch */
  }
  .swatch {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--r-round);
    background: var(--swatch);
    color: #0f1f1a;              /* mark on the swatch (design.md 8.14) */
  }
  .swatch[aria-checked='true'] {
    outline: 3px solid var(--text);
    outline-offset: 2px;
  }
  :global([data-keyboard-nav]) .swatch:focus-visible { outline: var(--focus-w) solid var(--focus); outline-offset: 3px; }
  :global([data-keyboard-nav]) .swatch[aria-checked='true']:focus-visible { outline-width: 3px; }
  .description { font-size: var(--fs-sm); color: var(--text-2); }
  @container palette (min-width: 380px) {
    .grid { grid-template-columns: repeat(10, 32px); }
  }
</style>
