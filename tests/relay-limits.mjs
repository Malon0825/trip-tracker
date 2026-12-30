// Starts its own relay on this PC and checks the limits: open and reserved places, room per pair, daily limits. usage: node tests/relay-limits.mjs
import { spawn, execSync } from "node:child_process"; import { rmSync } from "node:fs";
const cwd = new URL("../relay/", import.meta.url), dir = "../test-out/relay-limits", port = 8799, U = `http://127.0.0.1:${port}`, K = U + "/j/secretkey"; let bad = 0;
rmSync(new URL(dir, cwd), { recursive: true, force: true });
const ok = (n, v, x = "") => { console.log(v ? "  ok " : "FAIL", n, v ? "" : x); if (!v) bad++; };
const sh = (c) => execSync(`npx wrangler ${c} --local --persist-to ${dir}`, { cwd, stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, CI: "1" } }).toString();
const sql = (q) => sh(`d1 execute our-days --command "${q}"`);
sh("d1 migrations apply our-days");
const dev = spawn(`npx wrangler dev --local --port ${port} --persist-to ${dir} --var JOIN_KEY:secretkey --var OPEN_SPACES:2 --var MAX_SPACES:1`, { cwd, shell: true, stdio: "ignore" });
const rnd = (n) => Buffer.from(crypto.getRandomValues(new Uint8Array(n))).toString("base64url"), pair = () => ({ space: rnd(16), auth: rnd(32) });
const go = async (p, m, path, body, base = U) => { const r = await fetch(base + path, { method: m, body, headers: { "x-space": p.space, authorization: "Bearer " + p.auth } }), b = Buffer.from(await r.arrayBuffer()); let j; try { j = JSON.parse(b); } catch {} return { s: r.status, b, j }; };
const make = async (p, base) => (await go(p, "POST", "/v1/space", "{}", base)).s, pic = (n) => Buffer.alloc(n, 7);
try {
  for (let i = 0; ; i++) { try { await fetch(U); break; } catch { if (i > 60) throw new Error("the relay did not start"); await new Promise((r) => setTimeout(r, 500)); } }
  const [a, b, c, me, me2] = Array.from({ length: 5 }, pair);
  ok("anyone can start a pair", (await make(a)) === 200 && (await make(b)) === 200);
  ok("until the open places are taken", (await make(c)) === 409);
  ok("a wrong key is refused", (await make(me, U + "/j/secretkez")) === 403);
  ok("the reserved place is still free", (await make(me, K)) === 200);
  ok("and holds one pair here", (await make(me2, K)) === 409);
  // room for records: 12 MB, the oldest go first
  const recs = Array.from({ length: 16 }, () => ({ id: rnd(18), data: "x".repeat(890_000) }));
  let s = []; for (let i = 0; i < 16; i += 8) s.push((await go(a, "POST", "/v1/push", JSON.stringify({ records: recs.slice(i, i + 8) }))).s);
  ok("a pair can keep sending when its room is full", s.every((x) => x === 200), s);
  const all = []; for (let q = 0; ;) { const r = (await go(a, "GET", `/v1/pull?since=${q}&limit=4`)).j.records; if (!r.length) break; all.push(...r); q = r.at(-1).seq; }
  ok("the newest records stay and the oldest go", all.length === 13 && all.every((x, i) => x.id === recs[i + 3].id), all.length);
  // room for photos: 30 MB
  const ids = Array.from({ length: 14 }, () => rnd(18)); s = []; for (const id of ids) s.push((await go(a, "PUT", "/v1/blob/" + id, pic(2.4e6))).s);
  ok("photos keep going up when the room is full", s.every((x) => x === 200), s);
  s = []; for (const id of ids) s.push((await go(a, "GET", "/v1/blob/" + id)).s); ok("the oldest photos went, the newest stay", s.join() === [404, 404, ...Array(12).fill(200)].join(), s);
  ok("a huge photo is refused in an open place only", (await go(a, "PUT", "/v1/blob/" + rnd(18), pic(3e6))).s === 413 && (await go(me, "PUT", "/v1/blob/" + rnd(18), pic(3e6))).s === 200);
  // daily limits, for each pair and for all open pairs together
  const one = () => JSON.stringify({ records: [{ id: rnd(18), data: "eA" }] });
  sql(`UPDATE hits SET n=6000 WHERE k='rows:${a.space}'`); let r = await go(a, "POST", "/v1/push", one());
  ok("a pair that used its day waits", r.s === 429 && r.j.error === "today", r.s); ok("the other pair doesn't", (await go(b, "POST", "/v1/push", one())).s === 200);
  sql("UPDATE hits SET n=40000 WHERE k='rows:all'"); ok("all open pairs wait when their share is used", (await go(b, "POST", "/v1/push", one())).s === 429); ok("the reserved pair never waits", (await go(me, "POST", "/v1/push", one())).s === 200);
  sql("UPDATE hits SET at=at-86400000"); ok("a new day starts again", (await go(b, "POST", "/v1/push", one())).s === 200 && (await go(a, "POST", "/v1/push", one())).s === 200);
  // an unused pair makes way only when there is no room
  sql(`UPDATE space SET seen=seen-91*86400000,made=made-200*86400000 WHERE id='${b.space}'`);
  ok("a pair unused for 90 days makes way", (await make(c)) === 200 && (await go(b, "GET", "/v1/pull?since=0")).s === 410 && (await go(a, "GET", "/v1/pull?since=0&limit=1")).s === 200);
  // unpair erases everything and frees the place
  r = await go(a, "DELETE", "/v1/space"); ok("unpair erases", r.s === 200 && (await go(a, "GET", "/v1/pull?since=0")).s === 410); const left = JSON.parse(sh(`d1 execute our-days --json --command "SELECT (SELECT COUNT(*) FROM rec WHERE space='${a.space}')+(SELECT COUNT(*) FROM blob WHERE space='${a.space}') n"`))[0].results[0].n; ok("nothing of it is left", left === 0, left);
  sql("DELETE FROM hits"); ok("and frees the place", (await make(pair())) === 200);
  s = []; for (let i = 0; i < 6; i++) s.push(await make(pair())); ok("one address can't start pairs forever", s.at(-1) === 429, s);
} finally { try { process.platform === "win32" ? execSync(`taskkill /pid ${dev.pid} /t /f`, { stdio: "ignore" }) : dev.kill(); } catch {} }
console.log(bad ? bad + " failed" : "all passed"); process.exit(bad ? 1 : 0);
