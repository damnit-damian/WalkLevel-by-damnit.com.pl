<script lang="ts">
  // Game profile icon in a backup row: a picture from the game or a glyph in the profile color (a data
  // color) on a neutral background; in the light theme the darker palette shade (readability).
  import type { IconRef } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';
  import Icon from '../../lib/ui/icon.svelte';

  let { icon, size = 28 }: { icon: IconRef; size?: number } = $props();
  const color = $derived(core.statics?.palette?.find((p) => p.name === icon.color));
</script>

<span
  class="icon"
  style:width="{size}px"
  style:height="{size}px"
  style:--color-dark={color?.dark}
  style:--color-light={color?.light}
  aria-hidden="true"
>
  {#if icon.url}
    <img src={icon.url} alt="" width={size - 6} height={size - 6} />
  {:else}
    <Icon glyph={icon.glyph ?? ''} size={Math.round(size * 0.55)} />
  {/if}
</span>

<style>
  .icon {
    display: grid;
    place-items: center;
    flex: none;
    border-radius: var(--r-sm);
    background: var(--surface-2);
    color: var(--color-dark, var(--text-2));
  }
  :global(:root[data-theme='light']) .icon { color: var(--color-light, var(--text-2)); }
  img { object-fit: contain; }
</style>
