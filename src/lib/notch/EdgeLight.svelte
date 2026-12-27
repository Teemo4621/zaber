<script lang="ts">
  import { reduceMotion } from "$lib/theme.svelte";
  import { settings } from "$lib/settings.svelte";
  import { media, mediaUi } from "$lib/modules/media/media.svelte";
  import { edge, needsYou } from "./edge.svelte";

  let { w, h, radius, ear, island, waiting, solid = false }: { w: number; h: number; radius: number; ear: number; island: boolean; waiting: boolean; solid?: boolean } = $props();

  const r = $derived(Math.min(radius, h / 2, w / 2));
  const path = $derived(
    island
      ? `M${w / 2} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`
      : `M${-ear} 0A${ear} ${ear} 0 0 1 0 ${ear}V${h - r}A${r} ${r} 0 0 0 ${r} ${h}H${w - r}A${r} ${r} 0 0 0 ${w} ${h - r}V${ear}A${ear} ${ear} 0 0 1 ${w + ear} 0`,
  );
  const TAILS = [
    { len: 34, width: 9, opacity: 0.12 },
    { len: 30, width: 5, opacity: 0.2 },
    { len: 26, width: 2, opacity: 0.35 },
    { len: 18, width: 2.2, opacity: 0.5 },
    { len: 9, width: 2, opacity: 1 },
  ];
  const LIGHTS = {
    run: [{ at: 0, flip: false }],
    meet: [{ at: 0, flip: false }, { at: 0, flip: true }],
    chase: [0, 25, 50, 75].map((at) => ({ at, flip: false })),
    draw: [],
    pulse: [],
  };
  const look = $derived(settings.value.edge);
  const art = $derived(media.now ? mediaUi.artColor : null);
  const urgent = $derived(needsYou(edge.cue));
  const tint = $derived((look.artwork && art) || (edge.cue === "song" && art) || (urgent ? look.ask : look.done));
  const resting = $derived((look.artwork && art) || (waiting ? look.ask : (art ?? look.done)));
  const lit = $derived(waiting || (look.music && !!media.now?.playing));
  const lights = $derived(LIGHTS[look.style]);
  const short = $derived(look.style === "chase" ? 0.5 : 1);
  const RUN = { ask: { laps: 2, ms: 2_600 }, done: { laps: 1, ms: 1_500 } };

  let comet = $state<SVGGElement>();
  let halo = $state<SVGGElement>();
  let line = $state<SVGGElement>();
  let seen = edge.run;
  $effect(() => {
    if (edge.run === seen) return;
    seen = edge.run;
    const run = RUN[urgent ? "ask" : "done"];
    const { laps } = run;
    const ms = run.ms * look.speed;
    const lap = { duration: ms / laps, iterations: laps };
    if (reduceMotion()) return void halo?.animate([{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 0 }], { duration: ms + 700, easing: "ease-out" });
    if (look.style === "pulse") return void halo?.animate([{ opacity: 0 }, { opacity: 1, offset: 0.4 }, { opacity: 0 }], { ...lap, easing: "ease-in-out" });
    if (look.style === "draw") {
      line?.animate([{ opacity: 1 }, { opacity: 1, offset: 0.7 }, { opacity: 0 }], lap);
      for (const path of line?.children ?? [])
        path.animate([{ strokeDashoffset: 100, easing: "cubic-bezier(0.45, 0.05, 0.35, 1)" }, { strokeDashoffset: 0, offset: 0.65 }, { strokeDashoffset: 0 }], lap);
      return;
    }
    halo?.animate([{ opacity: 0 }, { opacity: 0.35, offset: 0.2 }, { opacity: 0.35, offset: 0.55 }, { opacity: 1, offset: 0.75 }, { opacity: 0 }], { duration: ms + 700, easing: "ease-out" });
    const meet = look.style === "meet";
    const time = meet ? lap : { duration: ms };
    comet?.animate([{ opacity: 0 }, { opacity: 1, offset: 0.08 }, { opacity: 1, offset: 0.85 }, { opacity: 0 }], time);
    lights.forEach(({ at }, n) =>
      [...(comet?.children[n].children ?? [])].forEach((tail, i) => {
        const from = TAILS[i].len * short - at;
        tail.animate([{ strokeDashoffset: from }, { strokeDashoffset: from - (meet ? 50 : 100 * laps) }], { ...time, easing: "cubic-bezier(0.45, 0.05, 0.35, 1)" });
      }),
    );
  });
</script>

<svg class="edge" class:waiting class:lit style:--c={tint} width={w} height={h} aria-hidden="true">
  {#if solid}<path class="solid" d={path} />{/if}
  <g class="halo">
    <g bind:this={halo} class="flash">
      {@render ring()}
    </g>
    <g class="rest" style:--c={resting}>
      {@render ring()}
    </g>
  </g>
  <g class="line" bind:this={line}>
    {@render ring(100)}
  </g>
  <g class="comet" bind:this={comet}>
    {#each lights as light, n (n)}
      <g transform={light.flip ? `translate(${w} 0) scale(-1 1)` : undefined}>
        {#each TAILS as tail (tail.len)}
          <path d={path} pathLength="100" stroke-width={tail.width * look.size} stroke-dasharray="{tail.len * short} {100 - tail.len * short}" opacity={tail.opacity} class:core={tail.len === 9} />
        {/each}
      </g>
    {/each}
  </g>
</svg>

{#snippet ring(dash?: number)}
  <path d={path} pathLength={dash} stroke-dasharray={dash} stroke-width={10 * look.size} opacity="0.1" />
  <path d={path} pathLength={dash} stroke-dasharray={dash} stroke-width={5 * look.size} opacity="0.16" />
  <path d={path} pathLength={dash} stroke-dasharray={dash} stroke-width={1.6 * look.size} opacity="0.7" />
{/snippet}

<style>
  .edge {
    position: absolute;
    left: 0;
    top: 0;
    overflow: visible;
    pointer-events: none;
    z-index: 1;
  }
  path {
    fill: none;
    stroke: var(--c);
    stroke-linecap: round;
    transition: stroke 600ms ease-out;
  }
  .solid {
    fill: var(--notch-bg);
    stroke: none;
  }
  .core {
    stroke: color-mix(in srgb, var(--c) 35%, white);
  }
  .comet,
  .line,
  .flash {
    opacity: 0;
  }
  .rest {
    opacity: 0;
    transition: opacity 600ms ease-out;
  }
  .lit .rest {
    opacity: 0.75;
  }
  .waiting .rest {
    transition-delay: 2s;
  }
</style>
