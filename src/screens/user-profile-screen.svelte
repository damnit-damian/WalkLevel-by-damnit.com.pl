<script lang="ts">
  // Screen: Profile of a person with an online account (route 'onlinePerson') - docs/design.md 9.4,
  // docs/texts.md 22.10. Data: core.online.person (the last opened profile). Order: a note on my own
  // profile, level card (badge 70), achievements (4 newest + Show all), profile (member since,
  // treadmill, friendship + invite or remove), last 7 days, total, games.
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import LevelCard from './online/level-card.svelte';
  import AchievementRow from './online/achievement-row.svelte';
  import GameList from './online/game-list.svelte';
  import * as api from '../lib/api';
  import { core, attempt, type ScreenProps } from '../lib/state.svelte';
  import { duration, t, splitTitle } from '../lib/texts';
  import { num } from '../lib/format';
  import type { Achievement, PeriodTotals } from '../lib/contract';
  import { utcDate, rankForLevel } from './online/helpers';

  let _props: ScreenProps = $props();

  const INITIAL = 4;
  const person = $derived(core.online.person);
  const defs = $derived(core.statics.definitions);
  const busy = (a: 'invite' | 'removeFriend') => core.account.busy.includes(a);

  // Level and XP: from the server; on my own profile, when the server did not send them, from the app
  const level = $derived(person?.level ?? (person?.me ? core.levels?.level : null) ?? null);
  const xp = $derived(person?.xp ?? (person?.me ? core.levels?.xp : null) ?? null);
  const rank = $derived(level === null ? null : rankForLevel(defs, level));

  // Earned achievements, newest first; null: the server sent no list (my own: from the app).
  // Someone else's profile has no earn times (privacy): order from the server list, no dates.
  const earned = $derived.by((): Array<{ a: Achievement; when: number | null }> | null => {
    if (!person) return null;
    const list =
      person.achievements ??
      (person.me && core.levels
        ? core.levels.progress.filter((p) => p.earnedAt !== null).map((p) => ({ id: p.id, earnedAt: p.earnedAt }))
        : null);
    if (!list) return null;
    const byId = new Map(defs.achievements.map((a) => [a.id, a]));
    const result = list
      .flatMap((x) => {
        const a = byId.get(x.id);
        return a ? [{ a, when: x.earnedAt }] : [];
      });
    return list.every((x) => x.earnedAt !== null) ? result.sort((p, q) => (q.when ?? 0) - (p.when ?? 0)) : result;
  });
  const achievementsHeading = $derived(
    splitTitle(t('leveling.achievements-title', { count: earned?.length ?? 0, total: defs.achievements.length })),
  );

  // Expanded list, invite and remove: local state of the one open profile
  let showAll = $state(false);
  let invited = $state(false);
  let removed = $state(false);
  let previousId = '';
  $effect(() => {
    const id = person?.id ?? '';
    if (id !== previousId) {
      previousId = id;
      showAll = invited = removed = false;
    }
  });
  const isFriend = $derived(!!person?.friend && !removed);

  async function invite(id: string) {
    const result = await attempt(api.onlineInviteUser(id));
    if (result) invited = true;
  }
  async function remove(id: string) {
    const result = await attempt(api.onlineFriendRemove(id).then(() => true));
    if (result) removed = true;
  }

  const totalsRow = (s: PeriodTotals) => t('online-profile.row', { steps: s.steps, km: num(s.distanceKm, 2), duration: duration(s.activeS) });
  const sessions = (s: PeriodTotals) => (s.sessions === null ? '' : t('online-profile.sessions', { count: s.sessions }));
  const games = $derived(splitTitle(t('online-profile.games')));
</script>

<Page title={t('online-profile.title')} subtitle={person?.name ?? ''}>
  {#if !person}
    <p class="description note">{core.online.loading.includes('person') ? t('online.loading') : '–'}</p>
  {:else}
    {#if person.me}<p class="description note">{t('online-profile.my-about')}</p>{/if}

    {#if level !== null}
      <LevelCard {level} {xp} size={70} hint={rank?.about ?? ''} />
    {/if}

    {#if earned}
      <Card title={achievementsHeading.title} subtitle={achievementsHeading.subtitle}>
        {#if earned.length === 0}
          <p class="description">{t('online-profile.no-achievements')}</p>
        {:else}
          <ul class="achievements">
            {#each showAll ? earned : earned.slice(0, INITIAL) as e (e.a.id)}
              <AchievementRow achievement={e.a} earnedAt={e.when} />
            {/each}
          </ul>
          {#if !showAll && earned.length > INITIAL}
            <Button wide text={t('leveling.show-all', { count: earned.length })} onclick={() => (showAll = true)} />
          {/if}
        {/if}
      </Card>
    {/if}

    <Card>
      <ul class="facts">
        {#if person.description}<li class="friend-about wrap-anywhere">{person.description}</li>{/if}
        {#if person.since}<li>{t('online-profile.since', { date: utcDate(person.since) })}</li>{/if}
        {#if level === null && !person.me}<li>{t('online.level-hidden')}</li>{/if}
        {#if person.treadmillModel}<li class="wrap-anywhere">{t('online-profile.treadmill', { model: person.treadmillModel })}</li>{/if}
        {#if !person.me}<li>{isFriend ? t('online-profile.friend') : t('online-profile.stranger')}</li>{/if}
      </ul>
      {#if !person.me}
        <div class="buttons">
          {#if isFriend}
            <Button variant="confirm" text={t('friends.remove')} disabled={busy('removeFriend')} onclick={() => remove(person.id)} />
          {:else}
            <Button
              texts={[t('online-people.invite'), t('online-people.sent')]}
              text={invited ? t('online-people.sent') : t('online-people.invite')}
              disabled={invited || busy('invite')}
              onclick={() => invite(person.id)}
            />
          {/if}
        </div>
      {/if}
    </Card>

    {#if person.today}
      <Card title={t('online-profile.today')} subtitle={sessions(person.today)} subtitleEnd>
        <p class="totals">{totalsRow(person.today)}</p>
      </Card>
    {/if}
    {#if person.week}
      <Card title={t('online-profile.7-days')} subtitle={sessions(person.week)} subtitleEnd>
        <p class="totals">{totalsRow(person.week)}</p>
      </Card>
    {/if}
    {#if person.total}
      <Card title={t('online-profile.total')} subtitle={sessions(person.total)} subtitleEnd>
        <p class="totals">{totalsRow(person.total)}</p>
      </Card>
    {/if}

    <Card title={games.title} subtitle={games.subtitle}>
      {#if person.gamesHidden}
        <p class="description">{t('online-profile.games-hidden')}</p>
      {:else if person.games?.length || person.otherGames}
        <div class="game-split"><GameList games={person.games ?? []} others={person.otherGames} /></div>
      {:else}
        <p class="description">{t('online-profile.no-games')}</p>
      {/if}
    </Card>

    <p class="description note">{person.me ? t('online-profile.mine-hidden') : t('online-profile.others-hidden')}</p>
  {/if}
</Page>

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  /* notes outside cards are slightly indented as on the other screens; inside cards no indent */
  .note { padding-inline: 2px; }
  .achievements { display: flex; flex-direction: column; }
  .friend-about { font-style: italic; color: var(--text); overflow-wrap: anywhere; }
  .facts { display: flex; flex-direction: column; gap: 2px; font-size: var(--fs-md); color: var(--text-2); line-height: var(--lh-body); }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .buttons > :global(button) { flex: 0 1 auto; }
  .totals { font-size: var(--fs-base); }
  .game-split :global(.game:first-child) { border-top: 0; }
</style>
