<script lang="ts">
  // Online account > My account (docs/texts.md 22.3, 22.9): session upload, who sees sessions,
  // live status, Send now, my profile; nickname, profile and games visibility; password; e-mail
  // address and its confirmation, remember sign-in, terms, data download, sign-out, account removal.
  // No accent: none of these actions is the main action of the tab.
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import SegmentedControl from '../../lib/ui/segmented-control.svelte';
  import TextField from '../../lib/ui/text-field.svelte';
  import * as api from '../../lib/api';
  import { showToast, core, attempt, succeeded } from '../../lib/state.svelte';
  import { liveStatusText, t } from '../../lib/texts';
  import type { AccountAction, GamesVisibility, LiveStatus, ProfileVisibility, SessionVisibility } from '../../lib/contract';
  import { passwordError, nicknameError, tryCommand, termsVersion } from './helpers';

  interface Props {
    /** The tab is on screen; once hidden, passwords are cleared from the fields (the screen stays mounted). */
    visible: boolean;
    onopen: (userId: string) => void;
  }
  let { visible, onopen }: Props = $props();

  const account = $derived(core.account);
  const rules = $derived(core.statics.account);
  const busy = (a: AccountAction) => account.busy.includes(a);

  // --- upload ---
  async function sendNow() {
    const count = await attempt(api.accountUploadNow());
    if (count !== undefined) showToast(count > 0 ? t('my-account.sent', { liczba: count }) : t('my-account.sent-nothing'));
  }

  // --- nickname (the field goes back to the account name when that changes) ---
  let nickname = $state('');
  let nameError = $state('');
  $effect(() => {
    nickname = account.name;
  });
  async function saveNickname() {
    const name = nickname.trim();
    nameError = nicknameError(name, rules);
    if (nameError) return;
    const r = await tryCommand(api.accountRename(name));
    nameError = r.fields.name ?? r.error;
    if (r.ok) showToast(t('my-account.profile.saved'));
  }

  // --- password ---
  let current = $state('');
  let next = $state('');
  let repeat = $state('');
  let passwordErrors = $state({ current: '', next: '', repeat: '', general: '' });
  async function changePassword() {
    if (!current || !next) return;
    passwordErrors = { current: '', next: passwordError(next, rules), repeat: next === repeat ? '' : t('my-account.password.mismatch'), general: '' };
    if (passwordErrors.next || passwordErrors.repeat) return;
    const r = await tryCommand(api.accountChangePassword(current, next));
    passwordErrors = { current: r.fields.oldPassword ?? '', next: r.fields.newPassword ?? '', repeat: '', general: r.error };
    if (r.ok) {
      current = next = repeat = '';
      showToast(t('my-account.password.changed'));
    }
  }

  // --- account ---
  async function downloadData() {
    const file = await attempt(api.accountExportMyData());
    if (file) showToast(t('my-account.account.downloaded', { plik: file }));
  }
  let removePassword = $state('');
  let removeError = $state('');
  async function removeAccount() {
    if (!removePassword) {
      removeError = t('my-account.account.remove-no-password');
      return;
    }
    const r = await tryCommand(api.accountDelete(removePassword));
    removeError = r.fields.password ?? r.error;
    if (r.ok) removePassword = '';
  }

  $effect(() => {
    if (visible) return;
    current = next = repeat = removePassword = '';
    passwordErrors = { current: '', next: '', repeat: '', general: '' };
    removeError = '';
  });
</script>

