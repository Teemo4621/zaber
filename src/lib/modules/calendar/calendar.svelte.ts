import { invoke } from "@tauri-apps/api/core";
import { showPeek } from "$lib/notch/peeks.svelte";
import { settings } from "$lib/settings.svelte";
import { persisted } from "$lib/store.svelte";
import { dueAt, todo } from "$lib/modules/todo/todo.svelte";
import { addDays, dayKey, firstDay, occurrences, REPEATS, type Repeat, type Span } from "./repeat";

export type CalEvent = {
  title: string;
  startMs: number;
  endMs: number;
  allDay: boolean;
  location: string;
  link: string | null;
  color: string;
  id?: string;
  repeat?: Repeat;
};

export type Appointment = Span & { id: string; title: string };

const asAppointments = (v: unknown): Appointment[] =>
  Array.isArray(v)
    ? v
        .filter((a) => a && typeof a.title === "string" && Number.isFinite(a.startMs) && Number.isFinite(a.endMs))
        .map((a) => ({ ...a, repeat: REPEATS.includes(a.repeat) ? a.repeat : undefined, skip: Array.isArray(a.skip) ? a.skip : undefined }))
    : [];
export const appointments = persisted<Appointment[]>("events", [], asAppointments);
const OWN_COLOR = "#ff9f0a";

const system = $state<{ events: CalEvent[]; error: string | null; loaded: boolean }>({
  events: [],
  error: null,
  loaded: false,
});
let far = $state.raw<{ from: number; to: number; events: CalEvent[] }>({ from: 0, to: 0, events: [] });

export const calendar = {
  get error() {
    return system.error;
  },
  get loaded() {
    return system.loaded;
  },
};

export function eventsBetween(from: number, to: number): CalEvent[] {
  const os = from >= far.from && from < far.to ? far.events : system.events;
  const own = appointments.value.flatMap((a) =>
    occurrences(a, from, to).map((o) => ({ ...o, id: a.id, title: a.title, allDay: a.allDay, repeat: a.repeat, location: "", link: null, color: OWN_COLOR })),
  );
  return [...os.filter((e) => e.endMs > from && e.startMs < to), ...own].toSorted((a, b) => a.startMs - b.startMs);
}

export const startOfWeek = (d = new Date()) => {
  const s = new Date(d);
  s.setHours(0, 0, 0, 0);
  s.setDate(s.getDate() - ((s.getDay() + 6) % 7));
  return s;
};
export const onDay = (day: Date, now = 0) => eventsBetween(Math.max(addDays(day, 0).getTime(), now), addDays(day, 1).getTime());

export function addAppointment(title: string, day: Date, time: string, minutes = 60, repeat?: Repeat) {
  const text = title.trim().slice(0, 200);
  if (!text) return;
  const start = firstDay(day, repeat);
  const allDay = !time;
  const [h, m] = time ? time.split(":").map(Number) : [0, 0];
  start.setHours(h, m, 0, 0);
  const endMs = allDay ? addDays(start, 1).getTime() : start.getTime() + minutes * 60_000;
  appointments.save([...appointments.value, { id: crypto.randomUUID(), title: text, startMs: start.getTime(), endMs, allDay, repeat }]);
}
export const removeAppointment = (id: string) => appointments.save(appointments.value.filter((a) => a.id !== id));
export const skipAppointment = (id: string, startMs: number) =>
  appointments.save(appointments.value.map((a) => (a.id === id ? { ...a, skip: [...(a.skip ?? []), dayKey(new Date(startMs))] } : a)));

const AHEAD = 14;
let wanted = 0;
export async function refreshCalendar() {
  try {
    system.events = await invoke<CalEvent[]>("calendar_events", { fromMs: startOfWeek().getTime(), days: AHEAD });
    system.error = null;
  } catch (e) {
    system.events = [];
    system.error = String(e);
  }
  system.loaded = true;
}

export async function loadWeek(monday: Date) {
  const from = monday.getTime();
  wanted = from;
  const near = startOfWeek();
  if (from >= near.getTime() && from < addDays(near, AHEAD).getTime()) return;
  const events = await invoke<CalEvent[]>("calendar_events", { fromMs: from, days: 7 }).catch(() => []);
  if (wanted === from) far = { from, to: addDays(monday, 7).getTime(), events };
}

export const tomorrowFirst = () => onDay(addDays(new Date(), 1)).find((e) => !e.allDay);

const minute = () => Math.floor(Date.now() / 60_000) * 60_000;
export const clock = $state({ now: minute() });

export type Next = { title: string; startMs: number; color: string };
export function nextUp(): Next | null {
  const { now } = clock;
  const until = now + settings.value.upNext * 60_000;
  const events = eventsBetween(now, until + 1).filter((e) => !e.allDay);
  const tasks = todo.value.filter((t) => !t.done).map((t) => ({ title: t.title, startMs: dueAt(t) ?? 0, color: "var(--accent-media)" }));
  const soon = [...events, ...tasks].filter((e) => e.startMs > now && e.startMs <= until);
  return soon.toSorted((a, b) => a.startMs - b.startMs)[0] ?? null;
}

refreshCalendar();
setInterval(refreshCalendar, 5 * 60_000);

const announced = new Set<string>();
setInterval(() => {
  clock.now = minute();
  const before = settings.value.calendarHeadsUp * 60_000;
  if (!before) return;
  const now = Date.now();
  const next = eventsBetween(now, now + before + 1).find((e) => !e.allDay && e.startMs > now && !announced.has(e.title + e.startMs));
  if (!next) return;
  announced.add(next.title + next.startMs);
  showPeek({
    kind: "calendar",
    title: next.title,
    link: next.link,
    color: next.color,
    minutes: Math.max(1, Math.round((next.startMs - now) / 60_000)),
  });
}, 20_000);
