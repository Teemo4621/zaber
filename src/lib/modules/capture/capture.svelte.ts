import { locale, t } from "$lib/i18n.svelte";
import { addAppointment, clock } from "$lib/modules/calendar/calendar.svelte";
import { dayKey } from "$lib/modules/calendar/repeat";
import { notes, setNotes } from "$lib/modules/notes/notes.svelte";
import { addTask, today } from "$lib/modules/todo/todo.svelte";
import { parse, type Parsed } from "./parse";

export const KINDS = ["task", "event", "note"] as const;
export type Kind = (typeof KINDS)[number];

export const capture = $state<{ open: boolean; text: string; pick: Kind | null }>({ open: false, text: "", pick: null });

export function reading() {
  const p = parse(capture.text, new Date(Math.max(clock.now, Date.now())));
  const kind = capture.pick ?? p.kind;
  return { ...p, kind, title: kind === "note" ? capture.text.trim() : p.title };
}

export function clearCapture() {
  capture.text = "";
  capture.pick = null;
}

export function whenText(p: Omit<Parsed, "kind"> & { kind: Kind }) {
  if (p.kind === "note") return t("cap.toNotes");
  const day = dayKey(p.day) === today() ? t("cal.today") : p.day.toLocaleDateString(locale(), { weekday: "short", day: "numeric", month: "short" });
  if (p.kind === "task") return p.time ? `${day} ${p.time}` : dayKey(p.day) === today() ? t("todo.noTime") : day;
  const [h, m] = p.time.split(":").map(Number);
  const end = new Date(2000, 0, 1, h, m + p.minutes).toTimeString().slice(0, 5);
  const span = p.time ? `${p.time}–${end}` : t("cal.allDay");
  return `${day} ${span}${p.repeat ? ` · ${t(`cal.every.${p.repeat}`)}` : ""}`;
}

export function saveCapture() {
  const p = reading();
  if (!p.title) return null;
  if (p.kind === "note") setNotes([notes.value.text.trimEnd(), p.title].filter(Boolean).join("\n"), true);
  else if (p.kind === "task") addTask(p.title, p.time || null, dayKey(p.day));
  else addAppointment(p.title, p.day, p.time, p.minutes, p.repeat);
  clearCapture();
  return { kind: p.kind, title: p.title, when: whenText(p) };
}
