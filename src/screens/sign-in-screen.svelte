<script lang="ts">
  // Screen: Online account - sign-in, sign-up with an invitation code, password reminder and
  // "confirm your e-mail" after sign-up (route 'account', mode from params.accountMode) -
  // docs/texts.md 22.1-22.4, contract 6.8. Fields are checked right on submit (the same rules as
  // in the core); core errors go next to the fields or under the form. One main action on the screen.
  //
  // Account for a new person (new_person): when the selected person already has an account or the
  // screen was opened with params.personId === NEW_PERSON_ID (Settings > Account and people > Add a
  // person with an online account).
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import * as api from '../lib/api';
  import { go, core, attempt, NEW_PERSON_ID, type ScreenProps } from '../lib/state.svelte';
  import { t } from '../lib/texts';
  import type { AccountFormMode } from '../lib/contract';
  import { emailError, passwordError, nicknameError, tryCommand, termsVersion } from './online/helpers';

  const MODES: AccountFormMode[] = ['login', 'register', 'reset', 'registered'];

  let { params, active }: ScreenProps = $props();

  // browser preview and screenshots: ?form=register (in the app the mode comes in the params)
  const fromUrl = new URLSearchParams(location.search).get('form') as AccountFormMode | null;
  const mode = $derived<AccountFormMode>(params.accountMode ?? (fromUrl && MODES.includes(fromUrl) ? fromUrl : 'login'));

  const TITLES: Record<AccountFormMode, string> = {
    login: t('account.sign-in.title'),
    register: t('account.sign-up.title'),
    reset: t('account.reset.title'),
    registered: t('account.confirm.title'),
  };

  const account = $derived(core.account);
  const rules = $derived(core.statics.account);
  const newPerson = $derived(params.personId === NEW_PERSON_ID || account.loggedIn);
  const personName = $derived(core.people.people.find((o) => o.id === core.people.activePersonId)?.name ?? '');
  const busy = $derived(account.busy.includes('login') || account.busy.includes('register') || account.busy.includes('reset'));

  // --- form fields ---
  let code = $state('');
  let email = $state('');
  let nickname = $state('');
  let password = $state('');
  let password2 = $state('');
  let remember = $state(true);
  let terms = $state(false);
  let errors = $state<Record<string, string>>({});
  let generalError = $state('');

  // the selected person's address as a suggestion (sign-in and password reminder)
  $effect(() => {
    const address = newPerson ? '' : account.email;
    if (address) untrack(() => email || (email = address));
  });
  // passwords do not stay in the fields after leaving the screen; a mode change clears the errors
  $effect(() => {
    if (!active) password = password2 = '';
  });
  $effect(() => {
    void mode;
    errors = {};
    generalError = '';
  });

  const clear = (field: string) => () => {
    if (errors[field]) errors = { ...errors, [field]: '' };
    generalError = '';
  };

  async function afterSignIn() {
    password = password2 = '';
    if (remember !== core.account.remember) await attempt(api.accountSetRemember(remember));
  }

  async function signIn() {
    errors = { email: emailError(email, rules), password: password ? '' : t('account.error.sign-in') };
    if (errors.email || errors.password) return;
    const r = await tryCommand(api.accountLogin(email.trim(), password, newPerson));
    errors = r.fields;
    generalError = r.error;
    if (r.ok) await afterSignIn(); // the core moves to the Online account screen itself
  }

  async function signUp() {
    errors = {
      code: code.trim().length >= rules.codeMin ? '' : t('account.error.code'),
      email: emailError(email, rules),
      name: nicknameError(nickname, rules),
      password: passwordError(password, rules),
      password2: password === password2 ? '' : t('account.error.passwords-differ'),
      terms: terms ? '' : t('account.error.terms'),
    };
    if (Object.values(errors).some(Boolean)) return;
    const r = await tryCommand(api.accountRegister(code.trim(), email.trim(), password, nickname, newPerson));
    errors = r.fields;
    generalError = r.error;
    if (r.ok) {
      await afterSignIn();
      go('account', { accountMode: 'registered' });
    }
  }

  async function remind() {
    errors = { email: emailError(email, rules) };
    if (errors.email) return;
    const r = await tryCommand(api.accountRemindPassword(email.trim()));
    errors = r.fields;
    generalError = r.error;
  }

  const submit = () => (mode === 'login' ? signIn() : mode === 'register' ? signUp() : remind());
  const labels = $derived(
    mode === 'login'
      ? [t('account.button.sign-in'), t('account.busy.sign-in')]
      : mode === 'register'
        ? [t('account.button.sign-up'), t('account.busy.signing-up')]
        : [t('account.reset.send'), t('account.busy.sending')],
  );
  const switchTo = (accountMode: AccountFormMode) => () => go('account', { ...params, accountMode });
