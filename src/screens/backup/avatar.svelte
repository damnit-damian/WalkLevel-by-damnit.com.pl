<script lang="ts">
  // Person avatar: a circle in the person's swatch color (a data color, design.md 3) with the first letter.
  // Text on the swatch: #0f1f1a like the mark on a palette swatch (design.md 2.4, 8.14).
  import type { ColorName } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';

  let { name, color, size = 32 }: { name: string; color: ColorName; size?: number } = $props();
  const letter = $derived(name.trim().charAt(0).toUpperCase() || '?');
  const background = $derived(swatch(color, core.statics?.palette ?? []));
</script>

<span class="avatar" style:width="{size}px" style:height="{size}px" style:background={background} aria-hidden="true">{letter}</span>

<style>
  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    border-radius: var(--r-round);
    color: #0f1f1a;
    font-size: var(--fs-md);
    font-weight: var(--fw-bold);
    line-height: 1;
    user-select: none;
  }
</style>
