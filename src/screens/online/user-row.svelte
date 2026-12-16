<script lang="ts">
  // Row of a person with an account (docs/design.md 8.11): [place] | level badge 34 | nickname as a
  // link (underline on hover, no background) + rank in capitals + extra lines | end (stats or a
  // button). The whole row is not a button: only the nickname is clickable.
  // Without a level (the server does not send it without that person's consent): the nickname
  // initial in a circle with the "Level hidden" tooltip instead of an empty badge.
  import type { Snippet } from 'svelte';
  import RarityBadge, { levelRarity } from '../../lib/ui/rarity-badge.svelte';
  import InitialAvatar from '../../lib/ui/initial-avatar.svelte';
  import { core } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import { rankForLevel } from './helpers';

  interface Props {
    name: string;
    level: number | null;
    /** Place in the ranking (adds a column with the number). */
    place?: number;
    /** Own row: --surface-2 background and the "(You)" note. */
    me?: boolean;
    /** Without `onopen` the nickname is plain text. */
    onopen?: () => void;
    /** Lines under the nickname and rank (description, "walking now"). */
    details?: Snippet;
    end?: Snippet;
  }
  let { name, level: fromServer, place, me = false, onopen, details, end }: Props = $props();

  // the server does not always send the level (e.g. in my own row of the steps ranking): my own
  // comes from the app, as in 0.5.x; without it the badge was empty
  const level = $derived(fromServer ?? (me ? (core.levels?.level ?? null) : null));
  const rank = $derived(level === null ? null : rankForLevel(core.statics.definitions, level));
  const rarity = $derived(levelRarity(level ?? 1));
</script>

<li class="row" class:me class:with-place={place !== undefined}>
  {#if place !== undefined}
    <span class="place num">{t('ranking.place', { liczba: place })}</span>
  {/if}
  {#if level === null}
    <InitialAvatar {name} label={t('online.level-hidden')} title={t('online.level-hidden')} />
  {:else}
    <RarityBadge
      {rarity}
      number={level}
      size={34}
      label={t('leveling.rank-aria', { poziom: level, ranga: rank?.name ?? '' })}
    />
  {/if}
  <span class="person">
    <span class="name">
      {#if onopen}
        <!-- title with the full nickname: with an ellipsis it is the only place showing the whole name -->
        <button type="button" class="link one-line" title={name} onclick={onopen}>{name}</button>
      {:else}
        <span class="name-text one-line" title={name}>{name}</span>
      {/if}
      {#if me}<span class="you">{t('ranking.you')}</span>{/if}
    </span>
    {#if rank}
      <span class="rank hud one-line" style:color="var(--rarity-{rarity}-text)" title={rank.name}>{rank.name}</span>
    {/if}
    {@render details?.()}
  </span>
  {#if end}<span class="end">{@render end()}</span>{/if}
</li>

<style>
  .row {
    display: grid;
    grid-template-columns: 34px minmax(0, 1fr) auto;
    gap: 10px;
    align-items: center;
    min-height: 52px;
    padding: 6px;
    border-top: 1px solid var(--line);
    border-radius: 0;
  }
  .row:first-child,
  .me,
  .me + :global(li) { border-top-color: transparent; }
  .with-place { grid-template-columns: 32px 34px minmax(0, 1fr) auto; }
  .me { background: var(--surface-2); border-radius: 8px; }

  .place { font-size: var(--fs-base); text-align: end; }
  .me :global(.initial-avatar) { background: var(--surface-3); }
  .person { display: flex; flex-direction: column; min-width: 0; }
  .name { display: flex; align-items: baseline; gap: 6px; min-width: 0; }
  .link,
  .name-text {
    max-width: 100%;
    font-size: var(--fs-base);
    font-weight: var(--fw-semibold);
    line-height: var(--lh-tight);
    color: var(--text);
  }
  .link { border-radius: 2px; text-underline-offset: 3px; }
  .link:hover,
  :global([data-keyboard-nav]) .link:focus-visible { text-decoration: underline; }
  .you { flex: none; font-size: var(--fs-sm); color: var(--text-2); }
  .rank { padding-block-start: 0.12em; }
  .end { display: flex; justify-content: flex-end; min-width: 0; max-width: 11rem; }
</style>
