<script lang="ts">
  // Ekran: Profil osoby z kontem online (trasa 'onlinePerson') - docs/design.md 9.4,
  // docs/texts.md 22.10. Dane: stan.online.person (ostatnio otwarty profil). Kolejność: dopisek
  // przy własnym profilu, karta poziomu (odznaka 70), osiągnięcia (4 najnowsze + Pokaż wszystkie),
  // profil (od kiedy, bieżnia, znajomość + zaproszenie albo usunięcie), ostatnie 7 dni, razem, gry.
  import Strona from '../lib/ui/page.svelte';
  import Karta from '../lib/ui/card.svelte';
  import Przycisk from '../lib/ui/button.svelte';
  import KartaPoziomu from './online/level-card.svelte';
  import WierszOsiagniecia from './online/achievement-row.svelte';
  import ListaGier from './online/game-list.svelte';
  import * as api from '../lib/api';
  import { stan, wykonaj, type PropsEkranu } from '../lib/state.svelte';
  import { czas, t, tytulIPodpis } from '../lib/texts';
  import { liczba } from '../lib/format';
  import type { Achievement, PeriodTotals } from '../lib/contract';
  import { data, rangaPoziomu } from './online/helpers';

  let _props: PropsEkranu = $props();

  const NA_START = 4;
  const osoba = $derived(stan.online.person);
  const defs = $derived(stan.statics.definitions);
  const zajete = (a: 'invite' | 'removeFriend') => stan.account.busy.includes(a);

  // Poziom i XP: z serwera; przy własnym profilu, gdy serwer nie podał - z aplikacji
  const poziom = $derived(osoba?.level ?? (osoba?.me ? stan.levels?.level : null) ?? null);
  const xp = $derived(osoba?.xp ?? (osoba?.me ? stan.levels?.xp : null) ?? null);
  const ranga = $derived(poziom === null ? null : rangaPoziomu(defs, poziom));

  // Zdobyte osiągnięcia od najnowszego; null - serwer nie podał listy (własny: z aplikacji).
  // Cudzy profil nie ma czasów zdobycia (prywatność) - kolejność z listy serwera, bez dat.
  const zdobyte = $derived.by((): Array<{ a: Achievement; kiedy: number | null }> | null => {
    if (!osoba) return null;
    const lista =
      osoba.achievements ??
      (osoba.me && stan.levels
        ? stan.levels.progress.filter((p) => p.earnedAt !== null).map((p) => ({ id: p.id, earnedAt: p.earnedAt }))
        : null);
    if (!lista) return null;
    const wg = new Map(defs.achievements.map((a) => [a.id, a]));
    const wynik = lista
      .flatMap((x) => {
        const a = wg.get(x.id);
        return a ? [{ a, kiedy: x.earnedAt }] : [];
      });
    return lista.every((x) => x.earnedAt !== null) ? wynik.sort((p, q) => (q.kiedy ?? 0) - (p.kiedy ?? 0)) : wynik;
  });
  const osiagnieciaNaglowek = $derived(
    tytulIPodpis(t('leveling.achievements-title', { liczba: zdobyte?.length ?? 0, razem: defs.achievements.length })),
  );

  // Rozwinięcie listy, zaproszenie i usunięcie - stan lokalny jednego otwartego profilu
  let wszystkie = $state(false);
  let zaproszono = $state(false);
  let usunieto = $state(false);
  let poprzedni = '';
  $effect(() => {
    const id = osoba?.id ?? '';
    if (id !== poprzedni) {
      poprzedni = id;
      wszystkie = zaproszono = usunieto = false;
    }
  });
  const znajomy = $derived(!!osoba?.friend && !usunieto);

  async function zapros(id: string) {
    const wynik = await wykonaj(api.onlineInviteUser(id));
    if (wynik) zaproszono = true;
  }
  async function usun(id: string) {
    const wynik = await wykonaj(api.onlineFriendRemove(id).then(() => true));
    if (wynik) usunieto = true;
  }

  const wiersz = (s: PeriodTotals) => t('online-profile.row', { kroki: s.steps, km: liczba(s.distanceKm, 2), czas: czas(s.activeS) });
  const sesje = (s: PeriodTotals) => (s.sessions === null ? '' : t('online-profile.sessions', { liczba: s.sessions }));
  const gry = $derived(tytulIPodpis(t('online-profile.games')));
</script>

