// Holds encrypted records for one pair. It can't read them: it sees only random names, sizes and times.
interface Env { DB: D1Database; BLOBS: KVNamespace; MAX_SPACES?: string; JOIN_KEY?: string }

const PER_MINUTE = 240;
const NEW_PER_HOUR = 10;
const MAX_BODY = 8 * 1024 * 1024;
const NAME = /^[A-Za-z0-9_-]{16,64}$/;

const json = (v: unknown, status = 200) => new Response(JSON.stringify(v), { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });
const hash = async (s: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)))].map((b) => b.toString(16).padStart(2, "0")).join("");
function same(a: string, b: string) { let d = a.length ^ b.length; for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ (b.charCodeAt(i) || 0); return d === 0; }

async function limited(env: Env, key: string, max: number, windowMs: number) {
  const now = Date.now();
  const r = await env.DB.prepare("INSERT INTO hits VALUES(?1,1,?2) ON CONFLICT(k) DO UPDATE SET n=CASE WHEN at<?3 THEN 1 ELSE n+1 END, at=CASE WHEN at<?3 THEN ?2 ELSE at END RETURNING n").bind(key, now, now - windowMs).first<{ n: number }>();
  return (r?.n ?? 0) > max;
}
/** One request may delete only so many. False means there are more, and the phone asks again later. */
async function dropBlobs(env: Env, space: string) {
  const l = await env.BLOBS.list({ prefix: space + "/", limit: 800 });
  for (let i = 0; i < l.keys.length; i += 6) await Promise.all(l.keys.slice(i, i + 6).map((k) => env.BLOBS.delete(k.name)));
  return l.list_complete;
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const url = new URL(req.url), m = req.method;
    // the address can carry a private key, /j/<key>, so a stranger who finds the relay can't start a pair on it
    const j = url.pathname.match(/^\/j\/([A-Za-z0-9_-]{1,64})(\/.*)?$/), path = j ? j[2] ?? "/" : url.pathname;
    if (path === "/" && m === "GET") return new Response("Our Days relay is running.");
    const space = req.headers.get("x-space") ?? "", token = (req.headers.get("authorization") ?? "").replace(/^Bearer /, "");
    if (!NAME.test(space) || token.length < 40 || token.length > 100) return json({ error: "no pair" }, 401);
    if (Number(req.headers.get("content-length") ?? 0) > MAX_BODY) return json({ error: "too big" }, 413);
    const auth = await hash(token);
    let row = await env.DB.prepare("SELECT auth,gone FROM space WHERE id=?").bind(space).first<{ auth: string; gone: number }>();

    if (path === "/v1/space" && m === "POST" && !row) {
      if (await limited(env, "new:" + (req.headers.get("cf-connecting-ip") ?? "local"), NEW_PER_HOUR, 3600_000)) return json({ error: "slow down" }, 429);
      if (env.JOIN_KEY && !same(env.JOIN_KEY, j?.[1] ?? "")) return json({ error: "wrong address" }, 403);
      const n = await env.DB.prepare("SELECT COUNT(*) n FROM space WHERE gone=0").first<{ n: number }>();
      if ((n?.n ?? 0) >= Number(env.MAX_SPACES ?? 4)) return json({ error: "full" }, 403);
      await env.DB.prepare("INSERT INTO space(id,auth,made) VALUES(?,?,?)").bind(space, auth, Date.now()).run();
      return json({ ok: true });
    }
    if (!row) return json({ error: "unknown pair" }, 404);
    if (!same(row.auth, auth)) return json({ error: "no pair" }, 401);
    if (row.gone) return path === "/v1/space" && m === "DELETE" && !(await dropBlobs(env, space)) ? json({ error: "more to erase" }, 503) : json({ error: "ended" }, 410);
    if (await limited(env, "s:" + space, PER_MINUTE, 60_000)) return json({ error: "slow down" }, 429);

    if (path === "/v1/space" && m === "POST") return json({ ok: true });
    if (path === "/v1/space" && m === "DELETE") {
      await env.DB.batch([env.DB.prepare("UPDATE space SET gone=1 WHERE id=?").bind(space), env.DB.prepare("DELETE FROM rec WHERE space=?").bind(space)]);
      return (await dropBlobs(env, space)) ? json({ ok: true }) : json({ error: "more to erase" }, 503);
    }
    if (path === "/v1/push" && m === "POST") {
      const body = await req.json<{ records?: { id: string; data: string }[] }>().catch(() => null), recs = body?.records;
      if (!Array.isArray(recs) || recs.length > 200 || recs.some((r) => !NAME.test(r?.id ?? "") || typeof r.data !== "string" || r.data.length > 900_000)) return json({ error: "bad records" }, 400);
      if (!recs.length) return json({ ok: true });
      // one batch is one transaction, so a cut connection never leaves half a push
      const st: D1PreparedStatement[] = [];
      for (const r of recs) {
        st.push(env.DB.prepare("UPDATE space SET seq=seq+1 WHERE id=?").bind(space));
        st.push(env.DB.prepare("INSERT INTO rec(space,id,seq,data) SELECT ?1,?2,seq,?3 FROM space WHERE id=?1 ON CONFLICT(space,id) DO UPDATE SET seq=excluded.seq,data=excluded.data").bind(space, r.id, r.data));
      }
      await env.DB.batch(st);
      return json({ ok: true });
    }
    if (path === "/v1/pull" && m === "GET") {
      const since = Math.max(0, Number(url.searchParams.get("since")) || 0), limit = Math.min(200, Math.max(1, Number(url.searchParams.get("limit")) || 100));
      const r = await env.DB.prepare("SELECT id,seq,data FROM rec WHERE space=? AND seq>? ORDER BY seq LIMIT ?").bind(space, since, limit).all();
      return json({ records: r.results });
    }
    const blob = path.match(/^\/v1\/blob\/([A-Za-z0-9_-]{16,64})$/);
    if (blob) {
      const key = space + "/" + blob[1];
      if (m === "PUT") { const b = await req.arrayBuffer(); if (b.byteLength > MAX_BODY) return json({ error: "too big" }, 413); await env.BLOBS.put(key, b); return json({ ok: true }); }
      if (m === "GET") { const o = await env.BLOBS.get(key, "stream"); return o ? new Response(o, { headers: { "content-type": "application/octet-stream" } }) : json({ error: "none" }, 404); }
      if (m === "DELETE") { await env.BLOBS.delete(key); return json({ ok: true }); }
    }
    return json({ error: "not found" }, 404);
  },
};
