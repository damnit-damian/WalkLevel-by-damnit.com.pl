<script lang="ts">
  // Person avatar: a circle in the person's color (a data color) with the first letter of the name.
  import type { ColorName } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';

  let { name, color, size = 32 }: { name: string; color: ColorName; size?: number } = $props();
  const letter = $derived(name.trim().charAt(0).toLocaleUpperCase('pl-PL'));
</script>

<span
  class="avatar"
  aria-hidden="true"
  style:width="{size}px"
  style:height="{size}px"
  style:font-size="{Math.round(size * 0.45)}px"
  style:background={swatch(color, core.statics.palette)}>{letter}</span>

<style>
  .avatar {
    display: inline-grid;
    place-items: center;
    flex: none;
    border-radius: var(--r-round);
    color: var(--on-rarity);
    font-family: var(--font-num);
    font-weight: var(--fw-bold);
    line-height: 1;
  }
</style>
