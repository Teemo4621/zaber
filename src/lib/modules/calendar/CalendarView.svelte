<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Icon from "$lib/Icon.svelte";
  import TimeSpin from "$lib/TimeSpin.svelte";
  import { locale, t } from "$lib/i18n.svelte";
  import { dueAt, removeTask, setDone, today as todayKey, todo, type Task } from "$lib/modules/todo/todo.svelte";
  import { addAppointment, calendar, clock, loadWeek, onDay, refreshCalendar, removeAppointment, skipAppointment, startOfWeek, tomorrowFirst } from "./calendar.svelte";
  import { addDays, dayKey, firstDay, REPEATS, type Repeat } from "./repeat";

  refreshCalendar();

  const now = $derived(clock.now);
  const time = (ms: number) => new Date(ms).toLocaleTimeString(locale(), { hour: "2-digit", minute: "2-digit" });
  const today = new Date();
  let day = $state.raw(today);
  const monday = $derived(startOfWeek(day));
  const week = $derived(Array.from({ length: 7 }, (_, i) => addDays(monday, i)));
  const thisWeek = $derived(monday.getTime() === startOfWeek(today).getTime());
  const isToday = $derived(day.toDateString() === today.toDateString());
  function move(weeks: number) {
    day = addDays(day, weeks * 7);
    loadWeek(startOfWeek(day));
  }

  const events = $derived(onDay(day, isToday ? now : 0));
  const tasks = $derived.by(() => {
    const key = dayKey(day);
    return todo.value.filter((k) => k.day === key || (isToday && !k.done && k.day < key));
  });
  const order = (k: Task) => (k.done ? Infinity : (dueAt(k) ?? Number.MAX_VALUE));
  const rows = $derived(
    [
      ...events.map((event) => ({ at: event.startMs, event, task: null })),
      ...tasks.map((task) => ({ at: order(task), event: null, task })),
    ].toSorted((a, b) => (a.at === b.at ? 0 : a.at - b.at)),
  );
  const next = $derived(tomorrowFirst());
  const mac = navigator.userAgent.includes("Mac");
  const problem = $derived.by(() => {
    const e = calendar.error;
    if (!e || !mac || rows.length) return null;
    if (e.includes("pending")) return { title: t("cal.asking"), hint: t("cal.askingHint") };
    return { title: t("cal.unavailable"), hint: t("cal.unavailableHintMac") };
  });

  let title = $state("");
  let at = $state("");
  let picking = $state(false);
  function openPicker() {
    if (!at) at = `${String((new Date().getHours() + 1) % 24).padStart(2, "0")}:00`;
    picking = !picking;
  }
  let minutes = $state(60);
  let repeat = $state<Repeat>();
  const length = $derived(minutes % 60 ? `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}` : t("cal.hours", { n: minutes / 60 }));
  function submit(e: SubmitEvent) {
    e.preventDefault();
    addAppointment(title, day, at, minutes, repeat);
    day = firstDay(day, repeat);
    title = "";
    at = "";
    picking = false;
    minutes = 60;
    repeat = undefined;
  }

  let deleting = $state<string | null>(null);
</script>

