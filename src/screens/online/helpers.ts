// Small shared pieces of the online account screens (online, user profile, sign-in): level ->
// rank and XP bounds from the definitions, dates, account field checks matching the core (check_*),
// and running a command whose error is shown at the field or under the form (instead of a toast).
import type * as K from '../../lib/contract';
import { isCmdError } from '../../lib/api';
import { t } from '../../lib/texts';
import { formatDate, num } from '../../lib/format';

/** Rank for a level: the last one with `level <= level` (ranks in the definitions are ascending). */
export function rankForLevel(defs: K.LevelDefinitions, level: number): K.Rank | null {
  let result: K.Rank | null = null;
  for (const r of defs.ranks) if (r.level <= level) result = r;
  return result ?? defs.ranks[0] ?? null;
}

/** XP of the level threshold and of the next one (both equal at the top level). */
export function levelBounds(defs: K.LevelDefinitions, level: number): { from: number; to: number } {
  const from = defs.levelsXp[Math.max(0, level - 1)] ?? 0;
  return { from, to: defs.levelsXp[level] ?? from };
}

/** "26.11.2026" from UTC time in seconds (computer time zone). */
export function utcDate(seconds: number): string {
  return formatDate(new Date(seconds * 1000));
}

/** Terms version "2026-11-01" -> "01.11.2026" (other strings unchanged). */
export function termsVersion(version: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(version);
  return m ? formatDate(new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]))) : version;
}

/** "today", "yesterday", "3 days ago", counted in calendar days. */
export function daysAgo(seconds: number): string {
  const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((dayStart(new Date()) - dayStart(new Date(seconds * 1000))) / 86_400_000);
  if (days <= 0) return t('online-profile.earned-today');
  if (days === 1) return t('online-profile.earned-yesterday');
  return t('leveling.achievement.days-ago', { dni: days });
}

/** Distance with one decimal place ("12.3"). */
export const km1 = (x: number) => num(x, 1);

// ---------------------------------------------------------------------------
// Account fields (the core runs the same check_*; here only to answer sooner at the field)
// ---------------------------------------------------------------------------

export function nicknameError(name: string, rules: K.AccountRules): string {
  if (name !== name.trim()) return t('account.error.nickname-spaces');
  if (name.length < rules.nameMin || name.length > rules.nameMax) return t('account.error.nickname-length', { min: rules.nameMin, max: rules.nameMax });
  if (!new RegExp(rules.nameRe).test(name)) return t('account.error.nickname-characters');
  if (rules.reservedNames.includes(name.toLowerCase())) return t('account.error.nickname-reserved');
  return '';
}

export const emailError = (email: string, rules: K.AccountRules) =>
  new RegExp(rules.emailRe).test(email.trim()) ? '' : t('account.error.email');

export const passwordError = (password: string, rules: K.AccountRules) =>
  password.length >= rules.passwordMin ? '' : t('account.error.password-short', { liczba: rules.passwordMin });

// ---------------------------------------------------------------------------
// Commands with the error shown on the screen
// ---------------------------------------------------------------------------

export interface CommandResult<T> {
  ok: boolean;
  value?: T;
  /** General message (under the form); empty when the error is only about fields or there is none. */
  error: string;
  /** Field errors from the core (`invalid` with `fields`). */
  fields: Record<string, string>;
}

/**
 * Runs a command and returns the error to show in place (field, line under the button) instead of
 * a toast. `loggedOut` and `cancelled` give no message (the core has already said its part).
 */
export async function tryCommand<T>(promise: Promise<T>): Promise<CommandResult<T>> {
  try {
    return { ok: true, value: await promise, error: '', fields: {} };
  } catch (e) {
    if (!isCmdError(e)) {
      console.error(e);
      return { ok: false, error: t('common.unknown-error'), fields: {} };
    }
    const fields = e.fields ?? {};
    const quiet = e.code === 'loggedOut' || e.code === 'cancelled';
    return { ok: false, error: quiet || Object.keys(fields).length ? '' : e.message, fields };
  }
}