<Strona tytul={t('online-profile.title')} podpis={osoba?.name ?? ''}>
  {#if !osoba}
    <p class="opis uwaga">{stan.online.loading.includes('person') ? t('online.loading') : '–'}</p>
  {:else}
    {#if osoba.me}<p class="opis uwaga">{t('online-profile.my-about')}</p>{/if}

    {#if poziom !== null}
      <KartaPoziomu {poziom} {xp} rozmiar={70} podpowiedz={ranga?.about ?? ''} />
    {/if}

    {#if zdobyte}
      <Karta tytul={osiagnieciaNaglowek.tytul} podpis={osiagnieciaNaglowek.podpis}>
        {#if zdobyte.length === 0}
          <p class="opis">{t('online-profile.no-achievements')}</p>
        {:else}
          <ul class="osiagniecia">
            {#each wszystkie ? zdobyte : zdobyte.slice(0, NA_START) as z (z.a.id)}
              <WierszOsiagniecia osiagniecie={z.a} zdobyte={z.kiedy} />
            {/each}
          </ul>
          {#if !wszystkie && zdobyte.length > NA_START}
            <Przycisk szeroki napis={t('leveling.show-all', { liczba: zdobyte.length })} onclick={() => (wszystkie = true)} />
          {/if}
        {/if}
      </Karta>
    {/if}

    <Karta>
      <ul class="fakty">
        {#if osoba.description}<li class="opis-znajomego dane">{osoba.description}</li>{/if}
        {#if osoba.since}<li>{t('online-profile.since', { data: data(osoba.since) })}</li>{/if}
        {#if poziom === null && !osoba.me}<li>{t('online.level-hidden')}</li>{/if}
        {#if osoba.treadmillModel}<li class="dane">{t('online-profile.treadmill', { model: osoba.treadmillModel })}</li>{/if}
        {#if !osoba.me}<li>{znajomy ? t('online-profile.friend') : t('online-profile.stranger')}</li>{/if}
      </ul>
      {#if !osoba.me}
        <div class="przyciski">
          {#if znajomy}
            <Przycisk wariant="potwierdz" napis={t('friends.remove')} disabled={zajete('removeFriend')} onclick={() => usun(osoba.id)} />
          {:else}
            <Przycisk
              napisy={[t('online-people.invite'), t('online-people.sent')]}
              napis={zaproszono ? t('online-people.sent') : t('online-people.invite')}
              disabled={zaproszono || zajete('invite')}
              onclick={() => zapros(osoba.id)}
            />
          {/if}
        </div>
      {/if}
    </Karta>

    {#if osoba.today}
      <Karta tytul={t('online-profile.today')} podpis={sesje(osoba.today)} podpisZPrawej>
        <p class="wynik">{wiersz(osoba.today)}</p>
      </Karta>
    {/if}
    {#if osoba.week}
      <Karta tytul={t('online-profile.7-days')} podpis={sesje(osoba.week)} podpisZPrawej>
        <p class="wynik">{wiersz(osoba.week)}</p>
      </Karta>
    {/if}
    {#if osoba.total}
      <Karta tytul={t('online-profile.total')} podpis={sesje(osoba.total)} podpisZPrawej>
        <p class="wynik">{wiersz(osoba.total)}</p>
      </Karta>
    {/if}

    <Karta tytul={gry.tytul} podpis={gry.podpis}>
      {#if osoba.gamesHidden}
        <p class="opis">{t('online-profile.games-hidden')}</p>
      {:else if osoba.games?.length || osoba.otherGames}
        <div class="gry"><ListaGier gry={osoba.games ?? []} inne={osoba.otherGames} /></div>
      {:else}
        <p class="opis">{t('online-profile.no-games')}</p>
      {/if}
    </Karta>

    <p class="opis uwaga">{osoba.me ? t('online-profile.mine-hidden') : t('online-profile.others-hidden')}</p>
  {/if}
</Strona>

<style>
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  /* notatki poza kartami - lekko wcięte jak w pozostałych ekranach; w kartach bez wcięcia */
  .uwaga { padding-inline: 2px; }
  .osiagniecia { display: flex; flex-direction: column; }
  .opis-znajomego { font-style: italic; color: var(--text); overflow-wrap: anywhere; }
  .fakty { display: flex; flex-direction: column; gap: 2px; font-size: var(--fs-md); color: var(--text-2); line-height: var(--lh-body); }
  .przyciski { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .przyciski > :global(button) { flex: 0 1 auto; }
  .wynik { font-size: var(--fs-base); }
  .gry :global(.gra:first-child) { border-top: 0; }
</style>
