const root = document.documentElement, $ = (id) => document.getElementById(id), calm = matchMedia("(prefers-reduced-motion:reduce)").matches;
let who = root.classList.contains("pink") ? "pink" : "red", touched = false, raf = 0, shown = "";

// The day on the phone: real screenshots of the app at 31 moments, drawn as the slider moves.
const cv = $("cv"), cx = cv.getContext("2d"), rng = $("rng"), play = $("play"), film = {};
const load = (w) => (film[w] ??= Promise.all(Array.from({ length: 31 }, (_, i) => { const m = new Image(); m.src = `img/${w}/play/${String(i).padStart(2, "0")}.webp`; return m.decode().then(() => m); })));
const draw = async () => { const w = who, f = await load(w); if (w === who) shown = w, cx.drawImage(f[Math.round(rng.value)], 0, 0, cv.width, cv.height); };
const halt = () => { cancelAnimationFrame(raf); raf = 0; play.setAttribute("aria-label", "Play the day"); };
function run() {
  const from = +rng.value >= 30 ? 0 : +rng.value, t0 = performance.now(), ms = 7000 * (1 - from / 30);
  play.setAttribute("aria-label", "Pause");
  const step = (t) => { const k = Math.min(1, Math.max(0, t - t0) / ms), v = Math.round(from + (30 - from) * k); if (v !== +rng.value) { rng.value = v; draw(); } if (k < 1) raf = requestAnimationFrame(step); else halt(); };
  raf = requestAnimationFrame(step);
}
rng.addEventListener("input", () => { touched = true; halt(); draw(); });
play.addEventListener("click", () => { touched = true; raf ? halt() : run(); });

// Red or pink changes the whole page and every screenshot, like it does in the app.
function paint() {
  root.classList.toggle("pink", who === "pink");
  document.querySelector("meta[name=theme-color]").content = who === "pink" ? "#ffeaf4" : "#f6e9e6";
  document.querySelectorAll("[data-w]").forEach((b) => b.setAttribute("aria-pressed", b.dataset.w === who));
  document.querySelectorAll("[data-i]").forEach((m) => { const s = `img/${who}/${m.dataset.i}.webp`; if (m.getAttribute("src") !== s) m.src = s; });
}
document.querySelectorAll("[data-w]").forEach((b) => b.addEventListener("click", () => { who = b.dataset.w; try { localStorage.theme = who; } catch {} paint(); if (cv.hidden) return; if (shown !== who) { cx.clearRect(0, 0, cv.width, cv.height); shown = ""; } draw().catch(() => {}); })); // until its frames are here, the still picture underneath shows in the right colour
paint();

const seen = new IntersectionObserver((l) => l.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("in"); seen.unobserve(e.target); } }), { rootMargin: "0px 0px -12% 0px" });
document.querySelectorAll(".rise,.stop").forEach((e) => seen.observe(e));

addEventListener("load", async () => {
  try { await load(who); } catch { return; } // without the frames the normal screenshot stays
  await draw(); for (const e of [cv, rng, play, $("tip")]) e.hidden = false;
  if (!navigator.connection?.saveData) setTimeout(() => load(who === "red" ? "pink" : "red").catch(() => {}), 1500);
  if (!calm) new IntersectionObserver((l, o) => { if (l[0].isIntersecting) { o.disconnect(); setTimeout(() => touched || run(), 900); } }, { threshold: 0.6 }).observe($("scr"));
});
