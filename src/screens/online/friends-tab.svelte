<script lang="ts">
  // Online account > Friends (docs/texts.md 22.6): my level card (click: my profile as others see
  // it), the week's results split by game, invitations to me, the friends list ("walking now"),
  // invite by nickname and sent invitations, code for a new account.
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import TextField from '../../lib/ui/text-field.svelte';
  import LevelCard from './level-card.svelte';
  import UserRow from './user-row.svelte';
  import GameList from './game-list.svelte';
  import * as api from '../../lib/api';
  import { showToast, core, attempt } from '../../lib/state.svelte';
  import { duration, t, splitTitle } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { nicknameError, utcDate, tryCommand } from './helpers';

  interface Props {
    /** "Invite" is the main action of the view (there is no new terms card). */
    primary: boolean;
    onopen: (userId: string) => void;
  }
  let { primary, onopen }: Props = $props();

  const online = $derived(core.online);
  const account = $derived(core.account);
  const busy = (a: (typeof account.busy)[number]) => account.busy.includes(a);
  const loading = (what: (typeof online.loading)[number]) => online.loading.includes(what);

  const results = $derived(splitTitle(t('friends.my-results')));
  let showGames = $state(false);

  // --- invite by nickname ---
  let nickname = $state('');
  let inviteError = $state('');
  async function invite() {
    const name = nickname.trim();
    if (!name) return;
    const error = nicknameError(name, core.statics.account);
    if (error) {
      inviteError = error;
      return;
    }
    const r = await tryCommand(api.onlineInviteName(name));
    inviteError = r.error || Object.values(r.fields)[0] || '';
    if (r.ok) nickname = '';
  }

  // --- code for a new account ---
  const [beforeCode, afterCode] = t('friends.code.code', { code: '\u0000' }).split('\u0000');
  async function copyCode(code: string) {
    try {
      await navigator.clipboard.writeText(code);
      showToast(t('friends.code.copied'));
    } catch (e) {
      console.error('Clipboard unavailable', e);
    }
  }
</script>

