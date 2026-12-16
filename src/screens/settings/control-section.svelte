<script lang="ts">
  // Settings > Games and control: game profiles, control (the mode switch + settings of the chosen
  // mode), the toggle key, faster/slower keys (docs/texts.md 11-13). Changing the previewed mode
  // changes only the control card; what is under it slides with FLIP (no jump). A shortcut that
  // types a character or shares a key with another shortcut or with the walk/run key of a game
  // profile gets the warnings from the core under its button (typingWarning, collisionWarning,
  // docs/design.md 8.14) in one block.
  import { untrack } from 'svelte';
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import SegmentedControl from '../../lib/ui/segmented-control.svelte';
  import SelectRow from './select-row.svelte';
  import AddRow from './add-row.svelte';
  import ProfileIcon from './profile-icon.svelte';
  import KeyCaptureButton from './key-capture-button.svelte';
  import DirectionSettings from './direction-settings.svelte';
  import WrapRow from './wrap-row.svelte';
  import Icon from '../../lib/ui/icon.svelte';
  import { flip } from './flip';
  import { t, splitTitle } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { core, go, attempt, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { Direction, GameProfile, KeyBinding } from '../../lib/contract';

  const MODES: Direction[] = ['keyboard', 'gamepad', 'treadmill', 'training'];
  const kmh = (x: number) => num(x, 1);

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const profile = $derived(person?.profiles.find((p) => p.id === core.people.activeProfileId));
  const profilesCard = $derived(splitTitle(t('settings.profiles.title', { osoba: person?.name ?? '' })));
  const controlCard = $derived(splitTitle(t('settings.control.title', { profil: profile?.name ?? '' })));
  const active = $derived(core.settings.direction);
  const names = $derived(core.statics.modeNames);

  /** The mode whose settings the card shows (the active one by default; after a mode change, the new one). */
  let shown = $state<Direction>(untrack(() => core.settings.direction));
  $effect(() => {
    const d = active;
    untrack(() => (shown = d));
  });
  let body = $state<HTMLElement>();
  const options = $derived(
    MODES.map((d) => ({ value: d, label: names[d], active: d === active, title: d === active ? t('settings.control.active-mode') : undefined })),
  );

  function summary(p: GameProfile) {
    const z = p.summary;
    switch (z.direction) {
      case 'gamepad':
        return t('settings.profiles.summary.pad', { liczba: z.padStepCount, kmh: kmh(z.padMaxKmh) });
      case 'keyboard':
        return t('settings.profiles.summary.keys', { kmh: kmh(z.walkSpeed), kmh_bieg: kmh(z.runSpeed) });
      case 'training':
        return t('settings.profiles.summary.training', { min_kmh: kmh(z.trainingMin), max_kmh: kmh(z.trainingMax) });
      default:
        return t('settings.profiles.summary.walking', { kmh: kmh(z.standBelow) });
    }
  }

  // --- gamepad button ---
  const padText = $derived(
    core.control.padCapturing
      ? t('settings.toggle.pad-waiting')
      : core.settings.togglePad && core.control.padButtonLabel
        ? t('key.button', { rola: t('settings.toggle.pad-role'), klawisz: core.control.padButtonLabel })
        : t('settings.toggle.pad-assign'),
  );
  const padTexts = $derived([
    ...new Set([padText, t('settings.toggle.pad-waiting'), t('settings.toggle.pad-assign')]),
  ]);
</script>

{#snippet warning(k: KeyBinding, role?: string)}
  {@const texts = [k.typingWarning, k.collisionWarning].filter(Boolean)}
  {#if texts.length}
    <p class="warning" role="status">
      <span class="warning-icon"><Icon name="warning" size={16} /></span>
      <span class="texts">
        {#each texts as text, i (i)}
          <span class="text">{i === 0 && role ? t('key.button', { rola: role, klawisz: text }) : text}</span>
        {/each}
      </span>
    </p>
  {/if}
{/snippet}

<Card title={profilesCard.title} subtitle={profilesCard.subtitle}>
  <p class="description">{t('settings.profiles.about')}</p>
  {#each person?.profiles ?? [] as p (p.id)}
    <SelectRow
      title={p.name}
      description={summary(p)}
      selected={p.id === core.people.activeProfileId}
      editLabel={t('common.edit-what', { nazwa: p.name })}
      onselect={() => p.id !== core.people.activeProfileId && attempt(api.profileSwitch(p.id, 'settings'))}
      onedit={() => go('profile', { profileId: p.id })}
    >
      {#snippet start()}<ProfileIcon icon={p.icon} />{/snippet}
    </SelectRow>
  {/each}
  <AddRow text={t('settings.profiles.new')} onclick={() => go('profileNew')} />
</Card>

<Card title={controlCard.title} subtitle={controlCard.subtitle}>
  <SegmentedControl
    {options}
    value={shown}
    label={t('settings.control.choice')}
    onchange={(d) => flip(body, () => (shown = d))}
  />
  <div class="body" bind:this={body}>
    <div class="mode-status">
      {#if shown === active}
        <p class="description">{t('settings.control.active')}</p>
      {:else}
        <p class="description">{t('settings.control.inactive', { tryb_aktywny: names[active], tryb: names[shown] })}</p>
        <span class="switch-to">
          <Button
            text={t('settings.control.enable-mode', { tryb: names[shown] })}
            onclick={() => attempt(api.settingsSet('direction', shown))}
          />
        </span>
      {/if}
    </div>
    {#key shown}
      <div class="mode">
        <DirectionSettings mode={shown} />
      </div>
    {/key}
  </div>
</Card>

<Card title={t('settings.toggle.title')}>
  <p class="description">{t('settings.toggle.about')}</p>
  <KeyCaptureButton role="toggle" roleName={t('settings.toggle.role')} keyName={core.settings.toggleKey.label} combinations />
  {@render warning(core.settings.toggleKey)}
  <p class="description">{t('settings.toggle.pad-heading')}</p>
  <WrapRow>
    <Button
      text={padText}
      texts={padTexts}
      title={t('settings.toggle.pad-hint')}
      onclick={() => attempt(core.control.padCapturing ? api.padCaptureCancel() : api.padCaptureStart())}
    />
    {#if core.settings.togglePad}
      <span class="narrow">
        <Button text={t('settings.toggle.pad-remove')} onclick={() => attempt(api.settingsSet('togglePad', ''))} />
      </span>
    {/if}
  </WrapRow>
  <Switch
    title={t('settings.toggle.profile-switch')}
    description={t('settings.toggle.profile-switch-about')}
    checked={core.settings.showProfileSwitch}
    onchange={(v) => succeeded(api.settingsSet('showProfileSwitch', v))}
  />
</Card>

<Card title={t('settings.pace.title')}>
  <p class="description">{t('settings.pace.about')}</p>
  <WrapRow>
    <KeyCaptureButton role="faster" roleName={t('settings.pace.faster')} keyName={core.settings.fasterKey.label} combinations />
    <KeyCaptureButton role="slower" roleName={t('settings.pace.slower')} keyName={core.settings.slowerKey.label} combinations />
  </WrapRow>
  {#each [[t('settings.pace.faster'), core.settings.fasterKey], [t('settings.pace.slower'), core.settings.slowerKey]] as const as [role, k] (role)}
    {@render warning(k, role)}
  {/each}
</Card>

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .warning {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr);
    gap: var(--sp-2);
    align-items: start;
    font-size: var(--fs-sm);
    line-height: var(--lh-body);
    overflow-wrap: anywhere;
  }
  .warning .warning-icon { padding-top: 2px; color: var(--danger); }
  .warning .texts { display: flex; flex-direction: column; gap: var(--sp-1); min-width: 0; }
  .body { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
  /* The same height with the "Switch to …" button and without it; the button drops under the text */
  .mode-status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-height: var(--control-h);
    min-width: 0;
  }
  .mode-status .description { flex: 1 1 200px; min-width: 0; }
  .switch-to { flex: 0 1 auto; min-width: 0; max-width: 100%; display: flex; }
  .mode {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
    animation: wl-expand var(--t-in) var(--ease-enter);
  }
</style>
