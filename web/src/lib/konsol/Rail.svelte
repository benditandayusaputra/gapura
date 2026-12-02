<script lang="ts">
  import { Map, Presentation, ListChecks, Siren, Gauge, Link2, SlidersHorizontal } from '@lucide/svelte';
  let { path }: { path: string } = $props();
  const items = [
    { href: '/', label: 'Peta', icon: Map },
    { href: '/juri', label: 'Mode Juri', icon: Presentation },
    { href: '/keputusan', label: 'Keputusan', icon: ListChecks },
    { href: '/insiden', label: 'Insiden', icon: Siren },
    { href: '/kinerja', label: 'Kinerja', icon: Gauge },
    { href: '/ledger', label: 'Ledger', icon: Link2 },
    { href: '/sinyal', label: 'Sinyal', icon: SlidersHorizontal }
  ];
  const active = (href: string) => (href === '/' ? path === '/' || path === '/peta' : path.startsWith(href));
</script>

<nav class="rail" aria-label="Layar Ruang Kendali">
  {#each items as it (it.href)}
    <a href={it.href} class:active={active(it.href)} aria-current={active(it.href) ? 'page' : undefined}>
      <it.icon size={20} strokeWidth={1.5} aria-hidden="true" />
      <span>{it.label}</span>
    </a>
  {/each}
</nav>

<style>
  .rail {
    width: var(--rail-w);
    background: var(--k-surface);
    border-right: var(--line) solid var(--k-line);
    padding: var(--sp-3) 0;
    display: flex;
    flex-direction: column;
  }
  a {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-2) var(--sp-4);
    color: var(--k-text-2);
    text-decoration: none;
    border-left: 2px solid transparent;
  }
  a:hover { color: var(--k-text); background: var(--k-surface-2); }
  a.active { color: var(--k-text); border-left-color: var(--k-accent); background: var(--k-surface-2); }
</style>
