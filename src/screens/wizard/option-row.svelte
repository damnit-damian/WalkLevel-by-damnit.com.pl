<script lang="ts">
  // Wizard option (one of several): icon 40 | title + description | check mark.
  // Neutral selection (design.md 3): a 2 px --ink border, --sel-bg background; the thicker border
  // does not change the size. Extra content (e.g. the chosen game) goes under the button inside
  // the same border, because fields cannot be inside a button.
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from '../../lib/ui/icon.svelte';

  interface Props {
    icon: IconName;
    title: string;
    description: string;
    selected: boolean;
    onclick: () => void;
    children?: Snippet;
  }
  let { icon, title, description, selected, onclick, children }: Props = $props();

  /** Arrows move focus to the neighbouring option of the same group (the choice only with Space/Enter,
   *  because choosing "Point to the game folder" opens a system dialog). */
  function onArrows(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
    const current = e.currentTarget as HTMLButtonElement;
    const group = current.closest('[role="radiogroup"]');
    if (!step || !group) return;
    const options = [...group.querySelectorAll<HTMLButtonElement>(':scope > .option > .choice')];
    const next = options[options.indexOf(current) + step];
    if (!next) return;
    e.preventDefault();
    next.focus();
  }
</script>

<div class="option" class:selected>
  <button type="button" class="choice" role="radio" aria-checked={selected} {onclick} onkeydown={onArrows}>
    <span class="icon"><Icon name={icon} size={20} /></span>
    <span class="text">
      <span class="title">{title}</span>
      <span class="description">{description}</span>
    </span>
    <span class="mark" class:visible={selected}><Icon name="check" size={16} /></span>
  </button>
  {#if children}<div class="extra">{@render children()}</div>{/if}
</div>

<style>
  .option {
    display: flex;
    flex-direction: column;
    min-width: 0;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--surface);
    transition: border-color var(--t-color) linear, background-color var(--t-color) linear;
  }
  .option:hover:not(.selected) { background: var(--surface-2); }
  /* 2 px border without a size change: the second line is an inset shadow */
  .selected {
    border-color: var(--ink);
    box-shadow: inset 0 0 0 1px var(--ink);
    background: var(--sel-bg);
  }
  .choice {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) 16px;
    gap: var(--sp-3);
    align-items: center;
    width: 100%;
    min-height: 64px;
    padding: 12px 14px;
    border-radius: var(--r-md);
    text-align: start;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text-2);
  }
  /* in the dark theme --sel-bg = --surface-2: the icon tile one step darker/lighter */
  .selected .icon { background: var(--surface-3); color: var(--text); }
  .text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .mark { color: var(--text); opacity: 0; }
  .mark.visible { opacity: 1; }
  .extra {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    min-width: 0;
    padding: 0 14px 14px;
  }
</style>
