<script lang="ts">
  // Konto online > Moje konto (docs/texts.md 22.3, 22.9): wysyłanie sesji, kto je widzi, na żywo,
  // Wyślij teraz, mój profil; pseudonim, widoczność profilu i gier; hasło; adres e-mail i jego
  // potwierdzenie, zapamiętanie logowania, regulamin, pobranie danych, wylogowanie, usunięcie konta.
  // Bez akcentu - żadna z tych akcji nie jest główną akcją zakładki.
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import Segmentowy from '../../lib/ui/segmented-control.svelte';
  import Pole from '../../lib/ui/text-field.svelte';
  import * as api from '../../lib/api';
  import { komunikat, stan, wykonaj, succeeded } from '../../lib/state.svelte';
  import { liveStatusText, t } from '../../lib/texts';
  import type { AccountAction, GamesVisibility, LiveStatus, ProfileVisibility, SessionVisibility } from '../../lib/contract';
  import { bladHasla, bladPseudonimu, sprobuj, wersjaRegulaminu } from './helpers';

  interface Props {
    /** Zakładka jest na ekranie - po schowaniu hasła znikają z pól (ekran zostaje zamontowany). */
    widoczna: boolean;
    onotworz: (userId: string) => void;
  }
  let { widoczna, onotworz }: Props = $props();

  const konto = $derived(stan.account);
  const zasady = $derived(stan.statics.account);
  const zajete = (a: AccountAction) => konto.busy.includes(a);

  // --- wysyłanie ---
  async function wyslijTeraz() {
    const ile = await wykonaj(api.accountUploadNow());
    if (ile !== undefined) komunikat(ile > 0 ? t('my-account.sent', { liczba: ile }) : t('my-account.sent-nothing'));
  }

  // --- pseudonim (pole wraca do nazwy z konta, gdy ta się zmieni) ---
  let pseudonim = $state('');
  let bladNazwy = $state('');
  $effect(() => {
    pseudonim = konto.name;
  });
  async function zapiszPseudonim() {
    const nazwa = pseudonim.trim();
    bladNazwy = bladPseudonimu(nazwa, zasady);
    if (bladNazwy) return;
    const w = await sprobuj(api.accountRename(nazwa));
    bladNazwy = w.pola.name ?? w.blad;
    if (w.ok) komunikat(t('my-account.profile.saved'));
  }

  // --- hasło ---
  let stare = $state('');
  let nowe = $state('');
  let nowe2 = $state('');
  let bledyHasla = $state({ stare: '', nowe: '', nowe2: '', ogolny: '' });
  async function zmienHaslo() {
    if (!stare || !nowe) return;
    bledyHasla = { stare: '', nowe: bladHasla(nowe, zasady), nowe2: nowe === nowe2 ? '' : t('my-account.password.mismatch'), ogolny: '' };
    if (bledyHasla.nowe || bledyHasla.nowe2) return;
    const w = await sprobuj(api.accountChangePassword(stare, nowe));
    bledyHasla = { stare: w.pola.oldPassword ?? '', nowe: w.pola.newPassword ?? '', nowe2: '', ogolny: w.blad };
    if (w.ok) {
      stare = nowe = nowe2 = '';
      komunikat(t('my-account.password.changed'));
    }
  }

  // --- konto ---
  async function pobierzDane() {
    const plik = await wykonaj(api.accountExportMyData());
    if (plik) komunikat(t('my-account.account.downloaded', { plik }));
  }
  let hasloUsuniecia = $state('');
  let bladUsuniecia = $state('');
  async function usunKonto() {
    if (!hasloUsuniecia) {
      bladUsuniecia = t('my-account.account.remove-no-password');
      return;
    }
    const w = await sprobuj(api.accountDelete(hasloUsuniecia));
    bladUsuniecia = w.pola.password ?? w.blad;
    if (w.ok) hasloUsuniecia = '';
  }

  $effect(() => {
    if (widoczna) return;
    stare = nowe = nowe2 = hasloUsuniecia = '';
    bledyHasla = { stare: '', nowe: '', nowe2: '', ogolny: '' };
    bladUsuniecia = '';
  });
</script>

