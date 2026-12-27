import { persisted } from "./store.svelte";

export const TAB_IDS = ["media", "calendar", "focus", "todo", "notes", "water", "shelf"] as const;
export type TabId = (typeof TAB_IDS)[number];
export const PEEK_KINDS = ["volume", "caps", "layout", "power", "network", "audio", "notification", "battery", "brightness", "clipboard", "devices", "deviceBattery", "mic", "privacy", "files"] as const;
export type PeekKind = (typeof PEEK_KINDS)[number];

export const LOOK = {
  eyes: ["capsule", "round", "square", "cat", "sleepy"],
  mouth: ["none", "smile", "cat", "small"],
  wear: ["none", "ears", "antenna", "hat", "glasses", "blush"],
  color: ["white", "custom", "artwork"],
  energy: ["calm", "normal", "lively"],
  sleep: [30, 60, 300, 0],
} as const;
export const EDGE = {
  style: ["run", "meet", "chase", "draw", "pulse"],
  size: [0.6, 1, 1.6],
  speed: [1.5, 1, 0.65],
  cues: ["ask", "done", "song", "focus", "due", "notification", "battery"],
} as const;
export type EdgeCue = (typeof EDGE.cues)[number];
export type Edge = { on: Record<EdgeCue, boolean>; artwork: boolean; music: boolean; style: (typeof EDGE.style)[number]; ask: string; done: string; size: (typeof EDGE.size)[number]; speed: (typeof EDGE.speed)[number] };
type Of<K extends keyof typeof LOOK> = (typeof LOOK)[K][number];
export type Look = {
  eyes: Of<"eyes">;
  mouth: Of<"mouth">;
  wear: Of<"wear">;
  color: Of<"color">;
  tint: string;
  size: number;
  energy: Of<"energy">;
  sleep: Of<"sleep">;
  dance: boolean;
};

export type Settings = {
  language: "en" | "th";
  display: "main" | "cursor";
  openDelay: number;
  hideFullscreen: boolean;
  companion: boolean;
  look: Look;
  edgeLight: boolean;
  edge: Edge;
  tabs: { id: TabId; on: boolean }[];
  openTo: "live" | "last" | "first";
  lastTab: TabId | "agents";
  pillPriority: "focus" | "media";
  lyrics: boolean;
  calendarHeadsUp: number;
  upNext: number;
  peeks: Record<PeekKind, boolean>;
  peekSeconds: number;
  volumeKeys: boolean;
  claudeWait: number;
  claudeReply: number;
  notchStyle: "black" | "graphite" | "glass";
  shape: "notch" | "island";
  notchSize: number;
  fade: boolean;
  textSize: "standard" | "large";
  motion: "system" | "reduce";
  accents: { media: string; hud: string };
  useSystemAccent: boolean;
  followArtwork: boolean;
  glow: boolean;
  welcomed: boolean;
  autoUpdate: boolean;
  water: { goalMl: number; bottleMl: number; fromHour: number; toHour: number; everyMin: number };
};

export const DEFAULT_SETTINGS: Settings = {
  language: "en",
  display: "main",
  openDelay: 150,
  hideFullscreen: true,
  companion: true,
  look: { eyes: "capsule", mouth: "none", wear: "none", color: "white", tint: "#64d2ff", size: 1, energy: "normal", sleep: 60, dance: false },
  edgeLight: true,
  edge: { on: { ask: true, done: true, song: false, focus: false, due: false, notification: false, battery: false }, artwork: false, music: false, style: "run", ask: "#ff9f0a", done: "#30d158", size: 1, speed: 1 },
  tabs: TAB_IDS.map((id) => ({ id, on: true })),
  openTo: "last",
  lastTab: "media",
  pillPriority: "focus",
  lyrics: true,
  calendarHeadsUp: 5,
  upNext: 60,
  peeks: { volume: true, caps: true, layout: true, power: true, network: true, audio: true, notification: true, battery: true, brightness: true, clipboard: true, devices: true, deviceBattery: true, mic: true, privacy: true, files: true },
  peekSeconds: 2,
  volumeKeys: true,
  claudeWait: 60,
  claudeReply: 30,
  notchStyle: "black",
  shape: "notch",
  notchSize: 1,
  fade: false,
  textSize: "standard",
  motion: "system",
  accents: { media: "#30d158", hud: "#f5f5f7" },
  useSystemAccent: false,
  followArtwork: false,
  glow: true,
  welcomed: false,
  autoUpdate: true,
  water: { goalMl: 2000, bottleMl: 500, fromHour: 8, toHour: 20, everyMin: 60 },
};

