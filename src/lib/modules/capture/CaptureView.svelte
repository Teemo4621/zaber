<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import { t } from "$lib/i18n.svelte";
  import { capture, KINDS, reading, saveCapture, whenText } from "./capture.svelte";

  let { onsaved }: { onsaved: (saved: NonNullable<ReturnType<typeof saveCapture>>) => void } = $props();

  const now = $derived(reading());
  let field = $state<HTMLInputElement>();
  $effect(() => field?.focus());

  function submit(e?: SubmitEvent) {
    e?.preventDefault();
    const saved = saveCapture();
    if (saved) onsaved(saved);
  }
  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === "Tab") {
      e.preventDefault();
      capture.pick = KINDS[(KINDS.indexOf(now.kind) + (e.shiftKey ? 2 : 1)) % 3];
    }
  }
</script>

<form onsubmit={submit}>
  <div class="line">
    <input bind:this={field} bind:value={capture.text} {onkeydown} placeholder={t("cap.placeholder")} aria-label={t("cap.title")} maxlength="200" spellcheck="false" autocomplete="off" />
    <button class="btn icon" type="submit" aria-label={t("cap.save")} disabled={!now.title}><Icon name="check" size={16} /></button>
  </div>
  <div class="line">
    <div class="kinds" role="radiogroup" aria-label={t("cap.kind")}>
      {#each KINDS as k (k)}
        <button type="button" role="radio" aria-checked={now.kind === k} class:on={now.kind === k} onclick={() => ((capture.pick = k), field?.focus())}>{t(`cap.${k}`)}</button>
      {/each}
    </div>
    <kbd>Tab</kbd>
    <span class="when" aria-live="polite">{capture.text.trim() ? whenText(now) : ""}</span>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: 10px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 36px;
    box-sizing: border-box;
    border: 1px solid #ffffff22;
    border-radius: 12px;
    background: var(--notch-surface);
    color: var(--notch-fg);
    font: inherit;
    font-size: 15px;
    padding: 0 14px;
    color-scheme: dark;
  }
  input:focus {
    outline: none;
    border-color: #ffffff4d;
  }
  input::placeholder {
    color: var(--notch-fg-dim);
  }
  .kinds {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: 14px;
    background: var(--notch-surface);
  }
  .kinds button {
    height: 24px;
    padding: 0 12px;
    border-radius: 12px;
    font-size: 13px;
    display: grid;
    place-items: center;
    color: var(--notch-fg-dim);
    transition:
      background-color 150ms ease-out,
      color 150ms ease-out;
  }
  .kinds button:hover {
    color: var(--notch-fg);
  }
  .kinds button.on {
    background: var(--accent-focus);
    color: #000;
    font-weight: 600;
  }
  kbd {
    font: inherit;
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 5px;
    color: var(--notch-fg-dim);
    border: 1px solid #ffffff26;
  }
  .when {
    flex: 1;
    min-width: 0;
    text-align: right;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }
</style>
