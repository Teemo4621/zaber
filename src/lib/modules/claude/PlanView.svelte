<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { answer, claude, type Request } from "./claude.svelte";
  import Md from "./Md.svelte";

  let { request, keys }: { request: Request; keys: boolean } = $props();

  const draft = $derived(claude.drafts[request.id]);
  const revise = () => draft.text.trim() && answer(request, { kind: "revise", message: draft.text });

  function onKey(e: KeyboardEvent) {
    if (!keys || e.repeat || e.key !== "Enter" || (e.target as HTMLElement).closest("input, button")) return;
    answer(request, { kind: "approve", edits: false });
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="scroll paper"><Md source={request.detail} /></div>
<div class="actions">
  <input
    class="field grow"
    placeholder={t("claude.planChange")}
    aria-label={t("claude.planChange")}
    maxlength="4000"
    bind:value={draft.text}
    onkeydown={(e) => e.key === "Enter" && !e.isComposing && revise()}
  />
  {#if draft.text.trim()}
    <button class="btn solid" style:background="var(--accent-focus)" onclick={revise}>{t("claude.planRevise")}</button>
  {:else}
    <button class="btn" onclick={() => answer(request, { kind: "approve", edits: true })}>{t("claude.planAuto")}</button>
    <button class="btn solid" style:background="var(--accent-focus)" onclick={() => answer(request, { kind: "approve", edits: false })}>{t("claude.planApprove")}{#if keys}<kbd>Enter</kbd>{/if}</button>
  {/if}
</div>
