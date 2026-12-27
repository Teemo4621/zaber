<script lang="ts">
  import { reduceMotion } from "$lib/theme.svelte";
  import { edge } from "./edge.svelte";

  let { w, h, radius, ear, island, waiting }: { w: number; h: number; radius: number; ear: number; island: boolean; waiting: boolean } = $props();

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
  const RUN = { ask: { laps: 2, ms: 2_600 }, done: { laps: 1, ms: 1_500 } };

  let comet = $state<SVGGElement>();
  let halo = $state<SVGGElement>();
  let seen = edge.run;
  $effect(() => {
    if (edge.run === seen) return;
    seen = edge.run;
    const { laps, ms } = RUN[edge.tone];
    halo?.animate([{ opacity: 0 }, { opacity: 0.35, offset: 0.2 }, { opacity: 0.35, offset: 0.55 }, { opacity: 1, offset: 0.75 }, { opacity: 0 }], { duration: ms + 700, easing: "ease-out" });
    if (reduceMotion() || !comet) return;
    comet.animate([{ opacity: 0 }, { opacity: 1, offset: 0.08 }, { opacity: 1, offset: 0.85 }, { opacity: 0 }], { duration: ms });
    [...comet.children].forEach((tail, i) =>
      tail.animate([{ strokeDashoffset: TAILS[i].len }, { strokeDashoffset: TAILS[i].len - 100 * laps }], { duration: ms, easing: "cubic-bezier(0.45, 0.05, 0.35, 1)" }),
    );
  });
</script>

<svg class="edge {edge.tone}" class:waiting width={w} height={h} aria-hidden="true">
  <g class="halo">
    <g bind:this={halo} class="flash">
      {@render ring()}
    </g>
    <g class="rest">
      {@render ring()}
    </g>
  </g>
  <g class="comet" bind:this={comet}>
    {#each TAILS as tail (tail.len)}
      <path d={path} pathLength="100" stroke-width={tail.width} stroke-dasharray="{tail.len} {100 - tail.len}" opacity={tail.opacity} class:core={tail.len === 9} />
    {/each}
  </g>
</svg>

{#snippet ring()}
  <path d={path} stroke-width="10" opacity="0.1" />
  <path d={path} stroke-width="5" opacity="0.16" />
  <path d={path} stroke-width="1.6" opacity="0.7" />
{/snippet}

<style>
  .edge {
    position: absolute;
    left: 0;
    top: 0;
    overflow: visible;
    pointer-events: none;
    z-index: 1;
    --c: var(--accent-media);
  }
  .ask,
  .waiting {
    --c: var(--accent-focus);
  }
  path {
    fill: none;
    stroke: var(--c);
    stroke-linecap: round;
  }
  .core {
    stroke: color-mix(in srgb, var(--c) 35%, white);
  }
  .comet,
  .flash {
    opacity: 0;
  }
  .rest {
    opacity: 0;
    transition: opacity 600ms ease-out;
  }
  .waiting .rest {
    opacity: 0.75;
    transition-delay: 2s;
  }
</style>
