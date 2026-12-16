<script lang="ts">
  // Control card (docs/design.md 9.2, docs/texts.md 8): the game profile with the profile list,
  // the toggle key with its description (control.subtitle), the control switch, the mode tiles
  // and the mode hint (control.hint). The subtitle is one line and the hint always two lines, so
  // a mode change does not change the card height.
  import Card from '../../lib/ui/card.svelte';
  import Icon from '../../lib/ui/icon.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import * as api from '../../lib/api';
  import { core, go, attempt, succeeded } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import ProfileIcon from './profile-icon.svelte';
  import DirectionTiles from './direction-tiles.svelte';
  import Dropdown from './dropdown.svelte';

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const profile = $derived(person?.profiles.find((p) => p.id === core.people.activeProfileId));
  const several = $derived(!!person && person.profiles.length > 1 && core.settings.showProfileSwitch);
  const name = $derived(profile ? t('main.control.profile', { profil: profile.name }) : t('main.control.no-profile'));
  const icon = $derived(profile?.icon ?? { color: core.statics.defaultColor, glyph: core.statics.defaultGlyph, url: null });
  const items = $derived(
    (person?.profiles ?? []).map((p) => ({ id: p.id, title: p.name, active: p.id === core.people.activeProfileId })),
  );

  let listOpen = $state(false);
  let trigger = $state<HTMLButtonElement>();
  // a list opened with the mouse closes without focusing the trigger (report: arrows and Enter
  // from a gamepad mapping program changed the profile in the WalkLevel window); from the
  // keyboard focus returns as usual
  let fromKeyboard = $state(false);
</script>

<Card>
  <div class="header">
    <ProfileIcon {icon} />
    <div class="names">
      {#if several}
        <button
          type="button"
          class="profile"
          bind:this={trigger}
          aria-haspopup="dialog"
          aria-expanded={listOpen}
          aria-label={t('main.control.profile-aria', { profil: name })}
          title={name}
          onclick={(e) => {
            fromKeyboard = e.detail === 0;
            listOpen = !listOpen;
          }}
        >
          <span class="name one-line wrap-anywhere">{name}</span>
          <Icon name="down" size={12} />
        </button>
      {:else}
        <h2 class="name one-line wrap-anywhere" title={name}>{name}</h2>
      {/if}
      <div class="key">
        <button
          type="button"
          class="keycap"
          aria-label={t('main.control.key-aria', { klawisz_wlaczania: core.control.toggleLabel })}
          title={t('main.control.key-hint')}
          onclick={() => go('settings', { category: 'control' })}
        >{core.control.toggleLabel}</button>
        <span class="subtitle one-line" title={core.control.subtitle}>{core.control.subtitle}</span>
      </div>
    </div>
    <Switch
      checked={core.control.enabled}
      label={t('main.control.switch')}
      blurOnClick
      onchange={(on, fromKeyboard) => succeeded(api.controlSet(on, fromKeyboard))}
    />
  </div>

  <DirectionTiles />

  <div class="hint-slot">
    <p class="hint" title={core.control.hint}>{core.control.hint}</p>
  </div>
</Card>

{#if several}
  <Dropdown
    bind:open={listOpen}
    {trigger}
    label={t('main.control.list')}
    {items}
    links={[{ title: t('main.control.manage'), icon: 'settings', onclick: () => go('settings', { category: 'control' }) }]}
    focusOnClose={fromKeyboard}
    onselect={(id, keyboard) => id !== core.people.activeProfileId && attempt(api.profileSwitch(id, 'main', keyboard))}
  >
    {#snippet start(id)}
      {@const p = person?.profiles.find((x) => x.id === id)}
      {#if p}<ProfileIcon icon={p.icon} size={28} />{/if}
    {/snippet}
  </Dropdown>
{/if}

<style>
  .header {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .names { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .profile {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    min-width: 0;
    margin-inline-start: -6px;
    padding: 0 6px;
    border-radius: var(--r-sm);
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .profile:hover { background: var(--surface-2); }
  .profile :global(.icon-glyph) { color: var(--text-2); }
  .name { font-size: var(--fs-lg); font-weight: var(--fw-bold); line-height: var(--lh-tight); overflow-wrap: normal; }
  .key { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .keycap {
    flex: none;
    padding: 1px 8px;
    border: 1px solid var(--control);
    border-bottom-width: 3px;
    border-radius: var(--r-sm);
    background: var(--surface);
    color: var(--text);
    font-size: var(--fs-sm);
    font-weight: var(--fw-bold);
    line-height: var(--lh-body);
    white-space: nowrap;
    transition: background-color var(--t-color) linear;
  }
  .keycap:hover { background: var(--surface-2); }
  .subtitle { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
  /* The hint has a fixed number of lines (2, or 3 in a narrow card: as many as the longest one,
     about dry-run mode, takes), so a mode change does not change the card height. */
  .hint-slot { container-type: inline-size; min-width: 0; --lines: 2; }
  @container (max-width: 459px) {
    .hint { --lines: 3; }
  }
  .hint {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
    overflow: hidden;
    height: calc(var(--lines) * var(--lh-body) * var(--fs-sm));
    font-size: var(--fs-sm);
    color: var(--text-2);
    line-height: var(--lh-body);
  }
</style>
