<script lang="ts">
  // S3: a look-alike page on another origin asks the browser for a passkey of the real RP ID
  // (default gapura.localhost; the harness passes ?rp= when the stack runs on another domain).
  // The browser binds passkeys to their RP ID, so it refuses: there is nothing for the attacker to relay.
  const rpId = new URLSearchParams(location.search).get('rp') ?? 'gapura.localhost';
  let result = $state<{ name: string; message: string; at: string } | null>(null);
  let attempted = $state(false);

  async function tryPasskey() {
    attempted = true;
    try {
      await navigator.credentials.get({
        publicKey: {
          challenge: crypto.getRandomValues(new Uint8Array(32)),
          rpId,
          userVerification: 'required',
          timeout: 20000
        }
      });
      result = { name: 'Berhasil', message: 'Browser memberikan asersi (seharusnya tidak terjadi).', at: new Date().toISOString() };
    } catch (e: any) {
      result = { name: e?.name ?? 'Error', message: e?.message ?? String(e), at: new Date().toISOString() };
    }
  }
</script>

<svelte:head><title>Nusa Niaga | Masuk</title></svelte:head>

<div class="theme-niaga root">
  <div class="ribbon">SIMULASI PHISHING . halaman tiruan di {location.origin}, bukan Nusa Niaga asli</div>
  <header class="top"><span class="word">Nusa Niaga</span></header>
  <main>
    <section class="card">
      <h1>Masuk</h1>
      <p>Gunakan sidik jari, wajah, atau PIN perangkat Anda.</p>
      <button class="primary" onclick={tryPasskey} data-testid="phish-login">Masuk dengan passkey</button>
    </section>
    <section class="card explain" aria-live="polite">
      <h2>Penjelasan simulasi</h2>
      <p>Halaman ini meminta passkey untuk <span class="mono">{rpId}</span> dari origin <span class="mono">{location.origin}</span> (pola Adversary-in-the-Middle).</p>
      {#if result}
        <p class="res" data-testid="phish-result">Jawaban browser: <strong class="mono">{result.name}</strong></p>
        <p class="mono small">{result.message}</p>
        <p>Passkey terikat ke alamat asli, jadi browser menolak memberikannya. Tidak ada kata sandi yang bisa dicuri dan tidak ada asersi yang sampai ke penyerang.</p>
      {:else if attempted}
        <p>Menunggu jawaban browser.</p>
      {:else}
        <p>Tekan tombol masuk untuk melihat jawaban browser.</p>
      {/if}
    </section>
  </main>
</div>

<style>
  .root { min-height: 100vh; }
  .ribbon { position: sticky; top: 0; z-index: 5; background: var(--n-text); color: var(--n-surface); border-bottom: 2px dashed var(--n-surface); text-align: center; font-weight: var(--w-strong); line-height: 36px; }
  .top { padding: var(--sp-4) var(--sp-8); background: var(--n-surface); border-bottom: var(--line) solid var(--n-line); }
  .word { font-family: var(--font-serif); font-weight: var(--w-strong); font-size: 22px; color: var(--n-brand); }
  main { max-width: 720px; margin: 0 auto; padding: var(--sp-8); display: grid; gap: var(--sp-4); }
  .card { background: var(--n-surface); border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: var(--sp-6); }
  h1 { font-size: 24px; margin: 0 0 var(--sp-3); }
  h2 { font-size: var(--t-panel); margin: 0 0 var(--sp-3); }
  .primary { background: var(--n-brand); color: var(--n-brand-ink); border: 0; border-radius: var(--radius-panel); padding: var(--sp-2) var(--sp-4); font-weight: var(--w-strong); cursor: pointer; }
  .explain { border-style: dashed; }
  .res strong { color: var(--s-tolak); }
  .small { font-size: var(--t-dense); color: var(--n-text-2); word-break: break-word; }
</style>
