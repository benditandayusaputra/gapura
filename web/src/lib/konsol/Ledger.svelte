<script lang="ts">
  import { onMount } from 'svelte';
  import { dateTime, fmt2, fmtInt } from '$lib/format';
  import { api } from './store.svelte';

  let info = $state<any>(null);
  let blocks = $state<any[]>([]);
  let result = $state<any>(null);
  let sel = $state<number | null>(null);
  let busy = $state(false);

  async function load() {
    info = (await api('GET', '/api/ledger/info')).data;
    blocks = ((await api('GET', '/api/ledger/blocks?limit=48')).data.blocks ?? []).reverse();
  }
  async function verify() {
    busy = true;
    try {
      result = (await api('GET', '/api/ledger/verify')).data;
      await load();
      if (result.first_bad) sel = result.first_bad;
    } finally {
      busy = false;
    }
  }
  onMount(() => {
    load();
    const t = setInterval(load, 4000);
    return () => clearInterval(t);
  });

  const bad = $derived(result && !result.ok ? result.first_bad : null);
  const block = $derived(blocks.find((b) => b.seq === sel) ?? blocks[blocks.length - 1]);
  const blkState = (seq: number) => (bad === null ? (result?.ok ? 'ok' : '') : seq === bad ? 'bad' : seq > bad ? 'untrusted' : 'ok');
</script>

<div class="led">
  <section class="panel">
    <header class="ph">
      <h2>Audit ledger</h2>
      <span class="muted">{info ? `${fmtInt(info.blocks)} blok . ${info.alg} . kunci publik ${fmtInt(info.public_key_bytes)} byte` : ''}</span>
      <button class="primary" onclick={verify} disabled={busy}>Verifikasi ledger</button>
    </header>
    <div class="strip" role="list" aria-label="Blok terakhir">
      {#each blocks as b (b.seq)}
        <button role="listitem" class="blk {blkState(b.seq)}" class:sel={block?.seq === b.seq} onclick={() => (sel = b.seq)} title="blok #{b.seq}">
          {#if blkState(b.seq) === 'untrusted'}
            <svg class="hatchsvg" width="40" height="32" aria-hidden="true">
              {#each [-24, -16, -8, 0, 8, 16, 24, 32, 40] as o (o)}<line x1={o} y1="32" x2={o + 32} y2="0" />{/each}
            </svg>
          {/if}
          <span class="mono">{b.seq}</span>
        </button>
      {:else}
        <p class="muted">Ledger kosong. Blok dibuat dari keputusan non-izin, deteksi, dan respons.</p>
      {/each}
    </div>
    {#if result}
      <div class="res {result.ok ? 'ok' : 'bad'}">
        {#if result.ok}
          VALID: {fmtInt(result.blocks)} blok terverifikasi (rantai hash dan tanda tangan {result.alg}) dalam {fmt2(result.duration_ms)} ms, {dateTime(result.verified_at)} WIB.
        {:else}
          GAGAL di blok #{result.first_bad}: {result.reason}. Blok sesudahnya tidak dapat dipercaya.
        {/if}
      </div>
    {/if}
    {#if bad !== null}<p class="muted legend"><svg width="16" height="12" class="hatchkey" aria-hidden="true"><rect x="0.5" y="0.5" width="15" height="11" />{#each [-8, -2, 4, 10, 16] as o (o)}<line x1={o} y1="12" x2={o + 12} y2="0" />{/each}</svg> blok sesudah #{bad}: tidak dapat dipercaya</p>{/if}
  </section>

  <div class="two">
    <section class="panel">
      <h3>Detail blok {block ? `#${block.seq}` : ''}</h3>
      {#if block}
        <dl>
          <dt>Waktu</dt><dd class="mono">{dateTime(block.ts)} WIB</dd>
          <dt>Hash sebelumnya</dt><dd class="mono hash">{block.prev_hash}</dd>
          <dt>Hash isi</dt><dd class="mono hash">{block.payload_hash}</dd>
          <dt>Hash blok</dt><dd class="mono hash">{block.block_hash}</dd>
          <dt>Algoritma</dt><dd>ML-DSA-65 (FIPS 204), tanda tangan {fmtInt(block.signature_len)} byte</dd>
          <dt>Sidik jari kunci</dt><dd class="mono hash">sha256:{info?.fingerprint}</dd>
          <dt>Hasil verifikasi</dt><dd>{result ? (blkState(block.seq) === 'ok' ? 'valid' : blkState(block.seq) === 'bad' ? 'GAGAL: hash isi tidak cocok' : 'tidak dapat dipercaya (setelah blok rusak)') : 'belum diverifikasi'}</dd>
        </dl>
      {/if}
    </section>
    <section class="panel">
      <h3>Isi blok</h3>
      {#if block}<pre>{JSON.stringify(block.payload, null, 2)}</pre>{/if}
    </section>
  </div>
</div>

<style>
  .led { display: flex; flex-direction: column; gap: var(--sp-4); }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); padding: var(--sp-4); min-width: 0; }
  .ph { display: flex; align-items: center; gap: var(--sp-4); margin-bottom: var(--sp-4); }
  h2 { margin: 0; font-size: var(--t-screen); font-weight: var(--w-strong); }
  h3 { margin: 0 0 var(--sp-3); font-size: var(--t-panel); font-weight: var(--w-strong); }
  .muted { color: var(--k-text-2); font-size: var(--t-dense); }
  .primary { margin-left: auto; background: var(--k-accent); color: var(--k-accent-ink); border: 0; border-radius: var(--radius-panel); padding: var(--sp-2) var(--sp-4); font-weight: var(--w-strong); cursor: pointer; }
  .strip { display: flex; flex-wrap: wrap; gap: var(--sp-1); }
  .blk { width: 40px; height: 32px; border: var(--line) solid var(--k-line-strong); background: var(--k-surface-2); border-radius: var(--radius-badge); cursor: pointer; font-size: var(--t-meta); }
  .blk.sel { outline: var(--focus-ring) solid var(--k-accent); }
  .blk.bad { border: 2px solid var(--s-tolak); color: var(--s-tolak); font-weight: var(--w-strong); }
  .blk { position: relative; overflow: hidden; }
  .blk .mono { position: relative; }
  .hatchsvg { position: absolute; inset: 0; }
  .hatchsvg line, .hatchkey line { stroke: var(--k-line-strong); stroke-width: 1.5; }
  .hatchkey { vertical-align: middle; }
  .hatchkey rect { fill: none; stroke: var(--k-line-strong); }
  .res { margin-top: var(--sp-4); padding: var(--sp-3); border: var(--line) solid; border-radius: var(--radius-panel); font-weight: var(--w-strong); }
  .res.ok { border-color: var(--s-izin); color: var(--s-izin); }
  .res.bad { border-color: var(--s-tolak); color: var(--s-tolak); }
  .legend { margin-top: var(--sp-2); }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-4); }
  dl { display: grid; grid-template-columns: 160px 1fr; gap: var(--sp-2) var(--sp-3); margin: 0; font-size: var(--t-dense); }
  dt { color: var(--k-text-2); }
  dd { margin: 0; }
  .hash { word-break: break-all; }
  pre { margin: 0; max-height: 420px; overflow: auto; font-family: var(--font-mono); font-size: var(--t-meta); color: var(--k-text-2); background: var(--k-bg); padding: var(--sp-3); border: var(--line) solid var(--k-line); }
</style>
