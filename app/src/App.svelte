<script lang="ts">
  import { onMount } from "svelte"; import "@fontsource-variable/figtree"; import "./glass.css"; import "./app.css";
  import { api, phone, start, setCurrency, log, dayName, why, isApp, type State, type Phone, type Up, type DayView, type Photo, type Row } from "./lib/bridge";
  import { DayMap } from "./lib/map"; import { lens, setLens, watchFrames, lensState } from "./lib/lens"; import { toast, say, layer, calm } from "./lib/ui.svelte";
  import Ic from "./lib/Ic.svelte"; import Day from "./Day.svelte"; import Habits from "./Habits.svelte"; import Memories from "./Memories.svelte"; import Setup from "./Setup.svelte"; import Settings from "./Settings.svelte"; import Viewer from "./Viewer.svelte";
  let s = $state<State>()!, ph = $state<Phone>()!, view = $state<DayView | null>(null), fail = $state("");
  let tab = $state<"day" | "habits" | "memories">("day"), tall = $state(false), island = $state(false), settings = $state(false), section = $state(""), sq = $state(""), plain = $state(false), mapOk = $state(true), wide = $state(innerWidth >= 900);
  let photos = $state<{ list: Photo[]; i: number; row: Row | null } | null>(null), box = $state<HTMLElement>(), map = $state.raw<DayMap>(), h = $state(innerHeight), rev = $state(0);
  const drop = $derived(Math.round(Math.max(150, Math.min(h * 0.33, 300)))); const cover = $derived(wide ? 20 : h - 86 - drop);
  const them = $derived(s?.partner || "Your love");
  const frame = watchFrames(() => s?.lens === "auto" && !lensState.forced, () => (plain = true)); let raf = 0;
  /** Frames are measured only while something is moving. */
  export function moving(ms = 900) { const end = performance.now() + ms; cancelAnimationFrame(raf); const f = (t: number) => { frame(t); if (t < end) raf = requestAnimationFrame(f); }; raf = requestAnimationFrame(f); }
  export const officeName = (o: string) => (o === s.theme ? "Your office" : o ? `${them}’s office` : "The office");
  const placeName = (r: Row) => (r.type === "work" && (!r.name || /office|work/i.test(r.name)) ? officeName(r.owner) : r.name || (r.guess && !r.known ? `${r.guess}?` : "New place"));
  let phoneTheme = ""; function take(x: State) { if (isApp && x.setup && x.theme !== phoneTheme) { phoneTheme = x.theme; phone("theme", { kind: x.theme }).catch(() => {}); } s = x; setCurrency(x.currency || ph?.currency); if (x.lens !== "auto") { lensState.forced = true; setLens(x.lens === "on"); } }
  async function load(date?: string, keep = false) {
    try { const v = await api<DayView>("day", date ? { date } : {}); const blank = !view || view.empty; view = v; if (!v.empty) { map?.setDay(v.day, placeName); if ((!keep || blank) && tab === "day") map?.whole(cover); } else map?.setDay(v.day, placeName); map?.show(tab === "day"); rev++; }
    catch (e) { fail = why(e); }
  }
  /** What to show when the day changes: "" is the newest day, "today", or a day picked by hand. */
  let want = ""; function go(d?: string) { want = d === s.today ? "today" : (d ?? ""); return load(d); }
  async function refresh(quiet = true) { try { ph = await phone<Phone>("status"); insets(); take(await api<State>("boot", { tz: -new Date().getTimezoneOffset() })); await load(want === "today" ? s.today : want || undefined, true); } catch (e) { if (!quiet) fail = why(e); } }
  function insets() { const r = document.documentElement.style; r.setProperty("--st", `${ph.top ?? 0}px`); r.setProperty("--sb", `${ph.bottom ?? 0}px`); plain = plain || ph.transparency === false; }
  async function later() {
    // photos and the other phone, after the day is already on screen
    try { if (ph.photos) { const p = await phone("photos"); if (p.added) await refresh(); } if (s.paired) { const r = await api("sync", { wifi: ph.wifi }); if (r.state === "unpaired") say("The pairing ended. Sharing has stopped."); await refresh(); } } catch {}
    // a new version installs by itself where Android allows it. Where it needs a tap, say so once each time the app starts
    try { if (isApp && !told) { const u = await phone<Up>("update", { kind: "look" }); if (u.latest && !u.silent) { told = true; say(`Version ${u.latest} is ready.`, () => openSettings("about"), "Update"); } } } catch {}
  }
  let told = false;
  onMount(() => {
    const err = (m: string, at = "") => log("ui_crash", { message: m.slice(0, 160), at: at.slice(0, 160) }, "error");
    addEventListener("error", (e) => err(String(e.message), `${e.filename?.split("/").pop()}:${e.lineno}`)); addEventListener("unhandledrejection", (e) => err(String((e as PromiseRejectionEvent).reason)));
    const size = () => { h = innerHeight; wide = innerWidth >= 900; }; addEventListener("resize", size);
    const back = () => { if (document.visibilityState === "visible" && s?.setup) { refresh().then(later); } }; document.addEventListener("visibilitychange", back);
    const tick = setInterval(() => { if (document.visibilityState === "visible" && s?.setup && !settings && (view?.day.live || !want || want === "today") && !document.activeElement?.matches("input,textarea")) refresh(); }, 60000);
    (async () => { try { await start(); ph = await phone<Phone>("status"); insets(); take(await api<State>("boot", { tz: -new Date().getTimezoneOffset() })); if (s.setup) { await load(); later(); } } catch (e) { fail = why(e); } })();
    return () => { clearInterval(tick); removeEventListener("resize", size); document.removeEventListener("visibilitychange", back); };
  });
  $effect(() => { if (box && s && !map) { const m = new DayMap(box, s.theme, s.tiles); m.onfail = (ok) => (mapOk = ok); map = m; if (view) { m.setDay(view.day, placeName); m.whole(cover); } } });
  let styled = ""; $effect(() => { if (map && s) { const k = s.theme + s.tiles; if (styled && styled !== k) map.setStyle(s.theme, s.tiles); styled = k; } });
  function to(t: typeof tab) { if (t === tab) return; tab = t; tall = false; island = false; sq = sq === "sqa" ? "sqb" : "sqa"; map?.show(t === "day"); if (t !== "habits") { map?.routes([], 0); map?.mark(null); } if (t === "day") map?.whole(cover); moving(); }
  async function openDay(d: string) { want = d === s.today ? "today" : d; await load(d, true); to("day"); map?.whole(cover); }
  let shut = () => {}; function openSettings(at = "") { section = at; settings = true; island = false; }
  async function pause() { const on = !s.paused; try { if (isApp) await phone("pause", { on }); take(await api("pause", { on })); ph = await phone("status"); say(on ? "Paused. Nothing is recorded until you resume." : "Recording again when you travel."); if (s.paired) api("sync", { wifi: ph.wifi }).catch(() => {}); } catch (e) { say(why(e)); } }
  const missing = $derived(ph && isApp && (!ph.location || !ph.always || !ph.location_on)); const status = $derived(!s ? "" : s.paused ? "Paused" : ph?.recording ? "Recording" : missing ? "Needs a fix" : "Ready");
  const long = $derived(!s ? "" : s.paused ? `Nothing is recorded until you resume.${s.paired ? " You both see this." : ""}` : ph?.recording ? "Saving your route. It stops by itself when you do." : missing ? (!ph.location_on ? "Your phone’s location is off." : "Location must be allowed all the time to record by itself.") : "GPS is off until you travel again.");
  function view1(list: Photo[], i: number, row: Row | null) { photos = { list, i, row }; shut = layer(() => (photos = null)); }
  const NAV = [["day", "Day"], ["habits", "Habits"], ["memories", "Memories"]] as const;
