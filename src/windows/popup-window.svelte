<script lang="ts">
  // Notification stack over the game (docs/design.md 8.13): at most 3 cards of 380 × 96, the newest
  // at the bottom, older ones above (gap 10). Enter opacity + translateY(12px -> 0) 220 ms, leave
  // (leaving from the core) opacity 180 ms, the other cards close up with a transform (FLIP).
  // Accent: only the rarity color of the badge and the kicker; no gradient, no stripe on the left.
  import { onMount } from 'svelte';
  import { flip } from 'svelte/animate';
  import { cubicOut } from 'svelte/easing';
  import type { PopupItem } from '../lib/contract';
  import * as api from '../lib/api';
  import { t } from '../lib/texts';
  import RarityBadge from '../lib/ui/rarity-badge.svelte';
  import XpBar from '../lib/ui/xp-bar.svelte';

  let items = $state<PopupItem[]>([]);
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const shift = { duration: reducedMotion ? 0 : 140, easing: cubicOut };

  onMount(() => {
    let closed = false;
    let unsubscribe: (() => void) | undefined;
    let gotEvent = false;
    (async () => {
      const stop = await api.subscribe('wl:popups', (v) => {
        gotEvent = true;
        items = v.items;
      });
      if (closed) return stop();
      unsubscribe = stop;
      const start = await api.popupReady();
      // An event that arrived in the meantime is newer than the start state.
      if (!gotEvent) items = start.items;
      await api.uiReady('popup');
    })()
      .catch((e) => console.error('Popup window start failed', e))
      .finally(() => (document.documentElement.dataset.ready = '1'));
    return () => {
      closed = true;
      unsubscribe?.();
    };
  });

  // Window title (e.g. for screen readers): the newest notification
  $effect(() => {
    const newest = items.at(-1);
    document.title = newest ? t('notification.window-title', { title: newest.title }) : t('app.name');
  });
</script>

<div class="stack" aria-live="polite">
  {#each items as it (it.id)}
    <div class="slot" animate:flip={shift}>
      <!-- "Achievement notification" only for achievements (no level number); a level-up and a
           history summary are read out by their content alone. A leaving card is hidden from screen readers too. -->
      <article
        class="card"
        class:leaving={it.leaving}
        aria-label={it.badgeText === null ? t('notification.aria') : undefined}
        aria-hidden={it.leaving || undefined}
        style:--color={it.color}
      >
        <RarityBadge rarity={it.rarity} mark={it.mark || undefined} number={it.badgeText ?? undefined} size={64} />
        <div class="body">
          <p class="kicker hud one-line">{it.kicker}</p>
          <p class="title one-line">{it.title}</p>
          {#if it.progress !== null}
            <XpBar value={it.progress} height={8} color={it.color} label={it.line} />
          {/if}
          <p class="line one-line">{it.line}</p>
        </div>
      </article>
    </div>
  {/each}
</div>

<style>
  /* Transparent window: only the cards are visible */
  :global(html.transparent-window),
  :global(html.transparent-window body) { background: transparent; }
  :global(html.transparent-window #app) { position: relative; }

  /* Browser preview (?demo=1): a 380 × 308 window in the bottom right corner, margin 16 */
  :global(html.window-preview body) { background: var(--control); }
  :global(html.window-preview #app) {
    position: fixed;
    right: var(--sp-4);
    bottom: var(--sp-4);
    width: 380px;
    height: 308px;
  }

  .stack {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 10px;
    overflow: hidden;
    pointer-events: none;
    user-select: none;
  }
  .slot { flex: none; }

  .card {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: center;
    width: 100%;
    height: 96px;
    padding: 8px 16px 8px 14px;
    background: var(--popup-bg);
    border: 1px solid var(--popup-line);
    border-radius: 8px;
    color: var(--popup-text);
    animation: card-enter var(--t-in) var(--ease-enter) backwards;
    transition: opacity var(--t-out) var(--ease-exit);
  }
  .card.leaving { opacity: 0; }

  .body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .kicker {
    color: var(--color);
    letter-spacing: 0.15em;
    padding-block-start: 0.12em;   /* accents over Ó, Ś, Ż in Bahnschrift capitals */
  }
  .title {
    font-family: var(--font-num);
    font-size: 1.0625rem;
    font-weight: var(--fw-bold);
    line-height: 1.2;
    padding-block-start: 0.06em;
  }
  .line {
    color: var(--popup-text-2);
    font-size: var(--fs-xs);
    line-height: var(--lh-body);
  }

  @keyframes card-enter {
    from { opacity: 0; transform: translateY(12px); }
    to { opacity: 1; transform: none; }
  }
</style>
