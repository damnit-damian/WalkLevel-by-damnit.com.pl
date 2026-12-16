<script lang="ts">
  // Ekran: Konto online - logowanie, rejestracja z kodem zaproszenia, przypomnienie hasła i
  // „potwierdź e-mail” po rejestracji (trasa 'account', tryb z parametry.accountMode) -
  // docs/texts.md 22.1-22.4, kontrakt 6.8. Pola sprawdzane od razu przy wysłaniu (te same zasady
  // co w rdzeniu), błędy rdzenia przy polach albo pod formularzem. Jedna główna akcja na ekranie.
  //
  // Konto dla nowej osoby (new_person): gdy wybrana osoba ma już konto albo ekran otwarto z
  // parametry.personId === NEW_PERSON_ID (Ustawienia > Konto i osoby > Dodaj osobę z kontem online).
  import { untrack } from 'svelte';
  import Strona from '../lib/ui/page.svelte';
  import Karta from '../lib/ui/card.svelte';
  import Przycisk from '../lib/ui/button.svelte';
  import Przelacznik from '../lib/ui/switch.svelte';
  import Pole from '../lib/ui/text-field.svelte';
  import * as api from '../lib/api';
  import { idz, stan, wykonaj, NEW_PERSON_ID, type PropsEkranu } from '../lib/state.svelte';
  import { t } from '../lib/texts';
  import type { AccountFormMode } from '../lib/contract';
  import { bladEmaila, bladHasla, bladPseudonimu, sprobuj, wersjaRegulaminu } from './online/helpers';

  const TRYBY: AccountFormMode[] = ['login', 'register', 'reset', 'registered'];

  let { parametry, aktywny }: PropsEkranu = $props();

  // podgląd w przeglądarce i zrzuty: ?formularz=register (w aplikacji tryb przychodzi w parametrach)
  const zAdresu = new URLSearchParams(location.search).get('formularz') as AccountFormMode | null;
  const tryb = $derived<AccountFormMode>(parametry.accountMode ?? (zAdresu && TRYBY.includes(zAdresu) ? zAdresu : 'login'));

  const TYTULY: Record<AccountFormMode, string> = {
    login: t('account.sign-in.title'),
    register: t('account.sign-up.title'),
    reset: t('account.reset.title'),
    registered: t('account.confirm.title'),
  };

  const konto = $derived(stan.account);
  const zasady = $derived(stan.statics.account);
  const nowaOsoba = $derived(parametry.personId === NEW_PERSON_ID || konto.loggedIn);
  const osoba = $derived(stan.people.people.find((o) => o.id === stan.people.activePersonId)?.name ?? '');
  const zajete = $derived(konto.busy.includes('login') || konto.busy.includes('register') || konto.busy.includes('reset'));

  // --- pola formularza ---
  let kod = $state('');
  let email = $state('');
  let pseudonim = $state('');
  let haslo = $state('');
  let haslo2 = $state('');
  let zapamietaj = $state(true);
  let regulamin = $state(false);
  let bledy = $state<Record<string, string>>({});
  let bladOgolny = $state('');

  // adres wybranej osoby jako podpowiedź (logowanie i przypomnienie hasła)
  $effect(() => {
    const adres = nowaOsoba ? '' : konto.email;
    if (adres) untrack(() => email || (email = adres));
  });
  // hasła nie zostają w polach po wyjściu z ekranu; zmiana trybu czyści błędy
  $effect(() => {
    if (!aktywny) haslo = haslo2 = '';
  });
  $effect(() => {
    void tryb;
    bledy = {};
    bladOgolny = '';
  });

  const czysc = (pole: string) => () => {
    if (bledy[pole]) bledy = { ...bledy, [pole]: '' };
    bladOgolny = '';
  };

  async function poZalogowaniu() {
    haslo = haslo2 = '';
    if (zapamietaj !== stan.account.remember) await wykonaj(api.accountSetRemember(zapamietaj));
  }

  async function zaloguj() {
    bledy = { email: bladEmaila(email, zasady), password: haslo ? '' : t('account.error.sign-in') };
    if (bledy.email || bledy.password) return;
    const w = await sprobuj(api.accountLogin(email.trim(), haslo, nowaOsoba));
    bledy = w.pola;
    bladOgolny = w.blad;
    if (w.ok) await poZalogowaniu(); // rdzeń sam przechodzi na Konto online
  }

  async function zaloz() {
    bledy = {
      code: kod.trim().length >= zasady.codeMin ? '' : t('account.error.code'),
      email: bladEmaila(email, zasady),
      name: bladPseudonimu(pseudonim, zasady),
      password: bladHasla(haslo, zasady),
      password2: haslo === haslo2 ? '' : t('account.error.passwords-differ'),
      terms: regulamin ? '' : t('account.error.terms'),
    };
    if (Object.values(bledy).some(Boolean)) return;
    const w = await sprobuj(api.accountRegister(kod.trim(), email.trim(), haslo, pseudonim, nowaOsoba));
    bledy = w.pola;
    bladOgolny = w.blad;
    if (w.ok) {
      await poZalogowaniu();
      idz('account', { accountMode: 'registered' });
    }
  }

  async function przypomnij() {
    bledy = { email: bladEmaila(email, zasady) };
    if (bledy.email) return;
    const w = await sprobuj(api.accountRemindPassword(email.trim()));
    bledy = w.pola;
    bladOgolny = w.blad;
  }

  const wyslij = () => (tryb === 'login' ? zaloguj() : tryb === 'register' ? zaloz() : przypomnij());
  const napisy = $derived(
    tryb === 'login'
      ? [t('account.button.sign-in'), t('account.busy.sign-in')]
      : tryb === 'register'
        ? [t('account.button.sign-up'), t('account.busy.signing-up')]
        : [t('account.reset.send'), t('account.busy.sending')],
  );
  const przejdz = (accountMode: AccountFormMode) => () => idz('account', { ...parametry, accountMode });
