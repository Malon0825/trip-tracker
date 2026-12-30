// Small shared pieces: layers that Android's Back button closes, and the message at the bottom.
export const calm = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
const stack: (() => void)[] = [];
let skip = 0;
/** Call when something opens. Back closes the top one. Returns the way to close it from a button. */
export function layer(close: () => void) {
  stack.push(close); history.pushState({ n: stack.length }, "");
  return () => { const i = stack.indexOf(close); if (i < 0) return; stack.splice(i, 1); skip++; history.back(); close(); };
}
addEventListener("popstate", () => { if (skip) { skip--; return; } stack.pop()?.(); });
export const toast = $state<{ text: string; undo: null | (() => void); label: string; on: boolean }>({ text: "", undo: null, label: "Undo", on: false });
let timer = 0;
export function say(text: string, undo: null | (() => void) = null, label = "Undo") { toast.text = text; toast.label = label; toast.undo = undo; toast.on = true; clearTimeout(timer); timer = window.setTimeout(() => (toast.on = false), undo ? (label === "Undo" ? 7000 : 15000) : 4500); }
