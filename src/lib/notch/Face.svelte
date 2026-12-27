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
        <circle cx={x} cy="13" r="4.8" />
      {:else if look.eyes === "square"}
        <rect x={x - 4.2} y="8.6" width="8.4" height="8.8" rx="2.4" />
      {:else if look.eyes === "cat"}
        <ellipse cx={x} cy="13" rx="4.7" ry="5.4" />
        <ellipse class="slit" cx={x} cy="13" rx="1.2" ry="3.9" />
      {:else if look.eyes === "sleepy"}
        <path d="M{x - 4.8} 11.4a1 1 0 0 1 1-1h7.6a1 1 0 0 1 1 1a4.8 4.9 0 0 1-9.6 0z" />
      {:else}
        <rect x={x - 3.7} y="7.5" width="7.4" height="11" rx="3.7" />
      {/if}
    </g>
    <path class="line arc" d="M{x - 3.9} 14.8a3.9 4.2 0 0 1 7.8 0" />
  </g>
{/snippet}

<svg class="face {mood} {look.energy}" class:blink viewBox="0 {TALL.includes(look.wear) ? 0 : 1.2} 56 24" width={56 * size} height={24 * size} style:--ink={color} style:--gaze="{gaze * 1.6}px" aria-hidden="true">
  <g class="head">
    {#if look.wear === "ears"}
      <path class="line band" d="M11 9.6 12.4 2.3Q12.7 1 13.9 1.7L20 5.2Q28 3.8 36 5.2L42.1 1.7Q43.3 1 43.6 2.3L45 9.6" />
    {:else if look.wear === "antenna"}
      <path class="line band" d="M22.5 6.8Q28 4.4 33.5 6.8" />
      <g class="antenna"><path class="line" d="M28 5.4V3.4" /><circle cx="28" cy="2" r="1.9" /></g>
    {:else if look.wear === "hat"}
      <g class="hat"><path d="M19.6 4.6 20.7.8Q20.9 0 21.8 0h12.4q.9 0 1.1.8l1.1 3.8z" /><rect x="12.5" y="4" width="31" height="2.1" rx="1.05" /></g>
    {/if}
    <g class="gaze">
      {#if look.wear === "blush"}
        <ellipse class="blush" cx="11.8" cy="18.8" rx="2.7" ry="1.6" />
        <ellipse class="blush" cx="44.2" cy="18.8" rx="2.7" ry="1.6" />
      {/if}
      {@render eye(19, "left")}
      {@render eye(37, "right")}
      <g transform={look.wear === "glasses" ? "translate(0 1)" : undefined}>
        {#if mood === "yawn" || mood === "startle"}
          <ellipse class="gape" cx="28" cy="19.3" rx="2.1" ry="2.3" />
        {:else if look.mouth === "smile"}
          <path class="line" d="M25.3 18.2q2.7 2.9 5.4 0" />
        {:else if look.mouth === "cat"}
          <path class="line" d="M24.2 18.2q1.9 2.5 3.8 0q1.9 2.5 3.8 0" />
        {:else if look.mouth === "small"}
          <path class="line" d="M26.7 19h2.6" />
        {/if}
      </g>
      {#if look.wear === "glasses"}
        <path class="line rim" d="M26 12.2q2-1.4 4 0" />
        <circle class="line rim" cx="19" cy="13" r="7" />
        <circle class="line rim" cx="37" cy="13" r="7" />
      {/if}
    </g>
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
  .line {
    fill: none;
    stroke: var(--ink);
    stroke-width: 1.6;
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
  .framed {
    transform: scale(0.8);
  }
  .rim {
    stroke-width: 1.2;
    stroke: color-mix(in srgb, var(--ink) 72%, var(--notch-bg));
  }
  .blush {
    fill: var(--face-blush);
  }
  .band,
  .hat,
  .antenna {
    transition: transform 420ms cubic-bezier(0.34, 1.6, 0.64, 1);
  }
  .band {
    transform-origin: 28px 8px;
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
  :is(.asleep, .yawn) .band {
    transform: translateY(1px) scaleY(0.86);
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
    transform-origin: 28px 19.3px;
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
