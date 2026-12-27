import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AGENTS } from "$lib/agents/AgentLogo.svelte";
import { t } from "$lib/i18n.svelte";
import { settings } from "$lib/settings.svelte";
import { cheerCompanion } from "$lib/notch/companionCue.svelte";
import { flashEdge } from "$lib/notch/edge.svelte";
import { dismissPeek, peeks, showPeek, type Agent, type Peek } from "$lib/notch/peeks.svelte";

export type Field = { name: string; title: string; kind: "string" | "number" | "boolean" | "enum"; options: string[]; required: boolean };
export type Question = { question: string; header: string; multiSelect: boolean; options: { label: string; description: string }[] };
export type Request = {
  id: number;
  kind: "permission" | "question" | "choice" | "plan" | "reply";
  project: string;
  session: string;
  tool: string | null;
  summary: string;
  detail: string;
  diff: boolean;
  message: string | null;
  fields: Field[];
  questions: Question[];
  canAlways: boolean;
  rules: string[];
  seconds: number;
};
export type Answer =
  | { kind: "allow"; always: boolean }
  | { kind: "deny"; message?: string }
  | { kind: "choose"; answers: Record<string, string | string[]> }
  | { kind: "approve"; edits: boolean }
  | { kind: "revise"; message: string }
  | { kind: "say"; text: string }
  | { kind: "accept"; content: Record<string, string | number | boolean> }
  | { kind: "decline" }
  | { kind: "pass" };
type Note = { agent: Agent; project: string; session: string; text: string };

export type Session = { id: string; agent: Agent; project: string; state: "working" | "waiting" | "done"; detail: string; since: number; seen: number };

export type Limit = { used: number; resetsAt: number };
export type Usage = { session: Limit | null; week: Limit | null };

export type Draft = { text: string; step: number; picks: string[][]; other: string[]; until: number };

export const claude = $state<{
  queue: Request[];
  sessions: Session[];
  usage: Usage | null;
  picked: number | null;
  typing: boolean;
  drafts: Record<number, Draft>;
}>({ queue: [], sessions: [], usage: null, picked: null, typing: false, drafts: {} });

export const asks = () => claude.queue.filter((r) => r.kind !== "reply");
export const head = () => claude.queue.find((r) => r.id === claude.picked) ?? asks()[0] ?? claude.queue[0] ?? null;

function drop(id: number) {
  if (head()?.id === id) claude.typing = false;
  claude.queue = claude.queue.filter((q) => q.id !== id);
  delete claude.drafts[id];
  if (claude.picked === id) claude.picked = null;
}

let heldAt = 0;
export function hold(r: Request) {
  const now = Date.now();
  if (now - heldAt < 10_000 && claude.drafts[r.id].until - now > 20_000) return;
  heldAt = now;
  claude.drafts[r.id].until = Math.max(claude.drafts[r.id].until, now + 60_000);
  invoke("claude_hold", { id: r.id }).catch(() => {});
}

export function panelSize(r: Request): { w: number; h: number } {
  const lines = (s: string, width: number) => s.split("\n").reduce((n, l) => n + Math.max(1, Math.ceil(l.length / width)), 0);
  if (r.kind === "plan") return { w: 560, h: 320 };
  if (r.kind === "reply") return { w: 520, h: 150 + Math.min(130, lines(r.detail, 72) * 19) };
  if (r.kind === "permission") return { w: 480, h: 150 + (r.rules.length ? 26 : 0) + Math.min(150, Math.max(46, lines(r.detail, 62) * 16 + 22)) };
  if (r.kind === "choice") {
    const rows = r.questions.map((q) => 126 + lines(q.question, 66) * 18 + q.options.reduce((h, o) => h + (o.description ? 34 + lines(o.description, 74) * 16 : 34) + 6, 0));
    return { w: 540, h: Math.max(...rows) };
  }
  return { w: 480, h: 140 + r.fields.reduce((h, f) => h + (f.kind === "enum" ? f.options.length * 42 : 42), 0) };
}

invoke<Usage | null>("claude_usage").then((u) => {
  claude.usage ??= u;
});
listen<Usage>("claude:usage", ({ payload }) => (claude.usage = payload));

const DONE_KEEP = 10 * 60_000;
const STALE = 30 * 60_000;
let staleTimer: ReturnType<typeof setTimeout> | undefined;

function track(n: { session: string; project: string; agent?: Agent }, state: Session["state"], detail = "") {
  const now = Date.now();
  const old = claude.sessions.find((s) => s.id === n.session);
  const since = old && old.state !== "done" && state !== "done" ? old.since : now;
  const next: Session = { id: n.session, agent: n.agent ?? "claude", project: n.project, state, detail: detail || (state === old?.state ? old.detail : ""), since, seen: now };
  claude.sessions = [next, ...claude.sessions.filter((s) => s.id !== n.session)];
  prune();
}

