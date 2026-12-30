// Checks the website in docs/. usage: node tests/site.mjs [url]
import { chromium } from "playwright"; import http from "node:http"; import fs from "node:fs"; import path from "node:path";
const T = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml", ".webp": "image/webp", ".woff2": "font/woff2", ".png": "image/png" };
let url = process.argv[2], srv; if (!url) { srv = http.createServer((q, r) => { const f = path.join(".", decodeURI(q.url.split("?")[0]).replace(/\/$/, "/index.html")); fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { "content-type": T[path.extname(f)] ?? "text/plain" }); r.end(b); }); }).listen(8799); url = "http://localhost:8799/"; }
const out = "test-out/site"; fs.mkdirSync(out, { recursive: true }); let bad = 0; const ok = (n, x, m = "") => { if (!x) bad++; console.log(x ? "  ok " : "FAIL ", n, x ? "" : m); };
const b = await chromium.launch({ executablePath: process.env.CHROME_EXE });
const view = async (n, w, h, o = {}) => {
  const c = await b.newContext({ viewport: { width: w, height: h }, ...o }), p = await c.newPage(), err = []; p.on("pageerror", (e) => err.push(String(e))); p.on("response", (r) => r.status() >= 400 && err.push(r.status() + " " + r.url())); p.on("requestfailed", (r) => err.push("failed " + r.url()));
  await p.goto(url); await p.waitForURL(/\/docs\/$|trip-tracker\/$/); ok(n + ": opens the website", await p.getByRole("heading", { level: 1 }).innerText() === "Your days together, saved by themselves."); await p.locator("#cv").waitFor({ state: "visible", timeout: 15000 }); if (o.pink) { await p.getByRole("button", { name: "I’m pink" }).click(); }
  await p.locator("#rng").evaluate((e) => { e.value = 16; e.dispatchEvent(new Event("input")); }); await p.waitForTimeout(700);
  const px = () => p.locator("#cv").evaluate((c) => { const d = c.getContext("2d").getImageData(0, 120, 640, 400).data; let s = 0; for (let i = 0; i < d.length; i += 97) s = (s * 31 + d[i]) >>> 0; return s; });
  const a = await px(); await p.locator("#rng").focus(); await p.keyboard.press("ArrowRight"); await p.keyboard.press("ArrowRight"); await p.waitForTimeout(150); ok(n + ": slider moves the day", a !== (await px()));
  await p.getByRole("button", { name: "Play the day" }).click(); await p.waitForTimeout(900); const v = +(await p.locator("#rng").inputValue()); ok(n + ": play moves", v > 18 || o.reducedMotion, v); await p.locator("#play").click(); await p.locator("#rng").evaluate((e) => { e.value = 16; e.dispatchEvent(new Event("input")); });
  if (o.pink) ok(n + ": pink pictures everywhere", await p.evaluate(() => [...document.querySelectorAll("[data-i]")].every((m) => m.src.includes("/pink/"))));
  ok(n + ": no sideways scroll", await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), await p.evaluate(() => document.documentElement.scrollWidth));
  await p.evaluate(() => { document.activeElement?.blur(); }); await p.screenshot({ path: `${out}/${n}-top.png` });
  await p.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += innerHeight * 0.6) { scrollTo({ top: y, behavior: "instant" }); await new Promise((r) => setTimeout(r, 90)); } }); await p.waitForTimeout(900);
  ok(n + ": all pictures load", await p.evaluate(() => [...document.images].every((m) => m.complete && m.naturalWidth)));
  const small = await p.evaluate(() => [...document.querySelectorAll("a.btn,button.sw,.top a,footer a")].filter((e) => e.offsetParent && e.getBoundingClientRect().height < 44).map((e) => e.textContent)); ok(n + ": touch targets", !small.length, small.join());
  for (const h of await p.evaluate(() => [...document.querySelectorAll('a[href^="#"]')].map((a) => a.getAttribute("href")))) if (!(await p.locator(h).count())) ok("link " + h, false);
  await p.evaluate(() => scrollTo({ top: 0, behavior: "instant" })); await p.screenshot({ path: `${out}/${n}-full.png`, fullPage: true }); ok(n + ": no errors", !err.length, err.join("; ").slice(0, 400)); await c.close();
};
await Promise.all([view("desk", 1360, 850), view("deskpink", 1360, 850, { pink: true }), view("phone", 390, 844, { deviceScaleFactor: 2, hasTouch: true, isMobile: true }), view("small", 320, 640, { pink: true, reducedMotion: "reduce" })].map((x) => x.catch((e) => ok("run", false, String(e).slice(0, 500)))));
await b.close(); srv?.close(); console.log(bad ? bad + " failed" : "all passed"); process.exit(bad ? 1 : 0);
