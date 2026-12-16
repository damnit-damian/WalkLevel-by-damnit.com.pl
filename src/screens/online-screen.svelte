<script lang="ts">
  // Screen: Online account (route 'online') - docs/design.md 8.11, 9.4; docs/texts.md 22.4-22.9.
  // Title "Online account", nickname as the subtitle. Tabs Friends / Ranking / People with an
  // account / My account: each mounted on first open and then only hidden (a fixed screen).
  // Data from the core (core.online, core.account); entering the screen or switching tabs does a
  // quiet refresh (online_load without force), and the open Friends tab shares refreshing with the
  // friends panel (friends.svelte.ts): data replaced in place, one request at a time. A load error
  // shows a message with "Try again" in place (a failed quiet refresh keeps the last list).
  import { untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import FriendsTab from './online/friends-tab.svelte';
  import RankingTab from './online/ranking-tab.svelte';
  import PeopleTab from './online/people-tab.svelte';
  import AccountTab from './online/account-tab.svelte';
  import * as api from '../lib/api';
  import { go, core, attempt, type ScreenProps } from '../lib/state.svelte';
  import { t, splitTitle } from '../lib/texts';
  import type { OnlineTab } from '../lib/contract';
  import { tryCommand } from './online/helpers';
  import { refreshFriends, needFriends, friendsSync } from '../lib/friends.svelte';
  import ErrorCard from '../lib/ui/error-card.svelte';
  import type { TextKey } from '../lib/texts';

  let { active }: ScreenProps = $props();

  const TABS: OnlineTab[] = ['friends', 'ranking', 'people', 'me'];
  const isTab = (v: unknown): v is OnlineTab => TABS.includes(v as OnlineTab);
  // browser preview and screenshots: ?tab=ranking (in the app the address has no parameters)
  const fromUrl = new URLSearchParams(location.search).get('tab');

  let tab = $state<OnlineTab>(isTab(fromUrl) ? fromUrl : 'friends');
  // the chosen tab renders at once (no empty frame before the effect), then stays mounted and is
  // only hidden on later changes
  const visited = new SvelteSet<OnlineTab>();
  $effect(() => {
    visited.add(tab);
  });

  const account = $derived(core.account);
  const heading = $derived(
    account.loggedIn ? splitTitle(t('online.title', { pseudonim: account.name })) : { title: t('online.title-generic'), subtitle: '' },
  );

  // --- loading: on entry, on a tab change and when the person changes ---
  let errors = $state<Partial<Record<OnlineTab, string>>>({});
  // a load in progress (tab): the 10 s refresh does not duplicate requests
  let inFlight: OnlineTab | null = null;
  async function load(tabToLoad: OnlineTab, force: boolean) {
    if (tabToLoad === 'me') return; // My account is the account slice, nothing to fetch
    if (inFlight === tabToLoad) return;
    inFlight = tabToLoad;
    try {
      const r = await tryCommand(api.onlineLoad(tabToLoad, force));
      errors[tabToLoad] = r.ok ? '' : r.error || Object.values(r.fields)[0] || '';
    } finally {
      if (inFlight === tabToLoad) inFlight = null;
    }
  }
  $effect(() => {
    if (!active || !account.loggedIn) return;
    const current = tab;
    void core.online.personId;
    untrack(() => load(current, false));
  });
  // "walking now" on the open Friends tab: the same refreshing as the friends panel
  // (src/lib/friends.svelte.ts - 10 s with the window visible, 60 s when minimized)
  $effect(() => {
    if (!active || !account.loggedIn || tab !== 'friends') return;
    return needFriends();
  });

  // The error card only when there is nothing to show (a refresh error with existing data keeps
  // the last list). Friends: the error of the shared refresh (friends.svelte.ts).
  const ERROR_TITLE: Partial<Record<OnlineTab, TextKey>> = {
    friends: 'online.error.friends',
    ranking: 'online.error.ranking',
    people: 'online.error.people',
  };
  const tabError = $derived.by(() => {
    const o = core.online;
    if (tab === 'friends') return o.friends === null ? friendsSync.error || errors.friends || '' : '';
    if (tab === 'ranking') return o.ranking === null ? errors.ranking || '' : '';
    if (tab === 'people') return o.people === null ? errors.people || '' : '';
    return '';
  });

  function openProfile(userId: string) {
    if (!userId || account.busy.includes('person')) return;
    attempt(api.onlinePersonOpen(userId));
  }
</script>

<Page title={heading.title} subtitle={heading.subtitle}>
  {#if !account.loggedIn}
    <Card>
      <p class="description">{t('account.error.signed-out')}</p>
      <div class="buttons">
        <Button variant="primary" text={t('account.card.sign-in')} onclick={() => go('account', { accountMode: 'login' })} />
        <Button text={t('account.card.sign-up')} onclick={() => go('account', { accountMode: 'register' })} />
      </div>
    </Card>
  {:else}
    <SegmentedControl
      label={t('online.title-generic')}
      bind:value={tab}
      options={[
        { value: 'friends', label: t('online.tab.friends') },
        { value: 'ranking', label: t('online.tab.ranking') },
        { value: 'people', label: t('online.tab.people') },
        { value: 'me', label: t('online.tab.account') },
      ]}
    />

    {#if account.termsOutdated}
      <Card title={t('account.terms.change-title')}>
        <p class="description">{t('account.terms.change-about')}</p>
        <div class="buttons">
          <Button text={t('account.terms.read')} title={account.termsUrl || undefined} onclick={() => attempt(api.openLink('regulamin'))} />
          <Button
            variant="primary"
            text={t('account.terms.accept')}
            disabled={account.busy.includes('terms')}
            onclick={() => attempt(api.accountAcceptTerms())}
          />
        </div>
      </Card>
    {/if}

    {#if tabError}
      <ErrorCard
        title={t(ERROR_TITLE[tab] ?? 'online.error.friends')}
        description={tabError}
        busy={core.online.loading.length > 0}
        retryIn={tab === 'friends' && friendsSync.nextAt ? (friendsSync.nextAt - friendsSync.now) / 1000 : null}
        onretry={() => (tab === 'friends' ? refreshFriends(true) : load(tab, true))}
      />
    {/if}

    {#each TABS as name (name)}
      {#if visited.has(name) || name === tab}
        <div class="panel" hidden={name !== tab}>
          {#if name === 'friends'}
            <FriendsTab primary={!account.termsOutdated} onopen={openProfile} />
          {:else if name === 'ranking'}
            <RankingTab onopen={openProfile} />
          {:else if name === 'people'}
            <PeopleTab onopen={openProfile} />
          {:else}
            <AccountTab visible={active && tab === 'me'} onopen={openProfile} />
          {/if}
        </div>
      {/if}
    {/each}
  {/if}
</Page>

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .buttons > :global(button) { flex: 0 1 auto; }
  .panel { display: flex; flex-direction: column; min-width: 0; animation: wl-expand var(--t-in) var(--ease-enter); }
  .panel[hidden] { display: none; }
</style>
