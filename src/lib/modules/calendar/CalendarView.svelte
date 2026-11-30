<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Icon from "$lib/Icon.svelte";
  import { locale, t } from "$lib/i18n.svelte";
  import { addAppointment, calendar, onDay, refreshCalendar, removeAppointment, startOfWeek, tomorrowFirst } from "./calendar.svelte";

  refreshCalendar();

  const now = Date.now();
  const time = (ms: number) => new Date(ms).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit" });
  const today = new Date();
  const week = Array.from({ length: 7 }, (_, i) => {
    const d = startOfWeek(today);
    d.setDate(d.getDate() + i);
    return d;
  });
  let day = $state(today);
  const isToday = $derived(day.toDateString() === today.toDateString());
  const events = $derived(onDay(day, isToday ? now : 0));
  const next = $derived(tomorrowFirst());
  const mac = navigator.userAgent.includes("Mac");
  const problem = $derived.by(() => {
    const e = calendar.error;
    if (!e || !mac || events.length) return null;
    if (e.includes("pending")) return { title: t("cal.asking"), hint: t("cal.askingHint") };
    return { title: t("cal.unavailable"), hint: t("cal.unavailableHintMac") };
  });

  let title = $state("");
  let at = $state("");
  function submit(e: SubmitEvent) {
    e.preventDefault();
    addAppointment(title, day, at);
    title = "";
    at = "";
  }
</script>

<div class="cal">
    <div class="day">
      <div class="date">
        <span class="wd">{day.toLocaleDateString(locale(), { weekday: "long" })}</span>
        <span class="big">{day.toLocaleDateString(locale(), { day: "numeric", month: "short" })}</span>
      </div>
      <div class="week">
        {#each week as d (d.getDate())}
          <button
            class="wday"
            class:today={d.toDateString() === today.toDateString()}
            class:picked={d.toDateString() === day.toDateString()}
            aria-label={d.toLocaleDateString(locale(), { weekday: "long", day: "numeric", month: "long" })}
            aria-pressed={d.toDateString() === day.toDateString()}
            onclick={() => (day = d)}
          >
            {d.toLocaleDateString(locale(), { weekday: "narrow" })}<b>{d.getDate()}</b>
          </button>
        {/each}
      </div>
    </div>
    <div class="side">
    <form onsubmit={submit}>
      <input class="field" bind:value={title} placeholder={t("cal.add")} aria-label={t("cal.newEvent")} maxlength="200" />
      <input class="field at" type="time" bind:value={at} aria-label={t("cal.time")} />
      <button class="btn icon small" type="submit" aria-label={t("cal.newEvent")} disabled={!title.trim()}><Icon name="plus" size={14} /></button>
    </form>
    {#if problem}
      <div class="empty">
        <Icon name="calendar" size={22} />
        <strong>{problem.title}</strong>
        <span>{problem.hint}</span>
      </div>
    {:else if calendar.loaded && events.length === 0}
      <div class="empty">
        <Icon name="calendarCheck" size={22} />
        {#if isToday}
          <strong>{t("cal.nothingLeft")}</strong>
          <span>{next ? t("cal.tomorrowStarts", { title: next.title, time: time(next.startMs) }) : t("cal.tomorrowFree")}</span>
        {:else}
          <strong>{t("cal.freeDay")}</strong>
        {/if}
      </div>
    {:else}
    <ul>
      {#each events as e (e.id ?? e.title + e.startMs)}
        {@const live = isToday && e.startMs <= now}
        <li class:live>
          <time>{e.allDay ? t("cal.allDay") : live ? t("cal.now") : time(e.startMs)}</time>
          <i style:background={e.color}></i>
          <span class="what">
            {e.title}
            {#if live && !e.allDay}<small>{t("cal.until", { time: time(e.endMs) })}{e.location && !e.link ? ` · ${e.location}` : ""}</small>{/if}
          </span>
          {#if e.link}
            <button class="btn solid join" onclick={() => openUrl(e.link!)}>{t("cal.join")}</button>
          {/if}
          {#if e.id}
            <button class="del" aria-label={t("cal.delete", { title: e.title })} onclick={() => removeAppointment(e.id!)}><Icon name="x" size={14} /></button>
          {/if}
        </li>
      {/each}
    </ul>
    {/if}
    </div>
</div>

<style>
  .cal {
    display: flex;
    gap: 18px;
    height: 100%;
    min-height: 0;
  }
  .day {
    width: 168px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .date {
    display: grid;
  }
  .wd {
    font-size: 13px;
    font-weight: 600;
    color: var(--accent-alert);
  }
  .big {
    font-size: 30px;
    font-weight: 650;
    line-height: 1.1;
  }
  .week {
    display: flex;
    justify-content: space-between;
  }
  .wday {
    width: 22px;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    font-size: 11px;
    color: var(--notch-fg-dim);
  }
  .wday b {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-size: 12px;
    color: var(--notch-fg);
  }
  .wday b {
    transition: background-color 150ms ease-out;
  }
  .wday:hover b {
    background: var(--notch-hover);
  }
  .wday.picked b {
    box-shadow: inset 0 0 0 1.5px var(--notch-fg-dim);
  }
  .wday.today b {
    background: var(--accent-alert);
    color: #000;
  }
  .side {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-left: 12px;
    border-left: 1px solid #ffffff1a;
  }
  form {
    display: flex;
    gap: 6px;
  }
  .field {
    flex: 1;
    min-width: 0;
    height: 28px;
    box-sizing: border-box;
    border: 1px solid #ffffff22;
    border-radius: 9px;
    background: var(--notch-surface);
    color: var(--notch-fg);
    font: inherit;
    font-size: 13px;
    padding: 0 10px;
    color-scheme: dark;
  }
  .field:focus {
    outline: none;
    border-color: #ffffff4d;
  }
  .field.at {
    flex: none;
    width: 92px;
    padding: 0 6px;
  }
  .del {
    width: 24px;
    height: 24px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: var(--notch-fg-dim);
    transition: background-color 150ms ease-out, transform 150ms ease-out;
  }
  .del:hover {
    background: var(--notch-hover);
    color: var(--notch-fg);
  }
  .del:active {
    transform: scale(0.9);
  }
  ul {
    flex: 1;
    min-height: 0;
    list-style: none;
    margin: 0;
    padding: 0;
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 36px;
    padding: 0 8px;
    border-radius: 10px;
    font-size: 13px;
  }
  li.live {
    background: #ffffff0f;
  }
  time {
    width: 46px;
    flex: none;
    font-size: 12px;
    color: var(--notch-fg-dim);
    font-variant-numeric: tabular-nums;
  }
  i {
    width: 4px;
    height: 22px;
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
  small {
    display: block;
    font-size: 12px;
    color: var(--notch-fg-dim);
  }
  .join {
    height: 26px;
    background: var(--accent-media);
  }
  .empty {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    color: var(--notch-fg-dim);
    font-size: 13px;
    text-align: center;
  }
  .empty strong {
    color: var(--notch-fg);
    font-size: 15px;
  }
</style>
