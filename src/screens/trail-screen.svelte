<script lang="ts">
  // Screen: Your trail (route 'trail'), docs/design.md 8.10; docs/texts.md 21.2; definitions v2.
  // A vertical axis of stops ("dystans" achievements by km) with the "YOU ARE HERE" row at the
  // walked km. On entry "You are here" sits at 1/3 of the view height, set before painting.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import RarityBadge from '../lib/ui/rarity-badge.svelte';
  import TrailRow from './trail/trail-row.svelte';
  import { shortKm } from './achievements/achievement-progress';
  import type { Achievement } from '../lib/contract';
  import { rarityName, t } from '../lib/texts';
  import { num } from '../lib/format';
  import { core, type ScreenProps } from '../lib/state.svelte';

  let { active }: ScreenProps = $props();

  type Row =
    | { kind: 'stop'; a: Achievement; km: number; passed: boolean }
    | { kind: 'here'; km: number; next: number | null };

  const levels = $derived(core.levels);
  const kmNow = $derived(levels?.km ?? 0);

  const trail = $derived(
    core.statics.definitions.achievements
      .filter((a) => a.kind === 'dystans' && a.km !== null)
      .sort((x, y) => (x.km ?? 0) - (y.km ?? 0)),
  );
  const earned = $derived(new Set(levels?.progress.filter((p) => p.earnedAt !== null).map((p) => p.id) ?? []));

  const rows = $derived.by((): Row[] => {
    const result: Row[] = [];
    const next = trail.find((a) => (a.km ?? 0) > kmNow);
    let here = false;
    for (const a of trail) {
      const km = a.km ?? 0;
      if (!here && km > kmNow) {
        result.push({ kind: 'here', km: kmNow, next: km });
        here = true;
      }
      // earned "ahead of time" (the v1 threshold lower than v2) also counts as passed
      result.push({ kind: 'stop', a, km, passed: km <= kmNow || earned.has(a.id) });
    }
    if (!here) result.push({ kind: 'here', km: kmNow, next: next?.km ?? null });
    return result;
  });

  const passedCount = $derived(trail.filter((a) => (a.km ?? 0) <= kmNow || earned.has(a.id)).length);

  /** The rail segment between two rows is passed when its end lies within the walked km. */
  const segment = (i: number, j: number): 'none' | 'passed' | 'ahead' => {
    const w = rows[i];
    const v = rows[j];
    if (!w || !v) return 'none';
    return Math.max(w.km, v.km) <= kmNow ? 'passed' : 'ahead';
  };

  function hereSentence(next: number | null): string {
    if (next === null) return t('trail.end');
    const left = next - kmNow;
    return t('trail.next', { km: shortKm(left), dni: Math.max(1, Math.round(left / 5)) });
  }

  let list = $state<HTMLElement>();

  // Entering the screen: "You are here" at 1/3 of the scroll container height (no animation).
  $effect(() => {
    if (!active || !list) return;
    untrack(() => {
      const here = list?.querySelector<HTMLElement>('.here');
      const container = list?.closest<HTMLElement>('.page-scroll');
      if (!here || !container) return;
      const c = container.getBoundingClientRect();
      const r = here.getBoundingClientRect();
      container.scrollTop += r.top + r.height / 2 - (c.top + c.height / 3);
    });
  });
</script>

<Page title={t('trail.title')} subtitle={levels ? t('trail.km', { km: shortKm(kmNow) }) : ''}>
  <section class="header">
    <span class="total">{t('trail.km', { km: num(kmNow, 1) })}</span>
    <span class="description">{t('trail.total', { liczba: passedCount, razem: trail.length })}</span>
  </section>

  <ol class="trail" bind:this={list} aria-label={t('trail.stops')}>
    {#each rows as w, i (w.kind === 'here' ? 'here' : w.a.id)}
      {#if w.kind === 'here'}
        <TrailRow km={t('trail.km', { km: shortKm(w.km) })} node="here" above={segment(i - 1, i)} below={segment(i, i + 1)}>
          <p class="you-are-here hud">{t('trail.you-are-here')}</p>
          <p class="sentence">{hereSentence(w.next)}</p>
        </TrailRow>
      {:else}
        <TrailRow
          km={t('trail.km', { km: shortKm(w.km) })}
          node={w.passed ? 'passed' : 'ahead'}
          rarity={w.a.rarity}
          above={segment(i - 1, i)}
          below={segment(i, i + 1)}
        >
          <div class="stop">
            <RarityBadge
              rarity={w.a.rarity}
              mark={w.a.mark}
              size={44}
              locked={!w.passed}
              label={w.passed ? t('achievements.earned') : t('leveling.achievement.to-earn')}
            />
            <div class="text">
              <p class="name" title={w.a.name}>{w.a.name}</p>
              <p class="rarity hud" style:color="var(--rarity-{w.a.rarity}-text)">{rarityName(w.a.rarity)}</p>
              <p class="stop-description" class:passed={w.passed}>{w.a.flavor}</p>
            </div>
          </div>
        </TrailRow>
      {/if}
    {/each}
  </ol>
</Page>

<style>
  .header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px var(--sp-3);
    min-width: 0;
    padding: var(--card-pad);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
  }
  .total {
    font-family: var(--font-num);
    font-size: var(--fs-num-lg);
    font-weight: var(--fw-bold);
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
    white-space: nowrap;
  }
  .description { min-width: 0; font-size: var(--fs-sm); color: var(--text-2); }

  .trail { display: flex; flex-direction: column; gap: 4px; min-width: 0; }

  .stop {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr);
    gap: 10px;
    align-items: center;
  }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .name {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
    font-size: 0.9375rem;
    font-weight: var(--fw-bold);
    line-height: var(--lh-tight);
  }
  .rarity { padding-block-start: 0.12em; }
  .stop-description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .stop-description.passed { font-style: italic; }

  .you-are-here {
    padding-block-start: 0.12em;
    font-size: var(--fs-xs);
    color: var(--accent);
  }
  .sentence { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