</script>

<Page title={TITLES[mode]}>
  {#if mode === 'registered'}
    <Card>
      <p class="body">{t('account.sign-up.done')}</p>
      <div class="buttons">
        <Button variant="primary" text={t('account.link.go')} onclick={switchTo('login')} />
      </div>
    </Card>
  {:else}
    <Card>
      <form class="form" novalidate onsubmit={(e) => { e.preventDefault(); submit(); }}>
        {#if mode === 'reset'}
          <p class="description">{t('account.reset.about')}</p>
        {:else}
          <p class="description wrap-anywhere">{newPerson ? t('account.new-person-about') : t('account.for-person', { osoba: personName })}</p>
        {/if}

        {#if mode === 'register'}
          <TextField label={t('account.field.code')} bind:value={code} error={errors.code} description={t('account.code-about')} autocomplete="off" oninput={clear('code')} />
        {/if}
        <TextField label={t('account.field.email')} type="email" autocomplete="email" bind:value={email} error={errors.email} oninput={clear('email')} />
        {#if mode === 'register'}
          <TextField
            label={t('account.field.nickname')}
            bind:value={nickname}
            maxlength={rules.nameMax}
            autocomplete="off"
            error={errors.name}
            description={t('account.nickname-rules')}
            oninput={clear('name')}
          />
        {/if}
        {#if mode !== 'reset'}
          <TextField
            label={t('account.field.password')}
            type="password"
            autocomplete={mode === 'register' ? 'new-password' : 'current-password'}
            bind:value={password}
            error={errors.password}
            description={mode === 'register' ? t('account.password-rules', { liczba: rules.passwordMin }) : undefined}
            showLabel={t('online.show-password')}
            oninput={clear('password')}
          />
        {/if}
        {#if mode === 'register'}
          <TextField
            label={t('account.field.password-2')}
            type="password"
            autocomplete="new-password"
            bind:value={password2}
            error={errors.password2}
            showLabel={t('online.show-password')}
            oninput={clear('password2')}
          />
        {/if}

        {#if mode !== 'reset'}
          <Switch bind:checked={remember} title={t('account.remember')} description={t('account.remember-about')} />
        {/if}
        {#if mode === 'register'}
          <div class="terms">
            <Switch
              bind:checked={terms}
              title={t('account.terms-consent')}
              description={account.termsCurrent ? t('account.terms-version', { data: termsVersion(account.termsCurrent) }) : undefined}
              onchange={() => clear('terms')()}
            />
            {#if errors.terms}<p class="error" role="alert">{errors.terms}</p>{/if}
            <Button variant="link" text={t('account.terms-read')} title={account.termsUrl || undefined} onclick={() => attempt(api.openLink('regulamin'))} />
          </div>
        {/if}

        {#if generalError}<p class="error" role="alert">{generalError}</p>{/if}
        {#if mode === 'reset' && account.message}<p class="description" role="status">{account.message}</p>{/if}

        <Button variant="primary" type="submit" wide texts={labels} text={busy ? labels[1] : labels[0]} disabled={busy} />
      </form>
    </Card>

    <div class="links">
      {#if mode === 'login'}
        <Button variant="link" text={t('account.link.forgot-password')} onclick={switchTo('reset')} />
        <Button variant="link" text={t('account.link.sign-up')} onclick={switchTo('register')} />
      {:else if mode === 'register'}
        <Button variant="link" text={t('account.link.have-account')} onclick={switchTo('login')} />
      {:else}
        <Button variant="link" text={t('account.link.to-sign-in')} onclick={switchTo('login')} />
      {/if}
    </div>

    {#if mode !== 'reset'}
      <Card title={t('account.what-we-send.title')}>
        <p class="description">{t('account.what-we-send')}</p>
      </Card>
    {/if}
  {/if}
</Page>

<style>
  .form { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .body { font-size: var(--fs-base); line-height: var(--lh-body); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .error { font-size: var(--fs-sm); color: var(--danger); line-height: var(--lh-body); }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .terms { display: flex; flex-direction: column; gap: 2px; }
  .terms > :global(button) { align-self: flex-start; }
  .links { display: flex; flex-wrap: wrap; justify-content: space-between; column-gap: var(--sp-4); padding-inline: 2px; }
</style>
