// How long between two ISO timestamps, as "3h 20m" or "2d 4h". Used for
// time-to-user and time-to-root. Not here: formatting dates themselves.

/** "" when either end is missing or the order is wrong. */
export function elapsed(from: string | null | undefined, to: string | null | undefined): string {
  if (!from || !to) return '';
  const mins = Math.round((Date.parse(to) - Date.parse(from)) / 60000);
  if (!Number.isFinite(mins) || mins < 0) return '';
  return mins >= 1440 ? `${Math.floor(mins / 1440)}d ${Math.floor((mins % 1440) / 60)}h` : `${Math.floor(mins / 60)}h ${mins % 60}m`;
}
