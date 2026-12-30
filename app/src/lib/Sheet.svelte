<script lang="ts">
  import { onMount, type Snippet } from "svelte"; import { layer } from "./ui.svelte"; import Ic from "./Ic.svelte";
  let { title, close, children, full = false }: { title: string; close: () => void; children: Snippet; full?: boolean } = $props();
  let shut = () => {}; onMount(() => { shut = layer(close); });
</script>
<div class="sheetbg" role="dialog" aria-modal="true" aria-label={title}>
  <button type="button" style="flex:1;min-height:36px" tabindex="-1" aria-hidden="true" onclick={() => shut()}></button>
  <div class="sheet glass" class:full><div class="line" style="padding:16px 12px 0 20px"><h1 class="h1 grow">{title}</h1><button type="button" class="icb" aria-label="Close" onclick={() => shut()}><Ic n="x" /></button></div><div class="body">{@render children()}</div></div>
</div>
