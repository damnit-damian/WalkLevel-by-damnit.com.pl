<script lang="ts">
  // Person avatar: a circle in the person's color (a data color, not the accent) with the first
  // letter of the name.
  import type { ColorName } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';

  interface Props {
    name: string;
    color: ColorName;
    size?: number;
  }
  let { name, color, size = 38 }: Props = $props();
  const letter = $derived([...name.trim()][0]?.toLocaleUpperCase('pl') ?? '');
</script>

<span
  class="avatar"
  aria-hidden="true"
  style:width="{size}px"
  style:height="{size}px"
  style:background={swatch(color, core.statics.palette)}>{letter}</span
>

<style>
  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    border-radius: var(--r-round);
    color: var(--on-rarity);
    font-family: var(--font-num);
    font-size: var(--fs-base);
    font-weight: var(--fw-bold);
    line-height: 1;
  }
</style>
