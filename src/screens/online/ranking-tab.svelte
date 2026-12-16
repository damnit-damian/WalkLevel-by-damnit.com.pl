<script lang="ts">
  // Online account > Ranking (docs/texts.md 22.7, design.md 8.11): scope (2 x 2 in a narrow window),
  // rows: place, level badge, nickname as a link + rank, stats in two lines.
  // No accent; my own row has a background. When the scope changes the old rows stay dimmed until
  // the new ones arrive (no jump in height).
  import Card from '../../lib/ui/card.svelte';
  import SegmentedControl from '../../lib/ui/segmented-control.svelte';
  import UserRow from './user-row.svelte';
  import Stats from './stats.svelte';
  import * as api from '../../lib/api';
  import { core, attempt } from '../../lib/state.svelte';
  import { t, splitTitle } from '../../lib/texts';
  import { num } from '../../lib/format';
  import type { RankingScope } from '../../lib/contract';
  import { km1 } from './helpers';

  let { onopen }: { onopen: (userId: string) => void } = $props();

  const ranking = $derived(core.online.ranking);
  // the chosen scope changes at once; the data comes from the core
  let chosen = $state<RankingScope | null>(null);
  const scope = $derived(chosen ?? ranking?.scope ?? 'tydzien');
  const pending = $derived(!!ranking && ranking.scope !== scope);

  const heading = $derived(
    splitTitle(
      ranking?.scope === 'poziom'
        ? t('ranking.title.levels')
        : ranking?.scope === 'razem'
          ? t('ranking.title.steps-all-time')
          : t('ranking.title.steps'),
    ),
  );

  async function change(s: RankingScope) {
    chosen = s;
    // on error (toast from attempt) the scope goes back to the data, so the rows do not stay dimmed
    const ok = await attempt(api.onlineRankingScope(s).then(() => true));
    if (!ok && chosen === s) chosen = null;
  }
</script>

<div class="tab">
  <SegmentedControl
    label={t('ranking.range')}
    value={scope}
    onchange={change}
    options={[
      { value: 'tydzien', label: t('ranking.range.week') },
      { value: 'miesiac', label: t('ranking.range.month') },
      { value: 'razem', label: t('ranking.range.all-time') },
      { value: 'poziom', label: t('ranking.range.levels') },
    ]}
  />

  <Card title={heading.title} subtitle={heading.subtitle}>
    {#if ranking === null}
      <p class="muted">{core.online.loading.includes('ranking') ? t('online.loading') : '–'}</p>
    {:else if ranking.rows.length === 0}
      <p class="muted" class:pending>{t('ranking.empty')}</p>
    {:else}
      <ol class="list" class:pending aria-busy={pending}>
        {#each ranking.rows as r (r.id || `${r.place}-${r.name}`)}
          {@const id = r.me ? core.account.userId : r.id}
          <UserRow name={r.name} level={r.level} place={r.place} me={r.me} onopen={id ? () => onopen(id) : undefined}>
            {#snippet end()}
              {#if ranking.scope === 'poziom'}
                <Stats value={t('ranking.row.km', { km: num(r.distanceKm) })} unit="" below={t('ranking.row.total')} />
              {:else}
                <Stats
                  value={num(r.steps)}
                  unit={t('ranking.row.steps-word', { steps: r.steps })}
                  below={t('ranking.row.km', { km: km1(r.distanceKm) })}
                />
              {/if}
            {/snippet}
          </UserRow>
        {/each}
      </ol>
    {/if}
  </Card>

  <p class="description">{scope === 'poziom' ? t('ranking.about.levels') : t('ranking.about.rules')}</p>
</div>

<style>
  .tab { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .list { display: flex; flex-direction: column; margin-inline: -6px; }
  .pending { opacity: 0.5; transition: opacity var(--t-color) linear; }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); padding-inline: 2px; }
</style>
