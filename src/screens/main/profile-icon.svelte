<script lang="ts">
  // Game profile icon: an image from the game or a Segoe Fluent glyph on a neutral field (the
  // profile color is the screen accent, so the icon does not repeat it).
  import type { IconRef } from '../../lib/contract';
  import Icon from '../../lib/ui/icon.svelte';

  let { icon, size = 40 }: { icon: IconRef; size?: number } = $props();
</script>

<span class="profile-icon" aria-hidden="true" style:width="{size}px" style:height="{size}px">
  {#if icon.url}
    <img src={icon.url} alt="" width={size} height={size} />
  {:else}
    <Icon glyph={icon.glyph ?? ''} size={Math.round(size * 0.5)} />
  {/if}
</span>

<style>
  .profile-icon {
    display: inline-grid;
    place-items: center;
    flex: none;
    overflow: hidden;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text);
  }
  img { width: 100%; height: 100%; object-fit: cover; }
</style>
