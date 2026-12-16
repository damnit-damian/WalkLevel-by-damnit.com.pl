<script lang="ts">
  // Game profile icon (contract IconRef): a picture from the game file or a glyph on the profile color.
  // The profile color is data (design.md 3), not the accent.
  import Icon from '../../lib/ui/icon.svelte';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';
  import type { ColorName } from '../../lib/contract';

  interface Props {
    color: ColorName;
    glyph: string | null;
    url: string | null;
    size?: number;
  }
  let { color, glyph, url, size = 44 }: Props = $props();
</script>

<span class="profile-icon" class:picture={!!url} style:--size="{size}px" style:background={url ? undefined : swatch(color, core.statics.palette)} aria-hidden="true">
  {#if url}
    <img src={url} alt="" width={size} height={size} />
  {:else}
    <Icon glyph={glyph ?? core.statics.defaultGlyph} size={Math.round(size * 0.46)} />
  {/if}
</span>

<style>
  .profile-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: var(--r-md);
    overflow: hidden;
    /* mark on a swatch in the "d" shade: dark in both themes (design.md 8.14) */
    color: #0f1f1a;
  }
  .picture { background: var(--surface-2); }
  img { width: 100%; height: 100%; object-fit: contain; }
</style>
