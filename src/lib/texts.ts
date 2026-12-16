// Teksty interfejsu w bieżącym języku (docs/i18n.md). Źródło kluczy: docs/texts.md
// (`npm run texts`), komunikaty w ICU MessageFormat, silnik: src/lib/i18n.svelte.ts.
// Użycie: t('main.status.connected.title', { model: 'KingSmith X21' })
//         t('main.people.today', { kroki: 1234 })  ->  „dziś 1 234 kroki”
import type { LiveStatus, Rarity } from './contract';
import { isTextKey, translate, type TextKey, type Values } from './i18n.svelte';

export type Klucz = TextKey;
export type Zmienne = Values;

/** Czy napis jest kluczem słownika (dla kluczy składanych w locie). */
export function jestKlucz(k: string): k is Klucz {
  return isTextKey(k);
}

/**
 * Tekst ze słownika z podstawionymi zmiennymi: `{nazwa}` - wartość (liczby całkowite
 * z separatorem tysięcy języka, ułamki z jednym miejscem; inną dokładność podaj jako gotowy
 * napis: `liczba(km, 2)`), `{nazwa, plural, ...}` - forma według reguł CLDR języka.
 * Brak zmiennej zostawia `{nazwa}` w tekście (widać to od razu na ekranie).
 */
export function t(klucz: Klucz, zmienne: Zmienne = {}): string {
  return translate(klucz, zmienne);
}

/** Tekst dzielony na części „ / ” (np. tytuł / opis kafelka, warianty „jak Windows / jasny / ciemny”). */
export function tl(klucz: Klucz, zmienne: Zmienne = {}): string[] {
  return t(klucz, zmienne).split(' / ');
}

/** Czas ruchu: „12 min”, „1 h 05 min”. */
export function czas(sekundy: number): string {
  const minuty = Math.floor(Math.max(0, sekundy) / 60);
  const godziny = Math.floor(minuty / 60);
  return godziny > 0
    ? t('history.time.hours', { godziny, minuty: String(minuty % 60).padStart(2, '0') })
    : t('history.time.minutes', { minuty });
}

/** „Konto online · Damianejro” -> tytuł „Konto online” i podpis „Damianejro” (design.md 9.1). */
export function tytulIPodpis(tekst: string): { tytul: string; podpis: string } {
  const i = tekst.indexOf(' · ');
  return i < 0 ? { tytul: tekst, podpis: '' } : { tytul: tekst.slice(0, i), podpis: tekst.slice(i + 3) };
}

// Values from data (definicje.json, settings, the account server) keep their spelling; their
// text keys are English.
const RARITY_KEY: Record<Rarity, Klucz> = {
  pospolite: 'rarity.common',
  rzadkie: 'rarity.rare',
  epickie: 'rarity.epic',
  heroiczne: 'rarity.heroic',
  legendarne: 'rarity.legendary',
};
const LIVE_STATUS_KEY: Record<LiveStatus, { name: Klucz; about: Klucz }> = {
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
