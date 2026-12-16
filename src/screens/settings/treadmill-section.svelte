<script lang="ts">
  // Settings > Treadmill: the remembered treadmill, belt start and stop, the simulator, supported
  // models (docs/texts.md 14). The core builds the treadmill description (device.label, two lines).
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import WrapRow from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { core, go, attempt, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';

  const lines = $derived(core.device.label.split('\n'));
</script>

<Card title={t('settings.treadmill.title')}>
  <p class="treadmill" title={core.settings.deviceName || undefined}>
    <span class="model wrap-anywhere" class:none={!core.device.remembered && !core.settings.simulator}>{lines[0]}</span>
    {#if lines[1]}<span class="details">{lines[1]}</span>{/if}
  </p>
  <Switch
    title={t('settings.treadmill.start-stop', { klawisz_wlaczania: core.settings.toggleKey.label })}
    description={t('settings.treadmill.start-stop-about')}
    checked={core.settings.beltControl}
    onchange={(v) => succeeded(api.settingsSet('beltControl', v))}
  />
  <Switch
    title={t('settings.treadmill.simulator')}
    description={t('settings.treadmill.simulator-switch-about', {
      klawisz_szybciej: core.settings.fasterKey.label,
      klawisz_wolniej: core.settings.slowerKey.label,
    })}
    checked={core.settings.simulator}
    onchange={(v) => succeeded(api.settingsSet('simulator', v))}
  />
  <WrapRow>
    <Button text={t('settings.treadmill.models')} title={t('settings.treadmill.models-hint')} onclick={() => go('models')} />
    <Button
      variant="confirm"
      text={t('settings.treadmill.forget')}
      disabled={!core.device.remembered}
      onclick={() => attempt(api.deviceForget())}
    />
  </WrapRow>
</Card>

<style>
  .treadmill { display: flex; flex-direction: column; min-width: 0; line-height: var(--lh-body); }
  .model { font-size: var(--fs-base); }
  .none { font-size: var(--fs-sm); color: var(--text-2); }
  .details { font-size: var(--fs-sm); color: var(--text-2); }
</style>
