<script lang="ts">
  import AgentLogo from "$lib/agents/AgentLogo.svelte";
  import { t } from "$lib/i18n.svelte";
  import Icon from "$lib/Icon.svelte";
  import ChoiceView from "./ChoiceView.svelte";
  import { answer, asks, claude, heading, hold, type Request } from "./claude.svelte";
  import PlanView from "./PlanView.svelte";
  import ReplyView from "./ReplyView.svelte";

  let { request, armed, keys = false }: { request: Request; armed: boolean; keys?: boolean } = $props();

  let values = $state<Record<string, string | number | boolean>>({});
  $effect(() => {
    request.id;
    telling = false;
    values = Object.fromEntries(request.fields.filter((f) => f.kind === "boolean").map((f) => [f.name, false]));
  });
  const ready = $derived(request.fields.every((f) => !f.required || (values[f.name] !== undefined && values[f.name] !== "")));
  const more = $derived(asks().filter((r) => r.id !== request.id).length);

  let telling = $state(false);
  const draft = $derived(claude.drafts[request.id]);
  const file = $derived(request.diff ? request.detail.split("\n", 1)[0] : "");
  const lines = $derived(request.diff ? request.detail.split("\n").slice(1) : []);
  const deny = () => answer(request, { kind: "deny", message: draft.text });
  const isField = (e: FocusEvent) => (e.target as HTMLElement).matches("input");
</script>

