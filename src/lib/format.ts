// Numbers and dates in the interface (docs/i18n.md, docs/design.md 4.2). Numbers follow the
// language (Intl.NumberFormat: PL "2,5" and "12 345", EN "2.5" and "12,345"), the unit goes after
// U+00A0. Dates are DD.MM.YYYY in every language (owner's decision), always through `formatDate`.
import { formatNumber } from './i18n.svelte';

const NBSP = '\u00a0';
const pad2 = (n: number) => String(n).padStart(2, '0');

/** `num(12345)` -> "12 345", `num(2.5, 1)` -> "2,5", `num(6, 1)` -> "6,0" (in Polish). */
export function num(x: number, places = 0): string {
  return formatNumber(x, places);
}

/** Number with a unit after a no-break space: `withUnit(2.5, 'km/h', 1)` -> "2,5 km/h". */
export function withUnit(x: number, unit: string, places = 0): string {
  return num(x, places) + NBSP + unit;
}

/** The only place with the date format: "26.11.2026" (`full`), "26.11" (`day`), "18:20" (`time`). */
export function formatDate(d: Date, kind: 'full' | 'day' | 'time' = 'full'): string {
  if (kind === 'time') return `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
  const day = `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)}`;
  return kind === 'day' ? day : `${day}.${d.getFullYear()}`;
}
