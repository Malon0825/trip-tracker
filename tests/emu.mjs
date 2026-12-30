// Drives the signed APK on our own emulators through adb. Never talks to any other device.
import { execFileSync, spawn } from "node:child_process"; import fs from "node:fs";
export const PKG = "com.ourdays.app", ADB = (process.env.ADB ?? "").replace(/^\/([a-z])\//, "$1:/"); export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export function device(name) {
  // find the serial by the emulator's own name, so another project's emulator can never be picked
  const list = execFileSync(ADB, ["devices"]).toString().split("\n").map((l) => l.split("\t")[0]).filter((s) => /^emulator-/.test(s));
  const serial = list.find((s) => { try { return execFileSync(ADB, ["-s", s, "emu", "avd", "name"]).toString().startsWith(name); } catch { return false; } });
  if (!serial || !name.startsWith("OurDays_")) throw new Error(name + " is not running");
  const adb = (...a) => execFileSync(ADB, ["-s", serial, ...a], { maxBuffer: 1 << 28, timeout: 60000, stdio: ["ignore", "pipe", "pipe"] }).toString(), sh = (c) => adb("shell", c);
  let W = 0, H = 0, fails = 0;
  const d = { serial, adb, sh, get fails() { return fails; },
    ok(n, x, m = "") { if (!x) fails++; console.log(`${x ? "  ok " : "FAIL "} ${n}${x ? "" : "  " + m}`); return !!x; },
    dump() { for (let i = 0; i < 4; i++) { try { const x = adb("exec-out", "uiautomator dump /dev/tty 2>/dev/null"); const l = [...x.matchAll(/<node ([^>]*?)\/?>/g)].map((m) => { const a = Object.fromEntries([...m[1].matchAll(/([\w-]+)="([^"]*)"/g)].map((q) => [q[1], q[2].replace(/&amp;/g, "&").replace(/&#8217;|&apos;/g, "’").replace(/&#10;/g, "\n").replace(/&quot;/g, '"')])); const b = (a.bounds.match(/-?\d+/g) ?? []).map(Number); return { text: a.text || a["content-desc"] || "", desc: a["content-desc"], cls: a.class, pkg: a.package, on: a.checked === "true" || a.selected === "true", b, hint: a.hint ?? "", id: a["resource-id"], enabled: a.enabled === "true" }; }); if (l.length) return l; } catch {} } return []; },
    texts() { return d.dump().map((n) => n.text).filter(Boolean); },
    find(t, l = d.dump()) { const f = (n) => (t instanceof RegExp ? t.test(n.text) : n.text === t) && n.b[3] > n.b[1] && n.b[2] > n.b[0]; return l.filter(f).sort((a, b) => /Button|EditText/.test(b.cls) - /Button|EditText/.test(a.cls))[0]; },
    async wait(t, ms = 12000) { const e = Date.now() + ms; do { const n = d.find(t); if (n) return n; await sleep(250); } while (Date.now() < e); return null; },
    at(n) { sh(`input tap ${(n.b[0] + n.b[2]) >> 1} ${(n.b[1] + n.b[3]) >> 1}`); },
    async tap(t, ms = 12000) { let n = await d.wait(t, ms); for (let i = 0; i < 7 && (!n || n.b[1] > d.h() * 0.88 && !/^(Day|Habits|Memories)$/.test(n.text)); i++) { d.scroll(); await sleep(600); n = d.find(t); } if (!n) throw new Error(`not on screen: ${t}\n${d.texts().join(" | ").slice(0, 900)}`); d.at(n); await sleep(500); return n; },
    h() { if (!H) [W, H] = sh("wm size").match(/(\d+)x(\d+)\s*$/).slice(1).map(Number); return H; },
    scroll(up = false) { d.h(); sh(up ? `input swipe ${W / 2} ${H * 0.4} ${W / 2} ${H * 0.75} 300` : `input swipe ${W / 2} ${H * 0.75} ${W / 2} ${H * 0.45} 300`); },
    async type(n, t) { d.at(n); await sleep(500); sh(`input text '${t.replace(/ /g, "%s").replace(/'/g, "")}'`); await sleep(300); }, back() { sh("input keyevent 4"); }, hide() { if (/mInputShown=true/.test(sh("dumpsys input_method | grep mInputShown"))) sh("input keyevent 4"); }, right(n) { d.h(); sh(`input tap ${Math.round(W * 0.855)} ${(n.b[1] + n.b[3]) >> 1}`); }, home() { sh("input keyevent 3"); },
    shot(f) { fs.writeFileSync(f, execFileSync(ADB, ["-s", serial, "exec-out", "screencap", "-p"], { maxBuffer: 1 << 28 })); },
    start() { sh(`monkey -p ${PKG} -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1`); }, stop() { sh(`am force-stop ${PKG}`); }, grant(p) { try { sh(`pm grant ${PKG} android.permission.${p}`); } catch {} }, grants() { ["ACCESS_FINE_LOCATION", "ACCESS_COARSE_LOCATION", "ACCESS_BACKGROUND_LOCATION", "ACTIVITY_RECOGNITION", "POST_NOTIFICATIONS", "READ_MEDIA_IMAGES", "ACCESS_MEDIA_LOCATION", "READ_EXTERNAL_STORAGE"].forEach(d.grant); sh(`dumpsys deviceidle whitelist +${PKG}`); },
    geo(lat, lng, ms = 0) { adb("emu", "geo", "fix", lng.toFixed(6), lat.toFixed(6), "10", "9", (ms * 1.944).toFixed(1)); },
    // stands in for Wi-Fi and cell positioning, which an emulator does not have (Android 12 and newer)
    net(lat, lng) { if (!d.netOn) { sh("appops set com.android.shell android:mock_location allow; cmd location providers add-test-provider network --requiresNetwork; cmd location providers set-test-provider-enabled network true"); d.netOn = true; } sh(`cmd location providers set-test-provider-location network --location ${lat.toFixed(5)},${lng.toFixed(5)} --accuracy 35`); },
    service() { return /RecorderService/.test(sh(`dumpsys activity services ${PKG}`)) ; }, crashes() { return adb("logcat", "-d", "-b", "crash").split("\n").filter((l) => l.includes(PKG)).length; } };
  return d;
}
/** Points between places, one a second. at = [lat,lng]. */
export function* drive(a, b, speed = 14) { const kx = 111320 * Math.cos((a[0] * Math.PI) / 180), dy = (b[0] - a[0]) * 110540, dx = (b[1] - a[1]) * kx, m = Math.abs(dx) + Math.abs(dy), n = Math.ceil(m / speed), k = Math.abs(dy) / m; for (let i = 1; i <= n; i++) { const f = i / n; yield f < k ? [a[0] + (b[0] - a[0]) * (f / k), a[1], speed] : [b[0], a[1] + (b[1] - a[1]) * ((f - k) / (1 - k || 1)), speed]; } }
export const jit = (p) => [p[0] + (Math.random() - 0.5) * 0.00008, p[1] + (Math.random() - 0.5) * 0.00008];
