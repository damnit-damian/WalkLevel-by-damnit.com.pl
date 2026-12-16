<script lang="ts">
  // Selection row for a person / game profile (docs/design.md 8.14): ring | picture | name +
  // description | pencil. The selected one is neutral (--ink border, filled ring), no accent.
  import type { Snippet } from 'svelte';
  import Icon from '../../lib/ui/icon.svelte';

  interface Props {
    title: string;
    description: string;
    selected: boolean;
    editLabel: string;
    start: Snippet;
    onselect: () => void;
    onedit: () => void;
  }
  let { title, description, selected, editLabel, start, onselect, onedit }: Props = $props();
</script>

<div class="row" class:selected>
  <button type="button" class="choice" aria-pressed={selected} onclick={onselect}>
    <span class="ring" aria-hidden="true"></span>
    {@render start()}
    <span class="text">
      <span class="title one-line" {title}>{title}</span>
      <span class="description wrap-anywhere">{description}</span>
    </span>
  </button>
  <button type="button" class="edit" aria-label={editLabel} title={editLabel} onclick={onedit}>
    <Icon name="edit" />
  </button>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 44px;
    align-items: center;
    min-height: 62px;
    padding-inline-end: 6px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .row:hover { background: var(--surface-2); border-color: var(--control); }
  /* a 2 px border without a size change: the second line is an inset outline */
  .selected,
  .selected:hover { border-color: var(--ink); box-shadow: inset 0 0 0 1px var(--ink); }
  .choice {
    display: grid;
    grid-template-columns: 20px 38px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: center;
    min-width: 0;
    min-height: 60px;
    padding: 8px 4px 8px 12px;
    border-radius: var(--r-md);
    text-align: start;
  }
  .ring {
    width: 20px;
    height: 20px;
    border: 2px solid var(--control);
    border-radius: var(--r-round);
  }
  .selected .ring { border: 6px solid var(--ink); }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .edit {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border: 1px solid transparent;
    border-radius: var(--r-md);
    color: var(--text-2);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear,
      color var(--t-color) linear;
  }
  .edit:hover { color: var(--text); border-color: var(--control); background: var(--surface); }
</style>
