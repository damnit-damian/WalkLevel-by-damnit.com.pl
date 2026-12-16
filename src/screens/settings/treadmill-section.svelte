<script lang="ts">
  // Ustawienia > Bieżnia: zapamiętana bieżnia, start i stop taśmy, symulator, obsługiwane modele
  // (docs/texts.md 14). Opis bieżni liczy rdzeń (device.label, dwie linie).
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import Rzad from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { stan, idz, wykonaj, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';

  const linie = $derived(stan.device.label.split('\n'));
</script>

<Karta tytul={t('settings.treadmill.title')}>
  <p class="bieznia" title={stan.settings.deviceName || undefined}>
    <span class="model dane" class:brak={!stan.device.remembered && !stan.settings.simulator}>{linie[0]}</span>
    {#if linie[1]}<span class="szczegoly">{linie[1]}</span>{/if}
  </p>
  <Przelacznik
    tytul={t('settings.treadmill.start-stop', { klawisz_wlaczania: stan.settings.toggleKey.label })}
    opis={t('settings.treadmill.start-stop-about')}
    wlaczony={stan.settings.beltControl}
    onzmiana={(v) => succeeded(api.settingsSet('beltControl', v))}
  />
  <Przelacznik
    tytul={t('settings.treadmill.simulator')}
    opis={t('settings.treadmill.simulator-switch-about', {
      klawisz_szybciej: stan.settings.fasterKey.label,
      klawisz_wolniej: stan.settings.slowerKey.label,
    })}
    wlaczony={stan.settings.simulator}
    onzmiana={(v) => succeeded(api.settingsSet('simulator', v))}
  />
  <Rzad>
    <Przycisk napis={t('settings.treadmill.models')} title={t('settings.treadmill.models-hint')} onclick={() => idz('models')} />
    <Przycisk
      wariant="potwierdz"
      napis={t('settings.treadmill.forget')}
      disabled={!stan.device.remembered}
      onclick={() => wykonaj(api.deviceForget())}
    />
  </Rzad>
</Karta>

<style>
  .bieznia { display: flex; flex-direction: column; min-width: 0; line-height: var(--lh-body); }
  .model { font-size: var(--fs-base); }
  .brak { font-size: var(--fs-sm); color: var(--text-2); }
  .szczegoly { font-size: var(--fs-sm); color: var(--text-2); }
</style>
