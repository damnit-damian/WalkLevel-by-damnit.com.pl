<script lang="ts">
  // Page title bar (docs/design.md 9.1): [back] a one-line title with the subtitle below it (the
  // dynamic part, e.g. a nickname) | actions. Same height with or without a subtitle. Does not scroll.
  import type { Snippet } from 'svelte';
  import Button from './button.svelte';
  import { t } from '../texts';

  interface Props {
    title: string;
    subtitle?: string;
    /** Without `onback` there is no Back button (main screen). */
    onback?: () => void;
    /** The title is never shortened (the app name on the main screen). */
    fullTitle?: boolean;
    actions?: Snippet;
  }
  let { title, subtitle = '', onback, fullTitle = false, actions }: Props = $props();
</script>

<header class="bar" class:with-back={!!onback} class:full={fullTitle}>
  {#if onback}
    <Button variant="icon" icon="back" label={t('app.back')} onclick={onback} />
  {/if}
  <div class="titles">
    <h1 class="title one-line" title={title}>{title}</h1>
    <p class="subtitle one-line" title={subtitle || undefined}>{subtitle}</p>
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</header>

<style>
  .bar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-2);
    align-items: center;
    height: max(var(--pagebar-h), calc(var(--fs-xl) * 1.25 + var(--fs-sm) * 1.25 + 20px));
    padding: 8px var(--sp-4) 8px;
  }
  .with-back { grid-template-columns: var(--icon-btn) minmax(0, 1fr) auto; padding-inline-start: var(--sp-2); }
  .titles { display: flex; flex-direction: column; min-width: 0; }
  /* The app name is never shortened: the column is at least as wide as the title, and the
     subtitle (width 0 + min-width 100%) does not widen it and gets an ellipsis */
  .full { grid-template-columns: minmax(min-content, 1fr) auto; }
  .full .title { overflow: visible; }
  .full .subtitle { width: 0; min-width: 100%; }
  .title { font-size: var(--fs-xl); font-weight: var(--fw-semibold); line-height: 1.25; }
  .subtitle { font-size: var(--fs-sm); color: var(--text-2); line-height: 1.25; min-height: 1.25em; }
  .actions { display: flex; align-items: center; gap: 2px; min-width: 0; }
</style>
