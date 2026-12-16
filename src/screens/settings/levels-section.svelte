<script lang="ts">
  // Ustawienia > Poziomy i powiadomienia (docs/texts.md 15).
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import { t } from '../../lib/texts';
  import { stan, wykonaj, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
</script>

<Karta tytul={t('settings.levels.title')}>
  <Przelacznik
    tytul={t('settings.levels.enable')}
    opis={t('settings.levels.enable-about')}
    wlaczony={stan.settings.achievementPopups}
    onzmiana={(v) => succeeded(api.settingsSet('achievementPopups', v))}
  />
  <Przelacznik
    tytul={t('settings.levels.sound')}
    opis={t('settings.levels.sound-about')}
    wlaczony={stan.settings.achievementSound}
    onzmiana={(v) => succeeded(api.settingsSet('achievementSound', v))}
  />
  <Przycisk szeroki napis={t('settings.levels.sample-popup')} onclick={() => wykonaj(api.levelsSamplePopup())} />
</Karta>
