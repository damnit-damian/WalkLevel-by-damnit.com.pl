<script module lang="ts">
  const remembered: { open?: Record<string, boolean> } = {};
</script>

<script lang="ts">
  // Screen: Settings (route 'settings'), docs/design.md 8.5, 9.3; docs/texts.md 9-18.
  // An accordion of 8 categories: they open independently, the clicked header stays in place
  // (only what is under it changes), no automatic scrolling. The values next to the headers are
  // computed live from the state. Open categories stay open after coming back (the screen is
  // mounted once). No accent.
  import Page from '../lib/ui/page.svelte';
  import AccordionHeader from '../lib/ui/accordion-header.svelte';
  import type { IconName } from '../lib/ui/icon.svelte';
  import PeopleSection from './settings/people-section.svelte';
  import ControlSection from './settings/control-section.svelte';
  import TreadmillSection from './settings/treadmill-section.svelte';
  import LevelsSection from './settings/levels-section.svelte';
  import AppearanceSection from './settings/appearance-section.svelte';
  import LanguageSection from './settings/language-section.svelte';
  import DataSection from './settings/data-section.svelte';
  import HelpSection from './settings/help-section.svelte';
  import { t, tl, type TextKey } from '../lib/texts';
  import { language } from '../lib/i18n.svelte';
  import { core, type ScreenProps } from '../lib/state.svelte';
  import * as api from '../lib/api';

  let { params, active }: ScreenProps = $props();

  type Category = 'people' | 'control' | 'treadmill' | 'levels' | 'appearance' | 'language' | 'data' | 'help';
  interface CategoryInfo {
    key: Category;
    icon: IconName;
    name: TextKey;
    about: TextKey;
  }
  const CATEGORIES: CategoryInfo[] = [
    { key: 'people', icon: 'account', name: 'settings.category.people.name', about: 'settings.category.people.about' },
    { key: 'control', icon: 'pad', name: 'settings.category.control.name', about: 'settings.category.control.about' },
    { key: 'treadmill', icon: 'treadmill', name: 'settings.category.treadmill.name', about: 'settings.category.treadmill.about' },
    { key: 'levels', icon: 'star', name: 'settings.category.levels.name', about: 'settings.category.levels.about' },
    { key: 'appearance', icon: 'appearance', name: 'settings.category.appearance.name', about: 'settings.category.appearance.about' },
    { key: 'language', icon: 'language', name: 'language.category.name', about: 'language.category.about' },
    { key: 'data', icon: 'data', name: 'settings.category.data.name', about: 'settings.category.data.about' },
    { key: 'help', icon: 'help', name: 'settings.category.help.name', about: 'settings.category.help.about' },
  ];

  /**
   * Browser preview (mock core, screenshot test): `?open=people,help` or `?open=all`; the mock
   * scenarios `settings*` open every category, `category-<key>` only one (e.g.
   * `category-language`). In the app all are collapsed.
   */
  function initial(): Record<Category, boolean> {
    const result = Object.fromEntries(CATEGORIES.map((k) => [k.key, false])) as Record<Category, boolean>;
    if (api.inTauri) return result;
    const p = new URLSearchParams(location.search);
    const scenario = p.get('scenario') ?? '';
    const list =
      p.get('open') ??
      (scenario.startsWith('settings') ? 'all' : scenario.startsWith('category-') ? scenario.slice(9) : '');
    for (const k of CATEGORIES) result[k.key] = list === 'all' || list.split(',').includes(k.key);
    return result;
  }
  // open categories survive the views being rebuilt after a language change (App.svelte {#key})
  const open = $state<Record<Category, boolean>>(remembered.open ?? initial());
  $effect(() => {
    remembered.open = { ...open };
  });
  // Coming from a link ("Manage game profiles", the toggle key on the main screen) expands the
  // given category; the others stay as they were.
  $effect(() => {
    if (active && params.category) open[params.category] = true;
  });

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const profile = $derived(person?.profiles.find((p) => p.id === core.people.activeProfileId));
  const theme = $derived.by(() => {
    const [system, light, dark] = tl('settings.value.theme');
    return { system, light, dark }[core.settings.theme];
  });
  const treadmill = $derived(
    core.settings.simulator
      ? t('settings.value.treadmill-simulator')
      : !core.device.remembered
        ? t('settings.value.treadmill-none')
        : t('settings.value.treadmill', {
            model: core.device.device?.model || core.device.label.split('\n')[0] || core.settings.deviceName,
          }),
  );
  // Someone who picked an unfamiliar language by mistake finds the category by the English word:
  // the suffix adds the code, not a translation, so no language pack can lose it (docs/i18n.md).
  const languageTitle = $derived.by(() => {
    const name = t('language.category.name');
    return language.code.split('-')[0] === 'en' || name === 'Language' ? name : `${name} · Language`;
  });
  // the chosen language goes in the description, not the value: the description is shown below
  // 440 px too, the value disappears there
  const chosenLanguage = $derived(core.language.languages.find((l) => l.code === core.language.chosen)?.name ?? core.language.chosen);
  const values = $derived<Record<Category, string | undefined>>({
    people: !person
      ? undefined
      : core.account.loggedIn && core.account.name
        ? t('settings.value.people', { osoba: person.name, pseudonim: core.account.name })
        : person.name,
    control: t('settings.value.control', {
      profil: profile?.name ?? '',
      tryb: core.statics.modeNames[core.settings.direction],
      klawisz_wlaczania: core.settings.toggleKey.label,
    }),
    treadmill,
    levels: t(core.settings.achievementPopups ? 'settings.value.levels-on' : 'settings.value.levels-off'),
    appearance: theme,
    language: undefined,
    data: undefined,
    help: t('settings.value.help', { wersja: core.app.version }),
  });
</script>

<Page title={t('settings.title')}>
  <div class="categories">
    {#each CATEGORIES as k (k.key)}
      <AccordionHeader
        icon={k.icon}
        title={k.key === 'language' ? languageTitle : t(k.name)}
        description={k.key === 'language' ? t(k.about, { jezyk: chosenLanguage }) : t(k.about)}
        value={values[k.key]}
        bind:open={open[k.key]}
      >
        {#if k.key === 'people'}
          <PeopleSection />
        {:else if k.key === 'control'}
          <ControlSection />
        {:else if k.key === 'treadmill'}
          <TreadmillSection />
        {:else if k.key === 'levels'}
          <LevelsSection />
        {:else if k.key === 'appearance'}
          <AppearanceSection />
        {:else if k.key === 'language'}
          <LanguageSection />
        {:else if k.key === 'data'}
          <DataSection />
        {:else}
          <HelpSection />
        {/if}
      </AccordionHeader>
    {/each}
  </div>
</Page>

<style>
  .categories { display: flex; flex-direction: column; gap: var(--sp-3); min-width: 0; }
</style>
