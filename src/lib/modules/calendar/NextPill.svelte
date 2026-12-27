<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { clock, type Next } from "./calendar.svelte";

  let { next }: { next: Next } = $props();
  const minutes = $derived(Math.max(1, Math.round((next.startMs - clock.now) / 60_000)));
</script>

<div class="pill">
  <i style:background={next.color}></i>
  <span class="what">{next.title}</span>
  <span class="left">{t("cal.minutes", { n: minutes })}</span>
</div>

<style>
  .pill {
    width: 100%;
    padding: 0 14px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--pill-text);
  }
  i {
    width: 4px;
    height: 16px;
    border-radius: 2px;
    flex: none;
  }
  .what {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .left {
    flex: none;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--notch-fg-dim);
  }
</style>
