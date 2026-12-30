<script lang="ts">
  import qrcode from "qrcode-generator"; import { api, phone, why, isApp, type State } from "./bridge"; import { say } from "./ui.svelte"; import Ic from "./Ic.svelte";
  let { s, take, them, joined = () => {} }: { s: State; take: (s: State) => void; them: string; joined?: () => void } = $props();
  let mode = $state<"" | "join">(""), url = $state(s.relay), own = $state(!!s.relay), code = $state(""), qr = $state(""), text = $state(""), recovery = $state(""), busy = $state(false), sure = $state(false);
  const draw = (c: string) => { const q = qrcode(0, "M"); q.addData(c); q.make(); qr = q.createSvgTag({ cellSize: 4, margin: 0, scalable: true }); text = c; };
  const run = async (f: () => Promise<void>) => { if (busy) return; busy = true; try { await f(); } catch (e) { say(why(e)); } busy = false; };
  const boot = async () => take(await api<State>("state").catch(() => api<State>("boot")));
  const create = () => run(async () => { const r = await api("pair_create", { relay: own ? url.trim() : "" }); await boot(); draw(r.code); });
  const show = () => run(async () => { const r = await api("pair_code"); draw(r.code); });
  const join = () => run(async () => { await api("pair_join", { code: code.trim() }); await boot(); code = ""; say("Paired. Days you both record from today are shared."); joined(); });
  const scan = () => run(async () => { const r = await phone("scan"); if (r.code) { code = r.code; busy = false; await join(); } });
  const recover = () => run(async () => { recovery = (await api("pair_code")).recovery; });
  const send = (t: string) => (isApp ? phone("share", { name: t }).catch((e) => say(why(e))) : navigator.clipboard?.writeText(t).then(() => say("Copied")));
  const stop = () => run(async () => { await api("unpair"); await boot(); sure = false; qr = recovery = ""; say("Unpaired. Your own days stay on this phone."); });
</script>
<div class="col">
  {#if s.paired}
    <p>{s.partner ? `Paired with ${s.partner}.` : "Waiting for the other phone. Scan this code with it."} Only you two can read what is shared.</p>
    {#if s.sync_error}<p style="color:#9c1326;font-weight:650">Last sync failed: {s.sync_error}</p>{:else if s.synced}<p class="mut">Last synced {new Date(s.synced * 1000).toLocaleString("en-GB", { day: "numeric", month: "short", hour: "numeric", minute: "2-digit" })}</p>{/if}
    {#if qr}<div class="qr" role="img" aria-label="Pairing code">{@html qr}</div><p class="mut" style="text-align:center">Show this only to your partner.</p><button class="btn" onclick={() => send(text)}>Send as text</button>{:else}<button class="btn" onclick={show}>Show pairing code</button>{/if}
    {#if recovery}<div class="card"><strong>Recovery code</strong><p class="mut">Use it on a new phone if you lose this one. Keep it somewhere safe.</p><p style="overflow-wrap:anywhere;-webkit-user-select:text;user-select:text;margin-top:6px">{recovery}</p><button class="mini" style="padding:0" onclick={() => send(recovery)}>Send or save it</button></div>{:else}<button class="btn" onclick={recover}>Show recovery code</button>{/if}
    {#if sure}<div class="card col"><p>Sharing stops on both phones and the copy on the relay is erased.</p><div class="wrap"><button class="btn bad" disabled={busy} onclick={stop}>Unpair</button><button class="btn" onclick={() => (sure = false)}>Keep pairing</button></div></div>{:else}<button class="btn bad" onclick={() => (sure = true)}>Unpair</button>{/if}
  {:else}
    {#if s.unpaired_by === "other"}<p>The pairing ended. Your own days are still on this phone.</p>{/if}
    {#if mode === ""}<p>On one phone, make a code. On the other, scan it. That’s all.</p>
      <button class="btn pri" disabled={busy || (own && !url.trim())} onclick={create}>{busy ? "Making the code…" : "Make a code"}</button><button class="btn" disabled={busy} onclick={() => (mode = "join")}>I have a code</button>
      <p class="mut">What you share is locked on your phones. It passes through a relay that can’t read it. When you pair, today is shared too, from 4 in the morning.</p>
      {#if own}<label class="lab">Your relay’s address<input class="inp" inputmode="url" autocapitalize="off" autocomplete="off" placeholder="https://…" bind:value={url} /></label><button class="mini" style="padding:0" onclick={() => (own = false)}>Use the normal relay</button>{:else}<button class="mini" style="padding:0" onclick={() => (own = true)}>Use my own relay</button>{/if}
    {:else}{#if isApp}<button class="btn pri" disabled={busy} onclick={scan}>Scan the code</button>{/if}<label class="lab">Or paste it<input class="inp" autocapitalize="off" autocomplete="off" placeholder="ourdays:…" bind:value={code} /></label><button class="btn" disabled={busy || !code.trim()} onclick={join}>{busy ? "Pairing…" : "Pair"}</button><button class="mini" style="padding:0" onclick={() => (mode = "")}>Back</button>{/if}
  {/if}
</div>
