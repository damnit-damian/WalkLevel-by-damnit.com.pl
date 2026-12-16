<script lang="ts" module>
  export type CheckState = 'yes' | 'no' | 'partial';
</script>

<script lang="ts">
  // Row with a checkbox (data backup): [box] [avatar/icon] title on one line + a wrapping
  // description. The whole row is a button (role="checkbox"), the check is neutral (--ink),
  // "partial" for a person with only some of the profiles. Indent: a profile box under the person's avatar.
  import type { Snippet } from 'svelte';
  import Icon from '../../lib/ui/icon.svelte';

  interface Props {
    checked: CheckState;
    title: string;
    description?: string;
    start?: Snippet;
    indent?: boolean;
    disabled?: boolean;
    onchange: (checked: boolean) => void;
  }
  let { checked, title, description, start, indent = false, disabled = false, onchange }: Props = $props();
  const aria = $derived(checked === 'partial' ? 'mixed' : checked === 'yes');
</script>

<button
  type="button"
  role="checkbox"
  class="row"
  class:indent
  aria-checked={aria}
  {disabled}
  onclick={() => onchange(checked !== 'yes')}
>
  <span class="box" class:filled={checked !== 'no'} aria-hidden="true">
    {#if checked === 'yes'}
      <Icon name="check" size={12} />
    {:else if checked === 'partial'}
      <span class="dash"></span>
    {/if}
  </span>
  {#if start}<span class="start">{@render start()}</span>{/if}
  <span class="text">
    <span class="title one-line wrap-anywhere" {title}>{title}</span>
    {#if description}<span class="description">{description}</span>{/if}
  </span>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    width: 100%;
    min-width: 0;
    min-height: var(--control-h);
    padding: 6px var(--sp-2);
    border-radius: var(--r-md);
    text-align: start;
    transition: background-color var(--t-color) linear;
  }
  .row:hover:not(:disabled) { background: var(--surface-2); }
  .row:disabled { color: var(--text-2); }
  /* a profile box under the person's avatar: box width (20) + gap (12) */
  .indent { padding-inline-start: calc(var(--sp-2) + 20px + var(--sp-3)); }

  .box {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    border: 2px solid var(--control);
    border-radius: 4px;
    color: var(--on-ink);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .filled { background: var(--ink); border-color: var(--ink); }
  .row:disabled .box { border-color: var(--line); }
  .row:disabled .filled { background: var(--line); }
  .dash { width: 10px; height: 2px; background: currentColor; }

  .start { display: grid; place-items: center; flex: none; }
  .text { display: flex; flex-direction: column; flex: 1; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .indent .title { font-weight: var(--fw-regular); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