<div class="cal">
  <div class="day">
    <div class="date">
      <span class="wd">{day.toLocaleDateString(locale(), { weekday: "long" })}</span>
      <span class="nav">
        <button class="mini" aria-label={t("cal.prevWeek")} onclick={() => move(-1)}><Icon name="left" size={14} /></button>
        <button class="mini" aria-label={t("cal.nextWeek")} onclick={() => move(1)}><Icon name="right" size={14} /></button>
      </span>
      <span class="big">{day.toLocaleDateString(locale(), { day: "numeric", month: "short" })}</span>
    </div>
    <div class="week">
      {#each week as d (d.getTime())}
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
    {#if !thisWeek}
      <button class="chip back" onclick={() => (day = today)}>{t("cal.today")}</button>
    {/if}
  </div>
  <div class="side">
    <form onsubmit={submit}>
      <div class="line">
        <input class="field" bind:value={title} placeholder={t("cal.add")} aria-label={t("cal.newEvent")} maxlength="200" />
        <button type="button" class="when" class:set={at} class:open={picking} aria-label={t("cal.time")} aria-expanded={picking} onclick={openPicker}>
          <Icon name="clock" size={14} />{at || t("todo.time")}
        </button>
        <button class="btn icon small" type="submit" aria-label={t("cal.newEvent")} disabled={!title.trim()}><Icon name="plus" size={14} /></button>
      </div>
      {#if picking}
        <div class="line picker">
          <TimeSpin bind:time={at} />
          <span class="end">
            <button type="button" class="chip" onclick={() => ((at = ""), (picking = false))}>{t("cal.allDay")}</button>
            <button type="button" class="chip on ok" aria-label={t("todo.setTime")} onclick={() => (picking = false)}><Icon name="check" size={14} /></button>
          </span>
        </div>
      {:else if title.trim()}
        {#if at}
          <div class="line" role="group" aria-label={t("cal.length")}>
            <button type="button" class="mini" aria-label={t("cal.shorter")} disabled={minutes <= 15} onclick={() => (minutes -= 15)}><Icon name="down" size={14} /></button>
            <b class="length">{length}</b>
            <button type="button" class="mini" aria-label={t("cal.longer")} disabled={minutes >= 1440} onclick={() => (minutes += 15)}><Icon name="up" size={14} /></button>
            {#each [30, 60, 120] as n (n)}
              <button type="button" class="chip" class:on={minutes === n} aria-pressed={minutes === n} onclick={() => (minutes = n)}>{n < 60 ? t("cal.minutes", { n }) : t("cal.hours", { n: n / 60 })}</button>
            {/each}
          </div>
        {/if}
        <div class="line" role="group" aria-label={t("cal.repeat")}>
          {#each [undefined, ...REPEATS] as r (r)}
            <button type="button" class="chip" class:on={repeat === r} aria-pressed={repeat === r} onclick={() => (repeat = r)}>{t(`cal.repeat.${r ?? "none"}`)}</button>
          {/each}
        </div>
      {/if}
    </form>
    {#if problem}
      <div class="empty">
        <Icon name="calendar" size={22} />
        <strong>{problem.title}</strong>
        <span>{problem.hint}</span>
      </div>
    {:else if calendar.loaded && rows.length === 0}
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
        {#each rows as { event: e, task } (task ?? e)}
          {#if task}
            <li class:done={task.done}>
              <button class="check" role="checkbox" aria-checked={task.done} aria-label={task.title} onclick={() => setDone(task.id, !task.done)}><span class:on={task.done}><Icon name="check" size={12} /></span></button>
              <span class="what">{task.title}</span>
              {#if task.time}<time class:late={!task.done && (task.day < todayKey() || (dueAt(task) ?? Infinity) <= now)}>{task.time}</time>{/if}
              <button class="mini" aria-label={t("todo.delete", { title: task.title })} onclick={() => removeTask(task.id)}><Icon name="x" size={14} /></button>
            </li>
          {:else if e}
            {@const live = isToday && e.startMs <= now}
            {@const key = `${e.id}${e.startMs}`}
            <li class:live>
              {#if e.id && deleting === key}
                <span class="what">{t("cal.deleteWhich")}</span>
                <button class="chip" onclick={() => skipAppointment(e.id!, e.startMs)}>{t("cal.deleteOne")}</button>
                <button class="chip warn" onclick={() => removeAppointment(e.id!)}>{t("cal.deleteAll")}</button>
                <button class="mini" aria-label={t("cal.keep")} onclick={() => (deleting = null)}><Icon name="x" size={14} /></button>
              {:else}
                <i style:background={e.color}></i>
                <span class="what">
                  {e.title}
                  {#if live && !e.allDay}<small>{t("cal.until", { time: time(e.endMs) })}{e.location && !e.link ? ` · ${e.location}` : ""}</small>{/if}
                </span>
                <time>{e.allDay ? t("cal.allDay") : live ? t("cal.now") : time(e.startMs)}</time>
                {#if e.repeat}<span class="again" title={t(`cal.every.${e.repeat}`)}><Icon name="reset" size={12} /></span>{/if}
                {#if e.link}
                  <button class="btn solid join" onclick={() => openUrl(e.link!)}>{t("cal.join")}</button>
                {/if}
                {#if e.id}
                  <button class="mini" aria-label={t("cal.delete", { title: e.title })} onclick={() => (e.repeat ? (deleting = key) : removeAppointment(e.id!))}><Icon name="x" size={14} /></button>
                {/if}
              {/if}
            </li>
          {/if}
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
    grid-template-columns: 1fr auto;
    align-items: center;
  }
  .big {
    grid-column: 1 / -1;
  }
  .nav {
    display: flex;
  }
  .back {
    align-self: start;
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
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .line .chip {
    flex: 1 1 auto;
  }
  .line .btn {
    height: 28px;
  }
  .length {
    min-width: 40px;
    text-align: center;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
  .chip {
    height: 26px;
    padding: 0 5px;
    box-sizing: border-box;
    border-radius: 13px;
    background: #ffffff14;
    font-size: 12px;
    display: grid;
    place-items: center;
    white-space: nowrap;
    transition:
      background-color 150ms ease-out,
      color 150ms ease-out;
  }
  .chip:hover {
    background: #ffffff2e;
  }
  .chip.on {
    background: var(--accent-focus);
    color: #000;
  }
  li .chip,
  .chip.back {
    padding: 0 10px;
  }
  .chip.warn {
    color: var(--accent-alert);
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
  .when {
    flex: none;
    height: 28px;
    padding: 0 9px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 5px;
    border-radius: 9px;
    border: 1px solid #ffffff22;
    background: var(--notch-surface);
    color: var(--notch-fg-dim);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    transition:
      background-color 150ms ease-out,
      color 150ms ease-out;
  }
  .when:hover,
  .when.open {
    background: #2c2c2e;
  }
  .when.set {
    color: var(--accent-focus);
    border-color: color-mix(in srgb, var(--accent-focus) 40%, transparent);
  }
  .picker {
    justify-content: space-between;
    gap: 0;
    padding: 4px;
    border-radius: 10px;
    background: var(--notch-surface);
  }
  .picker :global(.ibtn) {
    width: 20px;
  }
  .end {
    display: flex;
    gap: 4px;
  }
  .end .chip {
    padding: 0 8px;
  }
  .end .ok {
    width: 26px;
    padding: 0;
  }
  .mini {
    width: 24px;
    height: 24px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: var(--notch-fg-dim);
    transition: background-color 150ms ease-out, transform 150ms ease-out;
  }
  .mini:hover {
    background: var(--notch-hover);
    color: var(--notch-fg);
  }
  .mini:active {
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
    min-height: 32px;
    padding: 0 4px;
    border-radius: 10px;
    font-size: 13px;
  }
  li.live {
    background: #ffffff0f;
  }
  time {
    flex: none;
    font-size: 12px;
    color: var(--notch-fg-dim);
    font-variant-numeric: tabular-nums;
  }
  time.late {
    color: var(--accent-focus);
  }
  .check {
    width: 18px;
    height: 32px;
    flex: none;
    display: grid;
    place-items: center;
  }
  .check span {
    width: 18px;
    height: 18px;
    box-sizing: border-box;
    border-radius: 6px;
    border: 1.5px solid #ffffff59;
    display: grid;
    place-items: center;
    color: transparent;
    transition:
      background-color 150ms ease-out,
      border-color 150ms ease-out;
  }
  .check:hover span,
  .check span.on {
    border-color: var(--accent-media);
  }
  .check span.on {
    background: var(--accent-media);
    color: #000;
  }
  li.done .what {
    color: var(--notch-fg-dim);
    text-decoration: line-through;
  }
  .again {
    flex: none;
    display: grid;
    color: var(--notch-fg-dim);
  }
  i {
    margin: 0 7px;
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
