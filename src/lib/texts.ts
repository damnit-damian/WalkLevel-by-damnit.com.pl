// Interface texts in the current language (docs/i18n.md). Key source: docs/texts.md
// (`npm run texts`), messages in ICU MessageFormat, engine: src/lib/i18n.svelte.ts.
// Usage: t('main.status.connected.title', { model: 'KingSmith X21' })
//        t('main.people.today', { kroki: 1234 })  ->  "today 1,234 steps"
import type { LiveStatus, Rarity } from './contract';
import { translate, type TextKey, type Values } from './i18n.svelte';

export type { TextKey, Values };
export { isTextKey } from './i18n.svelte';

/**
 * Dictionary text with its values filled in: `{name}` is the value (integers with the language's
 * thousands separator, fractions with one decimal place; for another precision pass a ready
 * string: `num(km, 2)`), `{name, plural, ...}` is the form by the language's CLDR rules.
 * A missing value leaves `{name}` in the text, so it shows on screen right away.
 */
export function t(key: TextKey, values: Values = {}): string {
  return translate(key, values);
}

/** Text split on " / " (e.g. tile title and description, the "like Windows / light / dark" variants). */
export function tl(key: TextKey, values: Values = {}): string[] {
  return t(key, values).split(' / ');
}

/** Active time: "12 min", "1 h 05 min". */
export function duration(seconds: number): string {
  const minutes = Math.floor(Math.max(0, seconds) / 60);
  const hours = Math.floor(minutes / 60);
  return hours > 0
    ? t('history.time.hours', { godziny: hours, minuty: String(minutes % 60).padStart(2, '0') })
    : t('history.time.minutes', { minuty: minutes });
}

/** "Online account · Damianejro" -> title "Online account" and subtitle "Damianejro" (design.md 9.1). */
export function splitTitle(text: string): { title: string; subtitle: string } {
  const i = text.indexOf(' · ');
  return i < 0 ? { title: text, subtitle: '' } : { title: text.slice(0, i), subtitle: text.slice(i + 3) };
}

// Values from data (definicje.json, settings, the account server) keep their spelling; their
// text keys are English.
const RARITY_KEY: Record<Rarity, TextKey> = {
  pospolite: 'rarity.common',
  rzadkie: 'rarity.rare',
  epickie: 'rarity.epic',
  heroiczne: 'rarity.heroic',
  legendarne: 'rarity.legendary',
};
const LIVE_STATUS_KEY: Record<LiveStatus, { name: TextKey; about: TextKey }> = {
  wszystko: { name: 'panel.status.all', about: 'panel.status.all-about' },
  chodze: { name: 'panel.status.walking', about: 'panel.status.walking-about' },
  niewidoczny: { name: 'panel.status.invisible', about: 'panel.status.invisible-about' },
};

/** Name of an achievement rarity. */
export function rarityName(rarity: Rarity): string {
  return t(RARITY_KEY[rarity]);
}

/** Name of a live status for friends, or its description. */
export function liveStatusText(status: LiveStatus, part: 'name' | 'about' = 'name'): string {
  return t(LIVE_STATUS_KEY[status][part]);
}
