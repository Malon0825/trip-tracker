// Holds encrypted records for pairs of phones. It can't read them: it sees only random names, sizes and times.
interface Env { DB: D1Database; BLOBS: KVNamespace; RATE: RateLimit; MAX_SPACES?: string; OPEN_SPACES?: string; JOIN_KEY?: string }

const NEW_PER_HOUR = 10;
const NEW_PER_DAY = 5; // pairs one internet address can start in an open place
const DAY = 86400_000;
const MAX_BODY = 8 * 1024 * 1024;
const NAME = /^[A-Za-z0-9_-]{16,64}$/;
/**
 * What one pair can keep here. When it is full the oldest things go first; the phones keep their own copies.
 * Cloudflare's free plan has 500 MB of records and 1 GB of photos, so 20 open pairs and 2 reserved ones fit.
 */
const ROOM = { open: { recs: 12e6, pics: 30e6, pic: 2.5e6 }, kept: { recs: 60e6, pics: 180e6, pic: MAX_BODY } };
/** What pairs in open places can use in a day: each, and all together. The rest of the free plan's day stays for reserved places. */
const DAILY = { rows: [6_000, 40_000], pics: [150, 600], reads: [50_000, 1_000_000] };

const json = (v: unknown, status = 200) => new Response(JSON.stringify(v), { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });
const hash = async (s: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)))].map((b) => b.toString(16).padStart(2, "0")).join("");
function same(a: string, b: string) { let d = a.length ^ b.length; for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ (b.charCodeAt(i) || 0); return d === 0; }
const midnight = () => Math.floor(Date.now() / DAY) * DAY; // UTC, when the free plan starts a new day

/** Counts `n` more in this window. False when `max` was already reached. */
async function count(env: Env, key: string, n: number, max: number, start: number) {
  const r = await env.DB.prepare("INSERT INTO hits VALUES(?1,?2,?3) ON CONFLICT(k) DO UPDATE SET n=CASE WHEN at=?3 THEN n+?2 ELSE ?2 END, at=?3 WHERE at<>?3 OR n<?4 RETURNING n").bind(key, n, start, max).first();
  return r !== null;
}
type Space = { auth: string; gone: number; kept: number; bytes: number; seen: number };
async function today(env: Env, space: string, row: Space, what: keyof typeof DAILY, n: number) {
  if (row.kept) return true;
  const [one, all] = DAILY[what], d = midnight();
  return (await count(env, `${what}:${space}`, n, one, d)) && (await count(env, `${what}:all`, n, all, d));
}

async function dropPics(env: Env, space: string, ids: string[]) {
  for (let i = 0; i < ids.length; i += 6) {
    const some = ids.slice(i, i + 6);
    await Promise.all(some.map((id) => env.BLOBS.delete(space + "/" + id)));
    await env.DB.batch(some.map((id) => env.DB.prepare("DELETE FROM blob WHERE space=? AND id=?").bind(space, id)));
  }
}
/** One request may delete only so many. False means there are more, and the phone asks again later. */
async function dropBlobs(env: Env, space: string) {
  const r = await env.DB.prepare("SELECT id FROM blob WHERE space=? LIMIT 301").bind(space).all<{ id: string }>();
  await dropPics(env, space, r.results.slice(0, 300).map((x) => x.id));
  return r.results.length <= 300;
}
const end = (env: Env, space: string) => env.DB.batch([env.DB.prepare("UPDATE space SET gone=1,bytes=0 WHERE id=?").bind(space), env.DB.prepare("DELETE FROM rec WHERE space=?").bind(space)]);

/** Keeps a pair inside its room by letting the oldest records go. */
async function trimRecs(env: Env, space: string, max: number) {
  for (let i = 0; i < 6; i++) {
    const s = await env.DB.prepare("SELECT bytes FROM space WHERE id=?").bind(space).first<{ bytes: number }>();
    let over = (s?.bytes ?? 0) - max; if (over <= 0) return;
    const l = await env.DB.prepare("SELECT id,length(data)+200 n FROM rec WHERE space=? ORDER BY seq LIMIT 300").bind(space).all<{ id: string; n: number }>();
    const st: D1PreparedStatement[] = [];
    for (const r of l.results) { if (over <= 0) break; over -= r.n; st.push(env.DB.prepare("UPDATE space SET bytes=bytes-? WHERE id=?").bind(r.n, space), env.DB.prepare("DELETE FROM rec WHERE space=? AND id=?").bind(space, r.id)); }
    if (!st.length) return;
    await env.DB.batch(st);
  }
}

