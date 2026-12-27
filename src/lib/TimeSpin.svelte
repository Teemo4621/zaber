<script lang="ts">
  import Icon from "$lib/Icon.svelte";
  import { t } from "$lib/i18n.svelte";

  let { time = $bindable() }: { time: string } = $props();

  function step(min: number) {
    const [h, m] = time.split(":").map(Number);
    const total = (h * 60 + m + min + 1440) % 1440;
    time = `${String(Math.floor(total / 60)).padStart(2, "0")}:${String(total % 60).padStart(2, "0")}`;
  }
</script>

<div class="spin" role="group" aria-label={t("todo.dueTime")}>
  <button type="button" class="ibtn" aria-label={t("todo.earlier")} onclick={() => step(-60)}><Icon name="down" size={14} /></button>
  <b>{time.slice(0, 2)}</b>
  <button type="button" class="ibtn" aria-label={t("todo.later")} onclick={() => step(60)}><Icon name="up" size={14} /></button>
  <span class="colon">:</span>
  <button type="button" class="ibtn" aria-label={t("todo.earlier")} onclick={() => step(-5)}><Icon name="down" size={14} /></button>
  <b>{time.slice(3, 5)}</b>
  <button type="button" class="ibtn" aria-label={t("todo.later")} onclick={() => step(5)}><Icon name="up" size={14} /></button>
</div>

<style>
  .spin {
    display: flex;
    align-items: center;
    gap: 2px;
    font-variant-numeric: tabular-nums;
  }
  .spin b {
    width: 24px;
    text-align: center;
    font-size: 16px;
  }
  .colon {
    color: var(--notch-fg-dim);
    margin: 0 2px;
  }
  .ibtn {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    color: var(--notch-fg-dim);
  }
  .ibtn:hover {
    background: #ffffff14;
    color: var(--notch-fg);
  }
</style>
