<script lang="ts">
  // Ustawienia > Pomoc i diagnostyka: zgłoś problem, dziennik, nagrywanie, aktualizacje i
  // informacje o aplikacji (docs/texts.md 18). „Zgłoś problem…” to zwykły przycisk (bez akcentu).
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import Rzad from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { stan, idz, wykonaj, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { LinkKind } from '../../lib/contract';

  const LINKI: [LinkKind, 'app.link.website' | 'app.link.privacy' | 'app.link.code'][] = [
    ['strona', 'app.link.website'],
    ['prywatnosc', 'app.link.privacy'],
    ['kod', 'app.link.code'],
  ];
  const stanAktualizacji = $derived(
    stan.update.status ||
      (stan.update.available ? t('update.available', { nowa_wersja: stan.update.available }) : ''),
  );
</script>

<Karta tytul={t('settings.help.title')}>
  <Przycisk szeroki ikona="zglos" napis={t('settings.help.report')} onclick={() => idz('report')} />
  <Przelacznik
    tytul={t('settings.help.bt-logs')}
    opis={t('settings.help.bt-logs-about')}
    wlaczony={stan.settings.detailedLogs}
    onzmiana={(v) => succeeded(api.settingsSet('detailedLogs', v))}
  />
  <Przelacznik
    tytul={t('settings.help.recording')}
    opis={t('settings.help.recording-about')}
    wlaczony={stan.settings.record}
    onzmiana={(v) => succeeded(api.settingsSet('record', v))}
  />
  <Rzad>
    <Przycisk napis={t('settings.help.log')} onclick={() => idz('log')} />
    <Przycisk napis={t('settings.help.logs-folder')} onclick={() => wykonaj(api.openFolder('logi'))} />
  </Rzad>
</Karta>

<Karta tytul={t('settings.help.updates-title')}>
  {#if stanAktualizacji}<p class="opis" aria-live="polite">{stanAktualizacji}</p>{/if}
  <Przycisk
    szeroki
    napis={t('settings.help.check')}
    disabled={stan.update.busy || !stan.app.installed}
    title={stan.app.installed ? undefined : t('main.bar.update-unavailable')}
    onclick={() => wykonaj(api.updateCheck(false))}
  />
  <p class="o-aplikacji">{t('app.about-app', { wersja: stan.app.version, autor: stan.statics.author })}</p>
  <p class="o-aplikacji">{t('settings.help.credits')}</p>
  <div class="linki">
    {#each LINKI as [rodzaj, klucz] (rodzaj)}
      <Przycisk wariant="link" napis={t(klucz)} onclick={() => wykonaj(api.openLink(rodzaj))} />
    {/each}
  </div>
</Karta>

<style>
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .o-aplikacji { font-size: var(--fs-sm); color: var(--text-2); overflow-wrap: anywhere; }
  .linki { display: flex; flex-wrap: wrap; column-gap: var(--sp-5); min-width: 0; margin-block: -8px -6px; }
</style>
