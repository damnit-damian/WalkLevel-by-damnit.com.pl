<script lang="ts">
  // Level card (docs/design.md 8.14, 9.4): badge with the level number | "LEVEL 12" + XP on the right,
  // rank, XP bar (--ink, neutral), hint. No gradient and no colored background.
  // With `onclick` the whole card is a button (Friends: my profile as others see it).
  import Card from '../../lib/ui/card.svelte';
  import RarityBadge, { levelRarity } from '../../lib/ui/rarity-badge.svelte';
  import XpBar from '../../lib/ui/xp-bar.svelte';
  import { core } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import { levelBounds, rankForLevel } from './helpers';

  interface Props {
    level: number;
    /** Total XP (null: the server did not send it, no bar). */
    xp: number | null;
    hint?: string;
    size?: 62 | 70;
    label?: string;
    onclick?: () => void;
  }
  let { level, xp: totalXp, hint = '', size = 62, label, onclick }: Props = $props();

  const defs = $derived(core.statics.definitions);
  const rank = $derived(rankForLevel(defs, level));
  const bounds = $derived(levelBounds(defs, level));
  // XP that does not match the level (e.g. an old server response): no bar rather than nonsense
  const xp = $derived(totalXp !== null && totalXp >= bounds.from ? totalXp : null);
  const highest = $derived(bounds.to <= bounds.from);
  const fraction = $derived(xp === null || highest ? 1 : (xp - bounds.from) / (bounds.to - bounds.from));
  const xpText = $derived(
    xp === null ? '' : highest ? t('main.level.xp-max', { xp }) : t('leveling.xp', { xp, xp_max: bounds.to }),
  );
</script>

<Card {onclick} {label}>
  <span class="level">
    <RarityBadge
      rarity={levelRarity(level)}
      number={level}
      {size}
      label={t('leveling.rank-aria', { poziom: level, ranga: rank?.name ?? '' })}
    />
    <span class="column">
      <span class="top">
        <span class="hud muted">{t('leveling.heading', { poziom: level })}</span>
        {#if xpText}<span class="xp num muted">{xpText}</span>{/if}
      </span>
      {#if rank}<span class="rank wrap-anywhere">{rank.name}</span>{/if}
      {#if xp !== null}<XpBar value={fraction} label={xpText} />{/if}
      {#if hint}<span class="hint">{hint}</span>{/if}
    </span>
  </span>
</Card>

<style>
  .level { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .column { display: flex; flex-direction: column; gap: 4px; flex: 1; min-width: 0; }
  .top { display: flex; flex-wrap: wrap; justify-content: space-between; column-gap: var(--sp-3); }
  .xp { font-size: var(--fs-xs); line-height: var(--lh-caps); }
  .rank { font-size: var(--fs-lg); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .hint { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
