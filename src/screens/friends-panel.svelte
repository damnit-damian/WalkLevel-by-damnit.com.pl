<script lang="ts">
  // Friends panel at the side of the window (0.6.2, docs/design.md 8.16): mounted once next to the
  // screen column. Full 288 px or a narrow 64 px strip (badges only); collapsing narrows the window
  // (window.rs). 60 px header: "Friends" + who is walking; icons: plus (search/invite) and collapse
  // (collapse always on the main column side; in the strip the count of people walking now sits
  // under it). Invitations to me, "Walking now", "Others" (by steps this week), footer with the
  // status. No accent (design.md 3). Data: core.online.friends from a single refresh source
  // (friends.svelte.ts).
  import { SvelteSet } from 'svelte/reactivity';
  import Icon from '../lib/ui/icon.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import Button from '../lib/ui/button.svelte';
  import RarityBadge from '../lib/ui/rarity-badge.svelte';
  import InitialAvatar from '../lib/ui/initial-avatar.svelte';
  import FriendRow from './friends-panel/friend-row.svelte';
  import PanelFooter from './friends-panel/panel-footer.svelte';
  import * as api from '../lib/api';
  import { go, core, attempt } from '../lib/state.svelte';
  import { t } from '../lib/texts';
  import { refreshFriends, needFriends, liveXp, friendsSync } from '../lib/friends.svelte';
  import ErrorCard from '../lib/ui/error-card.svelte';
  import { panel as panelLayout, setPanel } from '../lib/friends-panel.svelte';
  import { nicknameError, rankForLevel, tryCommand } from './online/helpers';
  import type { Friend } from '../lib/contract';

  let { narrow }: { narrow: boolean } = $props();

  const account = $derived(core.account);
  const online = $derived(core.online);

  // the list is needed while the panel is in the window and the person has an account
  // (refreshed every 10 s / 60 s)
  $effect(() => {
    if (!account.loggedIn) return;
    return needFriends();
  });

  // --- removal with "Undo": the row disappears at once, the server gets the removal only after
  //     the message is gone (Undo = nothing was sent)
  const hidden = new SvelteSet<string>();
  const everyone = $derived((online.friends ?? []).filter((f) => !hidden.has(f.id)));

  let searching = $state(false);
  let query = $state('');
  let inviteError = $state('');
  const matches = (f: Friend) => !query.trim() || f.name.toLowerCase().includes(query.trim().toLowerCase());
  const walking = $derived(everyone.filter((f) => f.live && matches(f)));
  const others = $derived(everyone.filter((f) => !f.live && matches(f)).sort((a, b) => b.week.steps - a.week.steps));
  const walkingCount = $derived(everyone.filter((f) => f.live).length);
  const subtitle = $derived(
    !account.loggedIn
      ? t('panel.no-account')
      : online.friends === null
        ? ''
        : walkingCount
        ? t('panel.walking-count', { liczba: walkingCount, razem: everyone.length })
        : t('panel.on-list', { liczba: everyone.length }),
  );
  const invitations = $derived(query.trim() ? [] : (online.invitations?.incoming ?? []));
  const toInvite = $derived.by(() => {
    const n = query.trim();
    if (n.length < 3) return '';
    return everyone.some((f) => f.name.toLowerCase() === n.toLowerCase()) ? '' : n;
  });

  function toggleSearch() {
    searching = !searching;
    if (!searching) query = '';
    inviteError = '';
    if (searching) queueMicrotask(() => searchBox?.querySelector('input')?.focus());
  }
  let searchBox = $state<HTMLElement>();

  async function invite() {
    const name = toInvite;
    if (!name) return;
    const error = nicknameError(name, core.statics.account);
    if (error) {
      inviteError = error;
      return;
    }
    const r = await tryCommand(api.onlineInviteName(name));
    inviteError = r.error || Object.values(r.fields)[0] || '';
    if (r.ok) {
      query = '';
      searching = false;
    }
  }

  // --- message in the panel (like Toast: --ink), 4 s; "Undo" on removal
  let toast = $state<{ text: string; undo?: () => void } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let afterToast: (() => void) | undefined;
  function panelToast(text: string, undo?: () => void, then?: () => void) {
    clearTimeout(toastTimer);
    afterToast?.();
    afterToast = then;
    toast = { text, undo };
    toastTimer = setTimeout(() => {
      toast = null;
      const p = afterToast;
      afterToast = undefined;
      p?.();
    }, 4000);
  }
  function undo() {
    clearTimeout(toastTimer);
    toast?.undo?.();
    toast = null;
    afterToast = undefined;
  }

  function remove(f: Friend) {
    hidden.add(f.id);
    panelToast(
      t('panel.removed', { pseudonim: f.name }),
      () => hidden.delete(f.id),
      () => {
        void attempt(api.onlineFriendRemove(f.id)).finally(() => hidden.delete(f.id));
      },
    );
  }

  // --- a friend levels up: new number on the badge + a message in the panel
  const levels = new Map<string, number>();
  $effect(() => {
    const defs = core.statics.definitions;
    for (const f of everyone) {
      const { xp } = liveXp(f, defs.xpPerKm);
      if (xp === null) continue;
      let n = 1;
      while (n < defs.levelsXp.length && defs.levelsXp[n] <= xp) n++;
      // highest level seen: live XP drops back after a session ends, until the server counts it
      const was = levels.get(f.id);
      levels.set(f.id, Math.max(was ?? n, n));
      if (was !== undefined && n > was) {
        panelToast(t('panel.person', { pseudonim: f.name, poziom: n, ranga: rankForLevel(defs, n)?.name ?? '' }));
      }
    }
  });

  // --- profile and the right-click menu
  function open(f: Friend) {
    menu = null;
    if (account.busy.includes('person')) return;
    void attempt(api.onlinePersonOpen(f.id));
  }
  let menu = $state<{ f: Friend; x: number; y: number } | null>(null);
  let statusOpen = $state(false);
  let panel = $state<HTMLElement>();
  function openMenu(f: Friend, x: number, y: number) {
    statusOpen = false;
    const r = panel?.getBoundingClientRect();
    if (!r) return;
    menu = { f, x: Math.max(8, Math.min(x - r.left, r.width - 208)), y: Math.max(8, Math.min(y - r.top, r.height - 120)) };
  }
  $effect(() => {
    if (!menu && !statusOpen) return;
    const outside = (e: PointerEvent) => {
      const target = e.target as Element;
      if (!target.closest('.friend-menu, .panel-footer')) {
        menu = null;
        statusOpen = false;
      }
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        menu = null;
        statusOpen = false;
      }
    };
    window.addEventListener('pointerdown', outside, true);
    window.addEventListener('keydown', key);
    return () => {
      window.removeEventListener('pointerdown', outside, true);
      window.removeEventListener('keydown', key);
    };
  });

  // collapse / expand with a transition that does not jitter (lib/friends-panel.svelte.ts)
  const collapse = () => setPanel('friendsPanelCollapsed', !narrow);
  const collapseTitle = $derived(narrow ? t('panel.expand') : t('panel.collapse'));
  const onRight = $derived(panelLayout.side === 'right');
