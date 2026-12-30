// Takes the website's screenshots from the real app screens with sample days. usage: node tools/site-shots.mjs <red|pink>
import { chromium } from "playwright"; import { spawn } from "node:child_process"; import fs from "node:fs";
const who = process.argv[2] ?? "red", N = who === "red" ? 0 : 1, api = 8794 + N, web = 5183 + N, out = `test-out/site/${who}`, data = `test-out/site/data-${who}`;
for (const d of [out, data]) fs.rmSync(d, { recursive: true, force: true }); fs.mkdirSync(out, { recursive: true });
const kids = [], run = (c, a, env = {}) => { const k = spawn(c, a, { env: { ...process.env, ...env }, stdio: "pipe" }); kids.push(k); return new Promise((ok) => k.stdout.on("data", (d) => /ready/.test(String(d)) && ok())); };
await Promise.all([run("target/release/daytool.exe", ["serve", data, who, String(api)]), run(process.execPath, ["node_modules/vite/bin/vite.js", "--port", String(web)], { API: String(api) })]);
const b = await chromium.launch({ executablePath: process.env.CHROME_EXE, args: ["--use-angle=d3d11", "--enable-gpu", "--ignore-gpu-blocklist"] });
const open = async (scale) => { const c = await b.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: scale, timezoneId: "Asia/Manila" }); const p = await c.newPage(); p.setDefaultTimeout(5000); await p.goto(`http://localhost:${web}/`); await p.getByRole("region", { name: "Day" }).locator("h1").waitFor(); await p.waitForTimeout(2000); return p; };
const tab = async (p, n) => { await p.getByRole("navigation", { name: "Main" }).getByRole("button", { name: n }).click(); await p.waitForTimeout(1300); };
const go = async (p, d) => { await tab(p, "Memories"); await p.locator(".cal button.day").filter({ has: p.locator("b", { hasText: new RegExp(`^${d}$`) }) }).first().click(); await p.waitForTimeout(400); await p.getByRole("button", { name: "Open this day" }).click(); await p.waitForTimeout(2200); };
try {
  const p = await open(3), shot = (n) => p.screenshot({ path: `${out}/${n}.png` });
  await go(p, 4); await shot("day");
  await p.getByRole("button", { name: "Expand or shrink the day" }).click(); await p.waitForTimeout(900); await shot("tall");
  const row = p.getByRole("region", { name: "Day" }).locator("li").filter({ hasText: "Riverside Mall" }).last(); await row.locator(".row").click(); await p.waitForTimeout(1500); await shot("stop");
  await tab(p, "Habits"); await p.waitForTimeout(1200); await shot("habits"); await p.getByRole("region", { name: "Habits" }).locator(".grip").click(); await p.waitForTimeout(900); await shot("habits-tall");
  await tab(p, "Memories"); await shot("memories"); await p.getByRole("button", { name: "Spent", exact: true }).click(); await p.waitForTimeout(700); await shot("spent");
  const q = await open(2); await go(q, 4); const s = q.getByRole("slider"); for (let i = 0; i <= 30; i++) { await s.evaluate((e, v) => { e.value = v; e.dispatchEvent(new Event("input", { bubbles: true })); }, String((i * 100) / 30)); await q.waitForTimeout(130); await q.screenshot({ path: `${out}/play-${String(i).padStart(2, "0")}.png` }); }
  console.log(who, "done", (await q.getByRole("region", { name: "Day" }).innerText()).slice(0, 260).replace(/\n/g, " | "));
} catch (e) { console.log(who, "FAILED", String(e).slice(0, 700)); } finally { await b.close(); kids.forEach((k) => k.kill()); }
