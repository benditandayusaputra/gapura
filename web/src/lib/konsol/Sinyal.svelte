<script lang="ts">
  import { onMount } from 'svelte';
  import { fmtInt } from '$lib/format';
  import { api, clearLocal, K } from './store.svelte';
  import RiskBar from '$lib/components/RiskBar.svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import { asDecision } from '$lib/status';
  import { clockMs } from '$lib/format';
  import { who } from './describe';

  let st = $state<any>(null);
  let recs = $state<any>(null);
  let newIp = $state('');
  let rate = $state(5);
  let label = $state('demo');
  let msg = $state('');

  const EMPLOYEES = [
    { u: 'rina', role: 'cs-agent' }, { u: 'dimas', role: 'hr-staff' }, { u: 'tono', role: 'data-analyst' },
    { u: 'maya', role: 'approver' }, { u: 'anggit', role: 'soc-analyst' }
  ];
  const POSTURE: Record<string, string> = {
    managed_compliant: 'terkelola dan patuh (P = 0)',
    managed_noncompliant: 'terkelola, tidak patuh (P = 60)',
    unmanaged: 'tidak terkelola (P = 80)'
  };

  async function load() {
    st = (await api('GET', '/api/signals')).data;
    recs = (await api('GET', '/api/recordings')).data;
    if (st?.trafficgen?.rate) rate = st.trafficgen.rate;
  }
  onMount(() => {
    load();
    const t = setInterval(load, 3000);
    return () => clearInterval(t);
  });

  async function post(body: any, done: string) {
    msg = '';
    try {
      await api('POST', '/api/signals', body);
      msg = done;
      await load();
    } catch (e: any) {
      msg = e.message;
    }
  }
  const ioc = $derived<string[]>(st?.gateway?.ioc ?? []);
  const posture = (u: string) => st?.gateway?.posture?.[u] ?? 'managed_compliant';

  // Latest risk score per user, from the gateway's own decision events.
  const latest = $derived.by(() => {
    const m = new Map<string, any>();
    for (const e of K.events) {
      if (e.class === 'authorization' && e.source === 'gateway' && e.risk && e.resource?.type !== 'Console') m.set(who(e.actor?.principal), e);
    }
    return [...m.entries()].sort((a, b) => b[1].risk.r - a[1].risk.r);
  });

  async function rec(action: string) {
    await api('POST', '/api/recordings', action === 'start' ? { action, label } : { action });
    await load();
  }
  async function play(file: string) {
    clearLocal();
    await api('POST', '/api/replay', { file });
  }
  async function stopPlay() {
    await api('POST', '/api/replay', { action: 'stop' });
    clearLocal();
  }
</script>

