export const REPEATS = ["daily", "weekdays", "weekly", "monthly"] as const;
export type Repeat = (typeof REPEATS)[number];
export type Span = { startMs: number; endMs: number; allDay: boolean; repeat?: Repeat; skip?: string[] };

export const dayKey = (d = new Date()) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

export const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);

const weekend = (d: Date) => d.getDay() % 6 === 0;

export function firstDay(day: Date, repeat?: Repeat) {
  let d = addDays(day, 0);
  while (repeat === "weekdays" && weekend(d)) d = addDays(d, 1);
  return d;
}

const falls = (d: Date, first: Date, repeat: Repeat) =>
  repeat === "daily" ||
  (repeat === "weekdays" && !weekend(d)) ||
  (repeat === "weekly" && d.getDay() === first.getDay()) ||
  (repeat === "monthly" && d.getDate() === first.getDate());

export function occurrences(a: Span, from: number, to: number): { startMs: number; endMs: number }[] {
  if (!a.repeat) return a.endMs > from && a.startMs < to ? [{ startMs: a.startMs, endMs: a.endMs }] : [];
  const first = new Date(a.startMs);
  const out = [];
  for (let d = addDays(new Date(Math.max(a.startMs, from - (a.endMs - a.startMs))), 0); d.getTime() < to; d = addDays(d, 1)) {
    if (!falls(d, first, a.repeat) || a.skip?.includes(dayKey(d))) continue;
    const startMs = new Date(d).setHours(first.getHours(), first.getMinutes(), 0, 0);
    const endMs = a.allDay ? addDays(d, 1).getTime() : startMs + a.endMs - a.startMs;
    if (startMs >= a.startMs && endMs > from && startMs < to) out.push({ startMs, endMs });
  }
  return out;
}