<div class="ask" inert={!armed} oninput={() => hold(request)} onfocusin={(e) => isField(e) && (claude.typing = true)} onfocusout={(e) => isField(e) && (claude.typing = false)}>
  <div class="head">
    <span class="badge"><AgentLogo agent="claude" /></span>
    <span class="who">
      <b>{heading(request)}</b>
      <span>Claude Code · {request.project}{more > 0 ? ` · ${t("claude.more", { n: more })}` : ""}</span>
    </span>
  </div>

  {#if request.kind === "choice"}
    <ChoiceView {request} {keys} />
  {:else if request.kind === "plan"}
    <PlanView {request} {keys} />
  {:else if request.kind === "reply"}
    <ReplyView {request} {keys} />
  {:else if request.kind === "permission"}
    {#if request.diff}
      <div class="code diff">
        <span class="file">{file}</span>
        {#each lines as l, i (i)}<span class:add={l[0] === "+"} class:cut={l[0] === "-"}>{l}</span>{/each}
      </div>
    {:else}
      <pre class="code">{request.detail}</pre>
    {/if}
    {#if request.rules.length}<span class="rules">{t("claude.alwaysRule", { rules: request.rules.join(", ") })}</span>{/if}
    {#if telling}
      <div class="actions">
        <button class="btn icon" aria-label={t("claude.back")} onclick={() => (telling = false)}><Icon name="x" size={14} /></button>
        <!-- svelte-ignore a11y_autofocus -->
        <input class="field grow" autofocus placeholder={t("claude.tell")} aria-label={t("claude.tell")} maxlength="4000" bind:value={draft.text} onkeydown={(e) => e.key === "Enter" && !e.isComposing && deny()} />
        <button class="btn solid" style:background="var(--accent-focus)" disabled={!draft.text.trim()} onclick={deny}>{t("claude.send")}</button>
      </div>
    {:else}
    <div class="actions">
      <button class="btn icon" aria-label={t("claude.close")} title={t("claude.close")} onclick={() => answer(request, { kind: "pass" })}><Icon name="terminal" size={14} /></button>
      <button class="btn icon" aria-label={t("claude.tell")} title={t("claude.tell")} onclick={() => (telling = true)}><Icon name="pencil" size={14} /></button>
      <button class="btn" onclick={() => answer(request, { kind: "deny" })}>{t("claude.deny")}{#if keys}<kbd>Esc</kbd>{/if}</button>
      {#if request.canAlways}
        <button class="btn" onclick={() => answer(request, { kind: "allow", always: true })}>{t("claude.always")}{#if keys}<kbd>A</kbd>{/if}</button>
      {/if}
      <button class="btn solid" style:background="var(--accent-focus)" onclick={() => answer(request, { kind: "allow", always: false })}>{t("claude.allowOnce")}{#if keys}<kbd>Enter</kbd>{/if}</button>
    </div>
    {/if}
  {:else}
    <div class="fields">
      {#each request.fields as f (f.name)}
        {#if f.kind === "enum"}
          <div class="opts" role="radiogroup" aria-label={f.title}>
            {#each f.options as o, i (o)}
              <button class="opt" class:on={values[f.name] === o} role="radio" aria-checked={values[f.name] === o} onclick={() => (values[f.name] = o)}>
                <span class="k">{i + 1}</span>{o}
              </button>
            {/each}
          </div>
        {:else if f.kind === "boolean"}
          <label class="check"><input type="checkbox" bind:checked={values[f.name] as boolean} />{f.title}</label>
        {:else}
          <input
            class="field"
            type={f.kind === "number" ? "number" : "text"}
            placeholder={f.title}
            aria-label={f.title}
            oninput={(e) => (values[f.name] = f.kind === "number" ? +e.currentTarget.value : e.currentTarget.value)}
          />
        {/if}
      {/each}
    </div>
    <div class="actions">
      <button class="btn ghost" onclick={() => answer(request, { kind: "pass" })}>{t("claude.close")}</button>
      <button class="btn" onclick={() => answer(request, { kind: "decline" })}>{t("claude.decline")}{#if keys}<kbd>Esc</kbd>{/if}</button>
      <button class="btn solid" style:background="var(--accent-focus)" disabled={!ready} onclick={() => answer(request, { kind: "accept", content: values })}>{t("claude.answer")}</button>
    </div>
  {/if}
</div>

<style>
  .rules {
    font-size: 12px;
    color: var(--notch-fg-dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex: none;
  }
  .ask :global(kbd) {
    font: inherit;
    font-size: 10px;
    margin-left: 6px;
    padding: 0 5px;
    border-radius: 4px;
    border: 1px solid currentColor;
    opacity: 0.7;
  }
  .ask {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .badge {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    flex: none;
    background: var(--notch-surface);
  }
  .who {
    display: grid;
    min-width: 0;
    line-height: 1.3;
  }
  .who b,
  .who span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .who span {
    font-size: 12px;
    color: var(--notch-fg-dim);
  }
  .code {
    margin: 0;
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--notch-surface);
    font: 12px "Cascadia Mono", Consolas, ui-monospace, monospace;
    white-space: pre-wrap;
    word-break: break-all;
  }
  .diff {
    display: grid;
    align-content: start;
  }
  .diff span {
    padding: 0 4px;
    min-height: 1.35em;
  }
  .diff .file {
    color: var(--notch-fg-dim);
    margin-bottom: 4px;
  }
  .add {
    background: color-mix(in srgb, var(--accent-media) 18%, transparent);
  }
  .cut {
    background: color-mix(in srgb, var(--accent-alert) 18%, transparent);
  }
  .ask :global(.scroll) {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    align-content: start;
    gap: 8px;
  }
  .ask :global(.paper) {
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--notch-surface);
  }
  .ask :global(.grow) {
    flex: 1;
    min-width: 0;
  }
  .fields {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: grid;
    gap: 6px;
    align-content: start;
  }
  .opts {
    display: grid;
    gap: 6px;
  }
  .opt {
    height: 36px;
    border: 1px solid #ffffff1f;
    border-radius: 12px;
    background: var(--notch-surface);
    padding: 0 12px;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    transition: background-color 150ms ease-out;
  }
  .opt:hover {
    background: #2c2c2e;
  }
  .opt.on {
    border-color: var(--accent-focus);
    background: color-mix(in srgb, var(--accent-focus) 14%, transparent);
  }
  .k {
    font-size: 11px;
    color: var(--notch-fg-dim);
    font-variant-numeric: tabular-nums;
  }
  .ask :global(.field) {
    height: 34px;
    box-sizing: border-box;
    border-radius: 17px;
    border: 1px solid #ffffff26;
    background: var(--notch-surface);
    color: var(--notch-fg);
    font: inherit;
    font-size: 13px;
    padding: 0 14px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
  }
  .ask :global(.field:focus) {
    outline: none;
    border-color: #ffffff66;
  }
  .ask :global(.actions) {
    align-items: center;
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .ask :global(.actions .btn) {
    flex: none;
    height: 32px;
  }
  .ask :global(.actions .field) {
    height: 32px;
  }
  .ask :global(.actions .btn.icon) {
    width: 32px;
  }
  .ask :global(.actions .ghost) {
    margin-right: auto;
    background: none;
    color: var(--notch-fg-dim);
  }
  .ask :global(.actions .ghost:hover) {
    color: var(--notch-fg);
  }
</style>