async function start(env: Env, space: string, auth: string, key: string | undefined, ip: string) {
  // the key in the private address gives a reserved place. Without a JOIN_KEY every place is a reserved one.
  const open = !!env.JOIN_KEY && key === undefined, kept = open ? 0 : 1, max = Number(open ? env.OPEN_SPACES ?? 0 : env.MAX_SPACES ?? 4), now = Date.now();
  if (open && max <= 0) return json({ error: "wrong address" }, 403);
  const who = (await hash(`${ip}|${env.JOIN_KEY ?? ""}`)).slice(0, 24); // internet addresses are never stored as they are
  if (!(open ? await count(env, "day:" + who, 1, NEW_PER_DAY, midnight()) : await count(env, "new:" + who, 1, NEW_PER_HOUR, Math.floor(now / 3600_000) * 3600_000))) return json({ error: "slow down" }, 429);
  if (env.JOIN_KEY && !open && !same(env.JOIN_KEY, key ?? "")) return json({ error: "wrong address" }, 403);
  const add = async () => (await env.DB.prepare("INSERT INTO space(id,auth,made,seen,kept) SELECT ?1,?2,?3,?3,?4 WHERE (SELECT COUNT(*) FROM space WHERE gone=0 AND kept=?4)<?5").bind(space, auth, now, kept, max).run()).meta.changes > 0;
  let ok = await add();
  if (!ok) {
    // no room: a pair that nobody has used for 90 days makes way, or one that was tried for a day and left for a week
    const old = await env.DB.prepare("SELECT id FROM space WHERE gone=0 AND kept=?1 AND (seen<?2 OR (kept=0 AND seen-made<?3 AND seen<?4)) ORDER BY seen LIMIT 1").bind(kept, now - 90 * DAY, DAY, now - 7 * DAY).first<{ id: string }>();
    if (old) { await end(env, old.id); ok = await add(); }
  }
  // clearing up behind pairs that ended is never a reason to refuse this one
  try {
    await env.DB.prepare("DELETE FROM hits WHERE at<?").bind(now - 2 * DAY).run();
    const left = await env.DB.prepare("SELECT b.space id FROM blob b JOIN space s ON s.id=b.space WHERE s.gone=1 LIMIT 1").first<{ id: string }>();
    if (left) await dropBlobs(env, left.id);
  } catch {}
  return ok ? json({ ok: true }) : json({ error: "full" }, 409);
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const url = new URL(req.url), m = req.method;
    // the address can carry a private key, /j/<key>
    const j = url.pathname.match(/^\/j\/([A-Za-z0-9_-]{1,64})(\/.*)?$/), path = j ? j[2] ?? "/" : url.pathname;
    if (path === "/" && m === "GET") return new Response("Our Days relay is running.");
    const space = req.headers.get("x-space") ?? "", token = (req.headers.get("authorization") ?? "").replace(/^Bearer /, "");
    if (!NAME.test(space) || token.length < 40 || token.length > 100) return json({ error: "no pair" }, 401);
    if (Number(req.headers.get("content-length") ?? 0) > MAX_BODY) return json({ error: "too big" }, 413);
    if (!(await env.RATE.limit({ key: space })).success) return json({ error: "slow down" }, 429);
    const auth = await hash(token);
    const row = await env.DB.prepare("SELECT auth,gone,kept,bytes,seen FROM space WHERE id=?").bind(space).first<Space>();

    if (path === "/v1/space" && m === "POST" && !row) return start(env, space, auth, j?.[1], req.headers.get("cf-connecting-ip") ?? "local");
    if (!row) return json({ error: "unknown pair" }, 404);
    if (!same(row.auth, auth)) return json({ error: "no pair" }, 401);
    if (row.gone) return path === "/v1/space" && m === "DELETE" && !(await dropBlobs(env, space)) ? json({ error: "more to erase" }, 503) : json({ error: "ended" }, 410);
    if (Date.now() - row.seen > DAY / 2) await env.DB.prepare("UPDATE space SET seen=? WHERE id=?").bind(Date.now(), space).run();
    const room = row.kept ? ROOM.kept : ROOM.open;

    if (path === "/v1/space" && m === "POST") return json({ ok: true });
    if (path === "/v1/space" && m === "DELETE") { await end(env, space); return (await dropBlobs(env, space)) ? json({ ok: true }) : json({ error: "more to erase" }, 503); }
    if (path === "/v1/push" && m === "POST") {
      const body = await req.json<{ records?: { id: string; data: string }[] }>().catch(() => null), recs = body?.records;
      if (!Array.isArray(recs) || recs.length > 200 || recs.some((r) => !NAME.test(r?.id ?? "") || typeof r.data !== "string" || r.data.length > 900_000)) return json({ error: "bad records" }, 400);
      if (!recs.length) return json({ ok: true });
      if (!(await today(env, space, row, "rows", recs.length * 4 + 2))) return json({ error: "today" }, 429);
      // one batch is one transaction, so a cut connection never leaves half a push
      const st: D1PreparedStatement[] = [];
      for (const r of recs) {
        st.push(env.DB.prepare("UPDATE space SET seq=seq+1,bytes=bytes+?3-COALESCE((SELECT length(data)+200 FROM rec WHERE space=?1 AND id=?2),0) WHERE id=?1").bind(space, r.id, r.data.length + 200));
        st.push(env.DB.prepare("INSERT INTO rec(space,id,seq,data) SELECT ?1,?2,seq,?3 FROM space WHERE id=?1 ON CONFLICT(space,id) DO UPDATE SET seq=excluded.seq,data=excluded.data").bind(space, r.id, r.data));
      }
      await env.DB.batch(st);
      if (row.bytes + recs.reduce((n, r) => n + r.data.length + 200, 0) > room.recs) await trimRecs(env, space, room.recs);
      return json({ ok: true });
    }
    if (path === "/v1/pull" && m === "GET") {
      const since = Math.max(0, Number(url.searchParams.get("since")) || 0), limit = Math.min(200, Math.max(1, Number(url.searchParams.get("limit")) || 100));
      const r = await env.DB.prepare("SELECT id,seq,data FROM rec WHERE space=? AND seq>? ORDER BY seq LIMIT ?").bind(space, since, limit).all();
      if (r.results.length && !(await today(env, space, row, "reads", r.results.length))) return json({ error: "today" }, 429);
      return json({ records: r.results });
    }
    const blob = path.match(/^\/v1\/blob\/([A-Za-z0-9_-]{16,64})$/);
    if (blob) {
      const id = blob[1], key = space + "/" + id;
      if (m === "PUT") {
        const b = await req.arrayBuffer(); if (b.byteLength > room.pic) return json({ error: "too big" }, 413);
        if (!(await today(env, space, row, "pics", 1))) return json({ error: "today" }, 429);
        const size = Math.max(b.byteLength, 50_000), had = await env.DB.prepare("SELECT id,size FROM blob WHERE space=? AND id<>? ORDER BY at").bind(space, id).all<{ id: string; size: number }>();
        let over = had.results.reduce((n, x) => n + x.size, size) - room.pics; const old: string[] = [];
        for (const x of had.results) { if (over <= 0) break; over -= x.size; old.push(x.id); }
        await dropPics(env, space, old);
        await env.BLOBS.put(key, b);
        await env.DB.prepare("INSERT INTO blob VALUES(?,?,?,?) ON CONFLICT(space,id) DO UPDATE SET size=excluded.size,at=excluded.at").bind(space, id, size, Date.now()).run();
        return json({ ok: true });
      }
      const has = await env.DB.prepare("SELECT 1 FROM blob WHERE space=? AND id=?").bind(space, id).first();
      if (m === "GET") { const o = has && (await env.BLOBS.get(key, "stream")); return o ? new Response(o, { headers: { "content-type": "application/octet-stream" } }) : json({ error: "none" }, 404); }
      if (m === "DELETE") { if (has) await dropPics(env, space, [id]); return json({ ok: true }); }
    }
    return json({ error: "not found" }, 404);
  },
};
