<script lang="ts">
  // Earned achievement on a person's profile (compact version of the row from docs/design.md 9.5):
  // badge 44 | name (wraps), below it the rarity in capitals, the condition, "earned yesterday · +250 XP"
  // (someone else's profile has no earn time, just "+250 XP").
  // Neutral card: only the badge and the rarity label carry color.
  import RarityBadge from '../../lib/ui/rarity-badge.svelte';
  import type { Achievement } from '../../lib/contract';
  import { core } from '../../lib/state.svelte';
  import { rarityName, t } from '../../lib/texts';
  import { daysAgo } from './helpers';

  let { achievement: a, earnedAt }: { achievement: Achievement; earnedAt: number | null } = $props();
  const footer = $derived(
    [
      earnedAt === null ? '' : t('leveling.achievement.earned', { kiedy: daysAgo(earnedAt) }),
      t('leveling.achievement.xp', { xp: core.statics.definitions.rarityXp[a.rarity] }),
    ]
      .filter(Boolean)
      .join(' · '),
  );
  const rarityLabel = $derived(rarityName(a.rarity));
</script>

<li class="row">
  <RarityBadge rarity={a.rarity} mark={a.mark} size={44} label={rarityLabel} />
  <span class="text">
    <span class="name wrap-anywhere">{a.name}</span>
    <span class="hud rarity" style:color="var(--rarity-{a.rarity}-text)">{rarityLabel}</span>
    <span class="condition">{a.condition}</span>
    <span class="footer num">{footer}</span>
  </span>
</li>

<style>
  .row {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: start;
    padding-block: 10px;
    border-top: 1px solid var(--line);
    content-visibility: auto;
    contain-intrinsic-size: auto 96px;
  }
  .row:first-child { border-top: 0; padding-top: 2px; }
  .text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .name { font-size: var(--fs-base); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .rarity { padding-block-start: 0.12em; }
  .condition { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .footer { font-size: var(--fs-xs); font-weight: var(--fw-regular); color: var(--text-2); }
</style>
