<script lang="ts">
  // Online account > People with an account (docs/texts.md 22.8): search by nickname, pages,
  // "Invite" next to people who are not friends yet.
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import TextField from '../../lib/ui/text-field.svelte';
  import UserRow from './user-row.svelte';
  import * as api from '../../lib/api';
  import { core, attempt } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import { SvelteSet } from 'svelte/reactivity';

  let { onopen }: { onopen: (userId: string) => void } = $props();

  const online = $derived(core.online);
  const page = $derived(online.people?.page ?? online.peopleQuery.page);
  const paged = $derived(!!online.people && (online.people.hasNext || online.people.page > 1));

  let search = $state(core.online.peopleQuery.search);
  const invited = new SvelteSet<string>();

  function runSearch(nextPage = 1) {
    attempt(api.onlinePeopleSearch(nextPage === 1 ? search.trim() : online.peopleQuery.search, nextPage));
  }

  async function invite(id: string) {
    const result = await attempt(api.onlineInviteUser(id));
    if (result) invited.add(id);
  }
</script>

<div class="tab">
  <div class="search">
    <div class="field">
      <TextField
        type="search"
        bind:value={search}
        ariaLabel={t('online-people.search-field')}
        placeholder={t('online-people.search-field')}
        maxlength={core.statics.account.nameMax}
        onenter={() => runSearch()}
      />
    </div>
    <Button text={t('online-people.search')} disabled={core.account.busy.includes('loadPeople')} onclick={() => runSearch()} />
  </div>

  <Card
    title={t('online-people.title')}
    subtitle={paged ? t('online-people.page', { liczba: page }) : ''}
    subtitleEnd
  >
    {#if online.people === null}
      <p class="muted">{online.loading.includes('people') ? t('online.loading') : '–'}</p>
    {:else if online.people.people.length === 0}
      <p class="muted">{online.peopleQuery.search ? t('online-people.empty') : t('online-people.empty-list')}</p>
    {:else}
      <ul class="list">
        {#each online.people.people as o (o.id)}
          {@const me = o.id === core.account.userId}
          <UserRow name={o.name} level={o.level} {me} onopen={() => onopen(o.id)}>
            {#snippet details()}
              <span class="line">
                {o.place
                  ? t('online-people.row', { kroki: o.weekSteps, liczba: o.place }).replace(/(\d)\. /, '$1.\u00a0')
                  : t('online-people.row-no-place', { kroki: o.weekSteps })}
              </span>
              {#if o.friend}<span class="line">{t('online-profile.friend')}</span>{/if}
            {/snippet}
            {#snippet end()}
              {#if !o.friend && !me}
                <Button
                  texts={[t('online-people.invite'), t('online-people.sent')]}
                  text={invited.has(o.id) ? t('online-people.sent') : t('online-people.invite')}
                  disabled={invited.has(o.id) || core.account.busy.includes('invite')}
                  onclick={() => invite(o.id)}
                />
              {/if}
            {/snippet}
          </UserRow>
        {/each}
      </ul>
    {/if}
    {#if paged && online.people}
      <div class="pages">
        <Button text={t('online-people.previous')} disabled={online.people.page <= 1} onclick={() => runSearch(page - 1)} />
        <Button text={t('online-people.next')} disabled={!online.people.hasNext} onclick={() => runSearch(page + 1)} />
      </div>
    {/if}
  </Card>

  <p class="description">{t('online-people.about')}</p>
</div>

<style>
  .tab { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  .search { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .field { flex: 1 1 200px; min-width: 0; }
  .search > :global(button) { flex: 0 0 auto; min-width: 120px; }
  .list { display: flex; flex-direction: column; margin-inline: -6px; }
  .line { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .pages { display: flex; flex-wrap: wrap; gap: var(--sp-2); margin-top: var(--sp-1); }
  .pages > :global(button) { flex: 1 1 140px; }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); padding-inline: 2px; }
</style>