</script>

{#snippet collapseButton()}
  <button type="button" class="ib collapse" aria-label={collapseTitle} title={collapseTitle} onclick={collapse}>
    <Icon name={narrow ? 'collapse-panel' : 'expand-panel'} />
  </button>
{/snippet}

<aside class="panel" class:narrow class:right={onRight} bind:this={panel} aria-label={t('panel.title')}>
  <header class="header">
    {#if narrow}
      {@render collapseButton()}
      {#if account.loggedIn && walkingCount}
        {@const walkingLabel = t('panel.bar-count', { liczba: walkingCount })}
        <span class="walking-count" role="img" aria-label={walkingLabel} title={walkingLabel}>
          <span class="status-dot"></span><span class="num">{walkingCount}</span>
        </span>
      {/if}
    {:else}
      <!-- the collapse button sits at the edge next to the main column, where the strip has it -->
      {#if onRight}{@render collapseButton()}{/if}
      <div class="heading">
        <h2>{t('panel.title')}</h2>
        <p class="one-line" title={subtitle}>{subtitle}</p>
      </div>
      <div class="icons">
        {#if account.loggedIn}
          <button type="button" class="ib" aria-expanded={searching} aria-label={t('panel.search')} title={t('panel.search')} onclick={toggleSearch}>
            <Icon name="add" />
          </button>
        {/if}
        {#if !onRight}{@render collapseButton()}{/if}
      </div>
    {/if}
  </header>

  {#if !account.loggedIn}
    {#if !narrow}
      <div class="no-account">
        <p>{t('panel.no-account-about')}</p>
        <p>{t('panel.no-account-about-2')}</p>
        <Button wide text={t('panel.account')} onclick={() => go('account', { accountMode: 'login' })} />
      </div>
    {/if}
  {:else}
    {#if searching && !narrow}
      <div class="search" bind:this={searchBox}>
        <TextField
          bind:value={query}
          type="search"
          ariaLabel={t('panel.field-aria')}
          placeholder={t('panel.field')}
          maxlength={core.statics.account.nameMax}
          autocomplete="off"
          error={inviteError}
          oninput={() => (inviteError = '')}
          onenter={invite}
        />
        {#if toInvite}
          <Button wide text={t('panel.invite', { pseudonim: toInvite })} disabled={account.busy.includes('invite')} onclick={invite} />
        {:else}
          <p class="hint">{t('panel.field-about')}</p>
        {/if}
      </div>
    {/if}

    <div class="list">
      {#if invitations.length}
        {#if !narrow}<p class="group">{t('friends.received-invitations')}</p>{/if}
        {#each invitations as inv (inv.id)}
          {#if narrow}
            <button type="button" class="invitation-narrow" title={`${inv.person.name} · ${t('panel.invites')}`} onclick={collapse}>
              <RarityBadge rarity="pospolite" number="?" size={34} />
            </button>
          {:else}
            <div class="invitation">
              <InitialAvatar name={inv.person.name} />
              <span class="body">
                <span class="nick one-line wrap-anywhere" title={inv.person.name}>{inv.person.name}</span>
                <span class="line">{t('panel.invites')}</span>
              </span>
              <span class="answer">
                <button type="button" class="ib small" aria-label={t('friends.decline')} title={t('friends.decline')} disabled={account.busy.includes('answer')} onclick={() => attempt(api.onlineInvitationAnswer(inv.id, false))}>
                  <Icon name="close" size={14} />
                </button>
                <button type="button" class="ib small" aria-label={t('friends.accept')} title={t('friends.accept')} disabled={account.busy.includes('answer')} onclick={() => attempt(api.onlineInvitationAnswer(inv.id, true))}>
                  <Icon name="check" size={14} />
                </button>
              </span>
            </div>
          {/if}
        {/each}
        {#if narrow}<span class="divider"></span>{/if}
      {/if}

      {#if walking.length}
        {#if !narrow}<p class="group">{t('panel.walking-now', { liczba: walking.length })}</p>{/if}
        {#each walking as f (f.id)}
          <FriendRow {f} {narrow} expanded={menu?.f.id === f.id} onopen={open} onmenu={openMenu} />
        {/each}
        {#if narrow && others.length}<span class="divider"></span>{/if}
      {/if}
      {#if others.length}
        {#if !narrow}<p class="group">{t('panel.others', { liczba: others.length })}</p>{/if}
        {#each others as f (f.id)}
          <FriendRow {f} {narrow} expanded={menu?.f.id === f.id} onopen={open} onmenu={openMenu} />
        {/each}
      {/if}
      {#if !narrow && online.friends === null && friendsSync.error}
        <div class="panel-error">
          <ErrorCard
            compact
            title={t('online.error.friends')}
            description={friendsSync.error}
            retryIn={friendsSync.nextAt ? (friendsSync.nextAt - friendsSync.now) / 1000 : null}
            onretry={() => refreshFriends(true)}
          />
        </div>
      {/if}
      {#if !narrow && online.friends !== null && !walking.length && !others.length}
        <p class="hint empty">{query.trim() ? t('panel.nobody', { fraza: query.trim() }) : t('panel.empty')}</p>
      {/if}
    </div>

    <PanelFooter
      {narrow}
      open={statusOpen}
      ontoggle={() => {
        menu = null;
        statusOpen = !statusOpen;
      }}
      onclose={() => (statusOpen = false)}
    />
  {/if}

  {#if menu}
    <div class="friend-menu" role="menu" style:left="{menu.x}px" style:top="{menu.y}px">
      <button type="button" role="menuitem" class="item" onclick={() => menu && open(menu.f)}>{t('panel.menu.profile')}</button>
      <button
        type="button"
        role="menuitem"
        class="item"
        onclick={() => {
          const f = menu?.f;
          menu = null;
          if (f) remove(f);
        }}
      >{t('panel.menu.remove')}</button>
    </div>
  {/if}

  {#if toast && !narrow}
    <div class="toast" role="status">
      <span class="wrap-anywhere">{toast.text}</span>
      {#if toast.undo}<button type="button" onclick={undo}>{t('panel.undo')}</button>{/if}
    </div>
  {/if}
</aside>

<style>
  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100%;
    overflow: hidden;
    border-inline-start: 1px solid var(--line);
    background: var(--surface);
    color: var(--text);
  }
  :global([data-panel-side='left']) .panel { border-inline-start: 0; border-inline-end: 1px solid var(--line); }

  .header {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 4px;
    min-height: var(--pagebar-h);
    padding: 8px 12px 4px 14px;
  }
  /* left: title ...... [+] [collapse], right: [collapse] title ...... [+]; the collapse button is
     12 px from the column side, centred in the 64 px strip the same way, so it does not move when
     the panel collapses */
  .right .header { grid-template-columns: auto minmax(0, 1fr) auto; gap: 6px; padding-inline: 12px 6px; }
  .narrow .header {
    grid-template-columns: 1fr;
    grid-template-rows: calc(var(--pagebar-h) - 12px) auto;
    justify-items: center;
    padding: 8px 0 4px;
  }
  .walking-count {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-bottom: 2px;
    font-size: var(--fs-sm);
    font-weight: var(--fw-bold);
    line-height: var(--lh-tight);
    color: var(--text);
  }
  .walking-count .status-dot { width: 8px; height: 8px; border-radius: var(--r-round); background: var(--zone-walk); }
  .heading { min-width: 0; }
  h2 { font-size: var(--fs-base); font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .heading p { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .icons { display: flex; }
  .ib {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: var(--r-md);
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .ib:hover,
  .ib[aria-expanded='true'] { background: var(--surface-2); }
  .ib:active { transform: scale(0.96); }
  .ib:disabled { color: var(--text-2); }
  .ib.small { width: 36px; height: 36px; border: 1px solid var(--control); }
  /* the arrow points the way the window's outer edge moves: towards the main column when
     collapsing, away from it in the strip; drawn for a panel on the left, mirrored on the right */
  .right .collapse :global(.icon-glyph) { transform: scaleX(-1); }

  .search { display: grid; gap: 6px; padding: 4px 10px 8px; min-width: 0; }
  .hint { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); padding-inline: 2px; }
  .empty { padding: 12px 6px; }
  .panel-error { padding: 8px 6px 0 0; }

  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: 0 2px 8px 8px;
  }
  .narrow .list { padding: 4px 0; scrollbar-width: none; }
  .group {
    padding: 12px 6px 4px;
    font-size: var(--fs-sm);
    font-weight: var(--fw-semibold);
    color: var(--text-2);
    line-height: var(--lh-tight);
  }
  .divider { display: block; height: 1px; margin: 6px 14px; background: var(--line); }

  .invitation {
    display: grid;
    grid-template-columns: 34px minmax(0, 1fr) auto;
    gap: 10px;
    align-items: center;
    margin: 0 4px 2px 0;
    padding: 6px 6px 6px 8px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
  }
  .invitation-narrow { display: grid; place-items: center; width: 100%; min-height: 50px; }
  .body { display: grid; gap: 2px; min-width: 0; }
  .nick { font-size: 0.9375rem; font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .line { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  .answer { display: flex; gap: 4px; }

  .no-account {
    display: grid;
    gap: 10px;
    align-content: start;
    padding: 8px 16px;
    color: var(--text-2);
    font-size: var(--fs-md);
    line-height: var(--lh-body);
  }

  .friend-menu {
    position: absolute;
    z-index: 30;
    display: grid;
    gap: 2px;
    width: min(200px, calc(100% - 16px));
    padding: 6px;
    border: 1px solid var(--control);
    border-radius: var(--r-lg);
    background: var(--surface-2);
    box-shadow: var(--shadow-pop);
    animation: wl-expand var(--t-in) var(--ease-enter);
  }
  .item {
    min-height: 42px;
    padding: 8px 10px;
    border-radius: 8px;
    font-size: var(--fs-md);
    text-align: start;
    color: var(--text);
  }
  .item:hover { background: color-mix(in srgb, var(--text) 10%, transparent); }

  .toast {
    position: absolute;
    inset-inline: 10px;
    bottom: 74px;
    z-index: 25;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
    align-items: center;
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--ink);
    color: var(--on-ink);
    box-shadow: var(--shadow-pop);
    font-size: var(--fs-md);
    font-weight: var(--fw-semibold);
    line-height: var(--lh-tight);
    overflow-wrap: anywhere;
    animation: wl-rise var(--t-in) var(--ease-enter);
  }
  .toast button { color: inherit; font-weight: var(--fw-bold); text-decoration: underline; }
</style>
