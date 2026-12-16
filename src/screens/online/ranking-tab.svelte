<script lang="ts">
  // Konto online > Ranking (docs/texts.md 22.7, design.md 8.11): zakres (2 x 2 w wąskim oknie),
  // wiersze: miejsce, odznaka poziomu, pseudonim jako link + ranga, statystyki w dwóch liniach.
  // Bez akcentu - własny wiersz wyróżniony tłem. Przy zmianie zakresu stare wiersze zostają
  // przygaszone do czasu nowych (bez skoku wysokości).
  import Karta from '../../lib/ui/card.svelte';
  import Segmentowy from '../../lib/ui/segmented-control.svelte';
  import WierszOsoby from './user-row.svelte';
  import Statystyki from './stats.svelte';
  import * as api from '../../lib/api';
  import { stan, wykonaj } from '../../lib/state.svelte';
  import { t, tytulIPodpis } from '../../lib/texts';
  import { liczba } from '../../lib/format';
  import type { RankingScope } from '../../lib/contract';
  import { km1 } from './helpers';

  let { onotworz }: { onotworz: (userId: string) => void } = $props();

  const ranking = $derived(stan.online.ranking);
  // wybrany zakres zmienia się od razu; dane przychodzą z rdzenia
  let wybrany = $state<RankingScope | null>(null);
  const zakres = $derived(wybrany ?? ranking?.scope ?? 'tydzien');
  const czeka = $derived(!!ranking && ranking.scope !== zakres);

  const naglowek = $derived(
    tytulIPodpis(
      ranking?.scope === 'poziom'
        ? t('ranking.title.levels')
        : ranking?.scope === 'razem'
          ? t('ranking.title.steps-all-time')
          : t('ranking.title.steps'),
    ),
  );

  async function zmien(s: RankingScope) {
    wybrany = s;
    // błąd (toast z wykonaj) - wraca zakres z danych, żeby wiersze nie zostały przygaszone
    const ok = await wykonaj(api.onlineRankingScope(s).then(() => true));
    if (!ok && wybrany === s) wybrany = null;
  }
</script>

<div class="zakladka">
  <Segmentowy
    etykieta={t('ranking.range')}
    wartosc={zakres}
    onzmiana={zmien}
    opcje={[
      { wartosc: 'tydzien', napis: t('ranking.range.week') },
      { wartosc: 'miesiac', napis: t('ranking.range.month') },
      { wartosc: 'razem', napis: t('ranking.range.all-time') },
      { wartosc: 'poziom', napis: t('ranking.range.levels') },
    ]}
  />

  <Karta tytul={naglowek.tytul} podpis={naglowek.podpis}>
    {#if ranking === null}
      <p class="wyciszony">{stan.online.loading.includes('ranking') ? t('online.loading') : '–'}</p>
    {:else if ranking.rows.length === 0}
      <p class="wyciszony" class:czeka>{t('ranking.empty')}</p>
    {:else}
      <ol class="lista" class:czeka aria-busy={czeka}>
        {#each ranking.rows as w (w.id || `${w.place}-${w.name}`)}
          {@const id = w.me ? stan.account.userId : w.id}
          <WierszOsoby nazwa={w.name} poziom={w.level} miejsce={w.place} ja={w.me} onotworz={id ? () => onotworz(id) : undefined}>
            {#snippet koniec()}
              {#if ranking.scope === 'poziom'}
                <Statystyki liczba={t('ranking.row.km', { km: liczba(w.distanceKm) })} jednostka="" dol={t('ranking.row.total')} />
              {:else}
                <Statystyki
                  liczba={liczba(w.steps)}
                  jednostka={t('ranking.row.steps-word', { kroki: w.steps })}
                  dol={t('ranking.row.km', { km: km1(w.distanceKm) })}
                />
              {/if}
            {/snippet}
          </WierszOsoby>
        {/each}
      </ol>
    {/if}
  </Karta>

  <p class="opis">{zakres === 'poziom' ? t('ranking.about.levels') : t('ranking.about.rules')}</p>
</div>

<style>
  .zakladka { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .lista { display: flex; flex-direction: column; margin-inline: -6px; }
  .czeka { opacity: 0.5; transition: opacity var(--t-color) linear; }
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); padding-inline: 2px; }
</style>
