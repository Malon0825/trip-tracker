// One way in to the Rust core and the phone. On the PC the same calls go to `daytool serve`.
import { invoke, convertFileSrc, isTauri } from "@tauri-apps/api/core";
export type Row = { id: string; kind: "start" | "stop" | "pickup"; who: "red" | "pink" | "both"; t: number; end: number; at: number; tz: number; lat: number; lng: number; minutes: number; open: boolean; est: boolean; leg: null | { a: number; b: number; minutes: number; m: number; est: boolean; walk: boolean }; place: string; name: string; type: string; owner: string; known: boolean; guess: string; visits_month: number; visits: number; usual_min: number | null; last_stays: [number, number][]; spend: [number, number]; photos: Photo[]; fix: string };
export type Photo = { id: string; who: string; t: number; share: string; file: string; at: number | null };
export type Pt = [number, number, number];
export type Day = { n: number; date: string; weekday: string; tz: number; from: number; to: number; rows: Row[]; tracks: [Pt[], Pt[]]; est: [[number, number][], [number, number][]]; together: { a: number; b: number; lat: number; lng: number; pickup: string | null }[]; together_min: number; out: [number, number]; m: [number, number]; spend: [number, number]; question: string | null; live: boolean; loose_photos: Photo[] };
export type DayView = { text: { title: string; brief: string; by: string }; empty: boolean; first: boolean; prev: string | null; next: string | null; notes: { mine: string | null; theirs: string | null }; edited: number[]; day: Day };
export type State = { setup: boolean; theme: "red" | "pink"; themed: boolean; nick: string; partner: string | null; paired: boolean; relay: string; today: string; currency: string; ai: { on: boolean; has_key: boolean; model: string; cap: number; cost: number }; photos_wifi: boolean; lens: string; tiles: string; mode: string; paused: boolean; partner_paused: boolean; synced: number; sync_error: string | null; unpaired_by: string | null; partner_seen: number; places: { count: number; ready: boolean; asked: boolean }; home: boolean; undo: boolean; version: string };
export type Phone = { notifications: boolean; activity: boolean; location: boolean; always: boolean; photos: boolean; battery: boolean; location_on: boolean; play: boolean; paused: boolean; recording: boolean; enabled: boolean; mode: string; wifi: boolean; model: string; maker: string; android: string; sdk: number; transparency: boolean; updates: boolean; currency: string; top?: number; bottom?: number };

export type Up = { current: string; latest: string; ready: boolean; allowed: boolean; auto: boolean; silent: boolean; mb: number; percent: number; busy: boolean; looked: number };

const app = isTauri();
let dir = "";
export async function api<T = any>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (app) return invoke("api", { cmd, args });
  const r = await fetch("/api", { method: "POST", body: JSON.stringify({ cmd, args }) }).then((x) => x.json());
  if (r.error) throw r.error; return r.ok;
}
const fake: Phone = { notifications: false, activity: false, location: false, always: false, photos: false, battery: false, location_on: true, play: true, paused: false, recording: false, enabled: false, mode: "auto", wifi: true, model: "PC", maker: "PC", android: "-", sdk: 0, transparency: true, updates: false, currency: "PHP" };
export async function phone<T = any>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (app) return invoke("phone", { cmd, args });
  if (cmd === "status") return { ...fake } as T;
  if (cmd === "ask") (fake as any)[args.kind as string] = true;
  if (cmd === "update") return { current: "-", latest: "", ready: false, allowed: false, auto: true, silent: false, mb: 0, percent: -1, busy: false, looked: 0 } as T;
  return { added: 0, saved: true, code: "", file: "" } as T;
}
export const isApp = app;
export async function start() { if (app) dir = await invoke("data_dir"); }
export const photoUrl = (p: { file: string } | string) => { const f = typeof p === "string" ? p : p.file; return app ? convertFileSrc(`${dir}/photos/${f}`) : `/photos/${f}`; };
export const why = (e: unknown) => { const s = String((e as any)?.message ?? e); return s.charAt(0).toUpperCase() + s.slice(1); };
export function log(event: string, data: Record<string, unknown> = {}, level = "info") { api("log", { event, data, level }).catch(() => {}); }

// Text helpers
const two = (n: number) => String(n).padStart(2, "0");
export const mins = (t: number, tz: number) => Math.floor((((t + tz * 60) % 86400) + 86400) % 86400 / 60);
export const clock = (t: number, tz: number) => { const m = mins(t, tz); return clockM(m); };
export const clockM = (m: number) => `${Math.floor(m / 60) % 12 || 12}:${two(m % 60)}`;
export const hm24 = (t: number, tz: number) => { const m = mins(t, tz); return `${two(Math.floor(m / 60))}:${two(m % 60)}`; };
export const dur = (m: number) => (m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? " " + (m % 60) : ""}`);
export const km = (m: number) => (m < 950 ? `${Math.round(m / 50) * 50} m` : `${(m / 1000).toFixed(m < 9950 ? 1 : 0)} km`);
export const D = (s: string) => new Date(s + "T12:00:00");
export const dayName = (s: string) => D(s).toLocaleDateString("en-GB", { weekday: "short", day: "numeric", month: "long" });
let cur = "USD";
export const setCurrency = (c: string) => { cur = c || "USD"; };
export function money(c: number, short = false) {
  const v = c / 100; if (short && v >= 1000) return `${Math.round(v / 100) / 10}k`; if (short) return String(Math.round(v));
  try { return new Intl.NumberFormat("en", { style: "currency", currency: cur, currencyDisplay: "narrowSymbol", minimumFractionDigits: c % 100 ? 2 : 0, maximumFractionDigits: 2 }).format(v); } catch { return `${cur} ${v}`; }
}
export const symbol = () => { try { return new Intl.NumberFormat("en", { style: "currency", currency: cur, currencyDisplay: "narrowSymbol" }).formatToParts(1).find((p) => p.type === "currency")!.value; } catch { return cur; } };
/** Typed text to whole cents, with no decimals in between. */
export function cents(s: string) { const [a, b = ""] = s.replace(/[^0-9.]/g, "").split("."); return Number(a || 0) * 100 + Number((b + "00").slice(0, 2)); }
export const typed = (c: number) => (c ? (c % 100 ? `${Math.floor(c / 100)}.${two(c % 100)}` : String(c / 100)) : "");
export const clean = (v: string) => v.replace(/[^0-9.]/g, "").replace(/(\..*)\./g, "$1").replace(/^(\d{0,9})\d*(\.\d{0,2})?.*$/, "$1$2");
export const TYPES: [string, string][] = [["home", "Home"], ["work", "Office"], ["restaurant", "Food"], ["cafe", "Cafe"], ["mall", "Mall"], ["grocery", "Groceries"], ["shop", "Shop"], ["park", "Park"], ["sight", "Sight"], ["fun", "Fun"], ["bar", "Bar"], ["gym", "Gym"], ["health", "Health"], ["hotel", "Hotel"], ["school", "School"], ["worship", "Worship"], ["fuel", "Fuel"], ["other", "Other"]];
export const typeName = (t: string) => TYPES.find((x) => x[0] === t)?.[1] ?? "Other";
