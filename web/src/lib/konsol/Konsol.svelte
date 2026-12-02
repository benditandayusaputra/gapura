<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { getTokens, handleCallback, login } from '$lib/auth';
  import Glyph from '$lib/components/Glyph.svelte';
  import StatusBar from './StatusBar.svelte';
  import Rail from './Rail.svelte';
  import Peta from './Peta.svelte';
  import Juri from './Juri.svelte';
  import Keputusan from './Keputusan.svelte';
  import Insiden from './Insiden.svelte';
  import Kinerja from './Kinerja.svelte';
  import Ledger from './Ledger.svelte';
  import Sinyal from './Sinyal.svelte';
  import { api, start } from './store.svelte';

  let phase = $state<'loading' | 'login' | 'ready' | 'error'>('loading');
  let err = $state('');
  let wide = $state(true);

  onMount(() => {
    document.title = 'GAPURA Ruang Kendali';
    const check = () => (wide = window.innerWidth >= 1280);
    check();
    window.addEventListener('resize', check);
    (async () => {
      if (location.pathname === '/callback') {
        try {
          await goto(await handleCallback('konsol'), { replaceState: true });
        } catch (e: any) {
          err = e.message;
          phase = 'error';
          return;
        }
      }
      if (!getTokens('konsol')) {
        phase = 'login';
        return;
      }
      start();
      // Evidence automation calls the API with this page's own session (same token and DPoP key).
      (window as any).gapuraApi = (m: string, p: string, b?: unknown) => api(m, p, b).then((r) => r.data);
      phase = 'ready';
    })();
    return () => window.removeEventListener('resize', check);
  });

  const path = $derived(page.url.pathname);
</script>

<div class="theme-konsol root">
  {#if !wide}
    <p class="center">Ruang Kendali dirancang untuk layar lebar (minimal 1280 piksel). Perbesar jendela browser.</p>
  {:else if phase === 'login' || phase === 'error'}
    <main class="center">
      <section class="signin">
        <div class="brand"><Glyph size={28} /><h1>GAPURA Ruang Kendali</h1></div>
        <p>Konsol keamanan ini juga tunduk pada Zero Trust: hanya peran soc-analyst, token terikat DPoP, dan diperiksa gateway GAPURA.</p>
        {#if err}<p class="err">{err}</p>{/if}
        <button class="primary" onclick={() => login('konsol')}>Masuk dengan passkey</button>
      </section>
    </main>
  {:else if phase === 'ready'}
    <div class="shell">
      <StatusBar />
      <div class="body">
        <Rail {path} />
        <main class="screen">
          {#if path.startsWith('/juri')}<Juri />
          {:else if path.startsWith('/keputusan')}<Keputusan />
          {:else if path.startsWith('/insiden')}<Insiden />
          {:else if path.startsWith('/kinerja')}<Kinerja />
          {:else if path.startsWith('/ledger')}<Ledger />
          {:else if path.startsWith('/sinyal')}<Sinyal />
          {:else}<Peta />{/if}
        </main>
      </div>
    </div>
  {/if}
</div>

<style>
  .root { min-height: 100vh; }
  .shell { height: 100vh; display: grid; grid-template-rows: var(--statusbar-h) 1fr; }
  .body { display: grid; grid-template-columns: var(--rail-w) 1fr; min-height: 0; }
  .screen { min-height: 0; min-width: 0; overflow: auto; padding: var(--sp-4); }
  .center { min-height: 100vh; display: grid; place-items: center; color: var(--k-text-2); }
  .signin {
    width: 440px;
    background: var(--k-surface);
    border: var(--line) solid var(--k-line);
    border-radius: var(--radius-panel);
    padding: var(--sp-8);
    color: var(--k-text);
  }
  .brand { display: flex; align-items: center; gap: var(--sp-3); }
  h1 { font-size: var(--t-screen); line-height: var(--lh-screen); font-weight: var(--w-strong); margin: 0; }
  p { color: var(--k-text-2); }
  .err { color: var(--s-tolak); }
  .primary {
    background: var(--k-accent);
    color: var(--k-accent-ink);
    border: 0;
    border-radius: var(--radius-panel);
    padding: var(--sp-2) var(--sp-4);
    font-weight: var(--w-strong);
    cursor: pointer;
  }
</style>
