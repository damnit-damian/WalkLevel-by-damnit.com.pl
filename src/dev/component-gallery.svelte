<script lang="ts">
  // Wzornik komponentów (trasa 'wzornik', tylko podgląd: /?ekran=wzornik). Wszystkie komponenty
  // z src/lib/ui w najdłuższych wariantach tekstów - test „nic nie wystaje” sprawdza je przy
  // 420/740/1400 px. Teksty ze słownika (docs/texts.md); to nie jest ekran aplikacji.
  import Strona from '../lib/ui/page.svelte';
  import Przycisk from '../lib/ui/button.svelte';
  import Przelacznik from '../lib/ui/switch.svelte';
  import Segmentowy from '../lib/ui/segmented-control.svelte';
  import Karta from '../lib/ui/card.svelte';
  import NaglowekAkordeonu from '../lib/ui/accordion-header.svelte';
  import Pole from '../lib/ui/text-field.svelte';
  import KafelekStatystyki from '../lib/ui/stat-tile.svelte';
  import SiatkaKafelkow from '../lib/ui/tile-grid.svelte';
  import OdznakaRzadkosci, { rzadkoscPoziomu } from '../lib/ui/rarity-badge.svelte';
  import PasekXP from '../lib/ui/xp-bar.svelte';
  import WierszListy from '../lib/ui/list-row.svelte';
  import Ikona, { IKONY, type NazwaIkony } from '../lib/ui/icon.svelte';
  import { NAZWY_ZNAKOW } from '../lib/ui/badge-glyphs';
  import { rarityName, t, tytulIPodpis } from '../lib/texts';
  import { liczba, zJednostka } from '../lib/format';
  import { komunikat, stan, type PropsEkranu } from '../lib/state.svelte';
  import type { Rarity, ThemeChoice, HistoryRange, RankingScope } from '../lib/contract';

  let _props: PropsEkranu = $props();

  const RZADKOSCI: Rarity[] = ['pospolite', 'rzadkie', 'epickie', 'heroiczne', 'legendarne'];
  const STATUSY = ['brak', 'skanowanie', 'polaczono', 'ponawiam', 'symulator'] as const;
  const napisyStatusu = [
    t('main.status.none.action'), t('main.status.scanning.action'), t('main.status.connected.action'),
    t('main.status.retrying.action'), t('main.status.simulator.action'),
  ];
  let status = $state(0);
  let wlaczony = $state(true);
  let motyw = $state<ThemeChoice>('system');
  let zakres = $state<HistoryRange>('week');
  let ranking = $state<RankingScope>('tydzien');
  let dwa = $state('me');
  let otwarte = $state([true, false, false]);
  let opisZgloszenia = $state('Za');
  let haslo = $state('');
  const poziom = $derived(stan.levels?.level ?? 12);
  const profile = $derived(tytulIPodpis(t('settings.profiles.title', { osoba: stan.people.people[0]?.name ?? '' })));
</script>

