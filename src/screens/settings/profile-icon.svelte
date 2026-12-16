<script lang="ts">
  // Game profile icon (IconRef): an image from the game or a Segoe Fluent glyph on the profile
  // color (a data color).
  import type { IconRef } from '../../lib/contract';
  import Icon from '../../lib/ui/icon.svelte';
  import { core } from '../../lib/state.svelte';
  import { swatch } from '../../lib/theme';

  interface Props {
    icon: IconRef;
    size?: number;
  }
  let { icon, size = 38 }: Props = $props();
</script>

{#if icon.url}
  <img class="profile-icon" src={icon.url} alt="" width={size} height={size} />
{:else}
  <span
    class="profile-icon glyph"
    aria-hidden="true"
    style:width="{size}px"
    style:height="{size}px"
    style:background={swatch(icon.color, core.statics.palette)}
  >
    <Icon glyph={icon.glyph ?? core.statics.defaultGlyph} size={Math.round(size * 0.5)} />
  </span>
{/if}

<style>
  .profile-icon { flex: none; border-radius: var(--r-md); object-fit: contain; }
  .glyph { display: grid; place-items: center; color: var(--on-rarity); }
</style>
