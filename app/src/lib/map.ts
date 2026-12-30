// The one map behind the whole app. Works with no tiles: routes and labels are drawn by the app itself.
import maplibregl, { type Map as M, type StyleSpecification, type GeoJSONSource } from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
import type { Day, Pt, Row } from "./bridge";
import { calm } from "./ui.svelte"; import { log } from "./bridge";
if ((window as any).oldView) maplibregl.importScriptInWorkers(new URL("/old-worker.js", location.href).href).catch(() => {});
let told = 0;
export const RED = "#d3122f", PINK = "#ff7ab8";
const COL = { red: { land: "#efe7e4", road: "#ffffff", park: "#d3e2cd", water: "#c9d8e6", ink: "#6d4a4e", build: "#e6dbd7", alt: "#c9aeab", ac: RED }, pink: { land: "#ffdcec", road: "#fff5fa", park: "#d6ecdc", water: "#d9d2fa", ink: "#7f4369", build: "#fbd0e3", alt: "#e3a3c4", ac: PINK } };
export const HEART = "M12 21C5 15.5 2 12 2 8.2 2 5.2 4.3 3 7.2 3 9.2 3 11 4 12 5.7 13 4 14.8 3 16.8 3 19.7 3 22 5.2 22 8.2 22 12 19 15.5 12 21z";
export const HALF = "M12 21C5 15.5 2 12 2 8.2 2 5.2 4.3 3 7.2 3 9.2 3 11 4 12 5.7z";
type Theme = "red" | "pink";
function style(t: Theme, base: string): StyleSpecification {
  const c = COL[t], z = (a: number, b: number) => ["interpolate", ["exponential", 1.5], ["zoom"], 8, a, 18, b] as any;
  const road = (id: string, cls: string[], a: number, b: number, min = 0): any => ({ id, type: "line", source: "o", "source-layer": "transportation", minzoom: min, filter: ["in", ["get", "class"], ["literal", cls]], layout: { "line-cap": "round", "line-join": "round" }, paint: { "line-color": c.road, "line-width": z(a, b) } });
  const name = (id: string, layer: string, size: number, extra: any): any => ({ id, type: "symbol", source: "o", "source-layer": layer, layout: { "text-field": ["coalesce", ["get", "name:latin"], ["get", "name"]], "text-font": ["Noto Sans Regular"], "text-size": size, ...(extra.layout ?? {}) }, ...(extra.filter ? { filter: extra.filter } : {}), ...(extra.minzoom ? { minzoom: extra.minzoom } : {}), paint: { "text-color": c.ink, "text-halo-color": c.land, "text-halo-width": 1.4, "text-opacity": 0.8 } });
  return { version: 8, glyphs: `${base}/fonts/{fontstack}/{range}.pbf`, sources: { o: { type: "vector", url: `${base}/planet`, attribution: "© OpenStreetMap contributors, OpenFreeMap" } }, layers: [
    { id: "land", type: "background", paint: { "background-color": c.land } },
    { id: "green", type: "fill", source: "o", "source-layer": "landcover", filter: ["in", ["get", "class"], ["literal", ["grass", "wood"]]], paint: { "fill-color": c.park, "fill-opacity": 0.6 } },
    { id: "park", type: "fill", source: "o", "source-layer": "park", paint: { "fill-color": c.park } },
    { id: "water", type: "fill", source: "o", "source-layer": "water", paint: { "fill-color": c.water } },
    { id: "river", type: "line", source: "o", "source-layer": "waterway", paint: { "line-color": c.water, "line-width": z(0.6, 10) } },
    { id: "build", type: "fill", source: "o", "source-layer": "building", minzoom: 14.5, paint: { "fill-color": c.build } },
    road("r4", ["minor", "service", "track"], 0.2, 14, 12), road("r3", ["tertiary", "secondary"], 0.6, 20, 9), road("r2", ["primary", "trunk"], 1, 24), road("r1", ["motorway"], 1.4, 28),
    name("n-road", "transportation_name", 11, { minzoom: 14, layout: { "symbol-placement": "line" } }), name("n-place", "place", 13, { filter: ["in", ["get", "class"], ["literal", ["city", "town", "suburb", "village"]]] }),
  ] };
}
const line = (c: [number, number][], p: Record<string, unknown>) => ({ type: "Feature" as const, properties: p, geometry: { type: "LineString" as const, coordinates: c } });
const fc = (f: any[]) => ({ type: "FeatureCollection" as const, features: f });
const ease = (x: number) => 1 - Math.pow(1 - x, 3);

