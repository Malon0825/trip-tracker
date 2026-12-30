// Bends what is behind the glass at its edges. Turns itself off when frames are slow.
import { log } from "./bridge";
export const lensState = { on: true, forced: false };
const drawn = new Map<HTMLElement, SVGElement>();
function draw(n: HTMLElement) {
  const w = n.offsetWidth, h = n.offsetHeight; if (!lensState.on || !w || !h || n.dataset.lens === `${w}x${h}`) return;
  n.dataset.lens = `${w}x${h}`;
  const r = Math.min(parseFloat(getComputedStyle(n).borderRadius) || 0, w / 2, h / 2), edge = Math.min(20, h / 3), c = document.createElement("canvas"); c.width = w; c.height = h;
  const g = c.getContext("2d")!, im = g.createImageData(w, h);
  for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i += 4) {
    const px = x + 0.5 - w / 2, py = y + 0.5 - h / 2, qx = Math.abs(px) - w / 2 + r, qy = Math.abs(py) - h / 2 + r;
    const out = qx > 0 && qy > 0, l = Math.hypot(qx, qy), d = r - (out ? l : Math.max(qx, qy));
    const nx = out ? qx / l : qx > qy ? 1 : 0, ny = out ? qy / l : qx > qy ? 0 : 1, m = d < 0 || d > edge ? 0 : Math.pow(1 - d / edge, 2);
    im.data[i] = 128 - 127 * nx * Math.sign(px) * m; im.data[i + 1] = 128 - 127 * ny * Math.sign(py) * m; im.data[i + 2] = 128; im.data[i + 3] = 255;
  }
  g.putImageData(im, 0, 0);
  const id = "lens" + Math.random().toString(36).slice(2), box = document.createElement("div");
  box.innerHTML = `<svg width="0" height="0" aria-hidden="true" style="position:absolute"><filter id="${id}" x="0" y="0" width="${w}" height="${h}" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feImage href="${c.toDataURL()}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="56" xChannelSelector="R" yChannelSelector="G"/></filter></svg>`;
  const svg = box.firstChild as SVGElement; document.querySelector(".app")!.appendChild(svg); drawn.get(n)?.remove(); drawn.set(n, svg);
  const f = `url(#${id}) blur(${n.matches(".nav,.top") ? 4.5 : 9}px) saturate(1.9)`; n.style.backdropFilter = f; (n.style as any).webkitBackdropFilter = f;
}
const seen = new Set<HTMLElement>(); let timer = 0;
const size = new ResizeObserver((l) => { clearTimeout(timer); timer = window.setTimeout(() => l.forEach((x) => draw(x.target as HTMLElement)), 90); });
export function lens(n: HTMLElement) { seen.add(n); draw(n); size.observe(n); return { destroy() { size.unobserve(n); seen.delete(n); drawn.get(n)?.remove(); drawn.delete(n); } }; }
export function setLens(on: boolean) {
  if (lensState.on === on) return; lensState.on = on;
  seen.forEach((n) => { if (on) draw(n); else { n.style.backdropFilter = ""; (n.style as any).webkitBackdropFilter = ""; delete n.dataset.lens; drawn.get(n)?.remove(); drawn.delete(n); } });
}
/** Counts slow frames while something moves. Three slow seconds switch the bending off, then the blur. */
export function watchFrames(auto: () => boolean, plain: () => void) {
  let last = 0, n = 0, slow = 0, bad = 0, from = 0;
  return (t: number) => {
    if (last && t - last < 500) { n++; if (t - last > 34) slow++; } last = t; if (!from) from = t;
    if (t - from > 1000 && n > 5) { const share = slow / n; if (share > 0.4) { bad++; if (bad >= 3 && auto()) { log("slow_frames", { share: Math.round(share * 100), frames: n, lens: lensState.on }, "warn"); if (lensState.on) setLens(false); else plain(); bad = 0; } } else bad = 0; n = slow = 0; from = t; }
  };
}
