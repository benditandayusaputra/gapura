<script lang="ts">
  import '../../../design/tokens.css';
  import '../app.css';
  import Konsol from '$lib/konsol/Konsol.svelte';
  import Niaga from '$lib/niaga/Niaga.svelte';
  import Phish from '$lib/niaga/Phish.svelte';
  let { children } = $props();
  const host = location.hostname;
</script>

{#if host.startsWith('konsol.')}
  <Konsol />
{:else if host.startsWith('phish.')}
  <Phish />
{:else}
  <Niaga />
{/if}
{@render children?.()}