<div class="tab">
  <Card title={t('my-account.results.title')}>
    <Switch
      checked={account.upload}
      title={t('my-account.results.upload')}
      description={t('my-account.results.upload-about')}
      disabled={busy('profile')}
      onchange={(on) => succeeded(api.accountSetUpload(on))}
    />
    <div class="group">
      <p class="label">{t('my-account.results.who')}</p>
      <SegmentedControl
        label={t('my-account.results.who')}
        value={account.visibility}
        disabled={busy('profile')}
        onchange={(v: SessionVisibility) => succeeded(api.accountSetVisibility(v))}
        options={[
          { value: 'prywatna', label: t('my-account.visibility.me') },
          { value: 'znajomi', label: t('my-account.visibility.friends') },
          { value: 'publiczna', label: t('my-account.visibility.everyone') },
        ]}
      />
      <p class="description">{t('my-account.results.one-session')}</p>
    </div>
    <!-- status for friends: the same setting as in the friends panel footer (0.6.2) -->
    <div class="group">
      <p class="label">{t('panel.status')}</p>
      <SegmentedControl
        label={t('panel.status')}
        value={account.liveStatus}
        disabled={busy('live')}
        onchange={(v: LiveStatus) => succeeded(api.accountSetLiveStatus(v))}
        options={[
          { value: 'wszystko', label: liveStatusText('wszystko') },
          { value: 'chodze', label: liveStatusText('chodze') },
          { value: 'niewidoczny', label: liveStatusText('niewidoczny') },
        ]}
      />
      <p class="description">{liveStatusText(account.liveStatus, 'about')}</p>
    </div>
    <div class="buttons">
      <Button text={t('my-account.send-now')} disabled={busy('upload') || !account.upload} onclick={sendNow} />
      <Button text={t('friends.my-profile')} disabled={!account.userId || busy('person')} onclick={() => onopen(account.userId)} />
    </div>
    {#if account.pendingUploads > 0}<p class="description">{t('my-account.pending', { liczba: account.pendingUploads })}</p>{/if}
  </Card>

  <Card title={t('my-account.profile.label')}>
    <div class="group">
      <p class="label">{t('my-account.profile.nickname')}</p>
      <div class="field-row">
        <div class="field">
          <TextField
            ariaLabel={t('my-account.profile.nickname')}
            bind:value={nickname}
            maxlength={rules.nameMax}
            error={nameError}
            oninput={() => (nameError = '')}
            onenter={saveNickname}
          />
        </div>
        <Button
          text={t('my-account.profile.save')}
          disabled={busy('profile') || nickname.trim() === account.name}
          onclick={saveNickname}
        />
      </div>
      <p class="description">{t('account.nickname-rules')}</p>
    </div>
    <div class="group">
      <p class="label">{t('my-account.profile.list')}</p>
      <SegmentedControl
        label={t('my-account.profile.list-aria')}
        value={account.profileVisibility}
        disabled={busy('profile')}
        onchange={(v: ProfileVisibility) => succeeded(api.accountSetProfileVisibility(v))}
        options={[
          { value: 'ukryty', label: t('my-account.profile.hidden') },
          { value: 'znajomi', label: t('my-account.visibility.friends') },
          { value: 'publiczny', label: t('my-account.visibility.everyone') },
        ]}
      />
    </div>
    <div class="group">
      <p class="label">{t('my-account.games.who')}</p>
      <SegmentedControl
        label={t('my-account.games.who-aria')}
        value={account.gamesVisibility}
        disabled={busy('profile') || !account.gamesAllowed}
        onchange={(v: GamesVisibility) => succeeded(api.accountSetGamesVisibility(v))}
        options={[
          { value: 'ja', label: t('my-account.visibility.me') },
          { value: 'znajomi', label: t('my-account.visibility.friends') },
          { value: 'wszyscy', label: t('my-account.visibility.everyone') },
        ]}
      />
      <p class="description">{t('my-account.games.about')}</p>
    </div>
  </Card>

  <Card title={t('my-account.password.title')}>
    <TextField label={t('my-account.password.current')} type="password" autocomplete="current-password" bind:value={current} error={passwordErrors.current} showLabel={t('online.show-password')} />
    <TextField label={t('my-account.password.new')} type="password" autocomplete="new-password" bind:value={next} error={passwordErrors.next} description={t('account.password-rules', { liczba: rules.passwordMin })} showLabel={t('online.show-password')} />
    <TextField label={t('my-account.password.new-2')} type="password" autocomplete="new-password" bind:value={repeat} error={passwordErrors.repeat} showLabel={t('online.show-password')} onenter={changePassword} />
    {#if passwordErrors.general}<p class="error" role="alert">{passwordErrors.general}</p>{/if}
    <div class="buttons">
      <Button text={t('my-account.password.change')} disabled={busy('password') || !current || !next || !repeat} onclick={changePassword} />
    </div>
    <p class="description">{t('my-account.password.about')}</p>
  </Card>

  <Card title={t('my-account.account.title')}>
    <p class="address wrap-anywhere">{t('my-account.account.address', { email: account.email })}</p>
    {#if account.verified}
      <p class="description">{t('account.email.already')}</p>
    {:else}
      <p class="description">{t('account.email.unconfirmed')}</p>
      {#if account.verifyPolling}<p class="description">{t('account.email.sent')}</p>{/if}
      <div class="buttons">
        <Button
          texts={[t('account.email.send-link'), t('account.busy.sending')]}
          text={busy('verify') ? t('account.busy.sending') : t('account.email.send-link')}
          disabled={busy('verify')}
          onclick={() => attempt(api.accountSendVerification())}
        />
      </div>
    {/if}
    <Switch
      checked={account.remember}
      title={t('my-account.account.remember')}
      description={t('my-account.account.remember-off')}
      disabled={busy('profile')}
      onchange={(on) => succeeded(api.accountSetRemember(on))}
    />
    <div class="terms">
      {#if account.terms}<p class="description">{t('my-account.account.terms-version', { data: termsVersion(account.terms) })}</p>{/if}
      <Button variant="link" text={t('account.terms-read')} title={account.termsUrl || undefined} onclick={() => attempt(api.openLink('regulamin'))} />
    </div>
    <div class="buttons">
      <Button text={t('my-account.account.download')} disabled={busy('export')} onclick={downloadData} />
      <Button text={t('my-account.account.sign-out')} disabled={busy('logout')} onclick={() => attempt(api.accountLogout())} />
    </div>
    <div class="remove">
      <p class="description">{t('my-account.account.remove-about')}</p>
      <TextField
        label={t('my-account.account.remove-password')}
        type="password"
        autocomplete="current-password"
        bind:value={removePassword}
        error={removeError}
        showLabel={t('online.show-password')}
        oninput={() => (removeError = '')}
      />
      <div class="buttons">
        <Button variant="confirm" text={t('my-account.account.remove')} disabled={busy('delete')} onclick={removeAccount} />
      </div>
    </div>
  </Card>
</div>

<style>
  .tab { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .group { display: flex; flex-direction: column; gap: 6px; padding-block: 4px; }
  .label { font-size: var(--fs-md); font-weight: var(--fw-semibold); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .error { font-size: var(--fs-sm); color: var(--danger); }
  .address { font-size: var(--fs-base); }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .buttons > :global(button) { flex: 0 1 auto; }
  .field-row { display: flex; flex-wrap: wrap; align-items: flex-start; gap: var(--sp-2); }
  /* wide enough for the longest nickname (24 characters, side padding 12 px): when the button
     beside it would leave less, the button goes under the field */
  .field { flex: 1 1 calc(24ch + 26px); min-width: 0; }
  .field-row > :global(button) { flex: 0 0 auto; }
  .terms { display: flex; flex-direction: column; }
  .terms > :global(button) { align-self: flex-start; }
  .remove {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    margin-top: var(--sp-2);
    padding-top: var(--sp-3);
    border-top: 1px solid var(--line);
  }
</style>
