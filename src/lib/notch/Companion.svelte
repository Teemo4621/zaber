<script module lang="ts">
  let wakeNext = false;
  export const wakeCompanion = () => (wakeNext = true);
</script>

<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { settings } from "$lib/settings.svelte";
  import { companion } from "./companionCue.svelte";
  import Face, { type Mood } from "./Face.svelte";

  const look = $derived(settings.value.look);
  const NEXT: Record<Mood, [Mood, number] | null> = {
    away: ["awake", 8_000],
    wave: ["awake", 1_600],
    happy: ["awake", 2_600],
    startle: ["awake", 1_400],
    curious: ["awake", 2_600],
    cheer: ["awake", 2_600],
    awake: null,
    yawn: ["asleep", 2_400],
    asleep: null,
    dance: null,
  };
  const HABITS = {
    calm: { blinks: 3, glances: 1 },
    normal: { blinks: 7, glances: 3 },
    lively: { blinks: 14, glances: 8 },
  };
  const BUSY_MS = 60_000;

  let { awake = false }: { awake?: boolean } = $props();
  let mood = $state<Mood>(untrack(() => awake) || wakeNext ? "awake" : (companion.cue ?? (companion.napped ? "wave" : "away")));
  wakeNext = false;
  companion.cue = null;
  let blink = $state(false);
  let glance = $state(0);

  let timers: ReturnType<typeof setTimeout>[] = [];
  const later = (ms: number, fn: () => void) => timers.push(setTimeout(fn, ms));
  function shut(at: number) {
    later(at, () => (blink = true));
    later(at + 130, () => (blink = false));
  }
  function live() {
    const sleep = look.sleep * 1000;
    const span = sleep ? Math.min(sleep, BUSY_MS) : BUSY_MS;
    const { blinks, glances } = HABITS[look.energy];
    for (let i = 0; i < blinks; i++) {
      const at = ((i + 0.2 + Math.random() * 0.6) * span) / blinks;
      shut(at);
      if (Math.random() < 0.25) shut(at + 240);
    }
    for (let i = 0; i < glances; i++) {
      const at = ((i + 0.3 + Math.random() * 0.5) * span) / glances;
      const side = Math.random() < 0.5 ? -2 : 2;
      later(at, () => (glance = side));
      later(at + 650, () => (glance = -side));
      later(at + 1_400, () => (glance = 0));
    }
    if (sleep) later(sleep, () => enter("yawn"));
  }
  function enter(next: Mood) {
    timers.forEach(clearTimeout);
    timers = [];
    mood = next;
    blink = false;
    glance = 0;
    companion.napped = next === "asleep";
    if (next === "awake") live();
    const step = NEXT[next];
    if (step) later(step[1], () => enter(step[0]));
  }
  $effect(() => {
    void [look.sleep, look.energy];
    untrack(() => enter(mood));
  });
  onDestroy(() => timers.forEach(clearTimeout));

  $effect(() => {
    const cue = companion.cue;
    if (!cue) return;
    companion.cue = null;
    untrack(() => enter(cue));
  });

  const gaze = $derived(mood === "awake" || mood === "happy" ? (companion.near ?? glance) : 0);
</script>

<Face {look} {mood} {blink} {gaze} />
