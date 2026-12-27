<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import { emit } from "@tauri-apps/api/event";
  import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
  import { tick } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import AgentLogo, { AGENTS, type AgentId } from "$lib/agents/AgentLogo.svelte";
  import Icon, { type IconName } from "$lib/Icon.svelte";
  import { bothTexts, t, type TKey } from "$lib/i18n.svelte";
  import { DEFAULT_SETTINGS, EDGE, LOOK, LOOK_SIZE, NOTCH_SIZE, PEEK_KINDS, TAB_IDS, settings, updateSettings, type Edge, type EdgeCue, type Look, type PeekKind, type Settings, type TabId } from "$lib/settings.svelte";
  import { flashEdge } from "$lib/notch/edge.svelte";
  import EdgeLight from "$lib/notch/EdgeLight.svelte";
  import Face, { type Mood } from "$lib/notch/Face.svelte";
  import { status } from "$lib/status.svelte";
  import { checkForUpdate, installUpdate, updater } from "$lib/update.svelte";

  const MAC = navigator.userAgent.includes("Mac");

  type Section = "general" | "tabs" | "peeks" | "replies" | "appearance" | "aura" | "companion" | "about";
  let section = $state<Section>("general");
  let query = $state("");
  const s = $derived(settings.value);

  const NAV: { id: Section; group: TKey; icon: IconName; label: TKey; hint: TKey; rows: TKey[] }[] = [
    { id: "general", group: "set.group.notch", icon: "gear", label: "set.general", hint: "set.generalHint", rows: ["set.login", "set.language", "set.display", "set.delay", "set.fullscreen", "set.openKey", "cap.title", "set.muteKey"] },
    { id: "tabs", group: "set.group.notch", icon: "grid", label: "set.tabs", hint: "set.tabsHint", rows: [...TAB_IDS.map((id) => `tab.${id}` as const), "set.openTo", "set.pill", "set.upNext", "set.lyrics", "set.headsUp"] },
    { id: "peeks", group: "set.group.notch", icon: "bell", label: "set.peeks", hint: "set.peeksPageHint", rows: ["set.showFor", ...(MAC ? [] : (["set.volumeKeys"] as const)), ...PEEK_KINDS.filter((k) => k !== "notification").map((k) => `set.peek.${k}` as TKey)] },
    { id: "replies", group: "set.group.notch", icon: "message", label: "set.replies", hint: "set.repliesHint", rows: ["set.messages", "set.claude", "set.claudeWait", "set.claudeReply", "set.agy", "set.agents"] },
    { id: "appearance", group: "set.group.look", icon: "palette", label: "set.appearance", hint: "set.appearanceHint", rows: ["set.style", "set.shape", "set.size", "set.textSize", "set.motion", "set.systemAccent", "set.accent.media", "set.accent.hud", "set.followArt", "set.glow", "set.fade"] },
    { id: "aura", group: "set.group.look", icon: "sparkle", label: "set.aura", hint: "set.auraHint", rows: ["set.edge", "set.edgeOn", "set.edgeMusic", "set.edgeStyle", "set.edge.size", "set.edge.speed", "set.edgeArt", "set.edge.ask", "set.edge.done"] },
    { id: "companion", group: "set.group.look", icon: "eye", label: "set.pal", hint: "set.palHint", rows: ["set.companion", "set.pal.eyes", "set.pal.mouth", "set.pal.wear", "set.pal.color", "set.pal.artwork", "set.pal.size", "set.pal.energy", "set.pal.sleep", "set.pal.dance"] },
    { id: "about", group: "set.group.zaber", icon: "info", label: "set.about", hint: "set.aboutHint", rows: ["set.updates", "set.updateAuto", "set.data", "set.localOnly", "set.welcome", "set.resetAll", "set.uninstall"] },
  ];
  const GROUPS: TKey[] = ["set.group.notch", "set.group.look", "set.group.zaber"];
  const page = $derived(NAV.find((n) => n.id === section)!);

  const ALIASES: Partial<Record<TKey, string>> = {
    "set.login": "startup autostart boot",
    "set.openKey": "shortcut hotkey คีย์ลัด",
    "cap.title": "shortcut hotkey คีย์ลัด",
    "set.muteKey": "shortcut hotkey คีย์ลัด",
    "set.messages": "notification discord line chat",
    "set.claude": "ai approval hook",
    "set.agy": "ai gemini hook",
    "set.data": "backup files",
  };
  const plain = (text: string) => text.toLowerCase().replace(/[\s-]/g, "");
  const needle = $derived(plain(query));
  const found = $derived.by(() => {
    if (!needle) return [];
    const has = (key: TKey) => bothTexts(key).some((text) => plain(text).includes(needle));
    const rowHas = (row: TKey) => has(row) || plain(ALIASES[row] ?? "").includes(needle);
    const hintHas = (row: TKey) => has(`${row}Hint` as TKey) || has(row.replace("set.peek.", "set.peekHint.") as TKey);
    const all = NAV.flatMap((n) => n.rows.map((row) => ({ page: n, row, rank: rowHas(row) ? 0 : hintHas(row) ? 1 : has(n.label) ? 2 : 3 })));
    return all.filter((f) => f.rank < 3).sort((a, b) => a.rank - b.rank);
  });

  let main = $state<HTMLElement>();
  async function show(id: Section, row?: TKey) {
    section = id;
    query = "";
    await tick();
    main?.scrollTo(0, 0);
    const el = row && [...(main?.querySelectorAll<HTMLElement>("[data-row]") ?? [])].find((e) => e.dataset.row === t(row));
    if (!el) return;
    el.scrollIntoView({ block: "center" });
    el.animate([{ backgroundColor: "#ffffff24" }, { backgroundColor: "#ffffff24", offset: 0.5 }, { backgroundColor: "transparent" }], 1_400);
  }

  const OTHER_AGENTS: AgentId[] = ["codex", "hermes", "opencode"];
  const FEATURES: Record<TabId, { icon: IconName }> = {
    media: { icon: "music" },
    calendar: { icon: "calendar" },
    focus: { icon: "timer" },
    todo: { icon: "todo" },
    notes: { icon: "pencil" },
    water: { icon: "water" },
    shelf: { icon: "shelf" },
  };
  const PEEK_GROUPS: { cap: TKey; items: { kind: PeekKind; icon: IconName }[] }[] = [
    {
      cap: "set.cap.system",
      items: [
        { kind: "volume", icon: "volume" },
        { kind: "brightness", icon: "sun" },
        { kind: "caps", icon: "caps" },
        { kind: "layout", icon: "globe" },
        { kind: "mic", icon: "micOff" },
        { kind: "privacy", icon: "camera" },
      ],
    },
    {
      cap: "set.cap.power",
      items: [
        { kind: "power", icon: "charge" },
        { kind: "battery", icon: "batteryLow" },
        { kind: "deviceBattery", icon: "headphones" },
        { kind: "devices", icon: "drive" },
        { kind: "audio", icon: "headphones" },
        { kind: "network", icon: "wifiOff" },
      ],
    },
    {
      cap: "set.cap.apps",
      items: [
        { kind: "clipboard", icon: "copy" },
        { kind: "files", icon: "download" },
      ],
    },
  ];
  const PRESETS: [string, TKey][] = [
    ["#30d158", "color.green"], ["#64d2ff", "color.sky"], ["#0a84ff", "color.blue"], ["#bf5af2", "color.purple"],
    ["#ff375f", "color.pink"], ["#ff9f0a", "color.orange"], ["#ffd60a", "color.yellow"], ["#f5f5f7", "color.white"],
  ];
  let sizeDraft = $state<number | null>(null);
  const notchSize = $derived(sizeDraft ?? s.notchSize);
  const px = (n: number) => Math.round(n * notchSize);

  let notifyAccess = $state<string>();
  invoke<string>("notify_access").then((a) => (notifyAccess = a)).catch(() => {});

  let claudeOn = $state(false);
  let claudeError = $state("");
  invoke<boolean>("claude_hook_status").then((on) => (claudeOn = on)).catch(() => {});
  async function setClaude(on: boolean) {
    claudeError = "";
    try {
      claudeOn = await invoke<boolean>("claude_hook", { on });
    } catch (e) {
      claudeError = String(e);
    }
  }

  let agyOn = $state(false);
  let agyError = $state("");
  invoke<boolean>("antigravity_hook_status").then((on) => (agyOn = on)).catch(() => {});
  async function setAgy(on: boolean) {
    agyError = "";
    try {
      agyOn = await invoke<boolean>("antigravity_hook", { on });
    } catch (e) {
      agyError = String(e);
    }
  }

  let version = $state("");
  getVersion().then((v) => (version = v)).catch(() => {});

  let autostart = $state(false);
  isEnabled().then((on) => (autostart = on)).catch(() => {});
  async function setAutostart(on: boolean) {
    try {
      await (on ? enable() : disable());
      autostart = on;
    } catch {
      autostart = !on;
    }
  }

  let confirming = $state("");
  let confirmTimer: ReturnType<typeof setTimeout> | undefined;
  function confirmThen(id: string, run: () => void) {
    clearTimeout(confirmTimer);
    if (confirming === id) {
      confirming = "";
      return run();
    }
    confirming = id;
    confirmTimer = setTimeout(() => (confirming = ""), 3000);
  }

  let uninstallError = $state("");
  const removeApp = () => void invoke("app_uninstall").catch((e) => (uninstallError = String(e)));

  function tryEdge(cue: EdgeCue) {
    flashEdge(cue, true);
    emit("notch:edge", cue);
  }
  async function setEdge(patch: Partial<Edge>, tone: "ask" | "done" = "done") {
    await updateSettings({ edge: { ...s.edge, ...patch } });
    tryEdge(tone);
  }

  async function setCue(cue: EdgeCue, on: boolean) {
    await updateSettings({ edge: { ...s.edge, on: { ...s.edge.on, [cue]: on } } });
    if (on) tryEdge(cue);
  }

  let mood = $state<Mood>("awake");
  let moodTimer: ReturnType<typeof setTimeout> | undefined;
  function act(next: Mood) {
    clearTimeout(moodTimer);
    mood = "awake";
    moodTimer = setTimeout(() => {
      mood = next;
      moodTimer = setTimeout(() => (mood = "awake"), 2_800);
    }, 30);
  }
  const setLook = (patch: Partial<Look>) => set("look", { ...s.look, ...patch });
  const any = <T,>(list: readonly T[]) => list[Math.floor(Math.random() * list.length)];
  const surprise = () => (setLook({ eyes: any(LOOK.eyes), mouth: any(LOOK.mouth), wear: any(LOOK.wear), color: "custom", tint: any(PRESETS)[0] }), act("cheer"));

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) => updateSettings({ [key]: value } as Partial<Settings>);

  function moveTab(i: number, d: number) {
    const tabs = [...s.tabs];
    [tabs[i], tabs[i + d]] = [tabs[i + d], tabs[i]];
    set("tabs", tabs);
  }
  const toggleTab = (id: TabId, on: boolean) => set("tabs", s.tabs.map((x) => (x.id === id ? { ...x, on } : x)));

  const d = DEFAULT_SETTINGS;
  const RESETS: Partial<Record<Section, Partial<Settings>>> = {
    appearance: { notchStyle: d.notchStyle, shape: d.shape, notchSize: d.notchSize, fade: d.fade, textSize: d.textSize, motion: d.motion, accents: d.accents, useSystemAccent: d.useSystemAccent, followArtwork: d.followArtwork, glow: d.glow },
    aura: { edgeLight: d.edgeLight, edge: d.edge },
    companion: { companion: d.companion, look: d.look },
  };
  const resetAll = () => settings.save({ ...d, welcomed: s.welcomed });
  const secs = (n: number) => (n < 60 ? t("set.sec", { n }) : t("set.min", { n: n / 60 }));
