<script lang="ts">
  // Konto online > Osoby z kontem (docs/texts.md 22.8): wyszukiwanie po pseudonimie, strony,
  // „Zaproś” przy osobach spoza listy znajomych.
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Pole from '../../lib/ui/text-field.svelte';
  import WierszOsoby from './user-row.svelte';
  import * as api from '../../lib/api';
  import { stan, wykonaj } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import { SvelteSet } from 'svelte/reactivity';

  let { onotworz }: { onotworz: (userId: string) => void } = $props();

  const online = $derived(stan.online);
  const strona = $derived(online.people?.page ?? online.peopleQuery.page);
  const stronicowanie = $derived(!!online.people && (online.people.hasNext || online.people.page > 1));

  let szukaj = $state(stan.online.peopleQuery.search);
  const zaproszeni = new SvelteSet<string>();

  function wyszukaj(page = 1) {
    wykonaj(api.onlinePeopleSearch(page === 1 ? szukaj.trim() : online.peopleQuery.search, page));
  }

  async function zapros(id: string) {
    const stanZaproszenia = await wykonaj(api.onlineInviteUser(id));
    if (stanZaproszenia) zaproszeni.add(id);
  }
</script>

<div class="zakladka">
  <div class="szukaj">
    <div class="pole">
      <Pole
        typ="search"
        bind:wartosc={szukaj}
        etykietaDostepna={t('online-people.search-field')}
        podpowiedz={t('online-people.search-field')}
        maxlength={stan.statics.account.nameMax}
        onenter={() => wyszukaj()}
      />
    </div>
    <Przycisk napis={t('online-people.search')} disabled={stan.account.busy.includes('loadPeople')} onclick={() => wyszukaj()} />
  </div>

  <Karta
    tytul={t('online-people.title')}
    podpis={stronicowanie ? t('online-people.page', { liczba: strona }) : ''}
    podpisZPrawej
  >
    {#if online.people === null}
      <p class="wyciszony">{online.loading.includes('people') ? t('online.loading') : '–'}</p>
    {:else if online.people.people.length === 0}
      <p class="wyciszony">{online.peopleQuery.search ? t('online-people.empty') : t('online-people.empty-list')}</p>
    {:else}
      <ul class="lista">
        {#each online.people.people as o (o.id)}
          {@const ja = o.id === stan.account.userId}
          <WierszOsoby nazwa={o.name} poziom={o.level} {ja} onotworz={() => onotworz(o.id)}>
            {#snippet opis()}
              <span class="linia">
                {o.place
                  ? t('online-people.row', { kroki: o.weekSteps, liczba: o.place }).replace(/(\d)\. /, '$1. ')
                  : t('online-people.row-no-place', { kroki: o.weekSteps })}
              </span>
              {#if o.friend}<span class="linia">{t('online-profile.friend')}</span>{/if}
            {/snippet}
            {#snippet koniec()}
              {#if !o.friend && !ja}
                <Przycisk
                  napisy={[t('online-people.invite'), t('online-people.sent')]}
                  napis={zaproszeni.has(o.id) ? t('online-people.sent') : t('online-people.invite')}
                  disabled={zaproszeni.has(o.id) || stan.account.busy.includes('invite')}
                  onclick={() => zapros(o.id)}
                />
              {/if}
            {/snippet}
          </WierszOsoby>
        {/each}
      </ul>
    {/if}
    {#if stronicowanie && online.people}
      <div class="strony">
        <Przycisk napis={t('online-people.previous')} disabled={online.people.page <= 1} onclick={() => wyszukaj(strona - 1)} />
        <Przycisk napis={t('online-people.next')} disabled={!online.people.hasNext} onclick={() => wyszukaj(strona + 1)} />
      </div>
    {/if}
  </Karta>

  <p class="opis">{t('online-people.about')}</p>
</div>

<style>
  .zakladka { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .szukaj { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .pole { flex: 1 1 200px; min-width: 0; }
  .szukaj > :global(button) { flex: 0 0 auto; min-width: 120px; }
  .lista { display: flex; flex-direction: column; margin-inline: -6px; }
  .linia { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .strony { display: flex; flex-wrap: wrap; gap: var(--sp-2); margin-top: var(--sp-1); }
  .strony > :global(button) { flex: 1 1 140px; }
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); padding-inline: 2px; }
</style>