<div class="sig">
  <header class="title">
    <h2>Sinyal <span class="simtag">SIMULASI</span></h2>
    <p class="muted">Postur perangkat menggantikan MDM, daftar IOC menggantikan umpan MISP. Perubahan di sini langsung dipakai mesin skor risiko gateway dan tercatat sebagai event berlabel simulasi.</p>
    {#if msg}<p class="msg">{msg}</p>{/if}
  </header>

  <div class="grid">
    <section class="panel">
      <h3>Postur perangkat per pengguna</h3>
      <table>
        <thead><tr><th>Pengguna</th><th>Peran</th><th>Postur</th></tr></thead>
        <tbody>
          {#each EMPLOYEES as e (e.u)}
            <tr>
              <td>{e.u}</td><td class="muted">{e.role}</td>
              <td>
                <select aria-label="Postur perangkat {e.u}" value={posture(e.u)} onchange={(ev) => post({ posture: { [e.u]: (ev.currentTarget as HTMLSelectElement).value } }, `Postur ${e.u} diperbarui.`)}>
                  {#each Object.entries(POSTURE) as [k, v] (k)}<option value={k}>{v}</option>{/each}
                </select>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="muted">Pelanggan (sari, budi) memakai nilai dasar P = 20 sesuai SPEC_TEKNIS bagian 7.</p>
    </section>

    <section class="panel">
      <h3>Daftar IOC lokal</h3>
      <ul class="ioc">
        {#each ioc as ip (ip)}
          <li><span class="mono">{ip}</span> <button class="link" onclick={() => post({ ioc: ioc.filter((x) => x !== ip) }, `${ip} dihapus dari IOC.`)}>hapus</button></li>
        {:else}<li class="muted">kosong</li>{/each}
      </ul>
      <form onsubmit={(e) => { e.preventDefault(); if (newIp) post({ ioc: [...ioc, newIp.trim()] }, `${newIp} ditambahkan ke IOC.`); newIp = ''; }}>
        <label>IP <input bind:value={newIp} placeholder="172.30.1.66" class="mono" /></label>
        <button class="secondary" type="submit">Tambah</button>
      </form>
      <p class="muted">IP di daftar IOC memberi S_ancaman = 90. Container penyerang memakai 172.30.1.66.</p>
    </section>

    <section class="panel wide">
      <h3>Skor risiko terakhir per pengguna</h3>
      {#if latest.length === 0}
        <p class="muted">Belum ada keputusan. Skor muncul setelah pengguna membuat permintaan.</p>
      {:else}
        <table>
          <thead><tr><th>Pengguna</th><th>Waktu</th><th>Aksi</th><th>Keputusan</th><th>R</th><th>Komponen (I, P, B, A)</th></tr></thead>
          <tbody>
            {#each latest as [u, e] (u)}
              <tr>
                <td>{u}</td><td class="mono">{clockMs(e.time)}</td><td class="mono">{e.action}</td>
                <td>{#if asDecision(e.decision)}<StatusBadge decision={asDecision(e.decision)!} compact />{/if}</td>
                <td class="mono">{e.risk.r}</td>
                <td class="riskcell"><RiskBar risk={e.risk} width={240} tall /><span class="mono muted">I {e.risk.identity} . P {e.risk.device} . B {e.risk.behavior} . A {e.risk.threat}</span></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="muted">Garis kuning, jingga, dan merah pada batang menandai ambang 40, 60, dan 80.</p>
      {/if}
    </section>

    <section class="panel">
      <h3>Generator trafik persona</h3>
      {#if st?.trafficgen?.error}
        <p class="muted">Generator trafik tidak terjangkau: {st.trafficgen.error}</p>
      {:else if st?.trafficgen}
        <p>Status: <strong>{st.trafficgen.paused ? 'dijeda' : 'berjalan'}</strong>, {fmtInt(st.trafficgen.sent)} permintaan terkirim.</p>
        <p class="muted mono">{Object.entries(st.trafficgen.by_status ?? {}).map(([k, v]) => `HTTP ${k}: ${v}`).join(' . ')}</p>
        <div class="row">
          <label>Laju <input type="number" min="0.2" max="50" step="0.5" bind:value={rate} class="mono num" /> per detik</label>
          <button class="secondary" onclick={() => post({ traffic: { rate } }, 'Laju diperbarui.')}>Terapkan</button>
          {#if st.trafficgen.paused}
            <button class="primary" onclick={() => post({ traffic: { paused: false } }, 'Generator berjalan.')}>Lanjut</button>
          {:else}
            <button class="secondary" onclick={() => post({ traffic: { paused: true } }, 'Generator dijeda.')}>Jeda</button>
          {/if}
        </div>
      {/if}
    </section>

    <section class="panel">
      <h3>Rekaman</h3>
      {#if recs?.recording}
        <p>Merekam ke <span class="mono">{recs.recording.file}</span>: {fmtInt(recs.recording.events)} event.</p>
        <button class="secondary" onclick={() => rec('stop')}>Hentikan rekaman</button>
      {:else}
        <div class="row">
          <label>Label <input bind:value={label} class="mono" /></label>
          <button class="secondary" onclick={() => rec('start')}>Mulai rekam</button>
        </div>
      {/if}
      <ul class="files">
        {#each recs?.files ?? [] as f (f.file)}
          <li><span class="mono">{f.file}</span> <span class="muted">{fmtInt(Math.round(f.bytes / 1024))} KB</span> <button class="link" onclick={() => play(f.file)}>putar</button></li>
        {/each}
      </ul>
      <button class="link" onclick={stopPlay}>Hentikan pemutaran dan kembali ke LANGSUNG</button>
    </section>
  </div>
</div>

<style>
  .sig { display: flex; flex-direction: column; gap: var(--sp-4); }
  .title h2 { margin: 0; font-size: var(--t-screen); font-weight: var(--w-strong); display: flex; gap: var(--sp-3); align-items: center; }
  .simtag { color: var(--k-text-2); border: var(--line) dashed var(--k-text-2); border-radius: var(--radius-badge); padding: 0 var(--sp-2); font-size: var(--t-dense); font-weight: var(--w-strong); }
  .muted { color: var(--k-text-2); font-size: var(--t-dense); }
  .msg { color: var(--k-accent); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-4); }
  .wide { grid-column: 1 / -1; }
  .riskcell { display: flex; align-items: center; gap: var(--sp-3); }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); padding: var(--sp-4); }
  h3 { margin: 0 0 var(--sp-3); font-size: var(--t-panel); font-weight: var(--w-strong); }
  table { width: 100%; border-collapse: collapse; font-size: var(--t-dense); }
  th { text-align: left; color: var(--k-text-2); font-weight: var(--w-regular); border-bottom: var(--line) solid var(--k-line-strong); padding: var(--sp-1) var(--sp-2); }
  td { padding: var(--sp-1) var(--sp-2); border-bottom: var(--line) solid var(--k-line); }
  select, input { background: var(--k-bg); border: var(--line) solid var(--k-line-strong); border-radius: var(--radius-panel); padding: 2px var(--sp-2); color: var(--k-text); }
  .num { width: 72px; }
  ul { list-style: none; padding: 0; margin: 0 0 var(--sp-3); }
  li { padding: 2px 0; }
  .row, form { display: flex; gap: var(--sp-3); align-items: center; flex-wrap: wrap; }
  label { display: flex; gap: var(--sp-2); align-items: center; color: var(--k-text-2); }
  .primary, .secondary { border-radius: var(--radius-panel); padding: var(--sp-1) var(--sp-3); cursor: pointer; font-weight: var(--w-strong); }
  .primary { background: var(--k-accent); color: var(--k-accent-ink); border: 0; }
  .secondary { background: none; color: var(--k-text); border: var(--line) solid var(--k-line-strong); }
  .link { background: none; border: 0; color: var(--k-accent); cursor: pointer; padding: 0; text-decoration: underline; }
</style>