export function prune() {
  const now = Date.now();
  const keep = (s: Session) => (s.state === "done" ? now - s.since < DONE_KEEP : s.state === "waiting" || now - s.seen < STALE);
  if (!claude.sessions.every(keep)) claude.sessions = claude.sessions.filter(keep);
  clearTimeout(staleTimer);
  const next = Math.min(...claude.sessions.filter((s) => s.state === "working").map((s) => s.seen + STALE));
  if (Number.isFinite(next)) staleTimer = setTimeout(prune, next - now + 1000);
}

export const busy = () => claude.sessions.filter((s) => s.state !== "done");
export const mixed = () => new Set(claude.sessions.map((s) => s.agent)).size > 1;
export const lead = (): Agent => (busy().find((s) => s.state === "waiting") ?? busy()[0] ?? claude.sessions[0])?.agent ?? "claude";
export const agentName = () => (mixed() ? t("claude.agents") : AGENTS[lead()].name);

listen<Note>("claude:working", ({ payload }) => track(payload, "working", payload.text));
listen<Note>("claude:ended", ({ payload }) => (claude.sessions = claude.sessions.filter((s) => s.id !== payload.session)));

function note(n: Omit<Extract<Peek, { kind: "claudeNote" }>, "kind">, seconds: number | null) {
  if (seconds) showPeek({ kind: "claudeNote", ...n }, seconds);
}

function showHead() {
  const count = asks().length;
  if (count) showPeek({ kind: "claude", count }, Math.max(settings.value.peekSeconds, 8));
  else dismissPeek("claude");
}

listen<Request>("claude:request", ({ payload }) => {
  claude.drafts[payload.id] = {
    text: "",
    step: 0,
    picks: payload.questions.map(() => []),
    other: payload.questions.map(() => ""),
    until: Date.now() + payload.seconds * 1000,
  };
  claude.queue.push(payload);
  if (payload.kind === "reply") {
    if (!asks().length) note({ tone: "done", title: t("claude.done", { project: payload.project }), sub: payload.summary, reply: true }, 8);
    return;
  }
  track(payload, "waiting", heading(payload));
  flashEdge("ask");
  showHead();
});

listen<number>("claude:resolved", ({ payload: id }) => {
  const r = claude.queue.find((q) => q.id === id);
  if (!r) return;
  drop(id);
  if (r.kind === "reply") {
    if (peeks.current?.kind === "claudeNote" && peeks.current.reply) dismissPeek("claudeNote");
    return;
  }
  track(r, "working");
  if (peeks.current?.kind === "claude") showHead();
});

listen<number>("claude:expired", ({ payload: id }) => {
  const r = claude.queue.find((q) => q.id === id);
  drop(id);
  if (!r || r.kind === "reply") return;
  showHead();
  track(r, "working");
  note({ tone: "handed", title: t("claude.handedBack"), sub: r.project }, asks().length ? null : 4);
});

listen<Note>("claude:done", ({ payload }) => {
  track(payload, "done", payload.text);
  cheerCompanion("cheer");
  flashEdge("done");
  note({ tone: "done", agent: payload.agent, title: t("claude.done", { project: payload.project }), sub: payload.text }, asks().length ? null : 5);
});

listen<Note>("claude:waiting", ({ payload }) => {
  const old = claude.sessions.find((s) => s.id === payload.session);
  if (old?.state !== "done") track(payload, "done", old?.detail);
  const quiet = claude.queue.length || peeks.current?.kind === "claude";
  note({ tone: "waiting", agent: payload.agent, title: t("claude.waiting", { name: payload.agent === "claude" ? "Claude" : AGENTS[payload.agent].name }), sub: payload.project }, quiet ? null : 5);
});

export async function answer(r: Request, a: Answer) {
  if (a.kind === "say") a = { ...a, text: a.text.trim() };
  drop(r.id);
  if (r.kind !== "reply" || a.kind === "say") track(r, "working");
  try {
    await invoke("claude_answer", { id: r.id, answer: a });
  } catch {
    if (a.kind !== "pass") note({ tone: "handed", title: t("claude.handedBack"), sub: r.project }, 4);
    return;
  }
  if (a.kind === "pass") {
    if (r.kind === "reply") return dismissPeek("claudeNote");
    if (asks().length) showHead();
    else dismissPeek("claude");
    return;
  }
  const ok = a.kind !== "deny" && a.kind !== "decline" && a.kind !== "revise";
  const title = a.kind === "say" ? t("claude.sent") : a.kind === "revise" ? t("claude.revised") : ok ? t("claude.allowed") : t("claude.denied");
  note({ tone: ok ? "ok" : "no", title, sub: `${heading(r)} · ${r.project}` }, asks().length ? null : 2);
  if (asks().length) showHead();
}

export function heading(r: Request) {
  if (r.kind === "question") return r.message || t("claude.question");
  if (r.kind === "choice") return r.questions.length > 1 ? t("claude.questions", { n: r.questions.length }) : t("claude.question");
  if (r.kind === "plan") return t("claude.planReady");
  if (r.kind === "reply") return t("claude.done", { project: r.project });
  return t("claude.allowTool", { tool: r.tool ?? "?", project: r.project });
}
