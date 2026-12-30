/** Drag or tap the grip to open and close the panel. */
export function drag(n: HTMLElement, o: { get: () => boolean; set: (v: boolean) => void }) {
  let y: number | null = null, moved = false; const box = n.parentElement!;
  const down = (e: PointerEvent) => { y = e.clientY; moved = false; n.setPointerCapture(e.pointerId); };
  const move = (e: PointerEvent) => { if (y == null) return; const d = e.clientY - y; if (Math.abs(d) > 5) moved = true; if (moved) { box.style.transition = "none"; const base = o.get() ? 0 : parseFloat(getComputedStyle(box).getPropertyValue("--drop")) || 276; box.style.transform = `translateY(${Math.max(0, Math.min(base + (o.get() ? 400 : 40), base + d))}px)`; } };
  const up = (e: PointerEvent) => { if (y == null) return; const d = e.clientY - y; y = null; box.style.transition = ""; box.style.transform = ""; if (moved && d < -40) o.set(true); if (moved && d > 40) o.set(false); };
  const click = () => { if (!moved) o.set(!o.get()); moved = false; };
  n.addEventListener("pointerdown", down); n.addEventListener("pointermove", move); n.addEventListener("pointerup", up); n.addEventListener("pointercancel", up); n.addEventListener("click", click);
}
