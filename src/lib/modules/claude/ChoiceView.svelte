<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import { t } from "$lib/i18n.svelte";
  import { answer, claude, type Request } from "./claude.svelte";

  let { request, keys }: { request: Request; keys: boolean } = $props();

  const draft = $derived(claude.drafts[request.id]);
  const q = $derived(request.questions[draft.step]);
  const last = $derived(draft.step === request.questions.length - 1);
  const filled = (i: number) => draft.picks[i].length > 0 || !!draft.other[i].trim();
  const ready = $derived(request.questions.every((_, i) => filled(i)));

  function pick(label: string) {
    const now = draft.picks[draft.step];
    if (q.multiSelect) {
      draft.picks[draft.step] = now.includes(label) ? now.filter((l) => l !== label) : [...now, label];
      return;
    }
    draft.picks[draft.step] = [label];
    draft.other[draft.step] = "";
    if (!last) draft.step++;
  }

  function next() {
    if (!filled(draft.step)) return;
    if (!last) return void draft.step++;
    if (!ready) return void (draft.step = request.questions.findIndex((_, i) => !filled(i)));
    const answers = request.questions.map((q, i): [string, string | string[]] => {
      const other = draft.other[i].trim();
      return [q.question, q.multiSelect ? [...draft.picks[i], ...(other ? [other] : [])] : other || draft.picks[i][0]];
    });
    answer(request, { kind: "choose", answers: Object.fromEntries(answers) });
  }

  function onKey(e: KeyboardEvent) {
    if (!keys || e.repeat || (e.target as HTMLElement).closest("input")) return;
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const o = q.options[+(/^(?:Digit|Numpad)(\d)$/.exec(e.code)?.[1] ?? 0) - 1];
    if (o) pick(o.label);
    else if (e.key === "Enter" && !(e.target as HTMLElement).closest("button")) next();
    else if (e.key === "Backspace" && draft.step) draft.step--;
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="scroll">
  <p class="q">{q.question}</p>
  <div class="opts" role={q.multiSelect ? "group" : "radiogroup"} aria-label={q.question}>
    {#each q.options as o, i (o.label)}
      {@const on = draft.picks[draft.step].includes(o.label)}
      <button class="opt" class:on role={q.multiSelect ? "checkbox" : "radio"} aria-checked={on} onclick={() => pick(o.label)}>
        <span class="k" class:box={q.multiSelect}>{#if on}<Icon name="check" size={12} />{:else}{i + 1}{/if}</span>
        <span class="txt"><b>{o.label}</b>{#if o.description}<span>{o.description}</span>{/if}</span>
      </button>
    {/each}
  </div>
</div>
<div class="actions">
  <button class="btn icon" aria-label={t("claude.close")} title={t("claude.close")} onclick={() => answer(request, { kind: "pass" })}><Icon name="terminal" size={14} /></button>
  <input
    class="field grow"
    class:on={!!draft.other[draft.step].trim()}
    placeholder={t("claude.other")}
    aria-label={t("claude.other")}
    maxlength="2000"
    bind:value={draft.other[draft.step]}
    oninput={() => !q.multiSelect && draft.other[draft.step].trim() && (draft.picks[draft.step] = [])}
    onkeydown={(e) => e.key === "Enter" && !e.isComposing && next()}
  />
  {#if request.questions.length > 1}
    <span class="dots">
      {#each request.questions as other, i (i)}
        <button class="dot" class:at={i === draft.step} class:done={filled(i)} aria-label={other.header || other.question} aria-current={i === draft.step} onclick={() => (draft.step = i)}><i></i></button>
      {/each}
    </span>
  {/if}
  <button class="btn solid" style:background="var(--accent-focus)" disabled={!filled(draft.step)} onclick={next}>
    {last ? t("claude.answer") : t("claude.next")}{#if keys}<kbd>Enter</kbd>{/if}
  </button>
</div>

<style>
  .q {
    margin: 0;
    font-size: 13px;
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
  .opts {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
  }
  .opt {
    min-height: 34px;
    box-sizing: border-box;
    padding: 7px 12px;
    border: 1px solid #ffffff1f;
    border-radius: 12px;
    background: var(--notch-surface);
    display: flex;
    gap: 10px;
    font-size: 13px;
    line-height: 1.35;
    transition:
      background-color 150ms ease-out,
      border-color 150ms ease-out,
      transform 150ms ease-out;
  }
  .opt:hover {
    background: #2c2c2e;
  }
  .opt:active {
    transform: scale(0.985);
  }
  .on {
    border-color: var(--accent-focus) !important;
    background: color-mix(in srgb, var(--accent-focus) 14%, transparent);
  }
  .k {
    flex: none;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 11px;
    color: var(--notch-fg-dim);
    background: var(--notch-hover);
  }
  .k.box {
    border-radius: 5px;
  }
  .on .k {
    background: var(--accent-focus);
    color: #000;
  }
  .txt {
    min-width: 0;
    display: grid;
    overflow-wrap: anywhere;
  }
  .txt b {
    font-weight: 600;
  }
  .txt span {
    font-size: 12px;
    color: var(--notch-fg-dim);
  }
  .dots {
    display: flex;
    align-items: center;
  }
  .dot {
    width: 20px;
    height: 32px;
    display: grid;
    place-items: center;
  }
  .dot i {
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: var(--notch-fg);
    opacity: 0.25;
    transition:
      opacity 150ms ease-out,
      transform 150ms ease-out;
  }
  .dot.done i {
    opacity: 0.6;
  }
  .dot.at i {
    opacity: 1;
    background: var(--accent-focus);
    transform: scale(1.3);
  }
</style>
