<script lang="ts">
  // Error message in place of the content (docs/design.md 8.17): a neutral card as in 8.4 (no
  // stripe on the left, no pill), a warning icon in --danger, a title ("Couldn't load friends"),
  // one sentence on what happened and what to do, a "Try again" button and, when the app retries
  // by itself, "Next try in 10 s". `compact`: in the friends panel (no border).
  import Icon from './icon.svelte';
  import Button from './button.svelte';
  import { t } from '../texts';

  interface Props {
    title: string;
    description: string;
    /** Without it there is no button. */
    onretry?: () => void;
    /** Seconds until the app retries by itself (none: no automatic retry). */
    retryIn?: number | null;
    busy?: boolean;
    compact?: boolean;
  }
  let { title, description, onretry, retryIn = null, busy = false, compact = false }: Props = $props();
</script>

<section class="error" class:compact role="alert">
  <span class="icon"><Icon name="warning" size={20} /></span>
  <div class="body">
    <h2 class="title wrap-anywhere">{title}</h2>
    <p class="description wrap-anywhere">{description}</p>
    {#if onretry || retryIn !== null}
      <div class="actions">
        {#if onretry}<Button text={t('online.retry')} disabled={busy} onclick={onretry} />{/if}
        {#if retryIn !== null}
          <span class="retry-in" aria-live="off">{t('online.next-retry', { sekundy: Math.max(1, Math.ceil(retryIn)) })}</span>
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .error {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: start;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    background: var(--surface);
  }
  .compact { padding: 10px 12px; border-radius: var(--r-md); }
  .icon { padding-top: 1px; color: var(--danger); }
  .body { display: grid; gap: 4px; min-width: 0; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-bold); line-height: var(--lh-tight); overflow-wrap: anywhere; }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); overflow-wrap: anywhere; }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2) var(--sp-3); margin-top: 6px; }
  .actions > :global(button) { flex: 0 1 auto; }
  .retry-in { font-size: var(--fs-sm); color: var(--text-2); }
</style>