</script>
<svelte:head><meta name="theme-color" content={s?.theme === "pink" ? "#ffdcec" : "#efe7e4"} /></svelte:head>
<main class="app {wide ? 'win' : 'phone'}" class:pink={s?.theme === "pink"} class:paused={s?.paused} class:plain style="--drop:{drop}px">
  {#if fail}<div class="sheetbg" style="justify-content:center;padding:24px"><div class="card col"><h1 class="h2">Something went wrong</h1><p>{fail}</p><button class="btn pri" onclick={() => { fail = ""; refresh(false); }}>Try again</button></div></div>{/if}
  {#if s && ph}
    <div class="mapbox" bind:this={box} role="img" aria-label="Map of the day"></div>
    {#if !mapOk && s.setup && tab !== "memories"}<span class="att">The map can’t load. Your routes still show.</span>{:else if s.setup && tab !== "memories"}<a class="att" href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">© OpenStreetMap, OpenFreeMap</a>{/if}
    {#if s.setup}
      <div class="top glass" class:gone={tab !== "day" && !wide} use:lens>
        <div style="display:flex;align-items:center;gap:2px"><button class="icb" aria-label="Earlier day" disabled={!view?.prev} onclick={() => view?.prev && go(view.prev)}><Ic n="left" /></button><strong class="grow" style="font-size:16px;text-align:center">{view ? dayName(view.day.date) : ""}</strong><button class="icb" aria-label="Later day" disabled={!view?.next && !(view && view.day.date < s.today)} onclick={() => go(view?.next ?? s.today)}><Ic n="right" /></button>
          <button class="chipw" aria-expanded={island} onclick={() => (island = !island)} style="display:flex;align-items:center;gap:7px;min-height:44px;padding:0 14px;border-radius:24px;font-size:14px;font-weight:700"><span class="dot" style={status === "Needs a fix" ? "background:#b4531a" : ""}></span>{status}</button></div>
        <div class="fold" class:open={island}><div><div style="display:flex;align-items:center;gap:8px;padding:10px 6px 6px 14px"><p class="grow" style="font-size:14px">{long}{#if s.partner_paused}<br />{them} has paused too.{/if}</p>{#if missing && !s.paused}<button class="btn pri" onclick={() => openSettings("recording")}>Fix</button>{:else}<button class="btn pri" onclick={pause}>{s.paused ? "Resume" : "Pause"}</button>{/if}<button class="btn" style="padding:0 12px" aria-label="Settings" onclick={() => openSettings()}><Ic n="gear" /></button></div></div></div>
      </div>
      <Day {s} {ph} {view} {them} {map} {cover} {rev} {placeName} {moving} on={tab === "day"} bind:tall reload={() => load(view?.day.date, true)} {go} open={view1} {openSettings} {refresh} />
      <Habits {s} {map} {cover} {them} {moving} on={tab === "habits"} bind:tall {rev} spent={() => to("memories")} />
      <Memories {s} on={tab === "memories"} {rev} {openDay} {openSettings} />
      <nav class="nav glass" aria-label="Main" use:lens><span class="drop t{NAV.findIndex((x) => x[0] === tab)} {sq}" aria-hidden="true"><i></i></span>{#each NAV as [k, l]}<button aria-pressed={tab === k} onclick={() => to(k)}><Ic n={k} /><span>{l}</span></button>{/each}</nav>
      {#if photos}<Viewer {...photos} {s} {them} rows={view?.day.rows ?? []} {placeName} close={() => shut()} reload={async () => { await load(view?.day.date, true); if (s.paired) api("sync", { wifi: ph.wifi }).catch(() => {}); }} />{/if}
      {#if settings}<Settings {s} {ph} {them} {section} {take} setPhone={(p) => (ph = p)} close={() => { settings = false; refresh(); }} {pause} setPlain={(v) => (plain = v)} />{/if}
    {:else}<Setup {s} {ph} {take} setPhone={(p) => (ph = p)} done={async () => { await refresh(); await load(); later(); }} />{/if}
    <div class="toast glass" class:hid={!toast.on} role="status"><span class="grow">{toast.text}</span>{#if toast.undo}<button class="btn" onclick={() => { toast.on = false; toast.undo?.(); }}>{toast.label}</button>{:else}<button class="icb" aria-label="Dismiss" onclick={() => (toast.on = false)}><Ic n="x" /></button>{/if}</div>
  {/if}
</main>