export const LOOK_SIZE = { min: 0.8, max: 1.4 };

const HEX = /^#[0-9a-f]{6}$/i;

function mergeEdge(saved: unknown): Edge {
  const s = (saved && typeof saved === "object" ? saved : {}) as Partial<Edge>;
  const d = DEFAULT_SETTINGS.edge;
  const on = (s.on && typeof s.on === "object" ? s.on : {}) as Partial<Edge["on"]>;
  return {
    on: Object.fromEntries(EDGE.cues.map((c) => [c, typeof on[c] === "boolean" ? on[c] : d.on[c]])) as Edge["on"],
    artwork: s.artwork === true,
    music: s.music === true,
    style: EDGE.style.includes(s.style!) ? s.style! : d.style,
    ask: HEX.test(s.ask ?? "") ? s.ask! : d.ask,
    done: HEX.test(s.done ?? "") ? s.done! : d.done,
    size: EDGE.size.includes(s.size!) ? s.size! : d.size,
    speed: EDGE.speed.includes(s.speed!) ? s.speed! : d.speed,
  };
}

function mergeLook(saved: unknown): Look {
  const s = (saved && typeof saved === "object" ? saved : {}) as Partial<Look>;
  const d = DEFAULT_SETTINGS.look;
  const one = <K extends keyof typeof LOOK>(k: K) => ((LOOK[k] as readonly unknown[]).includes(s[k]) ? s[k] : d[k]) as Look[K];
  const size = typeof s.size === "number" && Number.isFinite(s.size) ? s.size : d.size;
  return {
    eyes: one("eyes"),
    mouth: one("mouth"),
    wear: one("wear"),
    color: one("color"),
    energy: one("energy"),
    sleep: one("sleep"),
    tint: HEX.test(s.tint ?? "") ? s.tint! : d.tint,
    size: Math.min(LOOK_SIZE.max, Math.max(LOOK_SIZE.min, size)),
    dance: s.dance === true,
  };
}

export function mergeSettings(saved: unknown): Settings {
  const s = (saved && typeof saved === "object" ? saved : {}) as Partial<Settings>;
  const tabs = (Array.isArray(s.tabs) ? s.tabs : []).filter((t) => TAB_IDS.includes(t?.id));
  for (const id of TAB_IDS) if (!tabs.some((t) => t.id === id)) tabs.push({ id, on: true });
  const d = DEFAULT_SETTINGS;
  return {
    ...d,
    ...s,
    tabs,
    lastTab: TAB_IDS.includes(s.lastTab as TabId) || s.lastTab === "agents" ? s.lastTab! : d.lastTab,
    notchSize: notchScale(s.notchSize),
    look: mergeLook(s.look),
    edge: mergeEdge(s.edge),
    peeks: { ...d.peeks, ...s.peeks },
    accents: { ...d.accents, ...s.accents },
    water: { ...d.water, ...s.water },
  };
}

export const settings = persisted("settings", DEFAULT_SETTINGS, mergeSettings);

export const updateSettings = (patch: Partial<Settings>) => settings.save({ ...settings.value, ...patch });

const LEGACY_SIZE: Record<string, number> = { compact: 0.88, standard: 1, large: 1.16 };
export const NOTCH_SIZE = { min: 0.8, max: 1.3 };

function notchScale(v: unknown) {
  const n = typeof v === "number" ? v : typeof v === "string" ? LEGACY_SIZE[v] : NaN;
  return Number.isFinite(n) ? Math.min(NOTCH_SIZE.max, Math.max(NOTCH_SIZE.min, n)) : 1;
}
