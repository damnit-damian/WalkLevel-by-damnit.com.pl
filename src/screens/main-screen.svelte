<script lang="ts">
  // Ekran główny (trasa 'main', docs/design.md 9.2): pasek z nazwą, osobą i ikonami -> karta
  // stanu bieżni -> karta poziomu -> wskaźnik prędkości z podpisem i slotem 56 (żetony stref albo
  // pasek Treningu) -> kafelki liczników -> karta sterowania. Ekran stały: telemetria (10-20 Hz)
  // zmienia tylko liczby, kąt łuku i aktywną strefę; zmiana trybu nie zmienia wysokości układu.
  import Strona from '../lib/ui/page.svelte';
  import Karta from '../lib/ui/card.svelte';
  import Przycisk from '../lib/ui/button.svelte';
  import Ikona from '../lib/ui/icon.svelte';
  import KafelekStatystyki from '../lib/ui/stat-tile.svelte';
  import SiatkaKafelkow from '../lib/ui/tile-grid.svelte';
  import WierszListy from '../lib/ui/list-row.svelte';
  import { liczba } from '../lib/format';
  import { czas, t } from '../lib/texts';
  import { stan, zywo, idz, wykonaj, type PropsEkranu, type Trasa } from '../lib/state.svelte';
  import * as api from '../lib/api';
  import { EKRANY } from './registry';
  import Awatar from './main/avatar.svelte';
  import KartaStanu from './main/status-card.svelte';
  import KartaPoziomu from './main/level-card.svelte';
  import KartaSterowania from './main/control-card.svelte';
  import ListaRozwijana from './main/dropdown.svelte';
  import SlotStref from './main/zone-chips.svelte';
  import Wskaznik from './main/speed-gauge.svelte';
  import { ukladStref } from './main/zones';

  let _props: PropsEkranu = $props();

  // --- pasek ---
  const osoba = $derived(stan.people.people.find((o) => o.id === stan.people.activePersonId));
  const wieleOsob = $derived(stan.people.people.length > 1);
  const aktualizacja = $derived(stan.update.available);
  // Pod nazwą: postęp aktualizacji („Sprawdzam…”, „Pobieram 0.6.1: 45%”) albo „Dostępna wersja
  // 0.6.1” (docs/texts.md 18.1, jak w 0.5.x), inaczej wersja z osobą.
  const statusAktualizacji = $derived(
    stan.update.busy || stan.update.installing
      ? stan.update.status
      : aktualizacja
        ? stan.update.status || t('update.available-short', { nowa_wersja: aktualizacja })
        : '',
  );
  const podpis = $derived(
    statusAktualizacji ||
      (wieleOsob && osoba
        ? t('app.person-and-version', { osoba: osoba.name, wersja: stan.app.version })
        : t('app.version', { wersja: stan.app.version })),
  );
  const zmianaOsoby = $derived(wieleOsob && !!osoba && stan.settings.showPersonSwitch);
  const pokazAktualizacje = $derived(!!aktualizacja || stan.update.busy);
  // przy 420 px pełny pasek (osoba + 5 ikon) ledwo się mieści - ikony trochę węższe
  const ciasno = $derived(zmianaOsoby && pokazAktualizacje && stan.account.loggedIn);

  let listaOsob = $state(false);
  let przyciskOsoby = $state<HTMLButtonElement>();
  const osoby = $derived(
    stan.people.people.map((o) => ({
      id: o.id,
      tytul: o.name,
      opis: t('main.people.today', { kroki: o.todaySteps }),
      aktywna: o.id === stan.people.activePersonId,
    })),
  );

  // --- wskaźnik i liczniki ---
  const uklad = $derived(ukladStref(stan.settings, stan.statics.maxSpeed));
  const tel = $derived(zywo.telemetria);
  const tryb = $derived(tel?.mode ?? 'offline');
  const aktywna = $derived(tel?.active ?? -1);
  const trening = $derived(stan.settings.direction === 'training');

  const kroki = $derived(tel?.steps == null ? null : liczba(tel.steps));
  const kadencja = $derived(tel?.cadence == null ? null : liczba(tel.cadence));
  const dystans = $derived(tel ? t('main.counter.km', { km: liczba(tel.distanceKm, 2) }) : null);
  const czasRuchu = $derived(tel ? czas(tel.activeS) : null);

  // --- podgląd w przeglądarce (?ekrany): lista wszystkich ekranów pod treścią ---
  const listaEkranow = !api.wTauri && new URLSearchParams(location.search).has('ekrany');
  const podglad = (Object.keys(EKRANY) as Trasa[]).filter((x) => x !== 'main');
  function otworz(trasa: Trasa) {
    idz(trasa, trasa === 'profile' ? { profileId: stan.people.activeProfileId } : {});
  }
</script>

