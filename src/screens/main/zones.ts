// Speed gauge zones, thresholds and chips for the mode from the profile settings (render_zones
// from 0.5.x, docs/design.md 8.14, docs/texts.md 6.1). A pure function, recomputed only when the
// settings change.
import type { Settings } from '../../lib/contract';
import { num } from '../../lib/format';
import { t, tl } from '../../lib/texts';

/** Zone color: tokens --zone-stop / --zone-walk / --zone-run. */
export type ZoneColor = 'stop' | 'walk' | 'run';

export interface Zone { from: number; to: number; color: ZoneColor }
export interface Threshold { v: number; text: string; zone: number }
export interface Chip { name: string; value: string; color: ZoneColor }

export interface ZoneLayout {
  zones: Zone[];
  thresholds: Threshold[];
  /** Top of the gauge scale (km/h). */
  vmax: number;
  /** Chips under the gauge (empty in Training mode, which has the level bar). */
  chips: Chip[];
}

const kmh = (v: number) => num(v, 1);

/** Zones between consecutive speeds, with the boundaries halfway between them. */
function ranges(speeds: number[], colors: ZoneColor[], vmax: number): Zone[] {
  const cuts = [0, ...speeds.slice(1).map((v, i) => (speeds[i] + v) / 2), vmax];
  return colors.map((color, i) => ({ from: cuts[i], to: cuts[i + 1], color }));
}

function chip(text: string, color: ZoneColor): Chip {
  const [name, value = ''] = text.split(' / ');
  return { name, value, color };
}

export function zoneLayout(s: Settings, maxSpeed: number): ZoneLayout {
  const keys = { klawisz_chodu: s.walkKey.name, klawisz_biegu: s.runKey.name };

  if (s.direction === 'treadmill') {
    const lo = s.standBelow;
    const hi = s.runOn;
    return {
      zones: [
        { from: 0, to: lo, color: 'stop' },
        { from: lo, to: hi, color: 'walk' },
        { from: hi, to: maxSpeed, color: 'run' },
      ],
      thresholds: [{ v: lo, text: kmh(lo), zone: 1 }, { v: hi, text: kmh(hi), zone: 2 }],
      vmax: maxSpeed,
      chips: [
        chip(t('main.zones.standing', { kmh: kmh(lo) }), 'stop'),
        chip(t('main.zones.walk', { ...keys, kmh: kmh(lo) }), 'walk'),
        chip(t('main.zones.run', { ...keys, kmh: kmh(hi) }), 'run'),
      ],
    };
  }

  if (s.direction === 'keyboard') {
    // "Belt stops": 0 km/h with no key and a "stop" chip (like the gamepad with the stick released)
    const stops = s.keyIdle === 'stop';
    const p = [stops ? 0 : s.idleSpeed, s.walkSpeed, s.runSpeed];
    const vmax = Math.max(3.5, Math.max(...p) * 1.4);
    const noKey = chip(t('main.zones.no-key', { kmh: kmh(p[0]) }), 'stop');
    return {
      zones: ranges(p, ['stop', 'walk', 'run'], vmax),
      thresholds: p.flatMap((v, i) => (v > 0 ? [{ v, text: kmh(v), zone: i }] : [])),
      vmax,
      chips: [
        stops ? { ...noKey, value: t('main.zones.stop') } : noKey,
        chip(t('main.zones.key', { ...keys, kmh: kmh(p[1]) }), 'walk'),
        chip(t('main.zones.key-run', { ...keys, kmh: kmh(p[2]) }), 'run'),
      ],
    };
  }

  if (s.direction === 'training') {
    const p = [...s.trainingLevels];
    const vmax = Math.max(3, Math.max(...p) * 1.25);
    return {
      zones: ranges(p, ['walk', 'walk', 'run', 'run'], vmax),
      thresholds: p.map((v, i) => ({ v, text: kmh(v), zone: i })),
      vmax,
      chips: [],
    };
  }

  // Gamepad: step 0 is the released stick (stop / 0 km/h / the step 1 speed)
  const steps = s.padSteps;
  const still = s.padIdle !== 'slow';
  const p = steps.map(([, v], i) => (i === 0 && still ? 0 : v));
  const vmax = Math.max(3, Math.max(...p) * 1.25);
  const n = steps.length;
  const colors: ZoneColor[] = steps.map((_, i) => (i === 0 ? 'stop' : i === n - 1 ? 'run' : 'walk'));
  const short = n > 4; // 5 chips: no unit (it is under the number on the gauge)
  return {
    zones: ranges(p, colors, vmax),
    thresholds: p.flatMap((v, i) => (v > 0 ? [{ v, text: kmh(v), zone: i }] : [])),
    vmax,
    chips: steps.map(([at, v], i) => {
      const speed = i === 0 && s.padIdle === 'zero' ? 0 : v;
      const [name, value] = i === 0
        ? tl('main.zones.released', { kmh: kmh(speed) })
        : tl('main.zones.gear', { procent: at, kmh: kmh(speed) });
      return {
        name: i === 0 && short ? t('main.zones.released-short') : name,
        value: i === 0 && s.padIdle === 'stop' ? t('main.zones.stop') : short ? kmh(speed) : value,
        color: colors[i],
      };
    }),
  };
}
