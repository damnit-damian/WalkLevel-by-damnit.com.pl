<script lang="ts">
  // Screen: Person editing (route 'person', params.personId; without it the selected person).
  // Based on bieznia/gui/ekrany/osoba.py and docs/texts.md 19: the name (saved 500 ms after the last
  // letter and on leaving the field, the dice picks one at random), the person's color, this
  // person's online account, removal (two clicks, not for the last person). Everything saves
  // itself, so the screen has no accent.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import Avatar from './person-edit/avatar.svelte';
  import ColorPalette from './game-profile/color-palette.svelte';
  import SaveStatus from './game-profile/save-status.svelte';
  import * as api from '../lib/api';
  import { go, core, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import { t } from '../lib/texts';
  import type * as K from '../lib/contract';

  let { params, active }: ScreenProps = $props();

  const personId = $derived(params.personId ?? core.people.activePersonId);
  const person = $derived(core.people.people.find((o) => o.id === personId));
  // after removal the last view stays while leaving the screen
  let last = $state<K.Person | null>(null);
  $effect(() => {
    if (person) last = person;
  });
  const view = $derived(person ?? last);
  const selected = $derived(!!view && view.id === core.people.activePersonId);
  const onlyPerson = $derived(core.people.people.length < 2);

  let name = $state('');
  let saveCount = $state(0);
  let busy = $state(false);
  let nameTimer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    if (!active) return;
    const id = personId;
    untrack(() => {
      clearTimeout(nameTimer);
      name = core.people.people.find((o) => o.id === id)?.name ?? '';
    });
  });
  $effect(() => {
    if (active) return;
    untrack(() => void saveName());
  });

  async function update(patch: K.PersonPatch) {
    if (!person) return;
    const ok = await attempt(api.personUpdate(person.id, patch).then(() => true));
    if (ok) saveCount++;
  }

  function nameTyped() {
    clearTimeout(nameTimer);
    nameTimer = setTimeout(saveName, 500);
  }

  async function saveName() {
    clearTimeout(nameTimer);
    const n = name.trim();
    if (person && n && n !== person.name) await update({ name: n });
  }

  // leaving the field: an empty name is not saved, so the saved one comes back (the field does not stay empty)
  async function nameDone() {
    await saveName();
    if (person && !name.trim()) name = person.name;
  }

  async function randomName() {
    const n = await attempt(api.nameRandom());
    if (!n) return;
    name = n;
    await saveName();
  }

  async function selectPerson() {
    if (!person || busy) return;
    busy = true;
    await attempt(api.personSwitch(person.id));
    busy = false;
  }

  async function remove() {
    if (!person || busy) return;
    busy = true;
    const ok = await attempt(api.personRemove(person.id).then(() => true));
    busy = false;
    if (ok) back();
  }
</script>

<Page title={t('person.edit.title')} subtitle={view?.name ?? ''}>
  {#if view}
    <Card title={t('person.edit.name')}>
      <div class="name">
        <Avatar name={name || view.name} color={view.color} />
        <div class="field">
          <TextField
            bind:value={name}
            ariaLabel={t('wizard.name.field')}
            placeholder={t('wizard.name.default')}
            oninput={nameTyped}
            onblur={nameDone}
            onenter={nameDone}
          />
        </div>
        <Button variant="icon" icon="shuffle" label={t('wizard.name.random')} onclick={randomName} />
      </div>
    </Card>

    <Card title={t('person.edit.color')}>
      <ColorPalette value={view.color} label={t('person.edit.color')} onchange={(k) => void update({ color: k })} />
    </Card>

    <SaveStatus count={saveCount} />

    {#if core.app.accountsEnabled}
      <Card title={t('person.edit.account')}>
        <p class="text wrap-anywhere">
          {view.hasAccount
            ? t('person.edit.has-account', { pseudonim: view.accountName ?? '' })
            : t('person.edit.no-account')}
        </p>
        {#if !selected}
          <p class="hint">{t('person.edit.choose-account')}</p>
          <div class="row">
            <Button text={t('person.edit.choose')} disabled={busy} onclick={selectPerson} />
          </div>
        {:else if view.hasAccount}
          <div class="row">
            <Button icon="people" text={t('account.card.open')} onclick={() => go('online')} />
          </div>
        {:else}
          <div class="row">
            <Button text={t('account.card.sign-up')} onclick={() => go('account', { accountMode: 'register' })} />
            <Button text={t('account.card.sign-in')} onclick={() => go('account', { accountMode: 'login' })} />
          </div>
        {/if}
      </Card>
    {/if}

    {#if !onlyPerson}
      <Card>
        <p class="hint">{t('person.edit.remove-about')}</p>
        <div class="row">
          <Button variant="confirm" text={t('person.edit.remove')} disabled={busy} onclick={remove} />
        </div>
      </Card>
    {/if}
  {/if}
</Page>

<style>
  .name { display: flex; align-items: center; gap: var(--sp-3); min-width: 0; }
  .field { flex: 1; min-width: 0; }
  .field :global(input) { text-overflow: ellipsis; }
  .text { line-height: var(--lh-body); }
  .hint { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .row { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .row > :global(*) { flex: 1 1 160px; }
</style>