<div class="zakladka">
  <Karta tytul={t('my-account.results.title')}>
    <Przelacznik
      wlaczony={konto.upload}
      tytul={t('my-account.results.upload')}
      opis={t('my-account.results.upload-about')}
      disabled={zajete('profile')}
      onzmiana={(on) => succeeded(api.accountSetUpload(on))}
    />
    <div class="grupa">
      <p class="etykieta">{t('my-account.results.who')}</p>
      <Segmentowy
        etykieta={t('my-account.results.who')}
        wartosc={konto.visibility}
        disabled={zajete('profile')}
        onzmiana={(v: SessionVisibility) => succeeded(api.accountSetVisibility(v))}
        opcje={[
          { wartosc: 'prywatna', napis: t('my-account.visibility.me') },
          { wartosc: 'znajomi', napis: t('my-account.visibility.friends') },
          { wartosc: 'publiczna', napis: t('my-account.visibility.everyone') },
        ]}
      />
      <p class="opis">{t('my-account.results.one-session')}</p>
    </div>
    <!-- status dla znajomych: to samo ustawienie co w stopce panelu znajomych (0.6.2) -->
    <div class="grupa">
      <p class="etykieta">{t('panel.status')}</p>
      <Segmentowy
        etykieta={t('panel.status')}
        wartosc={konto.liveStatus}
        disabled={zajete('live')}
        onzmiana={(v: LiveStatus) => succeeded(api.accountSetLiveStatus(v))}
        opcje={[
          { wartosc: 'wszystko', napis: liveStatusText('wszystko') },
          { wartosc: 'chodze', napis: liveStatusText('chodze') },
          { wartosc: 'niewidoczny', napis: liveStatusText('niewidoczny') },
        ]}
      />
      <p class="opis">{liveStatusText(konto.liveStatus, 'about')}</p>
    </div>
    <div class="przyciski">
      <Przycisk napis={t('my-account.send-now')} disabled={zajete('upload') || !konto.upload} onclick={wyslijTeraz} />
      <Przycisk napis={t('friends.my-profile')} disabled={!konto.userId || zajete('person')} onclick={() => onotworz(konto.userId)} />
    </div>
    {#if konto.pendingUploads > 0}<p class="opis">{t('my-account.pending', { liczba: konto.pendingUploads })}</p>{/if}
  </Karta>

  <Karta tytul={t('my-account.profile.label')}>
    <div class="grupa">
      <p class="etykieta">{t('my-account.profile.nickname')}</p>
      <div class="rzad-pola">
        <div class="pole">
          <Pole
            etykietaDostepna={t('my-account.profile.nickname')}
            bind:wartosc={pseudonim}
            maxlength={zasady.nameMax}
            blad={bladNazwy}
            oninput={() => (bladNazwy = '')}
            onenter={zapiszPseudonim}
          />
        </div>
        <Przycisk
          napis={t('my-account.profile.save')}
          disabled={zajete('profile') || pseudonim.trim() === konto.name}
          onclick={zapiszPseudonim}
        />
      </div>
      <p class="opis">{t('account.nickname-rules')}</p>
    </div>
    <div class="grupa">
      <p class="etykieta">{t('my-account.profile.list')}</p>
      <Segmentowy
        etykieta={t('my-account.profile.list-aria')}
        wartosc={konto.profileVisibility}
        disabled={zajete('profile')}
        onzmiana={(v: ProfileVisibility) => succeeded(api.accountSetProfileVisibility(v))}
        opcje={[
          { wartosc: 'ukryty', napis: t('my-account.profile.hidden') },
          { wartosc: 'znajomi', napis: t('my-account.visibility.friends') },
          { wartosc: 'publiczny', napis: t('my-account.visibility.everyone') },
        ]}
      />
    </div>
    <div class="grupa">
      <p class="etykieta">{t('my-account.games.who')}</p>
      <Segmentowy
        etykieta={t('my-account.games.who-aria')}
        wartosc={konto.gamesVisibility}
        disabled={zajete('profile') || !konto.gamesAllowed}
        onzmiana={(v: GamesVisibility) => succeeded(api.accountSetGamesVisibility(v))}
        opcje={[
          { wartosc: 'ja', napis: t('my-account.visibility.me') },
          { wartosc: 'znajomi', napis: t('my-account.visibility.friends') },
          { wartosc: 'wszyscy', napis: t('my-account.visibility.everyone') },
        ]}
      />
      <p class="opis">{t('my-account.games.about')}</p>
    </div>
  </Karta>

  <Karta tytul={t('my-account.password.title')}>
    <Pole etykieta={t('my-account.password.current')} typ="password" autocomplete="current-password" bind:wartosc={stare} blad={bledyHasla.stare} etykietaPokaz={t('online.show-password')} />
    <Pole etykieta={t('my-account.password.new')} typ="password" autocomplete="new-password" bind:wartosc={nowe} blad={bledyHasla.nowe} opis={t('account.password-rules', { liczba: zasady.passwordMin })} etykietaPokaz={t('online.show-password')} />
    <Pole etykieta={t('my-account.password.new-2')} typ="password" autocomplete="new-password" bind:wartosc={nowe2} blad={bledyHasla.nowe2} etykietaPokaz={t('online.show-password')} onenter={zmienHaslo} />
    {#if bledyHasla.ogolny}<p class="blad" role="alert">{bledyHasla.ogolny}</p>{/if}
    <div class="przyciski">
      <Przycisk napis={t('my-account.password.change')} disabled={zajete('password') || !stare || !nowe || !nowe2} onclick={zmienHaslo} />
    </div>
    <p class="opis">{t('my-account.password.about')}</p>
  </Karta>

  <Karta tytul={t('my-account.account.title')}>
    <p class="adres dane">{t('my-account.account.address', { email: konto.email })}</p>
    {#if konto.verified}
      <p class="opis">{t('account.email.already')}</p>
    {:else}
      <p class="opis">{t('account.email.unconfirmed')}</p>
      {#if konto.verifyPolling}<p class="opis">{t('account.email.sent')}</p>{/if}
      <div class="przyciski">
        <Przycisk
          napisy={[t('account.email.send-link'), t('account.busy.sending')]}
          napis={zajete('verify') ? t('account.busy.sending') : t('account.email.send-link')}
          disabled={zajete('verify')}
          onclick={() => wykonaj(api.accountSendVerification())}
        />
      </div>
    {/if}
    <Przelacznik
      wlaczony={konto.remember}
      tytul={t('my-account.account.remember')}
      opis={t('my-account.account.remember-off')}
      disabled={zajete('profile')}
      onzmiana={(on) => succeeded(api.accountSetRemember(on))}
    />
    <div class="regulamin">
      {#if konto.terms}<p class="opis">{t('my-account.account.terms-version', { data: wersjaRegulaminu(konto.terms) })}</p>{/if}
      <Przycisk wariant="link" napis={t('account.terms-read')} title={konto.termsUrl || undefined} onclick={() => wykonaj(api.openLink('regulamin'))} />
    </div>
    <div class="przyciski">
      <Przycisk napis={t('my-account.account.download')} disabled={zajete('export')} onclick={pobierzDane} />
      <Przycisk napis={t('my-account.account.sign-out')} disabled={zajete('logout')} onclick={() => wykonaj(api.accountLogout())} />
    </div>
    <div class="usun">
      <p class="opis">{t('my-account.account.remove-about')}</p>
      <Pole
        etykieta={t('my-account.account.remove-password')}
        typ="password"
        autocomplete="current-password"
        bind:wartosc={hasloUsuniecia}
        blad={bladUsuniecia}
        etykietaPokaz={t('online.show-password')}
        oninput={() => (bladUsuniecia = '')}
      />
      <div class="przyciski">
        <Przycisk wariant="potwierdz" napis={t('my-account.account.remove')} disabled={zajete('delete')} onclick={usunKonto} />
      </div>
    </div>
  </Karta>
</div>

<style>
  .zakladka { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .grupa { display: flex; flex-direction: column; gap: 6px; padding-block: 4px; }
  .etykieta { font-size: var(--fs-md); font-weight: var(--fw-semibold); }
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .blad { font-size: var(--fs-sm); color: var(--danger); }
  .adres { font-size: var(--fs-base); }
  .przyciski { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .przyciski > :global(button) { flex: 0 1 auto; }
  .rzad-pola { display: flex; flex-wrap: wrap; align-items: flex-start; gap: var(--sp-2); }
  /* wide enough for the longest nickname (24 characters, side padding 12 px): when the button
     beside it would leave less, the button goes under the field */
  .pole { flex: 1 1 calc(24ch + 26px); min-width: 0; }
  .rzad-pola > :global(button) { flex: 0 0 auto; }
  .regulamin { display: flex; flex-direction: column; }
  .regulamin > :global(button) { align-self: flex-start; }
  .usun {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    margin-top: var(--sp-2);
    padding-top: var(--sp-3);
    border-top: 1px solid var(--line);
  }
</style>
