<script lang="ts">
  // Card (docs/design.md 8.4): flat, --line border, no stripe on the left and no gradient.
  // With `onclick` the whole card is a button with an arrow on the right.
  import type { Snippet } from 'svelte';
  import Icon from './icon.svelte';

  interface Props {
    title?: string;
    /** Dynamic part of the title (e.g. the person's name): a second line or on the right. */
    subtitle?: string;
    subtitleEnd?: boolean;
    /** Accessible name of a clickable card. */
    label?: string;
    onclick?: () => void;
    children?: Snippet;
  }
  let { title, subtitle, subtitleEnd = false, label, onclick, children }: Props = $props();
</script>

{#snippet body()}
  {#if title}
    <svelte:element this={onclick ? 'span' : 'div'} class="header" class:inline={subtitleEnd}>
      <svelte:element this={onclick ? 'span' : 'h2'} class="title one-line" title={title}>{title}</svelte:element>
      {#if subtitle}<span class="subtitle one-line" title={subtitle}>{subtitle}</span>{/if}
    </svelte:element>
  {/if}
  {@render children?.()}
{/snippet}

{#if onclick}
  <button type="button" class="card clickable" aria-label={label} {onclick}>
    <span class="middle">{@render body()}</span>
    <span class="arrow"><Icon name="right" size={12} /></span>
  </button>
{:else}
  <section class="card">{@render body()}</section>
{/if}

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    min-width: 0;
    padding: var(--card-pad);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    contain: layout paint;
  }
  .clickable {
    flex-direction: row;
    align-items: center;
    width: 100%;
    text-align: start;
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .clickable:hover { background: var(--surface-2); border-color: var(--control); }
  .middle { display: flex; flex-direction: column; gap: var(--sp-2); flex: 1; min-width: 0; }
  .arrow { color: var(--text-2); flex: none; }

  .header { display: flex; flex-direction: column; min-width: 0; }
  .title { display: block; }
  .header.inline { flex-direction: row; align-items: baseline; gap: var(--sp-2); }
  .title { font-size: var(--fs-base); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .subtitle { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .inline .subtitle { margin-inline-start: auto; flex-shrink: 2; }
</style>
