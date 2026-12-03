<script lang="ts">
  import Glyph from '$lib/components/Glyph.svelte';
  import { clock, dateTime } from '$lib/format';
  import { DOMAIN, logout } from '$lib/auth';
  import { K } from './store.svelte';
  let now = $state(new Date());
  $effect(() => {
    const t = setInterval(() => (now = new Date()), 1000);
    return () => clearInterval(t);
  });
  const env = $derived(K.env);
  const role = $derived((env?.roles ?? []).find((r: string) => r === 'soc-analyst') ?? env?.roles?.[0] ?? '');
</script>

<header class="bar">
  <div class="brand">
    <Glyph size={20} />
    <span class="name">GAPURA</span>
    <span class="sub">Ruang Kendali</span>
  </div>
  <div class="env">
    <span class="caps">{DOMAIN.endsWith('.localhost') ? 'LOKAL' : 'DARING (VPS)'}</span>
    <span class="dot">.</span>
    {#if env}
      <span class:warn={env.containers.healthy < env.containers.total}>{env.containers.healthy}/{env.containers.total} container sehat</span>
      <span class="dot">.</span>
      <span>commit <span class="mono">{env.commit}</span></span>
    {:else}
      <span>memeriksa lingkungan</span>
    {/if}
  </div>
  {#if env?.mode === 'replay'}
    <div class="replay">REKAMAN, direkam {dateTime(env.replay.recorded_at)} WIB</div>
  {:else}
    <div class="live"><span class="caps">LANGSUNG</span>{#if !K.connected}<span class="warn"> (aliran terputus)</span>{/if}</div>
  {/if}
  <div class="clock mono">{clock(now)} WIB</div>
  <div class="user">
    {#if env?.user}<span>{env.user}</span> <span class="muted">({role})</span>{/if}
    <button class="out" onclick={() => logout('konsol')}>Keluar</button>
  </div>
</header>

<style>
  .bar {
    height: var(--statusbar-h);
    display: flex;
    align-items: center;
    gap: var(--sp-6);
    padding: 0 var(--sp-4);
    background: var(--k-surface);
    border-bottom: var(--line) solid var(--k-line-strong);
    font-size: var(--t-body);
    white-space: nowrap;
  }
  .brand { display: flex; align-items: center; gap: var(--sp-2); }
  .name { font-weight: var(--w-strong); letter-spacing: 0.02em; border-bottom: 2px solid var(--k-brand); }
  .sub { color: var(--k-text-2); }
  .env { display: flex; gap: var(--sp-2); color: var(--k-text-2); }
  .caps { color: var(--k-text); font-weight: var(--w-strong); }
  .dot { color: var(--k-text-3); }
  .warn { color: var(--s-baca); }
  .live { color: var(--k-text-2); }
  .replay {
    background: var(--k-accent);
    color: var(--k-accent-ink);
    font-weight: var(--w-strong);
    padding: 0 var(--sp-3);
    line-height: var(--statusbar-h);
  }
  .clock { margin-left: auto; color: var(--k-text); }
  .user { display: flex; gap: var(--sp-2); align-items: center; }
  .muted { color: var(--k-text-2); }
  .out {
    margin-left: var(--sp-2);
    background: none;
    border: var(--line) solid var(--k-line-strong);
    border-radius: var(--radius-panel);
    color: var(--k-text-2);
    padding: 0 var(--sp-2);
    cursor: pointer;
  }
</style>