<div class="tab">
  {#if core.levels}
    <LevelCard
      level={core.levels.level}
      xp={core.levels.xp}
      hint={t('friends.my-profile')}
      label={t('friends.my-profile')}
      onclick={() => onopen(account.userId)}
    />
  {/if}

  <Card title={results.title} subtitle={results.subtitle}>
    {#if online.stats}
      <p class="results-row">
        {t('friends.my-results-row', { steps: online.stats.steps, km: num(online.stats.distanceKm, 2), duration: duration(online.stats.activeS) })}
      </p>
      {#if online.stats.games?.length}
        <div class="buttons">
          <Button
            texts={[t('friends.breakdown-show'), t('friends.breakdown-hide')]}
            text={showGames ? t('friends.breakdown-hide') : t('friends.breakdown-show')}
            onclick={() => (showGames = !showGames)}
          />
        </div>
        {#if showGames}<div class="expanded"><GameList games={online.stats.games} /></div>{/if}
      {/if}
    {:else}
      <p class="muted">{loading('stats') ? t('online.loading') : '–'}</p>
    {/if}
  </Card>

  {#if online.invitations?.incoming.length}
    <Card title={t('friends.received-invitations')}>
      <ul class="list">
        {#each online.invitations.incoming as inv (inv.id)}
          <li class="invitation">
            <span class="who">
              <span class="name one-line" title={inv.person.name}>{inv.person.name}</span>
              {#if inv.createdAt}<span class="when">{utcDate(inv.createdAt)}</span>{/if}
            </span>
            <span class="answer">
              <Button text={t('friends.decline')} disabled={busy('answer')} onclick={() => attempt(api.onlineInvitationAnswer(inv.id, false))} />
              <Button text={t('friends.accept')} disabled={busy('answer')} onclick={() => attempt(api.onlineInvitationAnswer(inv.id, true))} />
            </span>
          </li>
        {/each}
      </ul>
    </Card>
  {/if}

  <Card title={t('friends.list')} subtitle={online.friends?.length ? String(online.friends.length) : ''} subtitleEnd>
    {#if online.friends === null}
      <p class="muted">{loading('friends') ? t('online.loading') : '–'}</p>
    {:else if online.friends.length === 0}
      <p class="muted">{t('friends.empty')}</p>
    {:else}
      <ul class="list people">
        {#each online.friends as f (f.id)}
          <UserRow name={f.name} level={f.level} onopen={() => onopen(f.id)}>
            {#snippet details()}
              {#if f.live}
                <span class="walking">{t('friends.walking-now', { kmh: num(f.live.kmh, 1), steps: f.live.steps })}</span>
              {:else}
                <span class="line">{t('friends.week', { steps: f.week.steps, duration: duration(f.week.activeS) })}</span>
              {/if}
            {/snippet}
          </UserRow>
        {/each}
      </ul>
    {/if}
  </Card>

  <Card title={t('friends.add')}>
    <p class="description">{t('friends.add-about')}</p>
    <div class="field-row">
      <div class="field">
        <TextField
          bind:value={nickname}
          ariaLabel={t('friends.add-field')}
          placeholder={t('friends.add-field')}
          maxlength={core.statics.account.nameMax}
          error={inviteError}
          oninput={() => (inviteError = '')}
          onenter={invite}
        />
      </div>
      <Button
        variant={primary ? 'primary' : 'plain'}
        text={t('friends.invite')}
        disabled={busy('invite')}
        onclick={invite}
      />
    </div>
    {#if online.invitations?.sent.length}
      <p class="subheading">{t('friends.sent')}</p>
      <ul class="list">
        {#each online.invitations.sent as inv (inv.id)}
          <li class="invitation">
            <span class="who">
              <span class="name one-line" title={inv.person.name}>{inv.person.name}</span>
              {#if inv.createdAt}<span class="when">{utcDate(inv.createdAt)}</span>{/if}
            </span>
            <span class="answer">
              <Button text={t('friends.withdraw')} disabled={busy('answer')} onclick={() => attempt(api.onlineInvitationWithdraw(inv.id))} />
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </Card>

  <Card title={t('friends.code.title')}>
    <p class="description">{t('friends.code.about')}</p>
    {#if online.regCode}
      <p class="code-row">{beforeCode}<span class="code num">{online.regCode.code}</span>{afterCode}</p>
      <p class="description">{t('friends.code.rules')}</p>
      <div class="buttons">
        <Button text={t('friends.code.copy')} onclick={() => online.regCode && copyCode(online.regCode.code)} />
        <Button text={t('friends.code.another')} disabled={busy('regCode')} onclick={() => attempt(api.onlineRegistrationCode())} />
      </div>
    {:else}
      <div class="buttons">
        <Button text={t('friends.code.show')} disabled={busy('regCode')} onclick={() => attempt(api.onlineRegistrationCode())} />
      </div>
    {/if}
  </Card>
</div>

<style>
  .tab { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .results-row { font-size: var(--fs-base); }
  .description,
  .line,
  .when { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .walking { font-size: var(--fs-sm); font-weight: var(--fw-semibold); line-height: var(--lh-body); }
  .subheading { margin-top: var(--sp-2); font-size: var(--fs-md); font-weight: var(--fw-semibold); }

  .buttons { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .buttons > :global(*) { flex: 0 1 auto; }
  .expanded { animation: wl-expand var(--t-in) var(--ease-enter); }

  .list { display: flex; flex-direction: column; }
  .people { margin-inline: -6px; }
  .invitation {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    padding-block: 8px;
    border-top: 1px solid var(--line);
  }
  .invitation:first-child { border-top: 0; padding-top: 0; }
  .who { display: flex; flex-direction: column; flex: 1 1 140px; min-width: 0; }
  .name { font-size: var(--fs-base); font-weight: var(--fw-semibold); }
  .answer { display: flex; flex-wrap: wrap; gap: var(--sp-2); margin-inline-start: auto; }

  .field-row { display: flex; flex-wrap: wrap; align-items: flex-start; gap: var(--sp-2); }
  .field { flex: 1 1 200px; min-width: 0; }
  .field-row > :global(button) { flex: 0 0 auto; min-width: 120px; }

  .code-row { font-size: var(--fs-base); overflow-wrap: anywhere; }
  .code {
    font-size: var(--fs-lg);
    letter-spacing: 0.04em;
    user-select: all;
  }
</style>
