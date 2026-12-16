// Session dates and times (the computer's local time): "Today"/"Yesterday"/"24.11", "18:20", "26.11.2026".
import { t } from '../../lib/texts';
import { formatDate } from '../../lib/format';

/** Start of the local day (ms). */
const startOfDay = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();

/** "Today", "Yesterday" or "24.11" for the moment `utcS` (UTC seconds). */
export function dayLabel(utcS: number, now = new Date()): string {
  const d = new Date(utcS * 1000);
  const days = Math.round((startOfDay(now) - startOfDay(d)) / 86_400_000);
  if (days === 0) return t('history.sessions.today');
  if (days === 1) return t('history.sessions.yesterday');
  return formatDate(d, 'day');
}

/** "18:20". */
export function clockTime(utcS: number): string {
  return formatDate(new Date(utcS * 1000), 'time');
}

/** "26.11.2026". */
export function fullDate(utcS: number): string {
  return formatDate(new Date(utcS * 1000));
}
