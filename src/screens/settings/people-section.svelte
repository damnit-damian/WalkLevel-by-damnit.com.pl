<script lang="ts">
  // Settings > Account and people: the list of people (choose, edit, add) and the online account
  // card of the chosen person (docs/texts.md 10, 22.1).
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import SelectRow from './select-row.svelte';
  import AddRow from './add-row.svelte';
  import Avatar from './avatar.svelte';
  import WrapRow from './wrap-row.svelte';
  import { t, splitTitle } from '../../lib/texts';
  import { core, go, attempt, NEW_PERSON_ID } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { Person } from '../../lib/contract';

  const people = $derived(core.people.people);
  const active = $derived(people.find((o) => o.id === core.people.activePersonId));
  const card = $derived(splitTitle(t('account.card.title', { person: active?.name ?? '' })));

  function describe(o: Person) {
    const values = { count: o.profiles.length, steps: o.todaySteps, nickname: o.accountName ?? '' };
    return o.hasAccount && o.accountName ? t('settings.people.row', values) : t('settings.people.row-no-account', values);
  }
</script>

<Card title={t('settings.people.title')}>
  <p class="description">{t('settings.people.about')}</p>
  {#each people as o (o.id)}
    <SelectRow
      title={o.name}
      description={describe(o)}
      selected={o.id === core.people.activePersonId}
      editLabel={t('settings.people.edit', { person: o.name })}
      onselect={() => o.id !== core.people.activePersonId && attempt(api.personSwitch(o.id))}
      onedit={() => go('person', { personId: o.id })}
    >
      {#snippet start()}<Avatar name={o.name} color={o.color} />{/snippet}
    </SelectRow>
  {/each}
  <AddRow text={t('settings.people.add')} onclick={() => go('wizard', { wizardMode: 'add' })} />
  {#if core.account.enabled}
    <AddRow
      text={t('settings.people.add-with-account')}
      onclick={() => go('account', { accountMode: 'login', personId: NEW_PERSON_ID })}
    />
  {/if}
</Card>

{#if core.account.enabled}
  <Card title={card.title} subtitle={card.subtitle}>
    {#if core.account.loggedIn}
      <div class="account">
        <span class="nickname wrap-anywhere">{core.account.name}</span>
        <span class="description wrap-anywhere">{core.account.email}</span>
      </div>
      {#if !core.account.verified}<p class="description">{t('account.email.unconfirmed')}</p>{/if}
      <Button wide text={t('account.card.open')} onclick={() => go('online')} />
    {:else}
      <p class="description">{t('account.card.about')}</p>
      <WrapRow>
        <Button text={t('account.card.sign-up')} onclick={() => go('account', { accountMode: 'register' })} />
        <Button text={t('account.card.sign-in')} onclick={() => go('account', { accountMode: 'login' })} />
      </WrapRow>
    {/if}
  </Card>
{/if}

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .account { display: flex; flex-direction: column; min-width: 0; }
  .nickname { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
</style>