<Strona tytul="Wzornik" podpis={t('app.tagline')}>
  <Karta tytul={profile.tytul} podpis={profile.podpis}>
    <div class="rzad">
      <Przycisk wariant="glowny" napis={t('report.send')} />
      <Przycisk napis={t('settings.data.export')} />
      <Przycisk wariant="stop" napis={t('main.training.stop')} />
      <Przycisk wariant="potwierdz" napis={t('session.remove.button')} onclick={() => komunikat(t('session.removed'))} />
      <Przycisk wariant="link" napis={t('app.link.privacy')} />
      <Przycisk disabled napis={t('common.cancel')} />
      <Przycisk ikona="dodaj" napis={t('settings.people.add-with-account')} />
    </div>
    <div class="rzad">
      <Przycisk napisy={napisyStatusu} napis={napisyStatusu[status]} onclick={() => (status = (status + 1) % STATUSY.length)} />
      <Przycisk wariant="ikona" ikona="ustawienia" etykieta={t('main.bar.settings')} />
      <Przycisk wariant="ikona" ikona="wykres" etykieta={t('main.bar.history')} />
    </div>
  </Karta>

  <Karta>
    <Przelacznik bind:wlaczony tytul={t('settings.appearance.button')} opis={t('settings.appearance.button-about')} />
    <Przelacznik wlaczony={false} tytul={t('settings.help.bt-logs')} opis={t('settings.help.bt-logs-about')} />
    <Przelacznik wlaczony disabled tytul={t('settings.appearance.large-text')} opis={t('settings.appearance.large-text-about')} />
  </Karta>

  <Karta tytul={t('settings.appearance.theme')}>
    <Segmentowy
      etykieta={t('settings.appearance.theme')}
      bind:wartosc={motyw}
      opcje={[
        { wartosc: 'system', napis: t('settings.appearance.theme.system') },
        { wartosc: 'light', napis: t('settings.appearance.theme.light') },
        { wartosc: 'dark', napis: t('settings.appearance.theme.dark') },
      ]}
    />
    <Segmentowy
      etykieta={t('history.range')}
      bind:wartosc={zakres}
      opcje={[
        { wartosc: 'day', napis: t('history.range.today') },
        { wartosc: 'week', napis: t('history.range.7') },
        { wartosc: 'month', napis: t('history.range.30') },
        { wartosc: 'all', napis: t('history.range.all') },
      ]}
    />
    <Segmentowy
      etykieta={t('ranking.range')}
      bind:wartosc={ranking}
      opcje={[
        { wartosc: 'tydzien', napis: t('ranking.range.week'), aktywny: true },
        { wartosc: 'miesiac', napis: t('ranking.range.month') },
        { wartosc: 'razem', napis: t('ranking.range.all-time') },
        { wartosc: 'poziom', napis: t('ranking.range.levels') },
      ]}
    />
    <Segmentowy
      etykieta={t('history.whose')}
      bind:wartosc={dwa}
      opcje={[
        { wartosc: 'me', napis: t('history.whose.mine') },
        { wartosc: 'all', napis: t('history.whose.everyone') },
      ]}
    />
  </Karta>

  <div class="akordeony">
    <NaglowekAkordeonu ikona="konto" tytul={t('settings.category.people.name')} opis={t('settings.category.people.about')} wartosc={t('settings.value.people', { osoba: 'Damianejro_bardzo_dlugi1', pseudonim: 'Damianejro_bardzo_dlugi1' })} bind:otwarty={otwarte[0]}>
      <Karta>
        <Przelacznik wlaczony tytul={t('settings.appearance.on-top')} opis={t('settings.appearance.on-top-about')} />
      </Karta>
    </NaglowekAkordeonu>
    <NaglowekAkordeonu ikona="pad" tytul={t('settings.category.control.name')} opis={t('settings.category.control.about')} wartosc={t('settings.value.control', { profil: 'Gra o bardzo długiej nazwie, czterdzieści', tryb: t('mode.training.name'), klawisz_wlaczania: 'Ctrl+Shift+F8' })} bind:otwarty={otwarte[1]}>
      <Karta>
        <Pole etykieta={t('report.about-label')} podpowiedz={t('report.about-example')} typ="wielowierszowe" bind:wartosc={opisZgloszenia} blad={opisZgloszenia.trim().length < 5 ? t('report.error.too-short', { liczba: 5 - opisZgloszenia.trim().length }) : ''} />
      </Karta>
    </NaglowekAkordeonu>
    <NaglowekAkordeonu ikona="bieznia" tytul={t('settings.category.treadmill.name')} opis={t('settings.category.treadmill.about')} wartosc="WalkingPad X21 (KS-ST-X21C)" bind:otwarty={otwarte[2]} />
  </div>

  <Karta>
    <Pole etykieta={t('account.field.email')} podpowiedz="imie@poczta.pl" typ="email" blad={t('account.error.email')} />
    <Pole etykieta={t('account.field.password')} typ="password" bind:wartosc={haslo} etykietaPokaz={t('account.field.password')} opis={t('account.password-rules', { liczba: 10 })} />
    <Pole etykietaDostepna={t('friends.add-field')} podpowiedz={t('friends.add-field')} />
  </Karta>

  <SiatkaKafelkow>
    <KafelekStatystyki tytul={t('main.counter.steps')} wartosc={liczba(123456)} />
    <KafelekStatystyki tytul="Kroki/min" etykieta={t('main.counter.cadence')} wartosc={null} />
    <KafelekStatystyki tytul={t('main.counter.distance')} wartosc={zJednostka(1234.56, 'km', 2)} />
    <KafelekStatystyki tytul={t('main.counter.time')} wartosc="12 h 05 min" />
  </SiatkaKafelkow>

  <Karta tytul={t('leveling.rank-row', { poziom, ranga: stan.levels?.rank.name ?? '' })} podpis={t('leveling.xp', { xp: stan.levels?.xp ?? 0, xp_max: stan.levels?.levelCeilingXp ?? 0 })}>
    <div class="odznaki">
      <OdznakaRzadkosci rzadkosc={rzadkoscPoziomu(poziom)} liczba={poziom} rozmiar={62} etykieta={t('leveling.rank-aria', { poziom, ranga: stan.levels?.rank.name ?? '' })} />
      <OdznakaRzadkosci rzadkosc="legendarne" liczba={100} rozmiar={62} />
      {#each RZADKOSCI as r, i (r)}
        <OdznakaRzadkosci rzadkosc={r} znak="korona" rozmiar={44} etykieta={rarityName(r)} />
        <OdznakaRzadkosci rzadkosc={r} znak="stopy" rozmiar={44} zablokowana postep={(i + 1) / 6} />
      {/each}
    </div>
    <PasekXP wartosc={stan.levels?.levelFraction ?? 0.62} opis={t('leveling.xp', { xp: stan.levels?.xp ?? 0, xp_max: stan.levels?.levelCeilingXp ?? 0 })} />
    <PasekXP wartosc={0.4} wysokosc={8} odcinki={0} kolor="var(--rarity-epickie)" opis={t('leveling.progress.km', { liczba: '12,3', razem: 42 })} />
    <p class="hud" style:color="var(--rarity-epickie-text)">{t('rarity.epic')}</p>
  </Karta>

  <Karta>
    <div class="znaki">
      {#each NAZWY_ZNAKOW as z (z)}
        <OdznakaRzadkosci rzadkosc={RZADKOSCI[z.length % 5]} znak={z} rozmiar={44} etykieta={z} />
      {/each}
    </div>
  </Karta>

  <div class="lista">
    <WierszListy tytul="Damianejro_bardzo_dlugi1_bez_spacji" opis={t('settings.people.row', { liczba: 6, kroki: 12345, pseudonim: 'Damianejro' })} ikona="konto" wybrany />
    <WierszListy tytul="Gra o bardzo długiej nazwie, czterdzieści" opis={t('history.sessions.row', { dzien: t('history.sessions.today'), godzina: '18:20', osoba: 'Damian', profil: 'Skyrim', kroki: 5432, czas: '42 min', kmh: '3,1' })} znak={''} onclick={() => komunikat(t('common.unknown-error'), 'error')} />
    <WierszListy tytul={t('backup.import.conflict', { osoba: 'Damian' })} opis={t('backup.import.merge-about')}>
      {#snippet koniec()}
        <Przelacznik etykieta={t('backup.import.merge')} wlaczony />
      {/snippet}
    </WierszListy>
  </div>

  <Karta>
    <div class="ikony">
      {#each Object.keys(IKONY) as nazwa (nazwa)}
        <span title={nazwa}><Ikona nazwa={nazwa as NazwaIkony} rozmiar={20} /></span>
      {/each}
    </div>
    <Przycisk napis={t('app.save.saved')} onclick={() => komunikat(t('backup.import.backup-before'))} />
  </Karta>
</Strona>

<style>
  .rzad { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .rzad > :global(*) { flex: 1 1 160px; }
  .akordeony, .lista { display: flex; flex-direction: column; gap: var(--sp-2); }
  .odznaki, .znaki, .ikony { display: flex; flex-wrap: wrap; gap: var(--sp-2); align-items: center; }
  .ikony { gap: var(--sp-3); color: var(--text-2); }
</style>