export class DayMap {
  map: M; day: Day | null = null; ok = true; private pins: maplibregl.Marker[] = []; private dots: maplibregl.Marker[] = []; private heart: maplibregl.Marker | null = null; private dayOn = true; private ready = false; private wait: (() => void)[] = []; private last = 0; onfail = (_: boolean) => {};
  constructor(el: HTMLElement, public theme: Theme, base: string) {
    this.map = new maplibregl.Map({ container: el, style: style(theme, base), center: [0, 20], zoom: 1.4, attributionControl: false, dragRotate: false, pitchWithRotate: false, fadeDuration: calm() ? 0 : 300, maxPitch: 0 });
    this.map.touchZoomRotate.disableRotation();
    this.map.on("style.load", () => this.layers());
    this.map.on("error", (e) => { if (told++ < 5) log("map_error", { message: String(e.error?.message ?? e.error).replace(/\d+\/\d+\/\d+\.pbf.*/, "tile").slice(0, 160) }, "warn"); if (this.ok) { this.ok = false; this.onfail(false); } });
    this.map.on("sourcedata", (e) => { if (!this.ok && e.sourceId === "o" && e.isSourceLoaded) { this.ok = true; this.onfail(true); } });
  }
  setStyle(t: Theme, base: string) { this.theme = t; this.ready = false; this.map.setStyle(style(t, base), { diff: false }); }
  private run(f: () => void) { if (this.ready) f(); else this.wait.push(f); }
  private layers() {
    const m = this.map, c = COL[this.theme], mine = (w: string): any => ["case", ["==", ["get", "who"], w], this.theme === w ? 7 : 4.5, 0];
    for (const s of ["alt", "day"]) if (!m.getSource(s)) m.addSource(s, { type: "geojson", data: fc([]) });
    const lay = { "line-cap": "round", "line-join": "round" } as const;
    m.addLayer({ id: "alt-w", type: "line", source: "alt", layout: lay, paint: { "line-color": "#fff", "line-width": 9, "line-opacity": 0.8 } });
    m.addLayer({ id: "alt-l", type: "line", source: "alt", layout: lay, paint: { "line-color": ["case", ["get", "on"], c.ac, c.alt], "line-width": ["case", ["get", "on"], 7, 4] } });
    m.addLayer({ id: "day-w", type: "line", source: "day", layout: lay, paint: { "line-color": "#fff", "line-opacity": 0.8, "line-width": ["case", ["get", "tog"], 16, 11] } });
    const off = (v: number): any => ["case", ["get", "tog"], v, 0], est: any = ["case", ["get", "est"], 0.45, 1];
    m.addLayer({ id: "day-l", type: "line", source: "day", filter: ["!", ["get", "tog"]], layout: lay, paint: { "line-color": ["case", ["==", ["get", "who"], "red"], RED, PINK], "line-width": ["+", mine("red"), mine("pink")], "line-opacity": est } });
    m.addLayer({ id: "day-r", type: "line", source: "day", filter: ["get", "tog"], layout: lay, paint: { "line-color": RED, "line-width": 5.5, "line-offset": off(3), "line-opacity": est } });
    m.addLayer({ id: "day-p", type: "line", source: "day", filter: ["get", "tog"], layout: lay, paint: { "line-color": PINK, "line-width": 5.5, "line-offset": off(-3), "line-opacity": est } });
    this.ready = true; this.wait.splice(0).forEach((f) => f()); if (this.day) { const d = this.day; this.draw(d, Infinity); }
  }
  private tog(d: Day, t: number) { return d.together.some((g) => t >= g.a && t <= g.b); }
  private draw(d: Day, until: number) {
    const f: any[] = [];
    d.tracks.forEach((tr, w) => {
      const who = w ? "pink" : "red"; let cur: [number, number][] = [], tag = "", prev: Pt | null = null;
      const flush = () => { if (cur.length > 1) { const [tog, est] = tag.split(","); if (!(tog === "1" && w === 1 && d.tracks[0].length)) f.push(line(cur, { who, tog: tog === "1", est: est === "1" })); } cur = []; };
      for (const p of tr) {
        const q: Pt = p[0] > until && prev ? [until, prev[1] + (p[1] - prev[1]) * Math.max(0, (until - prev[0]) / Math.max(1, p[0] - prev[0])), prev[2] + (p[2] - prev[2]) * Math.max(0, (until - prev[0]) / Math.max(1, p[0] - prev[0]))] : p;
        const mid = prev ? (prev[0] + q[0]) / 2 : q[0], k = `${this.tog(d, mid) ? 1 : 0},${prev && d.est[w].some((e) => mid > e[0] && mid < e[1]) ? 1 : 0}`;
        if (prev && k !== tag) { flush(); cur.push([prev[2], prev[1]]); } tag = k; cur.push([q[2], q[1]]); prev = p; if (p[0] > until) break;
      }
      flush();
    });
    (this.map.getSource("day") as GeoJSONSource)?.setData(fc(f));
  }
  setDay(d: Day, label: (r: Row) => string) {
    this.day = d; this.pins.forEach((p) => p.remove()); this.dots.forEach((p) => p.remove()); this.pins = []; this.dots = []; this.heart?.remove(); this.heart = null;
    const seen: Row[] = [];
    for (const r of d.rows) {
      if (r.kind === "pickup") continue; if (seen.some((s) => Math.hypot(s.lat - r.lat, (s.lng - r.lng) * Math.cos((r.lat * Math.PI) / 180)) < 0.0009)) continue; seen.push(r);
      const e = document.createElement("div"); e.className = "mpin"; const dot = document.createElement("i"), t = document.createElement("span"); t.textContent = label(r); e.append(dot, t);
      this.pins.push(new maplibregl.Marker({ element: e, anchor: "top", offset: [0, -8] }).setLngLat([r.lng, r.lat]).addTo(this.map));
    }
    const pk = d.together.find((t) => t.pickup);
    if (pk) { const e = document.createElement("div"); e.className = "mheart"; e.innerHTML = `<b></b><svg viewBox="0 0 24 24" width="38" height="38"><path d="${HEART}" fill="${PINK}" stroke="#fff" stroke-width="3.4"/><path d="${HEART}" fill="${PINK}"/><path d="${HALF}" fill="${RED}"/></svg>`; this.heart = new maplibregl.Marker({ element: e, anchor: "bottom", offset: [0, -4] }).setLngLat([pk.lng, pk.lat]).addTo(this.map); }
    for (const w of [1, 0]) { if (!d.tracks[w].length) continue; const e = document.createElement("div"); e.className = "mdot"; e.style.background = w ? PINK : RED; const l = d.tracks[w][d.tracks[w].length - 1]; const k = new maplibregl.Marker({ element: e }).setLngLat([l[2], l[1]]).addTo(this.map); (k as any).w = w; this.dots.push(k); }
    this.show(this.dayOn); this.run(() => this.draw(d, Infinity)); this.paint(Infinity, true);
  }
  show(on: boolean) { this.dayOn = on; [...this.pins, ...this.dots, ...(this.heart ? [this.heart] : [])].forEach((p) => (p.getElement().style.display = on ? "" : "none")); this.run(() => ["day-w", "day-l", "day-r", "day-p"].forEach((l) => this.map.setLayoutProperty(l, "visibility", on ? "visible" : "none"))); }
  private at(tr: Pt[], t: number): [number, number] { let a = 0, b = tr.length - 1; if (t >= tr[b][0]) return [tr[b][2], tr[b][1]]; if (t <= tr[0][0]) return [tr[0][2], tr[0][1]]; while (b - a > 1) { const m = (a + b) >> 1; if (tr[m][0] <= t) a = m; else b = m; } const f = (t - tr[a][0]) / Math.max(1, tr[b][0] - tr[a][0]); return [tr[a][2] + (tr[b][2] - tr[a][2]) * f, tr[a][1] + (tr[b][1] - tr[a][1]) * f]; }
  /** Moves both dots to a moment and draws the lines up to it. */
  paint(t: number, force = false) {
    const d = this.day; if (!d) return; const now = performance.now(), both = this.tog(d, Math.min(t, d.rows.at?.(-1)?.end ?? t));
    for (const k of this.dots) { const w = (k as any).w as number; k.setLngLat(this.at(d.tracks[both && d.tracks[0].length ? 0 : w], t)); k.setOffset(both ? [w ? 6 : -6, 0] : [0, 0]); }
    if (force || now - this.last > 45) { this.last = now; this.run(() => this.draw(d, t)); }
  }
  beat() { const e = this.heart?.getElement(); if (!e) return; e.classList.remove("go"); void e.offsetWidth; e.classList.add("go"); }
  private pad(cover: number) { const h = this.map.getContainer().clientHeight; return { top: 104, left: 46, right: 46, bottom: Math.min(h * 0.72, cover + 26) }; }
  fit(pts: [number, number][], cover: number, max = 15) {
    if (!pts.length) return; const b = new maplibregl.LngLatBounds(pts[0], pts[0]); pts.forEach((p) => b.extend(p));
    this.map.fitBounds(b, { padding: this.pad(cover), maxZoom: max, duration: calm() ? 0 : 1000, easing: ease });
  }
  whole(cover: number) { const d = this.day; if (d) this.fit([...d.tracks[0], ...d.tracks[1]].map((p) => [p[2], p[1]]), cover); }
  private tip: maplibregl.Marker | null = null;
  /** One extra pin, for a place that was suggested. */
  mark(p: { lat: number; lng: number; name: string } | null) { this.tip?.remove(); this.tip = null; if (!p) return; const e = document.createElement("div"); e.className = "mpin"; const i = document.createElement("i"), t = document.createElement("span"); t.textContent = p.name; e.append(i, t); this.tip = new maplibregl.Marker({ element: e, anchor: "top", offset: [0, -8] }).setLngLat([p.lng, p.lat]).addTo(this.map); }
  go(lat: number, lng: number, cover: number, z = 15.2) { this.fit([[lng, lat]], cover, z); }
  routes(paths: [number, number][][], on: number) { this.run(() => (this.map.getSource("alt") as GeoJSONSource).setData(fc(paths.map((p, i) => line(p.map((x) => [x[1], x[0]]), { on: i === on })).sort((a, b) => Number(a.properties.on) - Number(b.properties.on))))); }
}

