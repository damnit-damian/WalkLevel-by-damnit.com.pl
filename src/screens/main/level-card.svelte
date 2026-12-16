<script lang="ts">
  // Level card (docs/design.md 8.14, docs/texts.md 5): the whole card leads to Achievements.
  // Badge 62 with the number | LEVEL + XP, rank, XP bar (--ink, no accent), km to the next
  // level | trophy with the achievement count. No gradient and no background color.
  import Card from '../../lib/ui/card.svelte';
  import RarityBadge, { levelRarity } from '../../lib/ui/rarity-badge.svelte';
  import XpBar from '../../lib/ui/xp-bar.svelte';
  import type { LevelsView } from '../../lib/contract';
  import { num } from '../../lib/format';
  import { core, go } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';

  let { levels }: { levels: LevelsView } = $props();

  const highest = $derived(levels.level >= levels.maxLevel);
  const xp = $derived(
    highest
      ? t('main.level.xp-max', { xp: levels.xp })
      : t('main.level.xp', { xp: levels.xp, xp_max: levels.levelCeilingXp }),
  );
  const hint = $derived(
    core.settings.simulator
      ? t('main.level.simulator')
      : highest
        ? t('main.level.highest')
        : t('main.level.to-next', { km: num(levels.kmToNextLevel, 1), level: levels.level + 1 }),
  );
  const rank = $derived(t('main.level.hint', { rank: levels.rank.name, rank_description: levels.rank.about }));
</script>

<Card label={t('main.level.aria')} onclick={() => go('achievements')}>
  <span class="level" title={rank}>
    <RarityBadge rarity={levelRarity(levels.level)} number={levels.level} size={62} />
    <span class="middle">
      <span class="top">
        <span class="hud muted">{t('main.level.heading', { level: levels.level })}</span>
        <span class="xp num muted">{xp}</span>
      </span>
      <span class="rank one-line">{levels.rank.name}</span>
      <XpBar value={highest ? 1 : levels.levelFraction} label={xp} />
      <span class="hint one-line">{hint}</span>
    </span>
    <span class="trophy">
      <RarityBadge rarity="legendarne" mark="korona" size={40} />
      <span class="counter num">{t('main.level.counter', { count: levels.earnedCount, total: levels.total })}</span>
    </span>
  </span>
</Card>

<style>
  .level {
    display: grid;
    grid-template-columns: 62px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .middle { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .top {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    column-gap: var(--sp-2);
    min-width: 0;
  }
  .hud { font-size: var(--fs-xs); }
  .xp { font-size: var(--fs-xs); font-weight: var(--fw-regular); line-height: var(--lh-caps); white-space: nowrap; }
  .rank { font-size: var(--fs-lg); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .hint { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .trophy { display: flex; flex-direction: column; align-items: center; gap: 2px; }
  .counter { font-size: var(--fs-sm); line-height: 1.1; }
</style>
