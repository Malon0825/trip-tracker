<script lang="ts">
  import { phone, why, isApp, type Phone } from "./bridge"; import { say } from "./ui.svelte"; import Ic from "./Ic.svelte";
  let { ph, setPhone, glass = false }: { ph: Phone; setPhone: (p: Phone) => void; glass?: boolean } = $props();
  const L: [keyof Phone, string, string, string][] = [["location", "pin", "Location", "To draw where you went"], ["always", "day", "All the time", "So it works while the app is closed"], ["activity", "walk", "Activity", "Tells driving from walking, saves battery"], ["photos", "memories", "Photos", "From your normal camera app"], ["notifications", "bell", "Notifications", "Shows when recording, with Pause"], ["battery", "battery", "Battery", "Lets it wake for each trip"], ["updates", "check", "Updates", "Lets new versions install by themselves"]];
  async function tap(k: string) {
    if (ph[k as keyof Phone]) return say("Already on.");
    if (k === "always" && !ph.location) return say("Turn on Location first.");
    try { await phone("ask", { kind: k }); if (!isApp) setPhone(await phone("status")); } catch (e) { say(why(e)); }
  }
</script>
{#if isApp && !ph.location_on}<button type="button" class="opt {glass ? 'glass' : 'card'}" onclick={() => tap("location_on")}><span style="color:#b4531a"><Ic n="pin" s={24} /></span><span class="grow"><strong style="display:block">Location is off</strong><span class="mut">Turn it on in your phone’s settings</span></span></button>{/if}
{#each L as [k, i, t, d]}<button type="button" class="opt {glass ? 'glass' : 'card'}" aria-pressed={!!ph[k]} onclick={() => tap(k)}><span style="color:var(--act)"><Ic n={i} s={24} /></span><span class="grow"><strong style="display:block;font-size:16px">{t}</strong><span class="mut">{d}</span></span><span class="tick"><Ic n="check" s={18} w={3} /></span></button>{/each}
