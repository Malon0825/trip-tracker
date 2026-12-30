// Checks a running relay. usage: node tests/relay.mjs <address> [plain address without the key]
const base = process.argv[2], open = process.argv[3]; let bad = 0;
const ok = (n, v, x = "") => { console.log(v ? "  ok " : "FAIL", n, v ? "" : x); if (!v) bad++; };
const rnd = (n) => Buffer.from(crypto.getRandomValues(new Uint8Array(n))).toString("base64url"), space = rnd(16), auth = rnd(32);
const go = async (m, p, body, o = {}) => { const t = Date.now(), r = await fetch((o.base ?? base) + p, { method: m, body, headers: { "x-space": o.space ?? space, authorization: "Bearer " + (o.auth ?? auth) } }), b = Buffer.from(await r.arrayBuffer()); let j; try { j = JSON.parse(b); } catch {} return { s: r.status, b, j, ms: Date.now() - t }; };
const until = async (f, n = 14) => { for (let i = 0; i < n; i++) { if (await f()) return true; await new Promise((r) => setTimeout(r, 5000)); } return false; };
if (open) ok("a stranger without the key can't start a pair", (await go("POST", "/v1/space", "{}", { base: open })).s === 403);
ok("no credentials are refused", (await fetch(base + "/v1/pull")).status === 401);
let r = await go("POST", "/v1/space", "{}"); ok("starts a pair", r.s === 200, r.s); if (r.s !== 200) process.exit(1);
try {
  ok("wrong password is refused", (await go("GET", "/v1/pull?since=0", undefined, { auth: rnd(32) })).s === 401);
  const recs = Array.from({ length: 150 }, () => ({ id: rnd(18), data: rnd(1500) }));
  r = await go("POST", "/v1/push", JSON.stringify({ records: recs })); ok(`150 records in one push (${r.ms} ms)`, r.s === 200, r.s + r.b);
  r = await go("GET", "/v1/pull?since=0&limit=150"); ok(`they come back in order and unchanged (${r.ms} ms)`, r.j?.records?.length === 150 && r.j.records.every((x, i) => x.id === recs[i].id && x.data === recs[i].data && x.seq === i + 1));
  await go("POST", "/v1/push", JSON.stringify({ records: [{ id: recs[3].id, data: "bmV3" }] })); r = await go("GET", "/v1/pull?since=150"); ok("an edit is the only new thing", r.j.records.length === 1 && r.j.records[0].data === "bmV3");
  const pic = Buffer.concat(Array.from({ length: 48 }, () => Buffer.from(crypto.getRandomValues(new Uint8Array(65536))))), id = rnd(18);
  r = await go("PUT", "/v1/blob/" + id, pic); ok(`3 MB photo goes up (${r.ms} ms)`, r.s === 200, r.s + r.b);
  ok("and comes down the same", await until(async () => (r = await go("GET", "/v1/blob/" + id)).s === 200 && r.b.equals(pic)));
  ok("a photo that isn't there says so", (await go("GET", "/v1/blob/" + rnd(18))).s === 404);
} finally {
  ok("unpair erases", await until(async () => [200, 410].includes((await go("DELETE", "/v1/space")).s), 3));
  ok("the other phone is told", (await go("GET", "/v1/pull?since=0")).s === 410);
}
console.log(bad ? bad + " failed" : "all passed"); process.exit(bad ? 1 : 0);
