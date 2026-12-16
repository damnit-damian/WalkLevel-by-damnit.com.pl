<script lang="ts">
  // Screen: Choose a treadmill (route 'devices'), docs/texts.md 4.2. Scan results from
  // core.device: treadmills, other devices, tips for an empty list, the simulator.
  // "Search again" sits at the top: results appear under it, so the button does not move away.
  // Accent: "Search again".
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import ListRow from '../lib/ui/list-row.svelte';
  import { t, type TextKey } from '../lib/texts';
  import * as api from '../lib/api';
  import { go, core, attempt, type ScreenProps, succeeded } from '../lib/state.svelte';
  import type { FoundDevice } from '../lib/contract';

  let _props: ScreenProps = $props();

  const d = $derived(core.device);
  const treadmills = $derived(d.devices.filter((u) => u.treadmill));
  const others = $derived(d.devices.filter((u) => !u.treadmill).slice(0, 12));

  /** Thresholds from docs/texts.md 0.3: >= -60 strong, -61…-75 medium, < -75 weak. */
  const signal = (rssi: number) =>
    t(rssi >= -60 ? 'treadmill.signal.strong' : rssi >= -75 ? 'treadmill.signal.medium' : 'treadmill.signal.weak');
  const deviceName = (u: FoundDevice) => u.name || t('treadmill.list.unnamed');
  const remembered = (u: FoundDevice) => d.remembered && u.address === core.settings.deviceAddress;

  function treadmillCaption(u: FoundDevice) {
    const model = u.model && u.model !== u.name ? u.model : t('treadmill.list.treadmill-generic');
    const values = { model, sygnal: signal(u.rssi) };
    return remembered(u) ? t('treadmill.list.yours-caption', values) : t('treadmill.list.treadmill-caption', values);
  }

  async function connect(u: FoundDevice) {
    const ok = await attempt(api.deviceConnect(u.address, u.name).then(() => true));
    if (ok) go('main');
  }

  const emptyKey = $derived(d.bluetoothOff ? 'treadmill.list.bt-off' : 'treadmill.list.none');
  const steps = $derived(
    (d.bluetoothOff ? ['step-1', 'step-2', 'step-3'] : ['step-1', 'step-2', 'step-3', 'step-4']).map((k) => `${emptyKey}.${k}` as TextKey),
  );
</script>

<Page title={t('treadmill.list.title')} subtitle={d.scanText}>
  <Button
    variant="primary"
    text={t('treadmill.list.search-again')}
    wide
    disabled={d.scanning}
    onclick={() => void attempt(api.deviceScan())}
  />

  {#if d.scanning}
    <div class="searching" role="status">
      <span class="dot" aria-hidden="true"></span>
      <span>{t('main.status.scanning.subtitle')}</span>
    </div>
  {:else}
    {#if treadmills.length}
      <ul class="list">
        {#each treadmills as u (u.address)}
          <li>
            <ListRow
              title={deviceName(u)}
              description={treadmillCaption(u)}
              icon="treadmill"
              selected={remembered(u)}
              onclick={() => void connect(u)}
            />
          </li>
        {/each}
      </ul>
    {:else}
      <Card title={t(`${emptyKey}.title` as TextKey)}>
        <ol class="steps">
          {#each steps as k (k)}
            <li>{t(k)}</li>
          {/each}
        </ol>
      </Card>
    {/if}

    {#if others.length}
      <h2 class="heading">{t('treadmill.list.others-heading')}</h2>
      <ul class="list">
        {#each others as u (u.address)}
          <li>
            <ListRow
              title={deviceName(u)}
              description={t('treadmill.list.others-caption', { sygnal: signal(u.rssi) })}
              icon="bluetooth"
              onclick={() => void connect(u)}
            />
          </li>
        {/each}
      </ul>
    {/if}
  {/if}

  <Card>
    <Switch
      title={t('settings.treadmill.simulator')}
      description={t('settings.treadmill.simulator-switch-about', {
        klawisz_szybciej: core.settings.fasterKey.label,
        klawisz_wolniej: core.settings.slowerKey.label,
      })}
      checked={core.settings.simulator}
      onchange={(v) => succeeded(api.settingsSet('simulator', v))}
    />
  </Card>
</Page>

<style>
  .list { display: flex; flex-direction: column; gap: var(--sp-2); }
  .heading {
    margin-top: var(--sp-2);
    font-size: var(--fs-base);
    font-weight: var(--fw-bold);
  }
  .steps {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
    font-size: var(--fs-md);
    color: var(--text-2);
  }
  .searching {
    display: flex;
    align-items: flex-start;
    gap: var(--sp-3);
    min-height: var(--row-h);
    padding: 8px 12px;
    font-size: var(--fs-md);
    color: var(--text-2);
  }
  .dot {
    width: 10px;
    height: 10px;
    flex: none;
    margin-top: calc((1lh - 10px) / 2);   /* middle of the first line */
    border-radius: var(--r-round);
    background: var(--status-busy);
    animation: wl-pulse 1000ms var(--ease-smooth) infinite;
  }
</style>
