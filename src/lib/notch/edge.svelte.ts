export type EdgeTone = "ask" | "done";

export const edge = $state<{ tone: EdgeTone; run: number }>({ tone: "done", run: 0 });

export function flashEdge(tone: EdgeTone) {
  edge.tone = tone;
  edge.run++;
}
