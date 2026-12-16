<script lang="ts">
  // Screen: Session details (route 'session'), docs/texts.md 20.1. Data from history_session, on
  // entry and again after history.stamp changes (e.g. hiding online). Title "Session", the date and
  // times as the subtitle. Removal takes two clicks, then back to History (the core sends the toast).
  // No accent: the only strong action (remove) uses the warning color, not the accent.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import StatTile from '../lib/ui/stat-tile.svelte';
  import ProfileIcon from './history/profile-icon.svelte';
  import { duration, t } from '../lib/texts';
  import { num, withUnit } from '../lib/format';
  import { core, succeeded, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import * as api from '../lib/api';
  import type * as K from '../lib/contract';
  import { fullDate, clockTime } from './history/dates';

  let { params, active }: ScreenProps = $props();

  let session = $state.raw<K.SessionDetail | null>(null);
  let loaded = $state(false);

  /** Session id from the entry; in the preview without the parameter (?screen=session) the newest mock session. */
  async function whichSession(): Promise<string | undefined> {
    if (params.sessionId || api.inTauri) return params.sessionId;
    const v = await api.historyQuery({ scope: 'me', range: 'all' });
    return v.recent[0]?.id;
  }

  let requestNo = 0;
  /** The session just removed: on the way out we do not show "This session is gone". */
  let removed = '';
  $effect(() => {
    if (!active) return;
    const entry = params.sessionId;
    void core.history.stamp;
    // a different session than the one shown last time: do not show the old one until the reply
    untrack(() => {
      if (entry && session && session.id !== entry) {
        session = null;
        loaded = false;
      }
    });
    const mine = ++requestNo;
    (async () => {
      const id = await whichSession();
      const s = id ? await attempt(api.historySession(id)) : null;
      if (mine !== requestNo || s === undefined || (s === null && id === removed)) return;
      session = s;
      loaded = true;
    })();
  });

  const when = $derived(
    session ? t('session.when', { data: fullDate(session.start), godzina: clockTime(session.start), godzina_koniec: clockTime(session.end) }) : '',
  );

  const source = $derived.by(() => {
    if (!session) return '';
    if (session.source === 'symulator') return t('session.source.simulator');
    const parts = [session.deviceModel || t('session.source.treadmill')];
    if (session.firmware) parts.push(t('session.source.firmware', { wersja_bt: session.firmware }));
    if (session.appVersion) parts.push(t('session.source.app', { wersja: session.appVersion }));
    return parts.join(' · ');
  });

  const onlineState = $derived.by(() => {
    const o = session?.online;
    if (!o) return '';
    const s = o.hidden
      ? t('session.online.hidden')
      : o.rejected
        ? t('session.online.rejected')
        : o.sent ? t('session.online.sent') : t('session.online.pending');
    return t('session.online.label', { stan: s });
  });

  /** Who sees the session: the account setting, when the session belongs to the selected person with an account. */
  const audience = $derived.by(() => {
    const a = core.account;
    if (!session?.online || session.online.hidden || !a.loggedIn || a.personId !== session.personId) return '';
    const key = { prywatna: 'my-account.visibility.me', znajomi: 'my-account.visibility.friends', publiczna: 'my-account.visibility.everyone' } as const;
    return t('session.online.who', { kto: t(key[a.visibility]) });
  });

  function hide(hidden: boolean) {
    return session ? succeeded(api.historySessionHideOnline(session.id, hidden)) : false;
  }

  async function remove() {
    if (!session) return;
    const id = session.id;
    removed = id;
    const ok = await attempt(api.historySessionDelete(id).then(() => true));
    if (ok) back();
    else removed = '';
  }
</script>

<Page title={t('session.title')} subtitle={when}>
  {#if session}
    <div class="owner">
      <ProfileIcon icon={session.icon} size={38} />
      <div class="owner-text">
        <span class="profile one-line wrap-anywhere" title={session.profileName}>{session.profileName}</span>
        <span class="person one-line wrap-anywhere" title={session.personName}>{session.personName}</span>
      </div>
    </div>

    <div class="tiles">
      <div class="grid">
        <StatTile title={t('session.steps')} value={num(session.steps)} />
        <StatTile title={t('session.distance')} value={withUnit(session.distanceKm, 'km', 2)} />
        <StatTile title={t('session.time')} value={duration(session.activeS)} />
        <StatTile title={t('session.average')} value={withUnit(session.avgKmh, 'km/h', 1)} />
        <StatTile
          title={t('session.cadence')}
          label={t('main.counter.cadence')}
          value={session.cadence === null ? null : num(session.cadence)}
        />
        <StatTile title={t('session.chart')} value={duration(session.wholeS)} />
      </div>
    </div>

    <Card title={t('session.source')}>
      <p class="description wrap-anywhere">{source}</p>
      {#if session.source === 'symulator'}
        <p class="description">{t('session.online.simulator')}</p>
      {/if}
    </Card>

    {#if session.online}
      <Card>
        <Switch
          checked={session.online.hidden}
          title={t('session.online.hide')}
          description={onlineState}
          onchange={hide}
        />
        {#if (session.online.rejected && !session.online.hidden) || audience}
          <div class="notes">
            {#if session.online.rejected && !session.online.hidden}
              <p class="description wrap-anywhere">{session.online.rejected}</p>
            {/if}
            {#if audience}<p class="description">{audience}</p>{/if}
          </div>
        {/if}
      </Card>
    {/if}

    <Card title={t('session.remove.title')}>
      <p class="description">{t(session.linked && session.source === 'bieznia' ? 'session.remove.about' : 'session.remove.about-local')}</p>
      <div class="action">
        <Button variant="confirm" text={t('session.remove.button')} onclick={remove} />
      </div>
    </Card>
  {:else if loaded}
    <p class="info">{t('session.none')}</p>
  {/if}
</Page>

<style>
  .info { color: var(--text-2); font-size: var(--fs-md); }
  .owner {
    display: grid;
    grid-template-columns: 38px minmax(0, 1fr);
    gap: var(--sp-3);
    align-items: center;
    min-width: 0;
    padding-block: var(--sp-1);
  }
  .owner-text { display: flex; flex-direction: column; min-width: 0; }
  .profile { font-size: var(--fs-lg); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .person { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }

  /* 6 tiles: 3 × 2 when "1 h 05 min" fits in a third (the threshold is in rem, so it grows with
     "Large text"), narrower 2 × 3; the tile height does not change */
  .tiles { container-type: inline-size; min-width: 0; }
  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--sp-2); }
  @container (min-width: 25rem) {
    .grid { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }

  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .action { display: flex; flex-wrap: wrap; }
  /* notes under the switch description: the same gap as between description lines (the row has 10 px at the bottom) */
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
    margin-block-start: calc(-1 * var(--sp-3));
    padding-block-end: var(--sp-1);
  }
</style>
