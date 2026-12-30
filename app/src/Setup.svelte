<script lang="ts">
  import { api, phone, why, type State, type Phone } from "./lib/bridge"; import { HEART, RED, PINK } from "./lib/map"; import { say } from "./lib/ui.svelte"; import Ic from "./lib/Ic.svelte"; import Perms from "./lib/Perms.svelte"; import Pair from "./lib/Pair.svelte"; import Sheet from "./lib/Sheet.svelte";
  let { s, ph, take, setPhone, done }: { s: State; ph: Phone; take: (s: State) => void; setPhone: (p: Phone) => void; done: () => Promise<void> } = $props();
  let nick = $state(s.nick), pair = $state(false), busy = $state(false);
  const n = $derived([s.themed, s.nick || nick.trim(), ph.location && ph.always, ph.photos].filter(Boolean).length);
  async function colour(theme: string) { try { take(await api("theme", { theme })); await phone("theme", { kind: theme }); } catch (e) { say(why(e)); } }
  const name = async () => { if (nick.trim() !== s.nick) take(await api("set", { k: "nick", v: nick.trim() })); };
  async function begin() { if (busy) return; busy = true; try { await name(); if (!s.themed) await colour(s.theme); await phone("recorder", { on: true, kind: s.mode }); take(await api("set", { k: "setup", v: 1 })); await done(); } catch (e) { say(why(e)); } busy = false; }
  $effect(() => { const back = async () => { if (document.visibilityState === "visible") setPhone(await phone("status")); }; document.addEventListener("visibilitychange", back); addEventListener("focus", back); return () => { document.removeEventListener("visibilitychange", back); removeEventListener("focus", back); }; });
</script>
<div class="setup" style="background:var(--veil);backdrop-filter:blur(14px) saturate(1.5)">
  <svg viewBox="0 0 24 24" role="img" aria-label="A heart that completes as you set up" style="width:104px;height:104px;align-self:center;overflow:visible"><path d={HEART} fill="none" stroke="#fff" stroke-width="2.3" opacity=".8" />{#each [[RED, "M12 21C5 15.5 2 12 2 8.2 2 5.2 4.3 3 7.2 3 9.2 3 11 4 12 5.7"], [PINK, "M12 21C19 15.5 22 12 22 8.2 22 5.2 19.7 3 16.8 3 14.8 3 13 4 12 5.7"]] as [c, p]}<path pathLength="1" stroke={c} d={p} fill="none" stroke-width="2.6" stroke-linecap="round" stroke-dasharray="1" style="stroke-dashoffset:{1 - n / 4};transition:stroke-dashoffset .9s var(--e);opacity:{n ? 1 : 0}" />{/each}</svg>
  <div style="text-align:center"><h1 class="h1" style="font-size:32px">Our Days</h1><p style="margin-top:6px;font-size:16px">Your days together, saved by themselves.</p></div>
  <div style="display:flex;gap:10px"><button type="button" class="sw glass" aria-pressed={s.themed && s.theme === "red"} onclick={() => colour("red")}><i style="background:{RED}"></i>I’m red</button><button type="button" class="sw glass" aria-pressed={s.themed && s.theme === "pink"} onclick={() => colour("pink")}><i style="background:{PINK}"></i>I’m pink</button></div>
  <label class="lab">Your nickname<input class="inp" maxlength="30" autocomplete="off" placeholder="What your partner calls you" bind:value={nick} onblur={() => name().catch((e) => say(why(e)))} /></label>
  <div class="col"><Perms {ph} {setPhone} glass />
    <button type="button" class="opt glass" aria-pressed={s.paired} onclick={() => (pair = true)}><span style="color:var(--act)"><Ic n="link" s={24} /></span><span class="grow"><strong style="display:block;font-size:16px">Pair your phones</strong><span class="mut">Only you two can see this</span></span><span class="tick"><Ic n="check" s={18} w={3} /></span></button></div>
  <button type="button" class="btn pri" style="min-height:56px;font-size:17px" disabled={busy || !s.themed} onclick={begin}>{s.themed ? "Start our diary" : "Pick your colour first"}</button>
  <p class="mut" style="text-align:center">You can skip anything here and turn it on later in Settings.</p>
</div>
{#if pair}<Sheet title="Pair your phones" close={() => (pair = false)}><Pair {s} {take} them="Your love" /></Sheet>{/if}
