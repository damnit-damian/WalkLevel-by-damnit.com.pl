<script lang="ts">
  // Button (docs/design.md 8.1). Variants: plain, primary (at most one per screen), icon, link,
  // stop, confirm (a dangerous action: the first click asks "Are you sure?", a second one within
  // 4 s does it).
  import type { Snippet } from 'svelte';
  import Icon, { type IconName } from './icon.svelte';
  import { t } from '../texts';

  type Variant = 'plain' | 'primary' | 'icon' | 'link' | 'stop' | 'confirm';
  interface Props {
    variant?: Variant;
    /** Current text (or children). */
    text?: string;
    /** Every text the button can show; the width fits the longest (7.2 item 6). */
    texts?: string[];
    icon?: IconName;
    /** Accessible name and tooltip; required for the "icon" variant. */
    label?: string;
    title?: string;
    disabled?: boolean;
    type?: 'button' | 'submit';
    /** Stretches the button to the full container width. */
    wide?: boolean;
    onclick?: () => void;
    children?: Snippet;
  }
  let {
    variant = 'plain', text, texts, icon, label, title, disabled = false, type = 'button',
    wide = false, onclick, children,
  }: Props = $props();

  // --- confirm: two clicks ---
  const ASK_MS = 4000;
  let asking = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function confirmClick() {
    if (disabled) return;
    clearTimeout(timer);
    if (asking) {
      asking = false;
      onclick?.();
      return;
    }
    asking = true;
    timer = setTimeout(() => (asking = false), ASK_MS);
  }
  $effect(() => () => clearTimeout(timer));

  const confirm = $derived(variant === 'confirm');
  const question = t('common.confirm');
  const shown = $derived(confirm && asking ? question : (text ?? ''));
  // the width fits the longer text, so the button does not jump when it asks
  const all = $derived(confirm && !children ? [text ?? '', question] : texts);
  const accessibleName = $derived(
    confirm && !asking ? t('common.confirm-aria', { tekst: label ?? text ?? '' }) : (label ?? undefined),
  );
  const tooltip = $derived(title ?? (variant === 'icon' ? label : shown || undefined));
</script>

<button
  type={type}
  class="button {variant}"
  class:wide
  class:asking
  {disabled}
  aria-label={accessibleName}
  title={tooltip}
  onclick={confirm ? confirmClick : onclick}
  onblur={confirm ? () => { clearTimeout(timer); asking = false; } : undefined}
>
  {#if icon}<Icon name={icon} />{/if}
  {#if variant !== 'icon'}
    {#if children}
      <span class="label one-line">{@render children()}</span>
    {:else if all?.length}
      <span class="labels">
        {#each all as n (n)}
          <span class="label one-line" class:hidden={n !== shown} aria-hidden={n !== shown}>{n}</span>
        {/each}
      </span>
    {:else if shown}
      <span class="label one-line">{shown}</span>
    {/if}
  {/if}
</button>

<style>
  .button {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--sp-2);
    min-width: var(--control-h);
    max-width: 100%;
    height: var(--control-h);
    padding: 0 var(--sp-4);
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--surface);
    color: var(--text);
    font-size: var(--fs-base);
    font-weight: var(--fw-semibold);
    line-height: var(--lh-tight);
    white-space: nowrap;
    overflow: hidden;
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear,
      color var(--t-color) linear;
  }
  .wide { width: 100%; }
  .button:hover:not(:disabled) { background: var(--surface-2); }
  .button:active:not(:disabled) { background: var(--surface-3); transition-duration: var(--t-press); }
  .button:disabled { color: var(--text-2); border-color: var(--line); }

  .label { display: block; }
  /* All labels in one cell: the width of the longest, only the current one visible */
  .labels { display: grid; min-width: 0; }
  .labels > .label { grid-area: 1 / 1; text-align: center; }
  .hidden { visibility: hidden; }

  .primary { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }
  .primary:hover:not(:disabled) { background: color-mix(in srgb, var(--accent) 85%, var(--text)); }
  .primary:active:not(:disabled) { background: color-mix(in srgb, var(--accent) 75%, var(--text)); }
  .primary:disabled { background: var(--surface); }

  .icon {
    width: var(--icon-btn);
    padding: 0;
    border-color: transparent;
    background: transparent;
  }
  .icon:hover:not(:disabled) { border-color: var(--control); }

  .link {
    min-width: 0;
    height: auto;
    min-height: var(--control-h);
    padding: 0;
    border: 0;
    background: transparent;
    font-weight: var(--fw-regular);
  }
  .link:hover:not(:disabled),
  :global([data-keyboard-nav]) .link:focus-visible { background: transparent; text-decoration: underline; }
  .link:active:not(:disabled) { background: transparent; }

  .stop,
  .confirm { border-color: var(--danger); color: var(--danger); font-weight: var(--fw-bold); }
  .stop:hover:not(:disabled) { background: var(--danger); color: var(--bg); }
  .stop:active:not(:disabled) { background: color-mix(in srgb, var(--danger) 80%, var(--text)); color: var(--bg); }
  .confirm:hover:not(:disabled) { background: var(--surface-2); }
  /* the "Are you sure?" question: full danger background, the second click deletes */
  .confirm.asking,
  .confirm.asking:hover:not(:disabled) { background: var(--danger); color: var(--bg); }
</style>
