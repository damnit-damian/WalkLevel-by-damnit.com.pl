<script lang="ts">
  // Person avatar: a circle in the person's color (the "d" shade, data and not the accent) with the first letter of the name.
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';
  import type { ColorName } from '../../lib/contract';

  interface Props {
    name: string;
    color: ColorName;
    size?: number;
  }
  let { name, color, size = 52 }: Props = $props();
  const letter = $derived(Array.from(name.trim())[0]?.toLocaleUpperCase('pl-PL') ?? '?');
</script>

<span
  class="avatar"
  style:--size="{size}px"
  style:background={swatch(color, core.statics.palette)}
  aria-hidden="true">{letter}</span>

<style>
  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: var(--r-round);
    /* letter on a swatch in the "d" shade: dark in both themes (design.md 8.14) */
    color: #0f1f1a;
    font-size: calc(var(--size) * 0.42);
    font-weight: var(--fw-bold);
    line-height: 1;
  }
</style>