<Strona tytul={t('app.name')} {podpis} glowny>
  {#snippet akcje()}
    <div class="akcje" class:ciasno>
      {#if zmianaOsoby && osoba}
        <button
          type="button"
          class="osoba"
          bind:this={przyciskOsoby}
          aria-haspopup="dialog"
          aria-expanded={listaOsob}
          aria-label={t('main.bar.person')}
          title={t('main.bar.person')}
          onclick={() => (listaOsob = !listaOsob)}
        >
          <Awatar imie={osoba.name} kolor={osoba.color} />
          <Ikona nazwa="w_dol" rozmiar={12} />
        </button>
      {/if}
      {#if pokazAktualizacje}
        <Przycisk
          wariant="ikona"
          ikona="pobierz"
          etykieta={aktualizacja ? t('main.bar.update-to', { nowa_wersja: aktualizacja }) : t('main.bar.update')}
          disabled={stan.update.busy}
          onclick={() => wykonaj(api.updateCheck(true))}
        />
      {/if}
      <Przycisk wariant="ikona" ikona="zglos" etykieta={t('main.bar.report')} onclick={() => idz('report')} />
      {#if stan.account.loggedIn}
        <Przycisk wariant="ikona" ikona="osoby" etykieta={t('main.bar.online')} onclick={() => idz('online')} />
      {/if}
      <Przycisk wariant="ikona" ikona="wykres" etykieta={t('main.bar.history')} onclick={() => idz('history')} />
      <Przycisk wariant="ikona" ikona="ustawienia" etykieta={t('main.bar.settings')} onclick={() => idz('settings')} />
    </div>
  {/snippet}

  <KartaStanu />

  {#if stan.levels}
    <KartaPoziomu poziomy={stan.levels} />
  {/if}

  <Karta>
    <div class="wskaznik">
      <Wskaznik {uklad} predkosc={tel?.speedKmh ?? 0} {tryb} {aktywna} podpis={tel?.caption ?? ''} />
      <p class="podpis jedna-linia" title={tel?.caption}>{tel?.caption ?? ''}</p>
      <SlotStref {trening} zetony={uklad.zetony} {aktywna} />
    </div>
  </Karta>

  <SiatkaKafelkow>
    <KafelekStatystyki tytul={t('main.counter.steps')} wartosc={kroki} />
    <KafelekStatystyki tytul={t('main.counter.cadence-short')} etykieta={t('main.counter.cadence')} wartosc={kadencja} />
    <KafelekStatystyki tytul={t('main.counter.distance')} wartosc={dystans} />
    <KafelekStatystyki tytul={t('main.counter.time')} wartosc={czasRuchu} />
  </SiatkaKafelkow>

  <KartaSterowania />

  {#if listaEkranow}
    <nav class="podglad">
      {#each podglad as trasa (trasa)}
        <WierszListy tytul={t(EKRANY[trasa].nazwa)} opis={trasa} onclick={() => otworz(trasa)} />
      {/each}
    </nav>
  {/if}
</Strona>

{#if zmianaOsoby}
  <ListaRozwijana
    bind:otwarta={listaOsob}
    wyzwalacz={przyciskOsoby}
    strona="prawo"
    etykieta={t('main.people.list')}
    pozycje={osoby}
    linki={[
      { tytul: t('main.people.add'), ikona: 'dodaj', onclick: () => idz('wizard', { wizardMode: 'add' }) },
      { tytul: t('main.people.manage'), ikona: 'ustawienia', onclick: () => idz('settings', { kategoria: 'osoby' }) },
    ]}
    onwybierz={(id) => id !== stan.people.activePersonId && wykonaj(api.personSwitch(id))}
  >
    {#snippet poczatek(id)}
      {@const o = stan.people.people.find((x) => x.id === id)}
      {#if o}<Awatar imie={o.name} kolor={o.color} />{/if}
    {/snippet}
  </ListaRozwijana>
{/if}

<style>
  .akcje { display: flex; align-items: center; min-width: 0; }
  /* pełny pasek w wąskim oknie: ikony 40 px zamiast 44 */
  @media (max-width: 479px) {
    .ciasno { --icon-btn: 40px; --control-h: 40px; }
  }
  .osoba {
    display: flex;
    align-items: center;
    gap: 4px;
    height: var(--control-h);
    padding: 0 6px;
    border: 1px solid transparent;
    border-radius: var(--r-md);
    color: var(--text-2);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .osoba:hover { background: var(--surface-2); border-color: var(--control); }

  .wskaznik { display: flex; flex-direction: column; gap: var(--sp-2); min-width: 0; }
  .podpis {
    height: 22px;
    font-size: 0.9375rem;
    font-weight: var(--fw-bold);
    line-height: 22px;
    text-align: center;
  }
  .podglad { display: flex; flex-direction: column; gap: var(--sp-1); }
</style>
