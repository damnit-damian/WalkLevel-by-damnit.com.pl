<script lang="ts">
  // Settings of one control mode (docs/texts.md 12.1-12.4) on the "Control" card. Shows the mode
  // chosen in the card switch, which does not have to be active (settings for later).
  import SegmentedControl from '../../lib/ui/segmented-control.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import NumberField from './number-field.svelte';
  import KeyCaptureButton from './key-capture-button.svelte';
  import StepAxis from './step-axis.svelte';
  import WrapRow from './wrap-row.svelte';
  import { t, tl } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { core, live, attempt, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { Direction, KeyIdle, OutputKind, PadIdle, SettingKey, Settings } from '../../lib/contract';

  let { mode }: { mode: Direction } = $props();

  const s = $derived(core.settings);
  const caps = $derived(core.device.caps);
  const kmh = (x: number) => num(x, 1);

  // --- Treadmill ---
  const [outputLabel, outputTexts] = (() => {
    const text = t('settings.walking.keys-in-game');
    const i = text.indexOf(': ');
    return [text.slice(0, i), text.slice(i + 2).split(' / ')];
  })();
  const outputOptions: { value: OutputKind; label: string }[] = [
    { value: 'keys', label: outputTexts[0] },
    { value: 'dry', label: outputTexts[1] },
  ];

  // --- Keyboard: released key and the hold before speeding up (0.6.1) ---
  const releasedOptions: { value: KeyIdle; label: string }[] = [
    { value: 'slow', label: t('settings.keys.released.slow') },
    { value: 'stop', label: t('settings.keys.released.stop') },
  ];
  const holdOptions = [0, 1, 2, 3].map((seconds) => ({
    value: seconds,
    label: seconds === 0 ? t('settings.keys.hold.immediately') : t('settings.keys.hold.seconds', { sekundy: seconds }),
  }));
  /** Description of the "No key" field with "Belt stops": mentions the start-up when the treadmill takes at least 2 s to start. */
  const stopsDescription = $derived(
    caps.startDelayS >= 2
      ? t('settings.keys.none-stops-start-delay', { sekundy: Math.round(caps.startDelayS) })
      : t('settings.keys.none-stops'),
  );

  // --- Gamepad ---
  const countOptions = ([2, 3, 4, 5] as const).map((n) => ({ value: n, label: String(n) }));
  const stickOptions: { value: PadIdle; label: string }[] = [
    { value: 'stop', label: t('settings.pad.released.stop') },
    { value: 'slow', label: t('settings.pad.released.slow') },
    { value: 'zero', label: t('settings.pad.released.zero') },
  ];
  const pad = $derived(live.telemetry?.pad ?? null);
  const padStatus = $derived(pad?.name ? pad.statusText : t('settings.pad.none'));
  /** Label of the released stick when the belt does not run at the first step speed. */
  const released = $derived(
    s.padIdle === 'stop' ? t('settings.pad.released.stop') : s.padIdle === 'zero' ? t('field.kmh', { kmh: kmh(0) }) : undefined,
  );
  const speeds = $derived(s.padSteps.map(([, v], i) => (i === 0 && released ? released : kmh(v))));
  const [padMin, padMax] = $derived(core.statics.padSpeedRange);
  const [trainingMin, trainingMax] = $derived(core.statics.trainingRange);

  const save = <K extends SettingKey>(key: K, v: Settings[K]) => succeeded(api.settingsSet(key, v));
</script>

{#if mode === 'treadmill' || mode === 'keyboard'}
  {@const keys = mode === 'keyboard'}
  <WrapRow>
    <KeyCaptureButton
      role="walk"
      roleName={t(keys ? 'settings.keys.walk-key' : 'settings.walking.walk-key')}
      keyName={s.walkKey.label || s.walkKey.name}
    />
    <KeyCaptureButton
      role="run"
      roleName={t(keys ? 'settings.keys.run-key' : 'settings.walking.run-key')}
      keyName={s.runKey.label || s.runKey.name}
    />
  </WrapRow>
{/if}

{#if mode === 'treadmill'}
  <div class="group">
    <span class="label">{outputLabel}</span>
    <SegmentedControl options={outputOptions} value={s.output} label={outputLabel} onchange={(v) => save('output', v)} />
    <p class="description">{t('settings.walking.keys-in-game-about')}</p>
  </div>
  <NumberField
    title={t('settings.walking.walk-from')}
    value={s.standBelow}
    min={0}
    max={core.statics.maxSpeed - core.statics.thresholdGap}
    onchange={(v) => succeeded(api.thresholdsSet('walk', v))}
  />
  <NumberField
    title={t('settings.walking.run-from')}
    value={s.runOn}
    min={core.statics.thresholdGap}
    max={core.statics.maxSpeed}
    onchange={(v) => succeeded(api.thresholdsSet('run', v))}
  />
  <p class="description">{t('settings.walking.hysteresis', { kmh: kmh(core.statics.hysteresis), klawisz_biegu: s.runKey.name })}</p>
  <Switch
    title={t('settings.walking.quick-stop')}
    description={t('settings.walking.quick-stop-about')}
    checked={s.quickStop}
    onchange={(v) => save('quickStop', v)}
  />
{:else if mode === 'keyboard'}
  <p class="description">{t('settings.keys.about')}</p>
  {@const none = tl('settings.keys.none')}
  {@const walk = tl('settings.keys.walk', { klawisz_chodu: s.walkKey.name })}
  {@const run = tl('settings.keys.run', { klawisz_chodu: s.walkKey.name, klawisz_biegu: s.runKey.name })}
  {@const stops = s.keyIdle === 'stop'}
  <NumberField title={walk[0]} description={walk[1]} value={s.walkSpeed} min={caps.speedMin} max={caps.speedMax} onchange={(v) => save('walkSpeed', v)} />
  <NumberField title={run[0]} description={run[1]} value={s.runSpeed} min={caps.speedMin} max={caps.speedMax} onchange={(v) => save('runSpeed', v)} />
  <div class="group">
    <span class="label">{t('settings.keys.released')}</span>
    <SegmentedControl options={releasedOptions} value={s.keyIdle} label={t('settings.keys.released')} onchange={(v) => save('keyIdle', v)} />
  </div>
  <!-- with "Belt stops" the same field shows a label instead of the number, so the layout height does not change -->
  <NumberField
    title={none[0]}
    description={stops ? stopsDescription : none[1]}
    value={s.idleSpeed}
    min={caps.speedMin}
    max={caps.speedMax}
    fixed={stops ? t('settings.keys.released.stop') : undefined}
    onchange={(v) => save('idleSpeed', v)}
  />
  <div class="group">
    <span class="label">{t('settings.keys.hold')}</span>
    <SegmentedControl options={holdOptions} value={s.keyHoldS} label={t('settings.keys.hold')} onchange={(v) => save('keyHoldS', v)} />
    <p class="description">{t('settings.keys.hold-about')}</p>
  </div>
{:else if mode === 'training'}
  <p class="description">
    {t('settings.training.about', {
      klawisz_wlaczania: s.toggleKey.label,
      klawisz_szybciej: core.settings.fasterKey.label,
      klawisz_wolniej: core.settings.slowerKey.label,
    })}
  </p>
  {#each s.trainingLevels as v, i (i)}
    <NumberField
      title={t('settings.training.level', { poziom: i + 1 })}
      value={v}
      min={trainingMin}
      max={trainingMax}
      onchange={(x) => succeeded(api.trainingSpeedSet(i as 0 | 1 | 2 | 3, x))}
    />
  {/each}
{:else}
  <p class="description pad-status one-line" title={padStatus}>{padStatus}</p>
  <p class="description">{t('settings.pad.ladder-about')}</p>
  <StepAxis
    steps={s.padSteps}
    {speeds}
    stick={pad?.name ? pad.deflection : null}
    minGap={core.statics.padMinGap}
    label={t('settings.pad.ladder-aria')}
    stepLabel={(i, percent) => tl('settings.pad.gear', { stopien: i, procent: percent }).join(', ')}
    onthreshold={(i, at) => attempt(api.padStepSet(i, at, null))}
  />
  <div class="step-count">
    <span class="label">{t('settings.pad.count')}</span>
    <div class="segments">
      <SegmentedControl
        options={countOptions}
        value={s.padSteps.length as 2 | 3 | 4 | 5}
        label={t('settings.pad.count')}
        onchange={(n) => succeeded(api.padStepsCount(n))}
      />
    </div>
  </div>
  <div class="group">
    <span class="label">{t('settings.pad.released')}</span>
    <SegmentedControl options={stickOptions} value={s.padIdle} label={t('settings.pad.released')} onchange={(v) => save('padIdle', v)} />
    {#if caps.startDelayS >= 2 && s.padIdle === 'stop'}
      <p class="description">{t('settings.pad.countdown', { sekundy: Math.round(caps.startDelayS) })}</p>
    {/if}
  </div>
  {#each s.padSteps as [at, v], i (i)}
    {@const name = i === 0 ? [t('settings.pad.gear-released')] : tl('settings.pad.gear', { stopien: i, procent: at })}
    <NumberField
      title={name[0]}
      description={name[1]}
      value={v}
      min={padMin}
      max={padMax}
      fixed={i === 0 ? released : undefined}
      onchange={(x) => succeeded(api.padStepSet(i, null, x))}
    />
  {/each}
{/if}

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .group { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .label { font-size: var(--fs-base); line-height: var(--lh-tight); }
  /* "Number of steps": the label and the switch side by side; in a narrow card the switch drops below */
  .step-count {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  .step-count .label { flex: 1 1 120px; }
  .segments { flex: 1 1 200px; min-width: 0; }
</style>