/** Squeezes a day into 0..100: drives move, long stays pass quickly. */
export function timeline(d: Day) {
  const mv: [number, number][] = []; d.rows.forEach((r) => r.leg && mv.push([Math.max(r.leg.a, d.from), Math.min(r.leg.b, d.to)])); mv.sort((a, b) => a[0] - b[0]);
  const m: [number, number][] = []; for (const x of mv) { const l = m[m.length - 1]; if (l && x[0] <= l[1] + 60) l[1] = Math.max(l[1], x[1]); else m.push([...x]); }
  const all = [...d.tracks[0], ...d.tracks[1]].map((p) => p[0]), a = Math.min(...all), b = Math.max(...all); const parts: [number, number, number][] = []; let t = a;
  for (const x of m) { if (x[0] > t) parts.push([t, x[0], 2.4]); parts.push([x[0], x[1], Math.max(4, Math.pow((x[1] - x[0]) / 60, 0.7))]); t = Math.max(t, x[1]); }
  if (b > t) parts.push([t, b, 2.4]); if (!parts.length) parts.push([a, b, 1]);
  const sum = parts.reduce((s, p) => s + p[2], 0);
  return { seconds: Math.min(16, 5 + parts.length * 0.9), time(p: number) { let k = (Math.max(0, Math.min(100, p)) / 100) * sum; for (const [x, y, w] of parts) { if (k <= w) return x + ((y - x) * k) / w; k -= w; } return b; }, pos(t: number) { let k = 0; for (const [x, y, w] of parts) { if (t <= y) return Math.max(0, Math.min(100, ((k + (Math.max(0, t - x) / Math.max(1, y - x)) * w) / sum) * 100)); k += w; } return 100; } };
}
