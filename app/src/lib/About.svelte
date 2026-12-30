<script lang="ts">
  import { onMount } from "svelte"; import { phone, why, isApp, type Up } from "./bridge"; import { say } from "./ui.svelte";
  let { version }: { version: string } = $props(); let u = $state<Up>(), busy = $state("");
  const run = async (kind: string, on = false) => { if (busy) return; busy = kind || "x"; try { u = await phone<Up>("update", { kind, on }); } catch (e) { say(why(e)); } busy = ""; };
  onMount(() => {
    if (!isApp) return; run("look");
    // follows a download, and notices when updates were just allowed in the phone's settings
    let n = 0; const t = setInterval(async () => { if (document.visibilityState === "visible" && (u?.busy || busy || ++n % 5 === 0)) try { u = await phone<Up>("update", {}); } catch {} }, 1000); return () => clearInterval(t);
  });
  async function get() { const first = !u?.allowed; await run("get"); if (first) say("Allow updates from Our Days, then come back and tap Update."); }
</script>
<p>Our Days {version}</p>
{#if u}
  {#if u.latest}<div class="card col"><strong>Version {u.latest} is ready</strong><p class="mut">{u.silent ? "It installs by itself while you’re not using the phone or on a trip. You can also do it now. If Google asks to scan it, that’s normal." : "Your days stay where they are."} The app closes while it updates. Open it again after a moment.</p>
    <button class="btn pri" disabled={!!busy || u.busy} onclick={get}>{u.busy ? `Downloading… ${Math.max(0, u.percent)}%` : busy === "get" ? "Updating…" : u.ready || !u.mb ? "Update" : `Update (${u.mb} MB)`}</button></div>
  {:else}<button class="btn" disabled={!!busy} onclick={async () => { await run("look", true); if (u && !u.latest) say("You have the newest version."); }}>{busy === "look" ? "Looking…" : "Look for a new version"}</button>{/if}
  <div class="line set"><span class="grow"><strong>Update by itself</strong><span class="mut">Gets new versions on Wi-Fi</span></span><button type="button" class="sws" role="switch" aria-checked={u.auto} aria-label="Update by itself" onclick={() => run("auto", !u!.auto)}><i></i></button></div>
  {#if !u.allowed}<button class="btn" onclick={() => phone("ask", { kind: "updates" }).catch((e) => say(why(e)))}>Allow updates from Our Days</button><p class="mut">Android asks for this once.</p>{/if}
{/if}
