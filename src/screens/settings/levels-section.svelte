<script lang="ts">
  // Settings > Levels and notifications (docs/texts.md 15).
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import { t } from '../../lib/texts';
  import { core, attempt, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
</script>

<Card title={t('settings.levels.title')}>
  <Switch
    title={t('settings.levels.enable')}
    description={t('settings.levels.enable-about')}
    checked={core.settings.achievementPopups}
    onchange={(v) => succeeded(api.settingsSet('achievementPopups', v))}
  />
  <Switch
    title={t('settings.levels.sound')}
    description={t('settings.levels.sound-about')}
    checked={core.settings.achievementSound}
    onchange={(v) => succeeded(api.settingsSet('achievementSound', v))}
  />
  <Button wide text={t('settings.levels.sample-popup')} onclick={() => attempt(api.levelsSamplePopup())} />
</Card>
