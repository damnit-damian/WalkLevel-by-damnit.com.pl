<script lang="ts">
  // Game profile icon (IconRef): a picture from the game or a Segoe Fluent glyph in the profile
  // color on a neutral square (the profile color is data, not the accent). Without an icon: the
  // person's avatar, a circle in the person's color with the first letter of the name.
  import type { ColorName, IconRef } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';

  interface Props {
    icon?: IconRef | null;
    /** Person avatar (when the profile has no icon). */
    person?: { name: string; color: ColorName } | null;
    size?: number;
  }
  let { icon = null, person = null, size = 36 }: Props = $props();

  const color = (name: ColorName) =>
    core.statics.palette.find((k) => k.name === name) ?? core.statics.palette.find((k) => k.name === core.statics.defaultColor);
  const k = $derived(color(icon?.color ?? person?.color ?? core.statics.defaultColor));
</script>

{#if icon?.url}
  <img class="picture" src={icon.url} alt="" width={size} height={size} style:--r="{size}px" />
{:else if icon}
  <span
    class="glyph"
    aria-hidden="true"
    style:--r="{size}px"
    style:--k-d={k?.dark}
    style:--k-l={k?.light}>{icon.glyph ?? core.statics.defaultGlyph}</span
  >
{:else if person}
  <span class="avatar" aria-hidden="true" style:--r="{size}px" style:background={k?.dark}>
    {(person.name.trim()[0] ?? '?').toUpperCase()}
  </span>
{/if}

<style>
  .picture,
  .glyph,
  .avatar {
    display: grid;
    place-items: center;
    width: var(--r);
    height: var(--r);
    flex: none;
  }
  .picture { border-radius: calc(var(--r) * 0.24); object-fit: cover; }
  .glyph {
    border-radius: calc(var(--r) * 0.24);
    background: var(--surface-2);
    color: var(--k-d);
    font-family: var(--font-icon);
    font-size: calc(var(--r) * 0.5);
    line-height: 1;
  }
  :global(:root[data-theme='light']) .glyph { color: var(--k-l); }
  .avatar {
    border-radius: var(--r-round);
    color: var(--on-rarity); /* dark letter on a bright color (as in 0.5.x) */
    font-size: calc(var(--r) * 0.44);
    font-weight: var(--fw-bold);
    line-height: 1;
  }
</style>
