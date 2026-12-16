<script lang="ts">
  // Screen: Achievements (route 'achievements'), docs/design.md 8.8-8.9, 9.5; docs/texts.md 21.1.
  // The rarity bar, the way to the trail, groups: Recently earned, Closest to earning, Remaining.
  // No accent (the badges carry the colors). Lists are built from the definitions and progress (contract 6.7).
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Button from '../lib/ui/button.svelte';
  import RarityBadge from '../lib/ui/rarity-badge.svelte';
  import AchievementRow from './achievements/achievement-row.svelte';
  import { shortKm, type Entry } from './achievements/achievement-progress';
  import { rarityName, t } from '../lib/texts';
  import * as api from '../lib/api';
  import { core, ui, go, attempt, type ScreenProps } from '../lib/state.svelte';

  let { active }: ScreenProps = $props();

  let content = $state<HTMLElement>();
  let now = $state(new Date());

  // Entering the screen: recount without popups (levels_refresh); from the main screen start at the
  // top, coming back from the trail keeps the place in the list.
  $effect(() => {
    if (!active) return;
    untrack(() => {
      now = new Date();
      if (ui.direction === 1) content?.closest('.page-scroll')?.scrollTo({ top: 0 });
      void attempt(api.levelsRefresh());
      // "X% of players have it": from the online account, the core fetches it at most once a day;
      // without an account or network there is no note
      if (core.account.loggedIn) {
        api.onlineLoad('achievements', false).catch((e: unknown) => console.warn('Achievement stats', e));
      }
    });
  });

  const defs = $derived(core.statics.definitions);
  const levels = $derived(core.levels);

  const entries = $derived.by((): Entry[] => {
    if (!levels) return [];
    const byId = new Map(defs.achievements.map((a) => [a.id, a]));
    const result: Entry[] = [];
    for (const p of levels.progress) {
      const a = byId.get(p.id);
      if (a) result.push({ a, p, earned: p.earnedAt !== null });
    }
    return result;
  });

  const recent = $derived(
    entries
      .filter((x) => x.earned)
      .sort((x, y) => (y.p.earnedAt ?? 0) - (x.p.earnedAt ?? 0))
      .slice(0, 3),
  );
  const closest = $derived(
    entries
      .filter((x) => !x.earned && x.p.current > 0)
      .sort((x, y) => y.p.fraction - x.p.fraction)
      .slice(0, 3),
  );
  const remaining = $derived.by(() => {
    const shown = new Set([...recent, ...closest].map((x) => x.a.id));
    return entries
      .filter((x) => !shown.has(x.a.id))
      .sort((x, y) => Number(y.earned) - Number(x.earned) || y.p.fraction - x.p.fraction);
  });

  const rarities = $derived(
    defs.rarities.map((r) => {
      const all = entries.filter((x) => x.a.rarity === r);
      return { r, earned: all.filter((x) => x.earned).length, total: all.length };
    }),
  );

  const subtitle = $derived(
    levels ? t('achievements.caption', { liczba: levels.earnedCount, razem: levels.total }) : '',
  );
</script>

{#snippet group(title: string, list: Entry[], compact: boolean)}
  {#if list.length}
    <section class="group">
      <h2 class="group-title">{title}</h2>
      <ul class="list">
        {#each list as entry (entry.a.id)}
          <AchievementRow
            {entry}
            {now}
            percent={core.online.achievementStats?.percent[entry.a.id]}
            xp={defs.rarityXp[entry.a.rarity]}
            compact={compact && !entry.earned}
          />
        {/each}
      </ul>
    </section>
  {/if}
{/snippet}

<Page title={t('achievements.title')} {subtitle}>
  <div class="achievements-screen" bind:this={content}>
    {#if levels}
      <ul class="rarities card" aria-label={t('achievements.rarity-list')}>
        {#each rarities as { r, earned, total } (r)}
          {@const name = rarityName(r)}
          <li class="rarity" aria-label={t('achievements.rarity-aria', { rzadkosc: name, liczba: earned, razem: total })}>
            <RarityBadge rarity={r} number={earned} size={34} locked={earned === 0} />
            <span class="rarity-name hud one-line" style:color="var(--rarity-{r}-text)" aria-hidden="true">{name}</span>
            <span class="counter" aria-hidden="true">{t('leveling.group-count', { liczba: earned, razem: total })}</span>
          </li>
        {/each}
      </ul>

      <Button wide text={t('trail.title-km', { km: shortKm(levels.km) })} onclick={() => go('trail')} />

      {#if levels.earnedCount === 0}
        <p class="empty">{t('leveling.no-achievements')}</p>
      {/if}

      {@render group(t('leveling.recent'), recent, false)}
      {@render group(t('leveling.closest'), closest, false)}
      {@render group(t('leveling.remaining'), remaining, true)}

      <p class="note">{t('leveling.simulator')}</p>
    {:else}
      <p class="empty">{t('leveling.no-achievements')}</p>
    {/if}
  </div>
</Page>

<style>
  .achievements-screen {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
    container-type: inline-size;
  }

  .card {
    padding: var(--card-pad);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
  }

  /* Rarity bar: 5 equal columns; in a narrow container 3 + 2 (design.md 7.3), the second row
     shifted by half a cell, so the cells alternate under each other without uneven gaps */
  .rarities {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: var(--sp-3) var(--sp-2);
  }
  .rarity {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }
  @container (max-width: 459px) {
    .rarities { grid-template-columns: repeat(6, minmax(0, 1fr)); }
    .rarity { grid-column: span 2; }
    .rarity:nth-child(4) { grid-column: 2 / span 2; }
  }
  .rarity :global(.rarity-badge) { margin-block-end: 2px; }
  .rarity-name {
    max-width: 100%;
    font-size: 0.625rem;
    letter-spacing: 0.08em;
    padding-block-start: 0.12em;
  }
  .counter {
    font-family: var(--font-num);
    font-size: var(--fs-cap);
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    line-height: var(--lh-caps);
  }

  .group { display: flex; flex-direction: column; gap: var(--sp-2); min-width: 0; }
  .group-title {
    margin-block-start: var(--sp-2);
    font-size: var(--fs-base);
    font-weight: var(--fw-bold);
    line-height: var(--lh-tight);
  }
  .list { display: flex; flex-direction: column; gap: var(--sp-2); }

  .empty { color: var(--text-2); font-size: var(--fs-md); }
  .note {
    margin-block-start: var(--sp-2);
    color: var(--text-2);
    font-size: var(--fs-sm);
    text-align: center;
  }
</style>
