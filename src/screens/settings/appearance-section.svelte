<script lang="ts">
  // Settings > Look and window: the game profile color, theme, large text, window, the on-screen
  // button, the friends panel (docs/texts.md 11.1, 16, additions in 0.6.2). The color is saved in
  // the active profile (profile_update).
  import Card from '../../lib/ui/card.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import SegmentedControl from '../../lib/ui/segmented-control.svelte';
  import ColorPalette from './color-palette.svelte';
  import { t, splitTitle } from '../../lib/texts';
  import { core, ui, attempt, succeeded } from '../../lib/state.svelte';
  import { resolveTheme, applyTheme } from '../../lib/theme';
  import * as api from '../../lib/api';
  import { setPanel } from '../../lib/friends-panel.svelte';
  import type { PanelSide, SettingKey, ThemeChoice } from '../../lib/contract';

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const profile = $derived(person?.profiles.find((p) => p.id === core.people.activeProfileId));
  const color = $derived(splitTitle(t('settings.appearance.color', { profile: profile?.name ?? '' })));

  const themes: { value: ThemeChoice; label: string }[] = [
    { value: 'system', label: t('settings.appearance.theme.system') },
    { value: 'light', label: t('settings.appearance.theme.light') },
    { value: 'dark', label: t('settings.appearance.theme.dark') },
  ];
  const sides: { value: PanelSide; label: string }[] = [
    { value: 'left', label: t('settings.appearance.panel-side.left') },
    { value: 'right', label: t('settings.appearance.panel-side.right') },
  ];
  const SWITCHES = [
    ['largeText', 'settings.appearance.large-text', 'settings.appearance.large-text-about'],
    ['alwaysOnTop', 'settings.appearance.on-top', 'settings.appearance.on-top-about'],
    ['floatingButton', 'settings.appearance.button', 'settings.appearance.button-about'],
    ['showPersonSwitch', 'settings.appearance.person-switch', 'settings.appearance.person-switch-about'],
  ] as const satisfies ReadonlyArray<readonly [SettingKey, string, string]>;
</script>

<Card title={t('settings.appearance.title')}>
  {#if profile}
    <div class="group">
      <span class="label">{color.title}</span>
      {#if color.subtitle}<span class="description wrap-anywhere">{color.subtitle}</span>{/if}
      <ColorPalette
        palette={core.statics.palette}
        selected={profile.color}
        fromIcon={profile.iconColor}
        label={t('color.aria', { color: profile.color })}
        onselect={(k) => attempt(api.profileUpdate(profile.id, { color: k }))}
      />
    </div>
  {/if}
  <div class="group">
    <span class="label">{t('settings.appearance.theme')}</span>
    <SegmentedControl
      options={themes}
      value={core.settings.theme}
      label={t('settings.appearance.theme')}
      onchange={(v) => {
        // at once, without waiting for the core (saving runs in the background, the core comes back with the same theme)
        applyTheme(resolveTheme(v, ui.systemDark));
        void attempt(api.settingsSet('theme', v));
      }}
    />
  </div>
  {#each SWITCHES as [key, title, about] (key)}
    <Switch
      title={t(title)}
      description={t(about)}
      checked={core.settings[key]}
      onchange={(v) => succeeded(api.settingsSet(key, v))}
    />
  {/each}
  <!-- friends panel (0.6.2): on/off, side, notification (off by default) -->
  <Switch
    title={t('settings.appearance.panel')}
    description={t('settings.appearance.panel-about')}
    checked={core.settings.friendsPanel}
    onchange={(v) => setPanel('friendsPanel', v)}
  />
  {#if core.settings.friendsPanel}
    <div class="group">
      <span class="label">{t('settings.appearance.panel-side')}</span>
      <SegmentedControl
        options={sides}
        value={core.settings.friendsPanelSide}
        label={t('settings.appearance.panel-side')}
        onchange={(v) => succeeded(api.settingsSet('friendsPanelSide', v))}
      />
    </div>
    <Switch
      title={t('settings.appearance.panel-notify')}
      description={t('settings.appearance.panel-notify-about')}
      checked={core.settings.friendsNotify}
      onchange={(v) => succeeded(api.settingsSet('friendsNotify', v))}
    />
  {/if}
</Card>

<style>
  .group { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .label { font-size: var(--fs-base); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-tight); }
</style>
