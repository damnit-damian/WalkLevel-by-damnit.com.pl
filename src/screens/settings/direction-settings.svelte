<script lang="ts">
  // Ustawienia jednego trybu sterowania (docs/texts.md 12.1-12.4) na karcie „Sterowanie”.
  // Pokazuje tryb wybrany w przełączniku karty - nie musi być aktywny (ustawienia na później).
  import Segmentowy from '../../lib/ui/segmented-control.svelte';
  import Przelacznik from '../../lib/ui/switch.svelte';
  import PoleLiczby from './number-field.svelte';
  import PrzyciskKlawisza from './key-capture-button.svelte';
  import OsStopni from './step-axis.svelte';
  import Rzad from './wrap-row.svelte';
  import { t, tl } from '../../lib/texts';
  import { liczba } from '../../lib/format';
  import { stan, zywo, wykonaj, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { Direction, KeyIdle, OutputKind, PadIdle, SettingKey, Settings } from '../../lib/contract';

  let { tryb }: { tryb: Direction } = $props();

  const s = $derived(stan.settings);
  const caps = $derived(stan.device.caps);
  const kmh = (x: number) => liczba(x, 1);

  // --- Chodzenie ---
  const [etykietaWyjscia, napisyWyjscia] = (() => {
    const tekst = t('settings.walking.keys-in-game');
    const i = tekst.indexOf(': ');
    return [tekst.slice(0, i), tekst.slice(i + 2).split(' / ')];
  })();
  const opcjeWyjscia: { wartosc: OutputKind; napis: string }[] = [
    { wartosc: 'keys', napis: napisyWyjscia[0] },
    { wartosc: 'dry', napis: napisyWyjscia[1] },
  ];

  // --- Klawisze: puszczony klawisz i przytrzymanie przed przyspieszeniem (0.6.1) ---
  const opcjePuszczonego: { wartosc: KeyIdle; napis: string }[] = [
    { wartosc: 'slow', napis: t('settings.keys.released.slow') },
    { wartosc: 'stop', napis: t('settings.keys.released.stop') },
  ];
  const opcjePrzytrzymania = [0, 1, 2, 3].map((sekundy) => ({
    wartosc: sekundy,
    napis: sekundy === 0 ? t('settings.keys.hold.immediately') : t('settings.keys.hold.seconds', { sekundy }),
  }));
  /** Opis pola „Bez klawisza” przy „Taśma staje”: z rozruchem, gdy bieżnia rusza co najmniej 2 s. */
  const opisStoi = $derived(
    caps.startDelayS >= 2
      ? t('settings.keys.none-stops-start-delay', { sekundy: Math.round(caps.startDelayS) })
      : t('settings.keys.none-stops'),
  );

  // --- Pad ---
  const opcjeLiczby = ([2, 3, 4, 5] as const).map((n) => ({ wartosc: n, napis: String(n) }));
  const opcjeGalki: { wartosc: PadIdle; napis: string }[] = [
    { wartosc: 'stop', napis: t('settings.pad.released.stop') },
    { wartosc: 'slow', napis: t('settings.pad.released.slow') },
    { wartosc: 'zero', napis: t('settings.pad.released.zero') },
  ];
  const pad = $derived(zywo.telemetria?.pad ?? null);
  const stanPada = $derived(pad?.name ? pad.statusText : t('settings.pad.none'));
  /** Napis gałki puszczonej, gdy taśma nie jedzie tempem pierwszego stopnia. */
  const puszczona = $derived(
    s.padIdle === 'stop' ? t('settings.pad.released.stop') : s.padIdle === 'zero' ? t('field.kmh', { kmh: kmh(0) }) : undefined,
  );
  const predkosci = $derived(s.padSteps.map(([, v], i) => (i === 0 && puszczona ? puszczona : kmh(v))));
  const [padMin, padMax] = $derived(stan.statics.padSpeedRange);
  const [trenMin, trenMax] = $derived(stan.statics.trainingRange);

  const zapisz = <K extends SettingKey>(klucz: K, v: Settings[K]) => succeeded(api.settingsSet(klucz, v));
</script>

{#if tryb === 'treadmill' || tryb === 'keyboard'}
  {@const klawisze = tryb === 'keyboard'}
  <Rzad>
    <PrzyciskKlawisza
      rola="walk"
      nazwaRoli={t(klawisze ? 'settings.keys.walk-key' : 'settings.walking.walk-key')}
      klawisz={s.walkKey.label || s.walkKey.name}
    />
    <PrzyciskKlawisza
      rola="run"
      nazwaRoli={t(klawisze ? 'settings.keys.run-key' : 'settings.walking.run-key')}
      klawisz={s.runKey.label || s.runKey.name}
    />
  </Rzad>
{/if}

{#if tryb === 'treadmill'}
  <div class="grupa">
    <span class="etykieta">{etykietaWyjscia}</span>
    <Segmentowy opcje={opcjeWyjscia} wartosc={s.output} etykieta={etykietaWyjscia} onzmiana={(v) => zapisz('output', v)} />
    <p class="opis">{t('settings.walking.keys-in-game-about')}</p>
  </div>
  <PoleLiczby
    tytul={t('settings.walking.walk-from')}
    wartosc={s.standBelow}
    min={0}
    max={stan.statics.maxSpeed - stan.statics.thresholdGap}
    onzmiana={(v) => succeeded(api.thresholdsSet('walk', v))}
  />
  <PoleLiczby
    tytul={t('settings.walking.run-from')}
    wartosc={s.runOn}
    min={stan.statics.thresholdGap}
    max={stan.statics.maxSpeed}
    onzmiana={(v) => succeeded(api.thresholdsSet('run', v))}
  />
  <p class="opis">{t('settings.walking.hysteresis', { kmh: kmh(stan.statics.hysteresis), klawisz_biegu: s.runKey.name })}</p>
  <Przelacznik
    tytul={t('settings.walking.quick-stop')}
    opis={t('settings.walking.quick-stop-about')}
    wlaczony={s.quickStop}
    onzmiana={(v) => zapisz('quickStop', v)}
  />
{:else if tryb === 'keyboard'}
  <p class="opis">{t('settings.keys.about')}</p>
  {@const bez = tl('settings.keys.none')}
  {@const chod = tl('settings.keys.walk', { klawisz_chodu: s.walkKey.name })}
  {@const bieg = tl('settings.keys.run', { klawisz_chodu: s.walkKey.name, klawisz_biegu: s.runKey.name })}
  {@const stoi = s.keyIdle === 'stop'}
  <PoleLiczby tytul={chod[0]} opis={chod[1]} wartosc={s.walkSpeed} min={caps.speedMin} max={caps.speedMax} onzmiana={(v) => zapisz('walkSpeed', v)} />
  <PoleLiczby tytul={bieg[0]} opis={bieg[1]} wartosc={s.runSpeed} min={caps.speedMin} max={caps.speedMax} onzmiana={(v) => zapisz('runSpeed', v)} />
  <div class="grupa">
    <span class="etykieta">{t('settings.keys.released')}</span>
    <Segmentowy opcje={opcjePuszczonego} wartosc={s.keyIdle} etykieta={t('settings.keys.released')} onzmiana={(v) => zapisz('keyIdle', v)} />
  </div>
  <!-- przy „Taśma staje” to samo pole z napisem zamiast liczby - bez zmiany wysokości układu -->
  <PoleLiczby
    tytul={bez[0]}
    opis={stoi ? opisStoi : bez[1]}
    wartosc={s.idleSpeed}
    min={caps.speedMin}
    max={caps.speedMax}
    stala={stoi ? t('settings.keys.released.stop') : undefined}
    onzmiana={(v) => zapisz('idleSpeed', v)}
  />
  <div class="grupa">
    <span class="etykieta">{t('settings.keys.hold')}</span>
    <Segmentowy opcje={opcjePrzytrzymania} wartosc={s.keyHoldS} etykieta={t('settings.keys.hold')} onzmiana={(v) => zapisz('keyHoldS', v)} />
    <p class="opis">{t('settings.keys.hold-about')}</p>
  </div>
{:else if tryb === 'training'}
  <p class="opis">
    {t('settings.training.about', {
      klawisz_wlaczania: s.toggleKey.label,
      klawisz_szybciej: stan.settings.fasterKey.label,
      klawisz_wolniej: stan.settings.slowerKey.label,
    })}
  </p>
  {#each s.trainingLevels as v, i (i)}
    <PoleLiczby
      tytul={t('settings.training.level', { poziom: i + 1 })}
      wartosc={v}
      min={trenMin}
      max={trenMax}
      onzmiana={(x) => succeeded(api.trainingSpeedSet(i as 0 | 1 | 2 | 3, x))}
    />
  {/each}
{:else}
  <p class="opis stan-pada jedna-linia" title={stanPada}>{stanPada}</p>
  <p class="opis">{t('settings.pad.ladder-about')}</p>
  <OsStopni
    kroki={s.padSteps}
    {predkosci}
    galka={pad?.name ? pad.deflection : null}
    minOdstep={stan.statics.padMinGap}
    etykieta={t('settings.pad.ladder-aria')}
    opisKroku={(i, procent) => tl('settings.pad.gear', { stopien: i, procent }).join(', ')}
    onprog={(i, at) => wykonaj(api.padStepSet(i, at, null))}
  />
  <div class="liczba-stopni">
    <span class="etykieta">{t('settings.pad.count')}</span>
    <div class="segmenty">
      <Segmentowy
        opcje={opcjeLiczby}
        wartosc={s.padSteps.length as 2 | 3 | 4 | 5}
        etykieta={t('settings.pad.count')}
        onzmiana={(n) => succeeded(api.padStepsCount(n))}
      />
    </div>
  </div>
  <div class="grupa">
    <span class="etykieta">{t('settings.pad.released')}</span>
    <Segmentowy opcje={opcjeGalki} wartosc={s.padIdle} etykieta={t('settings.pad.released')} onzmiana={(v) => zapisz('padIdle', v)} />
    {#if caps.startDelayS >= 2 && s.padIdle === 'stop'}
      <p class="opis">{t('settings.pad.countdown', { sekundy: Math.round(caps.startDelayS) })}</p>
    {/if}
  </div>
  {#each s.padSteps as [at, v], i (i)}
    {@const nazwa = i === 0 ? [t('settings.pad.gear-released')] : tl('settings.pad.gear', { stopien: i, procent: at })}
    <PoleLiczby
      tytul={nazwa[0]}
      opis={nazwa[1]}
      wartosc={v}
      min={padMin}
      max={padMax}
      stala={i === 0 ? puszczona : undefined}
      onzmiana={(x) => succeeded(api.padStepSet(i, null, x))}
    />
  {/each}
{/if}

<style>
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .grupa { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .etykieta { font-size: var(--fs-base); line-height: var(--lh-tight); }
  /* „Liczba stopni”: napis i przełącznik obok siebie, w wąskiej karcie przełącznik schodzi niżej */
  .liczba-stopni {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  .liczba-stopni .etykieta { flex: 1 1 120px; }
  .segmenty { flex: 1 1 200px; min-width: 0; }
</style>
