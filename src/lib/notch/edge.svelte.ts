import { settings, type EdgeCue } from "$lib/settings.svelte";

const NEEDS_YOU: EdgeCue[] = ["ask", "due", "notification", "battery"];

export const edge = $state<{ cue: EdgeCue; run: number }>({ cue: "done", run: 0 });

export const needsYou = (cue: EdgeCue) => NEEDS_YOU.includes(cue);

export function flashEdge(cue: EdgeCue, preview = false) {
  if (!preview && !settings.value.edge.on[cue]) return;
  edge.cue = cue;
  edge.run++;
}
