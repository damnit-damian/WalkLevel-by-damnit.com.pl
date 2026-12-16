<script lang="ts">
  // Achievement row (docs/design.md 9.5): a neutral card, badge 58 | name (wraps), under it the
  // rarity name, the flavor text in italics, the condition, a progress bar with its caption and a
  // footer with XP. Only the badge, its caption and the progress bar carry color (data colors, design.md 3).
  import RarityBadge from '../../lib/ui/rarity-badge.svelte';
  import XpBar from '../../lib/ui/xp-bar.svelte';
  import { rarityName, t } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { earnedWhen, progressCaption, type Entry } from './achievement-progress';

  interface Props {
    entry: Entry;
    xp: number;
    /** Without the flavor text (not earned, in "Remaining": a shorter list). */
    compact?: boolean;
    /** Today (for "earned yesterday"), refreshed on entering the screen. */
    now: Date;
    /** Percentage of players who have this achievement (online account; missing means no note). */
    percent?: number;
  }
  let { entry, xp, compact = false, now, percent }: Props = $props();

  const a = $derived(entry.a);
  const p = $derived(entry.p);
  const rarity = $derived(rarityName(a.rarity));
  const progress = $derived(entry.earned ? '' : progressCaption(a, p));
  const footer = $derived(
    [
      entry.earned && p.earnedAt ? t('leveling.achievement.earned', { kiedy: earnedWhen(p.earnedAt, now) }) : '',
      t('leveling.achievement.xp', { xp: num(xp) }),
      percent === undefined ? '' : t('achievements.player-percent', { procent: num(percent, percent < 10 ? 1 : 0) }),
    ]
      .filter(Boolean)
      .join(' · '),
  );
  const ariaLabel = $derived(
    t('achievements.aria', {
      nazwa: a.name,
      rzadkosc: rarity,
      stan: entry.earned ? t('achievements.earned') : t('leveling.achievement.to-earn'),
      warunek: a.condition,
    }),
  );
</script>

<li class="achievement" aria-label={ariaLabel}>
  <RarityBadge
    rarity={a.rarity}
    mark={a.mark}
    size={58}
    locked={!entry.earned}
    progress={entry.earned ? 0 : p.fraction}
  />
  <div class="text">
    <h3 class="name">{a.name}</h3>
    <p class="rarity hud" style:color="var(--rarity-{a.rarity}-text)">{rarity}</p>
    {#if !compact}<p class="flavor">{a.flavor}</p>{/if}
    <p class="condition">{a.condition}</p>
    {#if progress}
      <div class="progress">
        <XpBar value={p.fraction} height={8} segments={0} color="var(--rarity-{a.rarity})" label={progress} />
        <span class="progress-caption" aria-hidden="true">{progress}</span>
      </div>
    {/if}
    <p class="footer">{footer}</p>
  </div>
</li>

<style>
  .achievement {
    display: grid;
    grid-template-columns: 58px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: start;
    padding: var(--card-pad);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    contain: layout paint;
    /* long list: rows out of view are not laid out or painted (design.md 6.3) */
    content-visibility: auto;
    contain-intrinsic-size: auto 132px;
  }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .name {
    font-size: var(--fs-base);
    font-weight: var(--fw-bold);
    line-height: var(--lh-tight);
    overflow-wrap: anywhere;
  }
  .rarity { margin-block: 2px 4px; padding-block-start: 0.12em; }
  .flavor {
    font-size: var(--fs-sm);
    font-style: italic;
    color: var(--text-2);
    line-height: var(--lh-body);
  }
  .condition { font-size: var(--fs-sm); line-height: var(--lh-body); }
  .progress {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-2);
    align-items: center;
    margin-block-start: 6px;
  }
  .progress-caption {
    font-family: var(--font-num);
    font-size: var(--fs-xs);
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    white-space: nowrap;
  }
  .footer {
    margin-block-start: 4px;
    font-family: var(--font-num);
    font-size: var(--fs-xs);
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    line-height: var(--lh-caps);
  }
</style>
