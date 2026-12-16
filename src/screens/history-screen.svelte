<script lang="ts">
  // Screen: step History (route 'history'), docs/design.md 8.15 and 9.6, docs/texts.md 20.
  // The range and "whose" stay in the screen (mounted once). Data from history_query, fetched on
  // entry and again when history.stamp or the query changes; until the reply the previous view
  // stays (no flicker, no height change). No accent: the bars use the profile colors.
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import TileGrid from '../lib/ui/tile-grid.svelte';
  import StatTile from '../lib/ui/stat-tile.svelte';
  import StepsChart from './history/steps-chart.svelte';
  import SessionRow from './history/session-row.svelte';
  import ProfileIcon from './history/profile-icon.svelte';
  import { duration, t, tl } from '../lib/texts';
  import { num, withUnit } from '../lib/format';
  import { core, go, attempt, type ScreenProps } from '../lib/state.svelte';
  import * as api from '../lib/api';
  import type * as K from '../lib/contract';

  let { active }: ScreenProps = $props();

  let range = $state<K.HistoryRange>('week'); // as in 0.5.x
  let whose = $state<K.HistoryScope>('me');
  let view = $state.raw<K.HistoryView | null>(null);
  let now = $state.raw(new Date());

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const several = $derived(core.people.people.length > 1);
  const available = $derived(core.people.ready && core.history.available);

  let requestNo = 0;
  $effect(() => {
    if (!active || !available) return;
    const query: K.HistoryQuery = { scope: whose, range };
    void core.history.stamp;
    const mine = ++requestNo;
    attempt(api.historyQuery(query)).then((v) => {
      if (!v || mine !== requestNo) return;
      view = v;
      now = new Date();
    });
  });

  const everyone = $derived(view?.everyone ?? false);
  const subtitle = $derived(several ? (whose === 'all' ? t('history.whose.everyone') : (person?.name ?? '')) : '');
  const totals = $derived(view?.totals ?? null);
  /** Chart title from the data shown (not from the chosen range: the old chart stays until the reply). */
  const hourly = $derived(view ? view.chart.hourly : range === 'day');

  const RANGES: Array<{ value: K.HistoryRange; label: string }> = [
    { value: 'day', label: t('history.range.today') },
    { value: 'week', label: t('history.range.7') },
    { value: 'month', label: t('history.range.30') },
    { value: 'all', label: t('history.range.all') },
  ];
  const WHOSE: Array<{ value: K.HistoryScope; label: string }> = [
    { value: 'me', label: t('history.whose.mine') },
    { value: 'all', label: t('history.whose.everyone') },
  ];

  /** Person of a group (breakdown by people): avatar color from the contract, name from the group. */
  const groupPerson = (g: K.HistoryGroup) => (g.avatarColor ? { name: g.name, color: g.avatarColor } : null);

  function hideOnline(s: K.SessionRow, hidden: boolean) {
    attempt(api.historySessionHideOnline(s.id, hidden));
  }
</script>

<Page title={t('history.title')} {subtitle}>
  {#if !core.people.ready}
    <p class="info">{t('history.no-person')}</p>
  {:else if !core.history.available}
    <p class="info">{t('history.unavailable')}</p>
  {:else}
    <div class="pickers">
      {#if several}
        <SegmentedControl label={t('history.whose')} options={WHOSE} bind:value={whose} />
      {/if}
      <SegmentedControl label={t('history.range')} options={RANGES} bind:value={range} />
    </div>

    <TileGrid>
      <StatTile title={t('history.totals.steps')} value={totals ? num(totals.steps) : null} />
      <StatTile title={t('history.totals.distance')} value={totals ? withUnit(totals.distanceKm, 'km', 2) : null} />
      <StatTile title={t('history.totals.time')} value={totals ? duration(totals.activeS) : null} />
      <StatTile title={t('history.totals.average')} value={totals ? withUnit(totals.avgKmh, 'km/h', 1) : null} />
    </TileGrid>

    <Card title={t(hourly ? 'history.chart.day' : 'history.chart.days')}>
      {#if view}
        <StepsChart chart={view.chart} {now} />
      {:else}
        <div class="chart-placeholder"></div>
      {/if}
    </Card>

    {#if view?.groups.length}
      <Card title={t(view.groupKey === 'person' ? 'history.breakdown.people' : 'history.breakdown.profiles')}>
        <ul class="groups">
          {#each view.groups as g (g.name)}
            {@const [steps, rest] = tl('history.breakdown.row', {
              steps: g.totals.steps,
              km: num(g.totals.distanceKm, 1),
              duration: duration(g.totals.activeS),
              percent: Math.round(g.share * 100),
            })}
            <li class="group">
              <ProfileIcon icon={g.icon} person={groupPerson(g)} size={36} />
              <div class="group-text">
                <div class="group-top">
                  <span class="group-name one-line wrap-anywhere" title={g.name}>{g.name}</span>
                  <span class="group-steps digits">{steps}</span>
                </div>
                <span class="share" aria-hidden="true">
                  <span class="share-bar" style:background={g.color} style:transform="scaleX({Math.min(1, Math.max(0, g.share))})"></span>
                </span>
                <span class="group-description">{rest}</span>
              </div>
            </li>
          {/each}
        </ul>
      </Card>
    {/if}

    <!-- "No sessions yet" only for the All range: a shorter range may have older sessions before
         it (e.g. Today without a session after yesterday's walk), and the chart already describes
         an empty period -->
    {#if view && (view.recent.length || view.query.range === 'all')}
      <Card title={t('history.sessions.title')}>
        {#if view.recent.length}
          <ul class="sessions">
            {#each view.recent as s (s.id)}
              <SessionRow
                session={view.online ? s : { ...s, online: null }}
                {everyone}
                {now}
                onopen={() => go('session', { sessionId: s.id })}
                oneye={(hidden) => hideOnline(s, hidden)}
              />
            {/each}
          </ul>
        {:else}
          <p class="muted card-text">{t('history.sessions.empty')}</p>
        {/if}
      </Card>
    {/if}
  {/if}
</Page>

<style>
  .info { color: var(--text-2); font-size: var(--fs-md); }
  .pickers { display: flex; flex-direction: column; gap: var(--sp-2); }
  .chart-placeholder { height: 190px; }
  .card-text { font-size: var(--fs-md); }

  .groups { display: flex; flex-direction: column; gap: var(--sp-3); }
  .group {
    display: grid;
    grid-template-columns: 36px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: center;
  }
  .group-text { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .group-top { display: flex; align-items: baseline; gap: var(--sp-2); min-width: 0; }
  .group-name { flex: 1; font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .group-steps {
    flex: none;
    font-size: var(--fs-md);
    color: var(--text);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .share {
    display: block;
    height: 6px;
    overflow: hidden;
    border-radius: var(--r-xs);
    background: var(--surface-2);
  }
  .share-bar {
    display: block;
    height: 100%;
    border-radius: var(--r-xs);
    transform-origin: left;
    transition: transform var(--t-gauge) var(--ease-enter);
  }
  .group-description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }

  .sessions { display: flex; flex-direction: column; }
</style>
