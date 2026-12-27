<script module lang="ts">
  export type Mood = "away" | "awake" | "yawn" | "asleep" | "wave" | "happy" | "startle" | "curious" | "cheer" | "dance";
</script>

<script lang="ts">
  import { mediaUi } from "$lib/modules/media/media.svelte";
  import type { Look } from "$lib/settings.svelte";

  let { look, mood, blink = false, gaze = 0, scale = 1 }: { look: Look; mood: Mood; blink?: boolean; gaze?: number; scale?: number } = $props();

  const color = $derived(look.color === "custom" ? look.tint : look.color === "artwork" ? (mediaUi.artColor ?? "var(--notch-fg)") : "var(--notch-fg)");
  const size = $derived(look.size * scale);
</script>

{#snippet eye(x: number, side: string)}
  <g class="eye {side}" style:transform-origin="{x}px 11px">
    <g class="open" style:transform-origin="{x}px 11px">
      {#if look.eyes === "round"}
        <circle cx={x} cy="11" r="4.6" />
      {:else if look.eyes === "square"}
        <rect x={x - 4} y="7" width="8" height="8" rx="1.8" />
      {:else if look.eyes === "cat"}
        <ellipse cx={x} cy="11" rx="4.6" ry="5.4" />
        <rect class="slit" x={x - 0.9} y="7.4" width="1.8" height="7.2" rx="0.9" />
      {:else if look.eyes === "sleepy"}
        <path d="M{x - 4.6} 10.4h9.2a4.6 4.6 0 0 1-9.2 0z" />
      {:else}
        <rect x={x - 3.5} y="5.5" width="7" height="11" rx="3.5" />
      {/if}
    </g>
    <path class="arc" d="M{x - 3.8} 13a3.8 4.2 0 0 1 7.6 0" />
  </g>
{/snippet}

<svg class="face {mood} {look.energy}" class:blink viewBox="0 0 56 24" width={56 * size} height={24 * size} style:--ink={color} style:--gaze="{gaze * 2}px" aria-hidden="true">
  <g class="head">
    {#if look.wear === "ears"}
      <path class="wear ear-l" d="M9.5 7.5 12 .8l6 3.6z" />
      <path class="wear ear-r" d="M46.5 7.5 44 .8l-6 3.6z" />
    {:else if look.wear === "antenna"}
      <g class="antenna"><path class="line" d="M28 8V3.6" /><circle cx="28" cy="2.4" r="1.9" /></g>
    {:else if look.wear === "hat"}
      <g class="hat"><path d="M22.6 4.9 24 .4h8l1.4 4.5z" /><rect x="19.5" y="4.6" width="17" height="1.9" rx=".95" /></g>
    {/if}
    <g class="gaze">
      {@render eye(17.5, "left")}
      {@render eye(38.5, "right")}
      {#if mood === "yawn" || mood === "startle"}
        <ellipse class="line gape" cx="28" cy="18" rx="2.6" ry="2.4" />
      {:else if look.mouth === "smile"}
        <path class="line mouth" d="M24.4 16.4q3.6 3.6 7.2 0" />
      {:else if look.mouth === "cat"}
        <path class="line mouth" d="M23 16.4q2.5 3 5 0q2.5 3 5 0" />
      {:else if look.mouth === "small"}
        <path class="line mouth" d="M26.4 17.4h3.2" />
      {/if}
      {#if look.wear === "glasses"}
        <path class="line glasses" d="M24.7 11q3.3-2 6.6 0M10.4 10l-3-1M45.6 10l3-1" />
        <circle class="line glasses" cx="17.5" cy="11" r="7.2" />
        <circle class="line glasses" cx="38.5" cy="11" r="7.2" />
      {:else if look.wear === "blush"}
        <ellipse class="blush" cx="10.4" cy="16.6" rx="3" ry="1.7" />
        <ellipse class="blush" cx="45.6" cy="16.6" rx="3" ry="1.7" />
      {/if}
    </g>
  </g>
  {#if mood === "yawn"}<text class="z" x="49" y="9">z</text><text class="z two" x="52" y="6">z</text>{/if}
  {#if mood === "startle"}<text class="sign" x="50" y="9">!</text>{/if}
  {#if mood === "curious"}<text class="sign stay" x="49" y="10">?</text>{/if}
  {#if mood === "happy"}<path class="heart" d="M28 9.4s-4.2-2.7-4.2-5.6a2.3 2.3 0 0 1 4.2-1.4 2.3 2.3 0 0 1 4.2 1.4c0 2.9-4.2 5.6-4.2 5.6z" />{/if}
  {#if mood === "cheer"}
    {#each [[6, 6], [12, 1.6], [28, 1.2], [44, 1.6], [50, 6]] as [x, y], i (i)}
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
    transition: transform 420ms cubic-bezier(0.34, 1.4, 0.64, 1);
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
  .arc,
  .line {
    fill: none;
    stroke: var(--ink);
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .arc {
    stroke-width: 2.1;
    opacity: 0;
    transition: opacity 120ms ease-out;
  }
  .slit {
    fill: var(--notch-bg);
  }
  .glasses {
    stroke-width: 1.3;
    opacity: 0.75;
  }
  .blush {
    fill: var(--accent-alert);
    opacity: 0.6;
  }
  .wear,
  .hat,
  .antenna {
    transition: transform 420ms cubic-bezier(0.34, 1.6, 0.64, 1);
  }
  .ear-l {
    transform-origin: 14px 6px;
  }
  .ear-r {
    transform-origin: 42px 6px;
  }
  .antenna {
    transform-origin: 28px 8px;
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
    opacity: 0.6;
    transition-duration: 900ms;
  }
  .asleep .head {
    transform: translateY(1.5px);
    transition-duration: 900ms;
  }
  .asleep .ear-l,
  .yawn .ear-l {
    transform: rotate(-16deg);
  }
  .asleep .ear-r,
  .yawn .ear-r {
    transform: rotate(16deg);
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
    transform-origin: 28px 18px;
    animation: gape 1.7s ease-in-out both;
  }
  .startle .gape {
    animation-duration: 0.9s;
  }
  .startle .open {
    transform: scale(1.28);
  }
  .startle .head {
    animation: jolt 420ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .curious .head {
    transform: rotate(-7deg);
  }
  .curious .right .open {
    transform: scale(1.18);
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
    transform-origin: 28px 6px;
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