</script>

<Strona tytul={TYTULY[tryb]}>
  {#if tryb === 'registered'}
    <Karta>
      <p class="tresc">{t('account.sign-up.done')}</p>
      <div class="przyciski">
        <Przycisk wariant="glowny" napis={t('account.link.go')} onclick={przejdz('login')} />
      </div>
    </Karta>
  {:else}
    <Karta>
      <form class="formularz" novalidate onsubmit={(e) => { e.preventDefault(); wyslij(); }}>
        {#if tryb === 'reset'}
          <p class="opis">{t('account.reset.about')}</p>
        {:else}
          <p class="opis dane">{nowaOsoba ? t('account.new-person-about') : t('account.for-person', { osoba })}</p>
        {/if}

        {#if tryb === 'register'}
          <Pole etykieta={t('account.field.code')} bind:wartosc={kod} blad={bledy.code} opis={t('account.code-about')} autocomplete="off" oninput={czysc('code')} />
        {/if}
        <Pole etykieta={t('account.field.email')} typ="email" autocomplete="email" bind:wartosc={email} blad={bledy.email} oninput={czysc('email')} />
        {#if tryb === 'register'}
          <Pole
            etykieta={t('account.field.nickname')}
            bind:wartosc={pseudonim}
            maxlength={zasady.nameMax}
            autocomplete="off"
            blad={bledy.name}
            opis={t('account.nickname-rules')}
            oninput={czysc('name')}
          />
        {/if}
        {#if tryb !== 'reset'}
          <Pole
            etykieta={t('account.field.password')}
            typ="password"
            autocomplete={tryb === 'register' ? 'new-password' : 'current-password'}
            bind:wartosc={haslo}
            blad={bledy.password}
            opis={tryb === 'register' ? t('account.password-rules', { liczba: zasady.passwordMin }) : undefined}
            etykietaPokaz={t('online.show-password')}
            oninput={czysc('password')}
          />
        {/if}
        {#if tryb === 'register'}
          <Pole
            etykieta={t('account.field.password-2')}
            typ="password"
            autocomplete="new-password"
            bind:wartosc={haslo2}
            blad={bledy.password2}
            etykietaPokaz={t('online.show-password')}
            oninput={czysc('password2')}
          />
        {/if}

        {#if tryb !== 'reset'}
          <Przelacznik bind:wlaczony={zapamietaj} tytul={t('account.remember')} opis={t('account.remember-about')} />
        {/if}
        {#if tryb === 'register'}
          <div class="regulamin">
            <Przelacznik
              bind:wlaczony={regulamin}
              tytul={t('account.terms-consent')}
              opis={konto.termsCurrent ? t('account.terms-version', { data: wersjaRegulaminu(konto.termsCurrent) }) : undefined}
              onzmiana={() => czysc('terms')()}
            />
            {#if bledy.terms}<p class="blad" role="alert">{bledy.terms}</p>{/if}
            <Przycisk wariant="link" napis={t('account.terms-read')} title={konto.termsUrl || undefined} onclick={() => wykonaj(api.openLink('regulamin'))} />
          </div>
        {/if}

        {#if bladOgolny}<p class="blad" role="alert">{bladOgolny}</p>{/if}
        {#if tryb === 'reset' && konto.message}<p class="opis" role="status">{konto.message}</p>{/if}

        <Przycisk wariant="glowny" typ="submit" szeroki {napisy} napis={zajete ? napisy[1] : napisy[0]} disabled={zajete} />
      </form>
    </Karta>

    <div class="linki">
      {#if tryb === 'login'}
        <Przycisk wariant="link" napis={t('account.link.forgot-password')} onclick={przejdz('reset')} />
        <Przycisk wariant="link" napis={t('account.link.sign-up')} onclick={przejdz('register')} />
      {:else if tryb === 'register'}
        <Przycisk wariant="link" napis={t('account.link.have-account')} onclick={przejdz('login')} />
      {:else}
        <Przycisk wariant="link" napis={t('account.link.to-sign-in')} onclick={przejdz('login')} />
      {/if}
    </div>

    {#if tryb !== 'reset'}
      <Karta tytul={t('account.what-we-send.title')}>
        <p class="opis">{t('account.what-we-send')}</p>
      </Karta>
    {/if}
  {/if}
</Strona>

<style>
  .formularz { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .tresc { font-size: var(--fs-base); line-height: var(--lh-body); }
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .blad { font-size: var(--fs-sm); color: var(--danger); line-height: var(--lh-body); }
  .przyciski { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .regulamin { display: flex; flex-direction: column; gap: 2px; }
  .regulamin > :global(button) { align-self: flex-start; }
  .linki { display: flex; flex-wrap: wrap; justify-content: space-between; column-gap: var(--sp-4); padding-inline: 2px; }
</style>
