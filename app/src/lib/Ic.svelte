<script lang="ts">
  let { n, s = 22, w = 2 }: { n: string; s?: number; w?: number } = $props();
  const I: Record<string, string> = {
    day: '<circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="6" r="2.5"/><path d="M8.5 18H15a3.5 3.5 0 0 0 0-7H9a3.5 3.5 0 0 1 0-7h6"/>', habits: '<path d="M4 19V11M10 19V5M16 19v-6M21 19H3"/>',
    memories: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 16l5-5 5 5 3-3 5 5"/><circle cx="15.5" cy="9" r="1.2"/>', pause: '<path d="M9 6v12M15 6v12"/>', check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    pin: '<path d="M12 21s7-6.2 7-11.5A7 7 0 0 0 5 9.5C5 14.8 12 21 12 21z"/><circle cx="12" cy="9.5" r="2.3"/>', link: '<path d="M9 15l6-6M10 7l2-2a4 4 0 0 1 6 6l-2 2M14 17l-2 2a4 4 0 0 1-6-6l2-2"/>', search: '<circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/>',
    left: '<path d="M14.5 6l-6 6 6 6"/>', right: '<path d="M9.500 6l6 6-6 6"/>', play: '<path d="M8 5.5v13l10.5-6.5z" fill="currentColor"/>', x: '<path d="M6 6l12 12M18 6L6 18"/>', next: '<path d="M5 12h13M12.5 6l6 6-6 6"/>', edit: '<path d="M4 20l1-4L16 5l3 3L8 19z"/>',
    gear: '<circle cx="12" cy="12" r="3.2"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.600 5.600l2.100 2.100M16.300 16.300l2.100 2.100M5.600 18.400l2.100-2.100M16.300 7.700l2.100-2.100"/>', bell: '<path d="M6 17V11a6 6 0 0 1 12 0v6l1.500 2h-15zM10 21h4"/>', walk: '<path d="M4 17h2a3 3 0 0 0 6 0h2M4 17V9l3-4h8l5 6v6h-2"/><circle cx="16" cy="17" r="2"/>', battery: '<rect x="3" y="8" width="16" height="9" rx="2"/><path d="M22 11v3M7 11v3M11 11v3"/>', moon: '<path d="M20 14A8 8 0 1 1 10 4a7 7 0 0 0 10 10z"/>', trash: '<path d="M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13"/>', lock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>', share: '<path d="M12 15V4M8 8l4-4 4 4M5 13v6h14v-6"/>', plus: '<path d="M12 5v14M5 12h14"/>',
  };
</script>
<svg width={s} height={s} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={w} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{@html I[n]}</svg>
