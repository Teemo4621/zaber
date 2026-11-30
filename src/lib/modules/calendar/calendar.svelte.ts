import { invoke } from "@tauri-apps/api/core";
import { showPeek } from "$lib/notch/peeks.svelte";
import { settings } from "$lib/settings.svelte";
import { persisted } from "$lib/store.svelte";

export type CalEvent = {
  title: string;
  startMs: number;
  endMs: number;
  allDay: boolean;
  location: string;
  link: string | null;
  color: string;
  id?: string;
};

export type Appointment = { id: string; title: string; startMs: number; endMs: number; allDay: boolean };

const asAppointments = (v: unknown): Appointment[] =>
  Array.isArray(v) ? v.filter((a) => a && typeof a.title === "string" && Number.isFinite(a.startMs) && Number.isFinite(a.endMs)) : [];
export const appointments = persisted<Appointment[]>("events", [], asAppointments);
const OWN_COLOR = "#ff9f0a";

const system = $state<{ events: CalEvent[]; error: string | null; loaded: boolean }>({
  events: [],
  error: null,
  loaded: false,
});

const own = (a: Appointment): CalEvent => ({ ...a, location: "", link: null, color: OWN_COLOR });
export const calendar = {
  get events() {
    return [...system.events, ...appointments.value.map(own)].toSorted((a, b) => a.startMs - b.startMs);
  },
  get error() {
    return system.error;
  },
  get loaded() {
    return system.loaded;
  },
};

export const startOfWeek = (d = new Date()) => {
  const s = new Date(d);
  s.setHours(0, 0, 0, 0);
  s.setDate(s.getDate() - ((s.getDay() + 6) % 7));
  return s;
};
export const onDay = (day: Date, now = 0) => {
  const from = new Date(day).setHours(0, 0, 0, 0);
  const to = new Date(day).setHours(24, 0, 0, 0);
  return calendar.events.filter((e) => e.endMs > Math.max(from, now) && e.startMs < to);
};

export function addAppointment(title: string, day: Date, time: string) {
  const text = title.trim().slice(0, 200);
  if (!text) return;
  const start = new Date(day);
  const [h, m] = time ? time.split(":").map(Number) : [0, 0];
  start.setHours(h, m, 0, 0);
  const allDay = !time;
  const endMs = allDay ? new Date(day).setHours(24, 0, 0, 0) : start.getTime() + 60 * 60_000;
  appointments.save([...appointments.value, { id: crypto.randomUUID(), title: text, startMs: start.getTime(), endMs, allDay }]);
}
export const removeAppointment = (id: string) => appointments.save(appointments.value.filter((a) => a.id !== id));

export async function refreshCalendar() {
  try {
    system.events = await invoke<CalEvent[]>("calendar_events", { fromMs: startOfWeek().getTime(), days: 7 });
    system.error = null;
  } catch (e) {
    system.events = [];
    system.error = String(e);
  }
  system.loaded = true;
}

const endOfToday = () => new Date().setHours(24, 0, 0, 0);
export const tomorrowFirst = () => calendar.events.find((e) => e.startMs >= endOfToday() && !e.allDay);

refreshCalendar();
setInterval(refreshCalendar, 5 * 60_000);

const announced = new Set<string>();
setInterval(() => {
  const before = settings.value.calendarHeadsUp * 60_000;
  if (!before) return;
  const now = Date.now();
  const next = calendar.events.find((e) => !e.allDay && e.startMs > now && e.startMs - now <= before && !announced.has(e.title + e.startMs));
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
