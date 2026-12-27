<script module lang="ts">
  export type Mood = "away" | "awake" | "yawn" | "asleep" | "wave" | "happy" | "startle" | "curious" | "cheer" | "dance";
</script>

<script lang="ts">
  import { mediaUi } from "$lib/modules/media/media.svelte";
  import type { Look } from "$lib/settings.svelte";

  let { look, mood, blink = false, gaze = 0, scale = 1 }: { look: Look; mood: Mood; blink?: boolean; gaze?: number; scale?: number } = $props();

  const color = $derived(look.color === "custom" ? look.tint : look.color === "artwork" ? (mediaUi.artColor ?? "var(--notch-fg)") : "var(--notch-fg)");
  const TALL: Look["wear"][] = ["ears", "antenna", "hat"];
  const size = $derived(look.size * scale);
</script>

{#snippet eye(x: number, side: string)}
  <g class="eye {side}" class:framed={look.wear === "glasses"} style:transform-origin="{x}px 13px">
    <g class="open" style:transform-origin="{x}px 13px">
      {#if look.eyes === "round" || (look.eyes === "sleepy" && (mood === "startle" || mood === "curious"))}
        <circle cx={x} cy="13" r="3.9" />
        <circle class="glint" cx={x + 1.3} cy="11.6" r="1.1" />
      {:else if look.eyes === "square"}
        <rect x={x - 3.5} y="9.5" width="7" height="7" rx="1.9" />
      {:else if look.eyes === "cat"}
        <ellipse cx={x} cy="13" rx="4" ry="4.5" />
        <ellipse class="glint" cx={x} cy="13" rx="1.1" ry="3.3" />
      {:else if look.eyes === "sleepy"}
        <path class="line lid" d="M{x - 3.4} 12.4q3.4 3.8 6.8 0" />
      {:else}
        <rect x={x - 3} y="8.4" width="6" height="9.2" rx="3" />
        <circle class="glint" cx={x + 0.9} cy="10.9" r="1" />
      {/if}
    </g>
    <path class="line arc" d="M{x - 3.2} 14.4a3.2 3.6 0 0 1 6.4 0" />
  </g>
{/snippet}

<svg class="face {mood} {look.energy}" class:blink viewBox="0 {TALL.includes(look.wear) ? 0 : 2.1} 56 24" width={56 * size} height={24 * size} style:--ink={color} style:--gaze="{gaze * 1.2}px" aria-hidden="true">
  <g class="head">
    {#if look.wear === "ears"}
      <path class="ear ear-l" d="M12.6 12 13 2.4q.1-1.6 1.5-.8L24 6.6z" />
      <path class="ear ear-r" d="M43.4 12 43 2.4q-.1-1.6-1.5-.8L32 6.6z" />
    {:else if look.wear === "antenna"}
      <g class="antenna"><path class="stem" d="M28 6V3" /><circle cx="28" cy="2.4" r="2.1" /></g>
    {/if}
    <rect x="10.5" y="4.8" width="35" height="18.6" rx="8.8" />
    <g class="gaze">
      {#if look.wear === "blush"}
        <ellipse class="blush" cx="15.4" cy="18" rx="2.2" ry="1.4" />
        <ellipse class="blush" cx="40.6" cy="18" rx="2.2" ry="1.4" />
      {/if}
      {@render eye(21, "left")}
      {@render eye(35, "right")}
      <g transform={look.wear === "glasses" ? "translate(0 1.6)" : undefined}>
        {#if mood === "yawn" || mood === "startle"}
          <ellipse class="gape" cx="28" cy="18.4" rx="2.1" ry="2.3" />
        {:else if look.mouth === "smile"}
          <path class="line" d="M25.6 17.2q2.4 2.7 4.8 0" />
        {:else if look.mouth === "cat"}
          <path class="line" d="M24.4 17.2q1.8 2.4 3.6 0q1.8 2.4 3.6 0" />
        {:else if look.mouth === "small"}
          <path class="line" d="M26.8 18h2.4" />
        {/if}
      </g>
      {#if look.wear === "glasses"}
        <path class="line rim" d="M26.7 12.2q1.3-1 2.6 0" />
        <circle class="line rim" cx="21" cy="13" r="5.8" />
        <circle class="line rim" cx="35" cy="13" r="5.8" />
      {/if}
    </g>
    {#if look.wear === "hat"}
      <g class="hat"><path d="M20.5 5 21.4 1Q21.6 0 22.6 0h10.8q1 0 1.2 1l.9 4z" /><rect x="15.5" y="4.3" width="25" height="2.5" rx="1.25" /></g>
    {/if}
  </g>
  {#if mood === "yawn"}<text class="z" x="48" y="10">z</text><text class="z two" x="51" y="7">z</text>{/if}
  {#if mood === "startle"}<text class="sign" x="49" y="10">!</text>{/if}
  {#if mood === "curious"}<text class="sign stay" x="48.5" y="10">?</text>{/if}
  {#if mood === "happy"}<path class="heart" d="M50 10s-3.7-2.4-3.7-5a2 2 0 0 1 3.7-1.2 2 2 0 0 1 3.7 1.2c0 2.6-3.7 5-3.7 5z" />{/if}
  {#if mood === "cheer"}
    {#each [[6, 9], [8.5, 3.5], [47.5, 3.5], [50, 9]] as [x, y], i (i)}
      <circle class="spark" cx={x} cy={y} r="1.3" style:--dx="{(x - 28) / 5}px" style:animation-delay="{i * 45}ms" />
    {/each}
  {/if}
</svg>

<style>
  .face {
    display: block;
    flex: none;
    overflow: visible;
    fill: var(--ink);
    transition: opacity 400ms ease-out;
  }
  .away {
    opacity: 0;
  }
  g,
  path,
  ellipse,
  circle {
    transform-box: view-box;
  }
  .head {
    transform-origin: 28px 20px;
    transition:
      transform 420ms cubic-bezier(0.34, 1.4, 0.64, 1),
      opacity 420ms ease-out;
  }
  .gaze {
    transform: translate(var(--gaze), 0);
    transition: transform 320ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  .open {
    transition:
      transform 260ms cubic-bezier(0.34, 1.3, 0.64, 1),
      opacity 120ms ease-out;
  }
  .gaze {
    fill: var(--face-ink);
  }
  .line {
    fill: none;
    stroke: var(--face-ink);
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .lid {
    stroke-width: 1.8;
  }
  .arc {
    stroke-width: 1.8;
    opacity: 0;
    transition: opacity 120ms ease-out;
  }
  .stem {
    stroke: var(--ink);
    stroke-width: 1.7;
  }
  .glint {
    fill: var(--ink);
  }
  .framed {
    transform: scale(0.76);
  }
  .rim {
    stroke-width: 1;
  }
  .blush {
    fill: var(--face-blush);
  }
  .hat {
    fill: var(--accent-focus);
    stroke: var(--notch-bg);
    stroke-width: 0.7;
    paint-order: stroke;
  }
  .ear,
  .hat,
  .antenna {
    transition: transform 420ms cubic-bezier(0.34, 1.6, 0.64, 1);
  }
  .ear-l {
    transform-origin: 17px 8px;
  }
  .ear-r {
    transform-origin: 39px 8px;
  }
  .antenna {
    transform-origin: 28px 6px;
  }
  .hat {
    transform-origin: 28px 6px;
  }
  .blink .open {
    transform: scaleY(0.12);
    transition-duration: 70ms;
  }
  .asleep .open {
    transform: scaleY(0.16);
    transition-duration: 900ms;
  }
  .asleep .head {
    transform: translateY(0.8px);
    opacity: 0.5;
    transition-duration: 900ms;
  }
  .asleep .ear-l,
  .yawn .ear-l {
    transform: rotate(-9deg);
  }
  .asleep .ear-r,
  .yawn .ear-r {
    transform: rotate(9deg);
  }
  .asleep .antenna {
    transform: rotate(38deg);
  }
  .yawn .open {
    transform: scaleY(0.42);
    transition-duration: 500ms;
  }
  .yawn .head {
    transform: translateY(-1px) rotate(-3deg);
    transition-duration: 700ms;
  }
  .gape {
    transform-origin: 28px 18.4px;
    animation: gape 1.7s ease-in-out both;
  }
  .startle .gape {
    animation-duration: 0.9s;
  }
  .startle .open {
    transform: scale(1.14);
  }
  .startle .head {
    animation: jolt 420ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .curious .head {
    transform: rotate(-7deg);
  }
  .curious .right .open {
    transform: scale(1.12);
  }
  .curious .left .open {
    transform: scaleY(0.78);
  }
  .curious .ear-l {
    transform: rotate(-12deg);
  }
  :is(.wave, .happy, .cheer) .open {
    opacity: 0;
  }
  :is(.wave, .happy, .cheer) .arc {
    opacity: 1;
  }
  :is(.wave, .happy) .head {
    animation: hop 420ms cubic-bezier(0.3, 0, 0.4, 1) 2;
  }
  .cheer .head {
    animation: cheer 760ms cubic-bezier(0.3, 0, 0.3, 1) 2;
  }
  :is(.wave, .happy, .cheer, .startle) .antenna {
    animation: wobble 900ms ease-out;
  }
  .dance .head {
    animation: dance 1.1s ease-in-out infinite;
  }
  .dance .antenna {
    animation: sway 1.1s ease-in-out infinite;
  }
  .z,
  .sign {
    font-size: 8px;
    font-weight: 800;
    transform-box: fill-box;
    transform-origin: center;
  }
  .z {
    opacity: 0;
    animation: z 1.8s ease-out 0.5s both;
  }
  .z.two {
    animation-delay: 0.85s;
  }
  .sign {
    fill: var(--accent-focus);
    animation: sign 1.2s ease-out both;
  }
  .sign.stay {
    animation: arrive 360ms cubic-bezier(0.34, 1.6, 0.64, 1) both;
  }
  .heart {
    fill: var(--accent-alert);
    transform-origin: 50px 6px;
    animation: heart 1.8s ease-out both;
  }
  .spark {
    fill: var(--accent-media);
    transform-box: fill-box;
    transform-origin: center;
    animation: spark 900ms ease-out both;
  }
  .spark:nth-of-type(even) {
    fill: var(--accent-bright);
  }
  @keyframes hop {
    50% {
      transform: translateY(-2.4px);
    }
  }
  @keyframes cheer {
    0%,
    100% {
      transform: none;
    }
    20% {
      transform: translateY(1px) scale(1.05, 0.9);
    }
    50% {
      transform: translateY(-3.6px) rotate(6deg) scale(0.97, 1.05);
    }
    80% {
      transform: translateY(0.8px) scale(1.04, 0.93);
    }
  }
  @keyframes jolt {
    40% {
      transform: translateY(-3px) scale(1.06);
    }
  }
  @keyframes dance {
    0%,
    100% {
      transform: translateX(-1.6px) rotate(-6deg);
    }
    25%,
    75% {
      transform: translateY(-1.6px);
    }
    50% {
      transform: translateX(1.6px) rotate(6deg);
    }
  }
  @keyframes sway {
    0%,
    100% {
      transform: rotate(14deg);
    }
    50% {
      transform: rotate(-14deg);
    }
  }
  @keyframes wobble {
    20% {
      transform: rotate(-26deg);
    }
    45% {
      transform: rotate(18deg);
    }
    70% {
      transform: rotate(-9deg);
    }
  }
  @keyframes gape {
    0%,
    100% {
      transform: scale(0);
    }
    30%,
    70% {
      transform: scale(1);
    }
  }
  @keyframes z {
    0% {
      opacity: 0;
      transform: scale(0.6);
    }
    25% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: translate(6px, -9px);
    }
  }
  @keyframes sign {
    0% {
      opacity: 0;
      transform: translateY(3px) scale(0.6);
    }
    20%,
    65% {
      opacity: 1;
      transform: none;
    }
    100% {
      opacity: 0;
    }
  }
  @keyframes arrive {
    0% {
      opacity: 0;
      transform: translateY(3px) scale(0.4) rotate(-20deg);
    }
  }
  @keyframes heart {
    0% {
      opacity: 0;
      transform: translateY(5px) scale(0.4);
    }
    25% {
      opacity: 1;
      transform: none;
    }
    100% {
      opacity: 0;
      transform: translateY(-9px);
    }
  }
  @keyframes spark {
    0% {
      opacity: 0;
      transform: scale(0.3);
    }
    30% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: translate(var(--dx), -6px) scale(0.7);
    }
  }
  :global(.reduce-motion) .face,
  :global(.reduce-motion) .face :global(*) {
    animation: none !important;
    transition: none !important;
  }
  :global(.reduce-motion) :is(.z, .heart, .spark, .sign:not(.stay)) {
    display: none;
  }
</style>