</script>

<svelte:head><title>Zaber — {t("set.title")}</title></svelte:head>

{#snippet badge(icon: IconName)}
  <span class="rb"><Icon name={icon} size={18} /></span>
{/snippet}

{#snippet words(title: string, hint = "")}
  <div class="rt"><b>{title}</b>{#if hint}<span>{hint}</span>{/if}</div>
{/snippet}

{#snippet flip(title: string, on: boolean, change: (on: boolean) => void)}
  <input class="switch" type="checkbox" checked={on} onchange={(e) => change(e.currentTarget.checked)} aria-label={title} />
{/snippet}

{#snippet toggle(icon: IconName, title: string, hint: string, on: boolean, change: (on: boolean) => void)}
  <div class="row" data-row={title}>
    {@render badge(icon)}
    {@render words(title, hint)}
    {@render flip(title, on, change)}
  </div>
{/snippet}

{#snippet choice(icon: IconName, title: string, hint: string, options: { label: string; on: boolean; pick: () => void }[])}
  <div class="row" data-row={title}>
    {@render badge(icon)}
    {@render words(title, hint)}
    <div class="seg" role="radiogroup" aria-label={title}>
      {#each options as o (o.label)}
        <label><input type="radio" name={title} checked={o.on} onchange={o.pick} />{o.label}</label>
      {/each}
    </div>
  </div>
{/snippet}

{#snippet list(icon: IconName, title: string, hint: string, value: string | number, options: [string | number, string][], pick: (value: string) => void)}
  <div class="row" data-row={title}>
    {@render badge(icon)}
    {@render words(title, hint)}
    <select {value} onchange={(e) => pick(e.currentTarget.value)} aria-label={title}>
      {#each options as [id, label] (id)}<option value={id}>{label}</option>{/each}
    </select>
  </div>
{/snippet}

{#snippet colors(icon: IconName, title: string, hint: string, value: string | null, pick: (color: string) => void)}
  {@const own = value && !PRESETS.some(([c]) => c === value.toLowerCase()) ? value : null}
  <div class="row" data-row={title}>
    {@render badge(icon)}
    {@render words(title, hint)}
    <div class="swatches" role="radiogroup" aria-label={title}>
      {#each PRESETS as [color, label] (color)}
        <label class="sw" style:background={color}>
          <input type="radio" name={title} checked={value?.toLowerCase() === color} onchange={() => pick(color)} aria-label={t(label)} />
        </label>
      {/each}
      <label class="sw own" class:on={own} style:--own={own ?? "transparent"} title={t("set.custom", { name: title })}>
        <input type="color" value={value ?? "#f5f5f7"} onchange={(e) => pick(e.currentTarget.value)} aria-label={t("set.custom", { name: title })} />
      </label>
    </div>
  </div>
{/snippet}

{#snippet keys(icon: IconName, title: string, hint: string, combo: string)}
  <div class="row" data-row={title}>
    {@render badge(icon)}
    {@render words(title, hint)}
    <span class="combo">{#each (MAC ? combo.replace("Alt", "Option") : combo).split("+") as k (k)}<kbd>{k}</kbd>{/each}</span>
  </div>
{/snippet}

{#snippet problem(text: string)}
  <div class="row note" role="alert">
    {@render badge("info")}
    {@render words("", text)}
  </div>
{/snippet}

{#snippet sure(id: string, label: string, ask: string, run: () => void, danger = false)}
  <button class="sbtn" class:danger={danger || confirming === id} onclick={() => confirmThen(id, run)}>{confirming === id ? ask : label}</button>
{/snippet}

<div class="app">
  <nav aria-label={t("set.title")}>
    <div class="brand">
      <span class="mini"><i></i><i></i></span>
      <span class="brand-text"><strong>Zaber</strong><span>{t("set.title")}</span></span>
    </div>
    <label class="search">
      <Icon name="search" size={15} />
      <input
        type="search"
        bind:value={query}
        placeholder={t("set.search")}
        aria-label={t("set.search")}
        onkeydown={(e) => {
          if (e.key === "Escape") query = "";
          if (e.key === "Enter" && !e.isComposing && found.length) show(found[0].page.id, found[0].row);
        }}
      />
    </label>
    {#each GROUPS as g (g)}
      <p class="grp">{t(g)}</p>
      {#each NAV.filter((n) => n.group === g) as n (n.id)}
        <button class="nav" class:on={!needle && section === n.id} aria-current={!needle && section === n.id ? "page" : undefined} onclick={() => show(n.id)}>
          <Icon name={n.icon} size={16} />{t(n.label)}
        </button>
      {/each}
    {/each}
  </nav>

  <main bind:this={main}>
    <div class="col">
    {#if needle}
      <header>
        <div class="ht"><h1>{t("set.results")}</h1><p>{found.length ? t("set.resultsHint", { n: found.length }) : t("set.noMatch", { q: query.trim() })}</p></div>
      </header>
      {#if found.length}
        <div class="card">
          {#each found as f (f.page.id + f.row)}
            <button class="row hit" onclick={() => show(f.page.id, f.row)}>
              {@render badge(f.page.icon)}
              {@render words(t(f.row), t(f.page.label))}
              <Icon name="right" size={15} />
            </button>
          {/each}
        </div>
      {/if}
    {:else}
    <header>
      <div class="ht">
        <h1>{t(page.label)}</h1>
        <p>{t(page.hint)}</p>
      </div>
      {#if RESETS[section]}
        {@render sure(section, t("set.reset"), t("set.resetConfirm"), () => updateSettings(RESETS[section]!))}
      {/if}
    </header>

    {#if !settings.loaded}
      <p class="hint">…</p>
    {:else if section === "general"}
      <p class="cap">{t("set.cap.startup")}</p>
      <div class="card">
        {@render toggle("power", t("set.login"), t("set.loginHint"), autostart, setAutostart)}
        {@render choice("language", t("set.language"), t("set.languageHint"), ([["en", "English"], ["th", "ไทย"]] as const).map(([id, label]) => ({ label, on: s.language === id, pick: () => set("language", id) })))}
      </div>
      <p class="cap">{t("set.cap.behavior")}</p>
      <div class="card">
        {@render list("monitor", t("set.display"), t("set.displayHint"), s.display, [["main", t("set.displayMain")], ["cursor", t("set.displayCursor")]], (v) => set("display", v as Settings["display"]))}
        <div class="row" data-row={t("set.delay")}>
          {@render badge("pointer")}
          {@render words(t("set.delay"), t("set.delayHint"))}
          <div class="range">
            <input type="range" min="0" max="600" step="50" value={s.openDelay} onchange={(e) => set("openDelay", +e.currentTarget.value)} aria-label={t("set.delay")} />
            <span class="pill">{s.openDelay} ms</span>
          </div>
        </div>
        {@render toggle("fullscreen", t("set.fullscreen"), t("set.fullscreenHint"), s.hideFullscreen, (on) => set("hideFullscreen", on))}
      </div>
      <p class="cap">{t("set.cap.keys")}</p>
      <div class="card">
        {@render keys("keyboard", t("set.openKey"), t("set.openKeyHint"), MAC ? "Ctrl+Alt+N" : "Ctrl+Alt+Space")}
        {@render keys("pencil", t("cap.title"), t("cap.hint"), "Ctrl+Alt+T")}
        {@render keys("micOff", t("set.muteKey"), t("set.muteKeyHint"), "Ctrl+Alt+M")}
      </div>
    {:else if section === "tabs"}
      <p class="cap">{t("set.cap.order")}</p>
      <div class="card">
        {#each s.tabs as tab, i (tab.id)}
          {@const name = t(`tab.${tab.id}`)}
          <div class="row slim" class:off={!tab.on} data-row={name}>
            {@render badge(FEATURES[tab.id].icon)}
            {@render words(name)}
            <div class="updown">
              <button class="ibtn" aria-label={t("set.moveUp", { name })} disabled={i === 0} onclick={() => moveTab(i, -1)}><Icon name="up" size={15} /></button>
              <button class="ibtn" aria-label={t("set.moveDown", { name })} disabled={i === s.tabs.length - 1} onclick={() => moveTab(i, 1)}><Icon name="down" size={15} /></button>
            </div>
            {@render flip(t("set.showTab", { name }), tab.on, (on) => toggleTab(tab.id, on))}
          </div>
        {/each}
      </div>
      <p class="cap">{t("set.cap.open")}</p>
      <div class="card">
        {@render list("door", t("set.openTo"), t("set.openToHint"), s.openTo, [["live", t("set.openLive")], ["last", t("set.openLast")], ["first", t("set.openFirst")]], (v) => set("openTo", v as Settings["openTo"]))}
        {@render list("layers", t("set.pill"), t("set.pillHint"), s.pillPriority, [["focus", t("set.pillFocus")], ["media", t("set.pillMedia")]], (v) => set("pillPriority", v as Settings["pillPriority"]))}
      </div>
      <p class="cap">{t("set.cap.features")}</p>
      <div class="card">
        {@render toggle("lyrics", t("set.lyrics"), t("set.lyricsHint"), s.lyrics, (on) => set("lyrics", on))}
        {@render list("calendar", t("set.headsUp"), t("set.headsUpHint"), s.calendarHeadsUp, [...[1, 5, 10, 15].map((n): [number, string] => [n, t("set.minBefore", { n })]), [0, t("set.off")]], (v) => set("calendarHeadsUp", +v))}
        {@render list("clock", t("set.upNext"), t("set.upNextHint"), s.upNext, [...[30, 60, 120].map((n): [number, string] => [n, t("set.minBefore", { n })]), [0, t("set.off")]], (v) => set("upNext", +v))}
      </div>
    {:else if section === "peeks"}
      <div class="card">
        {@render choice("clock", t("set.showFor"), t("set.peekTimeHint"), [2, 4, 6].map((n) => ({ label: t("set.sec", { n }), on: s.peekSeconds === n, pick: () => set("peekSeconds", n) })))}
      </div>
      {#each PEEK_GROUPS as g (g.cap)}
        <p class="cap">{t(g.cap)}</p>
        <div class="card">
          {#each g.items as p (p.kind)}
            {@render toggle(p.icon, t(`set.peek.${p.kind}` as TKey), t(`set.peekHint.${p.kind}` as TKey), s.peeks[p.kind], (on) => set("peeks", { ...s.peeks, [p.kind]: on }))}
            {#if p.kind === "volume" && s.peeks.volume && !MAC}
              {@render toggle("mute", t("set.volumeKeys"), t("set.volumeKeysHint"), s.volumeKeys, (on) => set("volumeKeys", on))}
            {/if}
          {/each}
        </div>
      {/each}
    {:else if section === "replies"}
      <p class="cap">{t("set.cap.messages")}</p>
      <div class="card">
        {@render toggle("message", t("set.messages"), t("set.messagesHint"), s.peeks.notification, (on) => set("peeks", { ...s.peeks, notification: on }))}
        {#if s.peeks.notification && notifyAccess && notifyAccess !== "allowed"}
          <div class="row note" role="alert">
            {@render badge("info")}
            {@render words("", notifyAccess === "denied" ? t("set.notifyBlocked") : t("set.notifyUnsupported"))}
            {#if notifyAccess === "denied"}
              <button class="sbtn" onclick={() => openUrl("ms-settings:privacy-notifications")}>{t("set.notifyOpen")}</button>
            {/if}
          </div>
        {/if}
      </div>
      <p class="cap">Claude Code</p>
      <div class="card">
        <div class="row" data-row={t("set.claude")}>
          <span class="rb"><AgentLogo agent="claude" size={20} /></span>
          {@render words(t("set.claude"), t("set.claudeHint"))}
          {@render flip(t("set.claude"), claudeOn, setClaude)}
        </div>
        {#if claudeError}{@render problem(t("set.claudeError", { e: claudeError }))}{/if}
        {#if claudeOn}
          {@render list("clock", t("set.claudeWait"), t("set.claudeWaitHint"), s.claudeWait, ([60, 300, 0] as const).map((n): [number, string] => [n, t(`set.claudeWait.${n}`)]), (v) => set("claudeWait", +v))}
          {@render list("message", t("set.claudeReply"), t("set.claudeReplyHint"), s.claudeReply, [[0, t("set.off")], ...[15, 30, 60, 300].map((n): [number, string] => [n, secs(n)])], (v) => set("claudeReply", +v))}
        {/if}
      </div>
      <p class="cap">{t("set.agents")}</p>
      <div class="card">
        <div class="row" data-row={t("set.agy")}>
          <span class="rb"><AgentLogo agent="antigravity" size={20} /></span>
          {@render words(t("set.agy"), t("set.agyHint"))}
          {@render flip(t("set.agy"), agyOn, setAgy)}
        </div>
        {#if agyError}{@render problem(t("set.agyError", { e: agyError }))}{/if}
        <div class="row" data-row={t("set.agents")}>
          <div class="chips">
            {#each OTHER_AGENTS as a (a)}
              <span class="chip"><AgentLogo agent={a} size={14} />{AGENTS[a].name}<i>{t("set.soon")}</i></span>
            {/each}
          </div>
        </div>
      </div>
    {:else if section === "appearance"}
      <div class="preview" aria-hidden="true">
        <span class="pv-label">{t("set.preview")}</span>
        <div class="pv-row" class:island={s.shape === "island"} style:zoom={notchSize}>
          <div class="pv" style:width="200px">
            <span class="art"></span>
            <span class="wave"><i></i><i></i><i></i><i></i></span>
          </div>
          <div class="pv" style:width="240px">
            <Icon name="volume" size={16} />
            <span class="bar"><span></span></span>
            <span class="num">64</span>
          </div>
        </div>
      </div>

      <p class="cap">{t("set.cap.notch")}</p>
      <div class="card">
        {@render choice("notch", t("set.style"), t(`set.styleHint.${s.notchStyle}`), (["black", "graphite", "glass"] as const).map((id) => ({ label: t(`set.style.${id}`), on: s.notchStyle === id, pick: () => set("notchStyle", id) })))}
        {@render choice("notch", t("set.shape"), t(`set.shapeHint.${s.shape}`), (["notch", "island"] as const).map((id) => ({ label: t(`set.shape.${id}`), on: s.shape === id, pick: () => set("shape", id) })))}
        <div class="row" data-row={t("set.size")}>
          {@render badge("resize")}
          {@render words(t("set.size"), t("set.sizeHint", { pw: px(180), ph: px(32), ow: px(480), oh: px(220) }))}
          <div class="range">
            <input
              type="range"
              min={NOTCH_SIZE.min}
              max={NOTCH_SIZE.max}
              step="0.01"
              value={s.notchSize}
              oninput={(e) => (sizeDraft = +e.currentTarget.value)}
              onchange={(e) => (set("notchSize", +e.currentTarget.value), (sizeDraft = null))}
              aria-label={t("set.size")}
            />
            <span class="pill">{Math.round(notchSize * 100)}%</span>
          </div>
        </div>
        {@render choice("text", t("set.textSize"), t("set.textSizeHint"), [
          { label: t("set.textStandard"), on: s.textSize === "standard", pick: () => set("textSize", "standard") },
          { label: t("set.textLarge"), on: s.textSize === "large", pick: () => set("textSize", "large") },
        ])}
        {@render list("motion", t("set.motion"), t("set.motionHint"), s.motion, [["system", t("set.motionSystem")], ["reduce", t("set.motionReduce")]], (v) => set("motion", v as Settings["motion"]))}
        {@render toggle("layers", t("set.fade"), t("set.fadeHint"), s.fade, (on) => set("fade", on))}
      </div>

      <p class="cap">{t("set.cap.colors")}</p>
      <div class="card">
        {@render toggle("palette", t("set.systemAccent"), t("set.systemAccentHint"), s.useSystemAccent, (on) => set("useSystemAccent", on))}
        {#each ["media", "hud"] as const as key (key)}
          {@const name = t(`set.accent.${key}`)}
          {#if s.useSystemAccent}
            <div class="row" data-row={name}>
              {@render badge(key === "media" ? "wave" : "volume")}
              {@render words(name, t(`set.accent.${key}Hint`))}
              <span class="sys"><i style:background={status.now?.accent ?? s.accents[key]}></i>{t("set.systemAccentShort")}</span>
            </div>
          {:else}
            {@render colors(key === "media" ? "wave" : "volume", name, t(`set.accent.${key}Hint`), s.accents[key], (c) => set("accents", { ...s.accents, [key]: c }))}
          {/if}
        {/each}
        {@render toggle("music", t("set.followArt"), t("set.followArtHint"), s.followArtwork, (on) => set("followArtwork", on))}
        {@render toggle("sun", t("set.glow"), t("set.glowHint"), s.glow, (on) => set("glow", on))}
      </div>
    {:else if section === "aura"}
      <div class="card">
        {@render toggle("sparkle", t("set.edge"), t("set.edgeHint"), s.edgeLight, (on) => set("edgeLight", on))}
      </div>
      {#if s.edgeLight}
        {@const island = s.shape === "island"}
        <div class="preview stage" class:top={!island}>
          <span class="pv-label" aria-hidden="true">{t("set.preview")}</span>
          <div class="pv-edge">
            <EdgeLight w={300} h={44} radius={island ? 22 : 14} ear={9} {island} waiting={false} solid />
          </div>
          <div class="acts">
            {#each ["ask", "done"] as const as tone (tone)}
              <button class="sbtn" onclick={() => tryEdge(tone)}><Icon name="play" size={13} filled />{t(`set.edge.${tone}`)}</button>
            {/each}
          </div>
        </div>

        <div class="card">
          <div class="row" data-row={t("set.edgeOn")}>
            {@render badge("bell")}
            <div class="rt">
              <b>{t("set.edgeOn")}</b><span>{t("set.edgeOnHint")}</span>
              <div class="chips" role="group" aria-label={t("set.edgeOn")}>
                {#each EDGE.cues as cue (cue)}
                  <label class="chip cue"><input type="checkbox" checked={s.edge.on[cue]} onchange={(e) => setCue(cue, e.currentTarget.checked)} />{t(`set.edgeOn.${cue}`)}</label>
                {/each}
              </div>
            </div>
          </div>
          {@render toggle("music", t("set.edgeMusic"), t("set.edgeMusicHint"), s.edge.music, (on) => set("edge", { ...s.edge, music: on }))}
        </div>

        <p class="cap">{t("set.cap.motion")}</p>
        <div class="card">
          {@render choice("motion", t("set.edgeStyle"), t(`set.edge.${s.edge.style}Hint`), EDGE.style.map((id) => ({ label: t(`set.edge.${id}`), on: s.edge.style === id, pick: () => setEdge({ style: id }) })))}
          {#each ["size", "speed"] as const as part (part)}
            {@render choice(part === "size" ? "resize" : "timer", t(`set.edge.${part}`), "", EDGE[part].map((value, i) => ({ label: t(`set.edge.${part}.${i as 0 | 1 | 2}`), on: s.edge[part] === value, pick: () => setEdge({ [part]: value }) })))}
          {/each}
        </div>

        <p class="cap">{t("set.cap.colors")}</p>
        <div class="card">
          {@render toggle("music", t("set.edgeArt"), t("set.edgeArtHint"), s.edge.artwork, (on) => setEdge({ artwork: on }))}
          {#each ["ask", "done"] as const as tone (tone)}
            {@render colors("palette", t(`set.edge.${tone}`), t(`set.edge.${tone}Hint`), s.edge[tone], (c) => setEdge({ [tone]: c }, tone))}
          {/each}
        </div>
      {/if}
    {:else if section === "companion"}
      <div class="card">
        {@render toggle("eye", t("set.companion"), t("set.companionHint"), s.companion, (on) => set("companion", on))}
      </div>
      {#if s.companion}
        <div class="preview stage">
          <span class="pv-label" aria-hidden="true">{t("set.preview")}</span>
          <div class="pal-pill" aria-hidden="true"><Face look={s.look} {mood} scale={1.9} /></div>
        </div>
        <div class="acts">
          {#each ["curious", "cheer", "happy", "startle", "yawn", "dance"] as const as m (m)}
            <button class="sbtn" onclick={() => act(m)}>{t(`set.mood.${m}`)}</button>
          {/each}
          <button class="sbtn" onclick={surprise}><Icon name="sparkle" size={15} />{t("set.palRandom")}</button>
        </div>

        <p class="cap">{t("set.cap.face")}</p>
        <div class="card">
          {#each ["eyes", "mouth", "wear"] as const as part (part)}
            <div class="row part" data-row={t(`set.pal.${part}`)}>
              {@render words(t(`set.pal.${part}`))}
              <div class="faces" role="radiogroup" aria-label={t(`set.pal.${part}`)}>
                {#each LOOK[part] as id (id)}
                  <label title={t(`set.pal.${part}.${id}` as TKey)}>
                    <input type="radio" name="pal-{part}" checked={s.look[part] === id} onchange={() => setLook({ [part]: id })} aria-label={t(`set.pal.${part}.${id}` as TKey)} />
                    <Face look={{ ...s.look, [part]: id, size: 1 }} mood="awake" scale={0.95} />
                  </label>
                {/each}
              </div>
            </div>
          {/each}
          {@render toggle("music", t("set.pal.artwork"), t("set.pal.artworkHint"), s.look.color === "artwork", (on) => setLook({ color: on ? "artwork" : "white" }))}
          {#if s.look.color !== "artwork"}
            {@render colors("palette", t("set.pal.color"), "", s.look.color === "white" ? "#f5f5f7" : s.look.tint, (c) => setLook(c === "#f5f5f7" ? { color: "white" } : { color: "custom", tint: c }))}
          {/if}
          <div class="row" data-row={t("set.pal.size")}>
            {@render badge("resize")}
            {@render words(t("set.pal.size"))}
            <div class="range">
              <input type="range" min={LOOK_SIZE.min} max={LOOK_SIZE.max} step="0.05" value={s.look.size} oninput={(e) => setLook({ size: +e.currentTarget.value })} aria-label={t("set.pal.size")} />
              <span class="pill">{Math.round(s.look.size * 100)}%</span>
            </div>
          </div>
        </div>

        <p class="cap">{t("set.cap.habits")}</p>
        <div class="card">
          {@render choice("motion", t("set.pal.energy"), t("set.pal.energyHint"), LOOK.energy.map((id) => ({ label: t(`set.pal.energy.${id}`), on: s.look.energy === id, pick: () => setLook({ energy: id }) })))}
          {@render list("clock", t("set.pal.sleep"), t("set.pal.sleepHint"), s.look.sleep, LOOK.sleep.map((n): [number, string] => [n, t(`set.pal.sleep.${n}`)]), (v) => setLook({ sleep: +v as Look["sleep"] }))}
          {@render toggle("wave", t("set.pal.dance"), t("set.pal.danceHint"), s.look.dance, (on) => setLook({ dance: on }))}
        </div>
      {/if}
    {:else}
      <div class="card">
        <div class="row tall">
          <span class="mini big"><i></i><i></i></span>
          {@render words("Zaber", t("set.version", { v: version || "…" }))}
        </div>
        <div class="row" data-row={t("set.updates")}>
          {@render badge("download")}
          {@render words(
            t("set.updates"),
            updater.status === "checking" ? t("set.updateChecking")
              : updater.status === "none" ? t("set.updateNone")
              : updater.status === "available" ? t("upd.available", { v: updater.version })
              : updater.status === "downloading" ? t("upd.downloading", { n: updater.progress })
              : updater.status === "error" ? t("set.updateError", { e: updater.error })
              : t("set.updatesHint"),
          )}
          {#if updater.status === "available"}
            <button class="sbtn" onclick={installUpdate}>{t("upd.install")}</button>
          {:else}
            <button class="sbtn" disabled={updater.status === "checking" || updater.status === "downloading"} onclick={checkForUpdate}>{t("set.updateCheck")}</button>
          {/if}
        </div>
        {@render toggle("reset", t("set.updateAuto"), t("set.updateAutoHint"), s.autoUpdate, (on) => set("autoUpdate", on))}
        <div class="row" data-row={t("set.welcome")}>
          {@render badge("play")}
          {@render words(t("set.welcome"), t("set.welcomeHint"))}
          <button class="sbtn" onclick={() => emit("notch:welcome")}>{t("set.replay")}</button>
        </div>
      </div>
      <p class="cap">{t("set.cap.privacy")}</p>
      <div class="card">
        <div class="row" data-row={t("set.localOnly")}>
          {@render badge("shield")}
          {@render words(t("set.localOnly"), t("set.localOnlyHint"))}
        </div>
        <div class="row" data-row={t("set.data")}>
          {@render badge("folder")}
          {@render words(t("set.data"), t("set.dataHint"))}
          <button class="sbtn" onclick={() => invoke("store_open_dir")}>{t("set.dataOpen")}</button>
        </div>
      </div>
      <p class="cap">{t("set.cap.remove")}</p>
      <div class="card">
        <div class="row" data-row={t("set.resetAll")}>
          {@render badge("reset")}
          {@render words(t("set.resetAll"), t("set.resetAllHint"))}
          {@render sure("all", t("set.resetAllBtn"), t("set.resetConfirm"), resetAll, true)}
        </div>
        <div class="row" data-row={t("set.uninstall")}>
          {@render badge("trash")}
          {@render words(t("set.uninstall"), t("set.uninstallHint"))}
          {@render sure("uninstall", t("set.uninstallOpen"), t("set.uninstallConfirm"), removeApp, true)}
        </div>
        {#if uninstallError}{@render problem(uninstallError)}{/if}
      </div>
    {/if}
    {/if}
    </div>
  </main>
</div>

<style>
  :global(html),
  :global(body) {
    background: #121214;
    color-scheme: dark;
  }
  .app {
    --on: #30d158;
    --line: #ffffff12;
    --dim: #a1a1a6;
    height: 100vh;
    display: grid;
    grid-template-columns: 216px minmax(0, 1fr);
  }
  nav {
    box-sizing: border-box;
    padding: 20px 12px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    border-right: 1px solid var(--line);
  }
  nav > :global(*) {
    flex-shrink: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px 16px;
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    font-size: 15px;
  }
  .brand-text span {
    font-size: 11px;
    color: #8e8e93;
  }
  .mini {
    width: 36px;
    height: 16px;
    border-radius: 0 0 8px 8px;
    background: #000;
    box-shadow: 0 0 0 1px #ffffff33;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    flex: none;
  }
  .mini i {
    width: 3px;
    height: 5px;
    border-radius: 2px;
    background: #f5f5f7;
  }
  .mini.big {
    width: 56px;
    height: 24px;
    border-radius: 0 0 12px 12px;
    gap: 8px;
  }
  .mini.big i {
    width: 4px;
    height: 7px;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    margin: 0 2px 6px;
    padding: 0 10px;
    border-radius: 9px;
    background: #ffffff0f;
    color: #8e8e93;
  }
  .search:focus-within {
    outline: 2px solid #0a84ff;
    outline-offset: 2px;
  }
  .search input {
    all: unset;
    flex: 1;
    min-width: 0;
    font-size: 13px;
    color: #f5f5f7;
  }
  .search input::placeholder {
    color: #8e8e93;
  }
  .grp {
    margin: 14px 10px 4px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #8e8e93;
  }
  .nav {
    box-sizing: border-box;
    width: 100%;
    min-height: 36px;
    padding: 0 10px;
    border-radius: 9px;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 14px;
    color: #d1d1d6;
    transition: background-color 150ms ease-out;
  }
  .nav :global(svg) {
    color: #8e8e93;
  }
  .nav:hover {
    background: #ffffff0d;
  }
  .nav.on {
    background: #ffffff1a;
    color: #fff;
    font-weight: 600;
  }
  .nav.on :global(svg) {
    color: #fff;
  }
  main {
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .col {
    box-sizing: border-box;
    max-width: 760px;
    margin: 0 auto;
    padding: 28px 28px 48px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 16px;
    margin: 0 4px 6px;
  }
  .ht {
    flex: 1;
    min-width: 0;
  }
  header h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 650;
  }
  header p,
  .hint {
    margin: 4px 0 0;
    font-size: 13.5px;
    line-height: 1.4;
    color: var(--dim);
  }
  .cap {
    margin: 12px 4px -6px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--dim);
  }
  .card {
    background: #1c1c1e;
    border: 1px solid #ffffff12;
    border-radius: 14px;
    overflow: hidden;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 60px;
    padding: 11px 16px;
    box-sizing: border-box;
    flex-wrap: wrap;
  }
  .row > :global(:last-child:not(.rt, .chips, .faces)) {
    margin-left: auto;
  }
  .row.slim {
    min-height: 50px;
    padding-block: 8px;
  }
  .row.tall {
    min-height: 84px;
  }
  .row.note {
    min-height: 0;
    background: #ff9f0a14;
  }
  .row.off .rb,
  .row.off .rt {
    opacity: 0.5;
  }
  .row + :global(.row) {
    border-top: 1px solid var(--line);
  }
  .hit {
    width: 100%;
    transition: background-color 150ms ease-out;
  }
  .hit:hover {
    background: #ffffff0d;
  }
  .hit:focus-visible {
    outline-offset: -2px;
    border-radius: 14px;
  }
  .hit > :global(svg) {
    color: #8e8e93;
  }
  .rb {
    width: 22px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--dim);
  }
  .rt {
    flex: 1 1 200px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .rt b {
    font-size: 14px;
    font-weight: 600;
  }
  .rt b:empty {
    display: none;
  }
  .rt span {
    font-size: 12.5px;
    line-height: 1.4;
    color: var(--dim);
    overflow-wrap: anywhere;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .rt .chips {
    margin-top: 8px;
  }
  .chip {
    position: relative;
    height: 32px;
    box-sizing: border-box;
    padding: 0 12px;
    border-radius: 16px;
    display: flex;
    align-items: center;
    gap: 6px;
    background: #ffffff12;
    font-size: 12.5px;
  }
  .chip i {
    font-style: normal;
    font-size: 11px;
    color: var(--dim);
  }
  .cue {
    cursor: pointer;
    transition: background-color 150ms ease-out;
  }
  .cue input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .cue:hover {
    background: #ffffff1f;
  }
  .cue:has(input:checked) {
    background: #f5f5f7;
    color: #1c1c1e;
    font-weight: 600;
  }
  .cue:has(input:focus-visible) {
    outline: 2px solid #0a84ff;
    outline-offset: 2px;
  }
  .combo {
    display: flex;
    gap: 4px;
  }
  kbd {
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    padding: 4px 8px;
    border-radius: 6px;
    background: #2c2c2e;
    border: 1px solid #ffffff1f;
    border-bottom-width: 2px;
  }
  .switch {
    appearance: none;
    margin: 0;
    flex: none;
    width: 44px;
    height: 26px;
    border-radius: 13px;
    background: #48484a;
    position: relative;
    cursor: pointer;
    transition: background-color 150ms ease-out;
  }
  .switch::before {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px #0006;
    transition: transform 180ms cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  .switch:checked {
    background: var(--on);
  }
  .switch:checked::before {
    transform: translateX(18px);
  }
  select {
    appearance: none;
    height: 34px;
    border-radius: 9px;
    border: 1px solid #ffffff1f;
    background: #2c2c2e
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%23a1a1a6' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E")
      right 10px center / 13px no-repeat;
    color: #f5f5f7;
    font: inherit;
    font-size: 13px;
    padding: 0 32px 0 12px;
    max-width: 100%;
    cursor: pointer;
    transition: background-color 150ms ease-out;
  }
  select:hover {
    background-color: #3a3a3c;
  }
  .seg {
    display: flex;
    padding: 3px;
    border-radius: 10px;
    background: #2c2c2e;
    gap: 2px;
  }
  .seg label {
    position: relative;
    height: 30px;
    padding: 0 12px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    font-size: 13px;
    color: #c7c7cc;
    cursor: pointer;
    transition: background-color 150ms ease-out;
  }
  .seg input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .seg label:has(input:checked) {
    background: #636366;
    color: #fff;
    font-weight: 600;
    box-shadow: 0 1px 2px #0005;
  }
  .seg label:has(input:focus-visible) {
    outline: 2px solid #0a84ff;
  }
  .range {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .range input {
    width: 160px;
    accent-color: var(--on);
  }
  .pill {
    min-width: 44px;
    text-align: center;
    font-size: 11px;
    font-weight: 700;
    padding: 3px 8px;
    border-radius: 6px;
    background: #ffffff14;
    color: #c7c7cc;
    font-variant-numeric: tabular-nums;
  }
  .ibtn {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: #c7c7cc;
  }
  .ibtn:hover:not(:disabled) {
    background: #ffffff1a;
  }
  .ibtn:disabled {
    color: #48484a;
  }
  .updown {
    display: flex;
    gap: 2px;
  }
  .sbtn {
    height: 34px;
    border: 1px solid #ffffff1f;
    border-radius: 9px;
    background: #2c2c2e;
    color: #f5f5f7;
    font-size: 13px;
    font-weight: 600;
    padding: 0 14px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    box-sizing: border-box;
    flex: none;
    transition:
      background-color 150ms ease-out,
      transform 150ms ease-out;
  }
  .sbtn:active:not(:disabled) {
    transform: scale(0.96);
  }
  .sbtn:hover:not(:disabled) {
    background: #3a3a3c;
  }
  .sbtn.danger {
    color: #ff6961;
  }
  .swatches {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .sw {
    position: relative;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    cursor: pointer;
    transition: transform 150ms ease-out;
  }
  .sw:hover {
    transform: scale(1.12);
  }
  .sw input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0;
    opacity: 0;
    cursor: pointer;
  }
  .sw:has(input:checked),
  .own.on {
    box-shadow:
      0 0 0 2px #1c1c1e,
      0 0 0 4px #f5f5f7;
  }
  .sw:has(input:focus-visible) {
    outline: 2px solid #0a84ff;
    outline-offset: 5px;
  }
  .own {
    background: conic-gradient(#ff453a, #ffd60a, #30d158, #64d2ff, #0a84ff, #bf5af2, #ff453a);
  }
  .own::before {
    content: "";
    position: absolute;
    inset: 4px;
    border-radius: 50%;
    background: var(--own);
  }
  .sys {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--dim);
  }
  .sys i {
    width: 20px;
    height: 20px;
    border-radius: 50%;
  }
  .stage {
    display: grid;
    place-items: center;
  }
  .stage.top {
    align-items: start;
  }
  .pv-edge {
    position: relative;
    width: 300px;
    height: 44px;
  }
  .stage:not(.top) .pv-edge {
    margin-bottom: 40px;
  }
  .stage .acts {
    position: absolute;
    bottom: 12px;
    right: 12px;
  }
  .pal-pill {
    width: 260px;
    height: 72px;
    border-radius: 36px;
    background: #000;
    display: grid;
    place-items: center;
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .part {
    flex-wrap: wrap;
  }
  .part .rt {
    flex-basis: 100%;
  }
  .faces {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .faces label {
    position: relative;
    width: 68px;
    height: 44px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    background: #000;
    border: 1.5px solid transparent;
    cursor: pointer;
    transition: border-color 150ms ease-out;
  }
  .faces label:hover {
    border-color: #ffffff33;
  }
  .faces label:has(input:checked) {
    border-color: var(--on);
  }
  .faces label:has(input:focus-visible) {
    outline: 2px solid #0a84ff;
    outline-offset: 2px;
  }
  .faces input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .preview {
    position: relative;
    height: 150px;
    border-radius: 14px;
    background:
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 400 100' preserveAspectRatio='none'%3E%3Cpath d='M0 58 L38 40 L70 52 L112 26 L150 46 L196 22 L238 44 L282 30 L326 50 L364 34 L400 46 V100 H0Z' fill='%23474c78'/%3E%3Cpath d='M0 78 L46 60 L92 72 L140 54 L188 70 L232 58 L276 74 L322 60 L366 72 L400 64 V100 H0Z' fill='%2326283f'/%3E%3C/svg%3E")
        bottom / 100% 62% no-repeat,
      radial-gradient(circle at 72% 78%, #ffd9a0 0 14px, #ffb37a66 15px, transparent 60px),
      linear-gradient(180deg, #141a33 0%, #2c3a6b 40%, #8a6a8f 72%, #e59a72 100%);
    overflow: hidden;
  }
  .pv-label {
    position: absolute;
    left: 12px;
    bottom: 10px;
    font-size: 11px;
    font-weight: 600;
    color: #ffffffcc;
  }
  .pv-row {
    display: flex;
    justify-content: center;
    gap: 16px;
    flex-wrap: wrap;
  }
  .pv {
    height: 34px;
    border-radius: 0 0 14px 14px;
    box-sizing: border-box;
    padding: 0 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    background: var(--notch-fill);
    border: var(--notch-border);
    border-top: 0;
    color: var(--notch-fg);
    font-size: var(--pill-text);
  }
  .island .pv {
    border-radius: 17px;
    border-top: var(--notch-border);
  }
  .pv .art {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: #5e5ce6;
  }
  .pv .wave {
    display: flex;
    gap: 2px;
    align-items: center;
    height: 14px;
  }
  .pv .wave i {
    width: 3px;
    height: 100%;
    border-radius: 2px;
    background: var(--accent-media);
  }
  .pv .wave i:nth-child(2n) {
    height: 60%;
  }
  .pv .bar {
    flex: 1;
    height: 5px;
    border-radius: 3px;
    background: #ffffff26;
  }
  .pv .bar span {
    display: block;
    width: 64%;
    height: 100%;
    border-radius: 3px;
    background: var(--accent-hud);
  }
  :global(.glow) .pv .bar span,
  :global(.glow) .pv .wave i {
    box-shadow:
      0 0 3px color-mix(in srgb, var(--accent-media) 90%, transparent),
      0 0 12px color-mix(in srgb, var(--accent-media) 60%, transparent);
  }
  .pv .num {
    font-size: 12px;
    color: #8e8e93;
    font-variant-numeric: tabular-nums;
  }
  @media (prefers-reduced-motion: reduce) {
    .switch::before,
    .nav,
    .sw,
    .sbtn,
    .seg label {
      transition: none;
    }
  }
</style>
