// Achievement lists and captions for the Achievements and Trail screens (contract 6.7: the UI
// builds the lists and the trail from `statics.definitions` and the `levels` slice).
import type { Achievement, AchievementProgress } from '../../lib/contract';
import { num } from '../../lib/format';
import { t } from '../../lib/texts';
import { fullDate } from '../history/dates';

/** An achievement from the definitions together with the person's progress. */
export interface Entry {
  a: Achievement;
  p: AchievementProgress;
  earned: boolean;
}

/** Km as in 0.5.x: from 100 without decimals ("1 257"), below with one ("44,7", "2"). */
export function shortKm(km: number): string {
  if (km >= 100) return num(km, 0);
  const s = num(km, 1);
  return s.endsWith(',0') ? s.slice(0, -2) : s;
}

/** Progress bar caption ("12,3 / 42 km", "15 600 / 20 000 steps"); empty means no bar. */
export function progressCaption(a: Achievement, p: AchievementProgress): string {
  switch (a.kind) {
    case 'dystans':
    case 'sesja_km':
    case 'gra_km':
      return t('leveling.progress.km', { liczba: shortKm(p.current), razem: shortKm(p.target) });
    case 'dzien_kroki':
      return t('leveling.progress.steps', { liczba: Math.floor(p.current), razem: Math.round(p.target) });
    case 'seria':
      return t('leveling.progress.days', { liczba: Math.floor(p.current), razem: Math.round(p.target) });
    case 'gry_km':
      return t('leveling.progress.games', { liczba: Math.floor(p.current), razem: Math.round(p.target) });
    default:
      return '';
  }
}

/** "today", "yesterday", "3 days ago", past 30 days the date (calendar days, local time). */
export function earnedWhen(utcS: number, now = new Date()): string {
  const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const date = new Date(utcS * 1000);
  const days = Math.round((day(now) - day(date)) / 86_400_000);
  if (days <= 0) return t('achievements.today');
  if (days === 1) return t('achievements.yesterday');
  if (days <= 30) return t('leveling.achievement.days-ago', { dni: days });
  return fullDate(utcS);
}
