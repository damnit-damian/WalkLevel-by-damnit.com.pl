<script lang="ts">
  // List row (design.md 8.14 "Choice row", 9.6 session row): [start] a one-line title and a
  // wrapping description | [end]. With `onclick` the whole row is a button (an arrow or its own
  // end). `selected`: a neutral highlight (--ink border).
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from './icon.svelte';

  interface Props {
    title: string;
    description?: string;
    icon?: IconName;
    /** Icon font glyph (e.g. a profile icon). */
    glyph?: string;
    /** Element at the start (avatar, badge) instead of an icon. */
    start?: Snippet;
    /** Element at the end (switch, button, value); the row is then not a button. */
    end?: Snippet;
    selected?: boolean;
    label?: string;
    onclick?: () => void;
  }
  let { title, description, icon, glyph, start, end, selected = false, label, onclick }: Props = $props();
  const clickable = $derived(!!onclick && !end);
</script>

{#snippet inner()}
  {#if start}
    <span class="start">{@render start()}</span>
  {:else if icon || glyph}
    <span class="start icon"><Icon name={icon} {glyph} size={20} /></span>
  {/if}
  <span class="text">
    <span class="title one-line wrap-anywhere" title={title}>{title}</span>
    {#if description}<span class="description wrap-anywhere">{description}</span>{/if}
  </span>
  {#if end}
    <span class="end">{@render end()}</span>
  {:else if clickable}
    <span class="end arrow"><Icon name="right" size={12} /></span>
  {/if}
{/snippet}

{#if clickable}
  <button type="button" class="row clickable" class:selected aria-label={label} aria-current={selected || undefined} {onclick}>
    {@render inner()}
  </button>
{:else}
  <div class="row" class:selected>{@render inner()}</div>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    width: 100%;
    min-width: 0;
    min-height: var(--row-h);
    padding: 8px 12px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    text-align: start;
  }
  .clickable {
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .clickable:hover { background: var(--surface-2); border-color: var(--control); }
  .selected { border: 2px solid var(--ink); padding: 7px 11px; }
  .start { display: grid; place-items: center; flex: none; }
  .icon {
    width: 38px;
    height: 38px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text-2);
  }
  .text { display: flex; flex-direction: column; flex: 1; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .end { display: flex; align-items: center; flex: none; min-width: 0; max-width: 50%; }
  .arrow { color: var(--text-2); }
</style>
