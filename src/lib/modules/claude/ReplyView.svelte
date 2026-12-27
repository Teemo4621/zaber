<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import { t } from "$lib/i18n.svelte";
  import { reduceMotion } from "$lib/theme.svelte";
  import { answer, claude, hold, type Request } from "./claude.svelte";
  import Md from "./Md.svelte";

  let { request, keys }: { request: Request; keys: boolean } = $props();

  const draft = $derived(claude.drafts[request.id]);
  const send = () => draft.text.trim() && answer(request, { kind: "say", text: draft.text });

  let field = $state<HTMLInputElement>();
  $effect(() => {
    if (keys) field?.focus();
  });

  let bar = $state<HTMLSpanElement>();
  $effect(() => {
    const left = Math.max(0, draft.until - Date.now());
    const still = reduceMotion();
    const run = bar?.animate([{ transform: `scaleX(${still ? 1 : Math.min(1, left / (request.seconds * 1000))})` }, { transform: still ? "scaleX(1)" : "scaleX(0)" }], { duration: left, fill: "forwards" });
    return () => run?.cancel();
  });
</script>

{#if request.detail}<div class="scroll paper"><Md source={request.detail} /></div>{/if}
<div class="actions">
  <input
    class="field grow"
    placeholder={t("claude.replyHint")}
    aria-label={t("claude.replyHint")}
    maxlength="8000"
    bind:this={field}
    bind:value={draft.text}
    oninput={() => hold(request)}
    onkeydown={(e) => e.key === "Enter" && !e.isComposing && send()}
  />
  <button class="btn icon" aria-label={t("claude.replyClose")} onclick={() => answer(request, { kind: "pass" })}><Icon name="x" size={14} /></button>
  <button class="btn solid" style:background="var(--accent-media)" disabled={!draft.text.trim()} onclick={send}>{t("claude.send")}</button>
</div>
<span class="time" aria-hidden="true"><span bind:this={bar}></span></span>

<style>
  .time {
    height: 2px;
    margin-top: -4px;
    border-radius: 1px;
    background: var(--notch-hover);
    overflow: hidden;
    flex: none;
  }
  .time span {
    display: block;
    height: 100%;
    background: var(--accent-media);
    transform-origin: left;
  }
</style>
