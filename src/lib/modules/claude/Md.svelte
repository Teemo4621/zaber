<script lang="ts">
  import { parseMd, type Span } from "./md";

  let { source }: { source: string } = $props();
  const blocks = $derived(parseMd(source));
</script>

{#snippet inline(list: Span[])}
  {#each list as s, i (i)}{#if s.style === "bold"}<b>{s.text}</b>{:else if s.style === "code"}<code>{s.text}</code>{:else}{s.text}{/if}{/each}
{/snippet}

<div class="md">
  {#each blocks as b, i (i)}
    {#if b.kind === "h"}
      <p class="h" class:top={b.level < 3}>{@render inline(b.spans)}</p>
    {:else if b.kind === "li"}
      <p class="li" style:padding-left="{b.depth * 14}px"><span class="mark">{b.mark}</span><span>{@render inline(b.spans)}</span></p>
    {:else if b.kind === "code"}
      <pre>{b.text}</pre>
    {:else if b.kind === "hr"}
      <hr />
    {:else}
      <p>{@render inline(b.spans)}</p>
    {/if}
  {/each}
</div>

<style>
  .md {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    font-size: 13px;
    line-height: 1.45;
    user-select: text;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
    white-space: pre-line;
  }
  .h {
    font-weight: 650;
    margin-top: 4px;
  }
  .h.top {
    font-size: 15px;
  }
  .li {
    display: flex;
    gap: 7px;
  }
  .mark {
    flex: none;
    color: var(--notch-fg-dim);
    font-variant-numeric: tabular-nums;
  }
  code,
  pre {
    font: 12px "Cascadia Mono", Consolas, ui-monospace, monospace;
  }
  code {
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--notch-hover);
  }
  pre {
    margin: 0;
    padding: 8px 10px;
    border-radius: 8px;
    background: #ffffff0f;
    white-space: pre-wrap;
  }
  hr {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--notch-hover);
    margin: 2px 0;
  }
</style>
