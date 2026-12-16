<script lang="ts">
  // Main screen (route 'main', docs/design.md 9.2): bar with the name, person and icons -> treadmill
  // status card -> level card -> speed gauge with its caption and the 56 slot (zone chips or the
  // Training bar) -> counter tiles -> control card. A static screen: telemetry (10-20 Hz) changes
  // only the numbers, the arc angle and the active zone; a mode change does not change the layout height.
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import Icon from '../lib/ui/icon.svelte';
  import StatTile from '../lib/ui/stat-tile.svelte';
  import TileGrid from '../lib/ui/tile-grid.svelte';
  import ListRow from '../lib/ui/list-row.svelte';
  import { num } from '../lib/format';
  import { duration, t } from '../lib/texts';
  import { core, live, go, attempt, type ScreenProps, type ScreenRoute } from '../lib/state.svelte';
  import * as api from '../lib/api';
  import { SCREENS } from './registry';
  import Avatar from './main/avatar.svelte';
  import StatusCard from './main/status-card.svelte';
  import LevelCard from './main/level-card.svelte';
  import ControlCard from './main/control-card.svelte';
  import Dropdown from './main/dropdown.svelte';
  import ZoneChips from './main/zone-chips.svelte';
  import SpeedGauge from './main/speed-gauge.svelte';
  import { zoneLayout } from './main/zones';

  let _props: ScreenProps = $props();

  // --- bar ---
  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const severalPeople = $derived(core.people.people.length > 1);
  const update = $derived(core.update.available);
  // Under the name: update progress ("Checking…", "Downloading 0.6.1: 45%") or "Version 0.6.1
  // available" (docs/texts.md 18.1, as in 0.5.x), otherwise the version with the person.
  const updateStatus = $derived(
    core.update.busy || core.update.installing
      ? core.update.status
      : update
        ? core.update.status || t('update.available-short', { new_version: update })
        : '',
  );
  const subtitle = $derived(
    updateStatus ||
      (severalPeople && person
        ? t('app.person-and-version', { person: person.name, version: core.app.version })
        : t('app.version', { version: core.app.version })),
  );
  const personSwitch = $derived(severalPeople && !!person && core.settings.showPersonSwitch);
  const showUpdate = $derived(!!update || core.update.busy);
  // at 420 px the full bar (person + 5 icons) barely fits, so the icons get a bit narrower
  const cramped = $derived(personSwitch && showUpdate && core.account.loggedIn);

  let peopleOpen = $state(false);
  let personButton = $state<HTMLButtonElement>();
  const people = $derived(
    core.people.people.map((o) => ({
      id: o.id,
      title: o.name,
      description: t('main.people.today', { steps: o.todaySteps }),
      active: o.id === core.people.activePersonId,
    })),
  );

  // --- gauge and counters ---
  const layout = $derived(zoneLayout(core.settings, core.statics.maxSpeed));
  const tel = $derived(live.telemetry);
  const mode = $derived(tel?.mode ?? 'offline');
  const active = $derived(tel?.active ?? -1);
  const training = $derived(core.settings.direction === 'training');

  const steps = $derived(tel?.steps == null ? null : num(tel.steps));
  const cadence = $derived(tel?.cadence == null ? null : num(tel.cadence));
  const distance = $derived(tel ? t('main.counter.km', { km: num(tel.distanceKm, 2) }) : null);
  const activeTime = $derived(tel ? duration(tel.activeS) : null);

  // --- browser preview (?screens): a list of all screens under the content ---
  const screenList = !api.inTauri && new URLSearchParams(location.search).has('screens');
  const previewRoutes = (Object.keys(SCREENS) as ScreenRoute[]).filter((x) => x !== 'main');
  function open(route: ScreenRoute) {
    go(route, route === 'profile' ? { profileId: core.people.activeProfileId } : {});
  }
</script>

<Page title={t('app.name')} subtitle={subtitle} home>
  {#snippet actions()}
    <div class="actions" class:cramped>
      {#if personSwitch && person}
        <button
          type="button"
          class="person"
          bind:this={personButton}
          aria-haspopup="dialog"
          aria-expanded={peopleOpen}
          aria-label={t('main.bar.person')}
          title={t('main.bar.person')}
          onclick={() => (peopleOpen = !peopleOpen)}
        >
          <Avatar name={person.name} color={person.color} />
          <Icon name="down" size={12} />
        </button>
      {/if}
      {#if showUpdate}
        <Button
          variant="icon"
          icon="download"
          label={update ? t('main.bar.update-to', { new_version: update }) : t('main.bar.update')}
          disabled={core.update.busy}
          onclick={() => attempt(api.updateCheck(true))}
        />
      {/if}
      <Button variant="icon" icon="report" label={t('main.bar.report')} onclick={() => go('report')} />
      {#if core.account.loggedIn}
        <Button variant="icon" icon="people" label={t('main.bar.online')} onclick={() => go('online')} />
      {/if}
      <Button variant="icon" icon="chart" label={t('main.bar.history')} onclick={() => go('history')} />
      <Button variant="icon" icon="settings" label={t('main.bar.settings')} onclick={() => go('settings')} />
    </div>
  {/snippet}

  <StatusCard />

  {#if core.levels}
    <LevelCard levels={core.levels} />
  {/if}

  <Card>
    <div class="gauge">
      <SpeedGauge {layout} speed={tel?.speedKmh ?? 0} {mode} {active} caption={tel?.caption ?? ''} />
      <p class="caption one-line" title={tel?.caption}>{tel?.caption ?? ''}</p>
      <ZoneChips {training} chips={layout.chips} {active} />
    </div>
  </Card>

  <TileGrid>
    <StatTile title={t('main.counter.steps')} value={steps} />
    <StatTile title={t('main.counter.cadence-short')} label={t('main.counter.cadence')} value={cadence} />
    <StatTile title={t('main.counter.distance')} value={distance} />
    <StatTile title={t('main.counter.time')} value={activeTime} />
  </TileGrid>

  <ControlCard />

  {#if screenList}
    <nav class="preview">
      {#each previewRoutes as route (route)}
        <ListRow title={t(SCREENS[route].name)} description={route} onclick={() => open(route)} />
      {/each}
    </nav>
  {/if}
</Page>

{#if personSwitch}
  <Dropdown
    bind:open={peopleOpen}
    trigger={personButton}
    side="right"
    label={t('main.people.list')}
    items={people}
    links={[
      { title: t('main.people.add'), icon: 'add', onclick: () => go('wizard', { wizardMode: 'add' }) },
      { title: t('main.people.manage'), icon: 'settings', onclick: () => go('settings', { category: 'people' }) },
    ]}
    onselect={(id) => id !== core.people.activePersonId && attempt(api.personSwitch(id))}
  >
    {#snippet start(id)}
      {@const o = core.people.people.find((x) => x.id === id)}
      {#if o}<Avatar name={o.name} color={o.color} />{/if}
    {/snippet}
  </Dropdown>
{/if}

<style>
  .actions { display: flex; align-items: center; min-width: 0; }
  /* the full bar in a narrow window: 40 px icons instead of 44 */
  @media (max-width: 479px) {
    .cramped { --icon-btn: 40px; --control-h: 40px; }
  }
  .person {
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
  .person:hover { background: var(--surface-2); border-color: var(--control); }

  .gauge { display: flex; flex-direction: column; gap: var(--sp-2); min-width: 0; }
  .caption {
    height: 22px;
    font-size: 0.9375rem;
    font-weight: var(--fw-bold);
    line-height: 22px;
    text-align: center;
  }
  .preview { display: flex; flex-direction: column; gap: var(--sp-1); }
</style>
