<script lang="ts">
  // Ustawienia > Gry i sterowanie: profile gier, sterowanie (przełącznik trybów + ustawienia
  // wybranego trybu), klawisz włączania, klawisze szybciej/wolniej (docs/texts.md 11-13). Zmiana podglądanego trybu zmienia
  // tylko kartę sterowania; to, co pod nią, zjeżdża FLIP-em (bez skoku). Skrót, który pisze znak albo
  // dzieli klawisz z innym skrótem lub z chodem/biegiem profilu gry, ma pod przyciskiem ostrzeżenia z
  // rdzenia (typingWarning, collisionWarning, docs/design.md 8.14) w jednym bloku.
  import { untrack } from 'svelte';
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import Segmentowy from '../../lib/ui/segmented-control.svelte';
  import WierszWyboru from './select-row.svelte';
  import WierszDodaj from './add-row.svelte';
  import IkonaProfilu from './profile-icon.svelte';
  import PrzyciskKlawisza from './key-capture-button.svelte';
  import UstawieniaTrybu from './direction-settings.svelte';
  import Rzad from './wrap-row.svelte';
  import Ikona from '../../lib/ui/icon.svelte';
  import { flip } from './flip';
  import { t, tytulIPodpis } from '../../lib/texts';
  import { liczba } from '../../lib/format';
  import { stan, idz, wykonaj, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { Direction, GameProfile, KeyBinding } from '../../lib/contract';

  const TRYBY: Direction[] = ['keyboard', 'gamepad', 'treadmill', 'training'];
  const kmh = (x: number) => liczba(x, 1);

  const osoba = $derived(stan.people.people.find((o) => o.id === stan.people.activePersonId));
  const profil = $derived(osoba?.profiles.find((p) => p.id === stan.people.activeProfileId));
  const kartaProfili = $derived(tytulIPodpis(t('settings.profiles.title', { osoba: osoba?.name ?? '' })));
  const kartaSterowania = $derived(tytulIPodpis(t('settings.control.title', { profil: profil?.name ?? '' })));
  const aktywny = $derived(stan.settings.direction);
  const nazwy = $derived(stan.statics.modeNames);

  /** Tryb, którego ustawienia widać na karcie (domyślnie aktywny; po zmianie trybu - nowy). */
  let widok = $state<Direction>(untrack(() => stan.settings.direction));
  $effect(() => {
    const d = aktywny;
    untrack(() => (widok = d));
  });
  let cialo = $state<HTMLElement>();
  const opcje = $derived(
    TRYBY.map((d) => ({ wartosc: d, napis: nazwy[d], aktywny: d === aktywny, title: d === aktywny ? t('settings.control.active-mode') : undefined })),
  );

  function podsumowanie(p: GameProfile) {
    const z = p.summary;
    switch (z.direction) {
      case 'gamepad':
        return t('settings.profiles.summary.pad', { liczba: z.padStepCount, kmh: kmh(z.padMaxKmh) });
      case 'keyboard':
        return t('settings.profiles.summary.keys', { kmh: kmh(z.walkSpeed), kmh_bieg: kmh(z.runSpeed) });
      case 'training':
        return t('settings.profiles.summary.training', { min_kmh: kmh(z.trainingMin), max_kmh: kmh(z.trainingMax) });
      default:
        return t('settings.profiles.summary.walking', { kmh: kmh(z.standBelow) });
    }
  }

  // --- przycisk pada ---
  const napisPada = $derived(
    stan.control.padCapturing
      ? t('settings.toggle.pad-waiting')
      : stan.settings.togglePad && stan.control.padButtonLabel
        ? t('key.button', { rola: t('settings.toggle.pad-role'), klawisz: stan.control.padButtonLabel })
        : t('settings.toggle.pad-assign'),
  );
  const napisyPada = $derived([
    ...new Set([napisPada, t('settings.toggle.pad-waiting'), t('settings.toggle.pad-assign')]),
  ]);
</script>

{#snippet ostrzezenie(k: KeyBinding, rola?: string)}
  {@const teksty = [k.typingWarning, k.collisionWarning].filter(Boolean)}
  {#if teksty.length}
    <p class="ostrzezenie" role="status">
      <span class="ikona"><Ikona nazwa="ostrzezenie" rozmiar={16} /></span>
      <span class="teksty">
        {#each teksty as tekst, i (i)}
          <span class="tekst">{i === 0 && rola ? t('key.button', { rola, klawisz: tekst }) : tekst}</span>
        {/each}
      </span>
    </p>
  {/if}
{/snippet}

<Karta tytul={kartaProfili.tytul} podpis={kartaProfili.podpis}>
  <p class="opis">{t('settings.profiles.about')}</p>
  {#each osoba?.profiles ?? [] as p (p.id)}
    <WierszWyboru
      tytul={p.name}
      opis={podsumowanie(p)}
      wybrany={p.id === stan.people.activeProfileId}
      etykietaEdycji={t('common.edit-what', { nazwa: p.name })}
      onwybierz={() => p.id !== stan.people.activeProfileId && wykonaj(api.profileSwitch(p.id, 'settings'))}
      onedytuj={() => idz('profile', { profileId: p.id })}
    >
      {#snippet poczatek()}<IkonaProfilu ikona={p.icon} />{/snippet}
    </WierszWyboru>
  {/each}
  <WierszDodaj napis={t('settings.profiles.new')} onclick={() => idz('profileNew')} />
</Karta>

<Karta tytul={kartaSterowania.tytul} podpis={kartaSterowania.podpis}>
  <Segmentowy
    {opcje}
    wartosc={widok}
    etykieta={t('settings.control.choice')}
    onzmiana={(d) => flip(cialo, () => (widok = d))}
  />
  <div class="cialo" bind:this={cialo}>
    <div class="stan-trybu">
      {#if widok === aktywny}
        <p class="opis">{t('settings.control.active')}</p>
      {:else}
        <p class="opis">{t('settings.control.inactive', { tryb_aktywny: nazwy[aktywny], tryb: nazwy[widok] })}</p>
        <span class="przelacz">
          <Przycisk
            napis={t('settings.control.enable-mode', { tryb: nazwy[widok] })}
            onclick={() => wykonaj(api.settingsSet('direction', widok))}
          />
        </span>
      {/if}
    </div>
    {#key widok}
      <div class="tryb">
        <UstawieniaTrybu tryb={widok} />
      </div>
    {/key}
  </div>
</Karta>

<Karta tytul={t('settings.toggle.title')}>
  <p class="opis">{t('settings.toggle.about')}</p>
  <PrzyciskKlawisza rola="toggle" nazwaRoli={t('settings.toggle.role')} klawisz={stan.settings.toggleKey.label} kombinacje />
  {@render ostrzezenie(stan.settings.toggleKey)}
  <p class="opis">{t('settings.toggle.pad-heading')}</p>
  <Rzad>
    <Przycisk
      napis={napisPada}
      napisy={napisyPada}
      title={t('settings.toggle.pad-hint')}
      onclick={() => wykonaj(stan.control.padCapturing ? api.padCaptureCancel() : api.padCaptureStart())}
    />
    {#if stan.settings.togglePad}
      <span class="wasko">
        <Przycisk napis={t('settings.toggle.pad-remove')} onclick={() => wykonaj(api.settingsSet('togglePad', ''))} />
      </span>
    {/if}
  </Rzad>
  <Przelacznik
    tytul={t('settings.toggle.profile-switch')}
    opis={t('settings.toggle.profile-switch-about')}
    wlaczony={stan.settings.showProfileSwitch}
    onzmiana={(v) => succeeded(api.settingsSet('showProfileSwitch', v))}
  />
</Karta>

<Karta tytul={t('settings.pace.title')}>
  <p class="opis">{t('settings.pace.about')}</p>
  <Rzad>
    <PrzyciskKlawisza rola="faster" nazwaRoli={t('settings.pace.faster')} klawisz={stan.settings.fasterKey.label} kombinacje />
    <PrzyciskKlawisza rola="slower" nazwaRoli={t('settings.pace.slower')} klawisz={stan.settings.slowerKey.label} kombinacje />
  </Rzad>
  {#each [[t('settings.pace.faster'), stan.settings.fasterKey], [t('settings.pace.slower'), stan.settings.slowerKey]] as const as [rola, k] (rola)}
    {@render ostrzezenie(k, rola)}
  {/each}
</Karta>

<style>
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .ostrzezenie {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr);
    gap: var(--sp-2);
    align-items: start;
    font-size: var(--fs-sm);
    line-height: var(--lh-body);
    overflow-wrap: anywhere;
  }
  .ostrzezenie .ikona { padding-top: 2px; color: var(--danger); }
  .ostrzezenie .teksty { display: flex; flex-direction: column; gap: var(--sp-1); min-width: 0; }
  .cialo { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  /* Ta sama wysokość z przyciskiem „Przełącz na …” i bez niego; przycisk schodzi pod tekst */
  .stan-trybu {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-height: var(--control-h);
    min-width: 0;
  }
  .stan-trybu .opis { flex: 1 1 200px; min-width: 0; }
  .przelacz { flex: 0 1 auto; min-width: 0; max-width: 100%; display: flex; }
  .tryb {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
    animation: wl-rozwin var(--t-in) var(--ease-enter);
  }
</style>
