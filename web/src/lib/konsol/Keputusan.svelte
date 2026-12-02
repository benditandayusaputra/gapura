<script lang="ts">
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import RiskBar from '$lib/components/RiskBar.svelte';
  import { asDecision, STATUS } from '$lib/status';
  import { clockMs, fmt2, fmtInt } from '$lib/format';
  import { K } from './store.svelte';
  import { who } from './describe';

  let fDecision = $state('');
  let fScenario = $state('');
  let fPrincipal = $state('');
  let hideConsole = $state(true);
  let open = $state<string | null>(null);
  let frozen = $state<any[] | null>(null);
  let scroller: HTMLElement;

  const all = $derived(K.events.filter((e) => e.class === 'authorization' && e.source === 'gateway' && asDecision(e.decision)));
  const filtered = $derived(
    all
      .filter((e) => (!hideConsole || e.resource?.type !== 'Console') && (!fDecision || e.decision === fDecision) && (!fScenario || e.scenario === fScenario))
      .filter((e) => !fPrincipal || String(e.actor?.principal ?? '').toLowerCase().includes(fPrincipal.toLowerCase()))
      .slice(-400)
      .reverse()
  );
  // While the user is reading lower rows, new rows do not push the table.
  const rows = $derived(frozen ?? filtered);
  const fresh = $derived(frozen ? filtered.length - frozen.length : 0);
  function onScroll() {
    if (scroller.scrollTop > 8 && !frozen) frozen = filtered;
    if (scroller.scrollTop <= 8 && frozen) frozen = null;
  }
  const scenarios = $derived([...new Set(all.map((e) => e.scenario).filter(Boolean))].sort());
  const STAGES = ['tls', 'jwt', 'dpop', 'pip', 'risk', 'cedar', 'upstream'];
  const STAGE_LABEL: Record<string, string> = { tls: 'TLS', jwt: 'JWT', dpop: 'DPoP', pip: 'atribut (PIP)', risk: 'risiko', cedar: 'Cedar', upstream: 'upstream' };
  const key = (e: any) => `${e.trace_id}`;
</script>

<section class="panel">
  <header class="ph">
    <h2>Keputusan Akses</h2>
    <span class="count">{fmtInt(filtered.length)} keputusan ditampilkan dari {fmtInt(all.length)} di memori</span>
    <div class="filters">
      <label>Keputusan
        <select bind:value={fDecision}>
          <option value="">semua</option>
          {#each Object.entries(STATUS) as [k, v] (k)}<option value={k}>{v.label}</option>{/each}
        </select>
      </label>
      <label>Skenario
        <select bind:value={fScenario}>
          <option value="">semua</option>
          {#each scenarios as s (s)}<option value={s}>{s}</option>{/each}
        </select>
      </label>
      <label>Principal <input bind:value={fPrincipal} placeholder="mis. sari" /></label>
      <label><input type="checkbox" bind:checked={hideConsole} /> sembunyikan trafik Ruang Kendali</label>
    </div>
  </header>
  {#if fresh > 0}
    <button class="fresh" onclick={() => { scroller.scrollTop = 0; frozen = null; }}>{fresh} keputusan baru di atas</button>
  {/if}
  <div class="scroll" bind:this={scroller} onscroll={onScroll} tabindex="0" role="region" aria-label="Tabel keputusan">
    {#if rows.length === 0}
      <p class="empty">Belum ada event. Jalankan skenario dari Mode Juri atau nyalakan generator trafik di Sinyal.</p>
    {:else}
      <table>
        <thead>
          <tr>
            <th>Waktu</th><th>Principal</th><th>Aksi</th><th>Sumber daya</th><th>Keputusan</th>
            <th>R</th><th>Kebijakan</th><th>Grup TLS</th><th class="num">Latensi</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as e (key(e))}
            <tr class="row" class:open={open === key(e)} tabindex="0"
              onclick={() => (open = open === key(e) ? null : key(e))}
              onkeydown={(ev) => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); open = open === key(e) ? null : key(e); } }}>
              <td class="mono">{clockMs(e.time)}</td>
              <td>{who(e.actor?.principal)}{#if e.scenario}<span class="sc mono"> {e.scenario}</span>{/if}</td>
              <td class="mono">{e.action ?? '-'}</td>
              <td class="mono ell">{e.resource?.id ?? e.reason ?? '-'}</td>
              <td><StatusBadge decision={asDecision(e.decision)!} compact /></td>
              <td class="risk">{#if e.risk}<span class="mono r">{e.risk.r}</span><RiskBar risk={e.risk} width={96} />{:else}<span class="mono">-</span>{/if}</td>
              <td class="mono ell">{(e.policy ?? []).join(', ') || e.reason || '-'}</td>
              <td class="mono">{e.tls?.group ?? '-'}</td>
              <td class="mono num">{e.latency_us?.total ? `${fmt2(e.latency_us.total / 1000)} ms` : '-'}</td>
            </tr>
            {#if open === key(e)}
              {@const total = e.latency_us?.total ?? 0}
              <tr class="detail">
                <td colspan="9">
                  <div class="det">
                    <div>
                      <h3>Latensi per tahap</h3>
                      {#if total}
                        <svg width="520" height={STAGES.length * 24 + 26} role="img" aria-label="Air terjun latensi">
                          {#each STAGES as s, i (s)}
                            {@const before = STAGES.slice(0, i).reduce((a, k) => a + (e.latency_us[k] ?? 0), 0)}
                            {@const v = e.latency_us[s] ?? 0}
                            <text x="0" y={i * 24 + 16} class="wl">{STAGE_LABEL[s]}</text>
                            <rect x={110 + (before / total) * 300} y={i * 24 + 5} width={Math.max((v / total) * 300, 1)} height="14" class="wb" class:up={s === 'upstream'} />
                            <text x={420} y={i * 24 + 16} class="wv">{fmt2(v / 1000)} ms</text>
                          {/each}
                          <text x="0" y={STAGES.length * 24 + 18} class="wl strong">total</text>
                          <text x={420} y={STAGES.length * 24 + 18} class="wv strong">{fmt2(total / 1000)} ms</text>
                        </svg>
                        <p class="note">Gateway (tanpa upstream): {fmt2((total - (e.latency_us.upstream ?? 0)) / 1000)} ms</p>
                      {:else}<p class="note">Tidak ada rincian latensi.</p>{/if}
                      {#if e.risk}
                        <h3>Skor risiko R = {e.risk.r}</h3>
                        <RiskBar risk={e.risk} width={320} tall />
                        <p class="note mono">I {e.risk.identity} . P {e.risk.device} . B {e.risk.behavior} . A {e.risk.threat} (bobot 0,30 / 0,25 / 0,25 / 0,20)</p>
                      {/if}
                    </div>
                    <pre tabindex="0">{JSON.stringify(e, null, 2)}</pre>
                  </div>
                </td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</section>

<style>
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); height: 100%; display: flex; flex-direction: column; min-height: 0; position: relative; }
  .ph { display: flex; align-items: center; gap: var(--sp-4); padding: var(--sp-3) var(--sp-4); border-bottom: var(--line) solid var(--k-line); flex-wrap: wrap; }
  h2 { margin: 0; font-size: var(--t-panel); font-weight: var(--w-strong); }
  h3 { margin: var(--sp-2) 0; font-size: var(--t-body); font-weight: var(--w-strong); }
  .count { color: var(--k-text-2); font-size: var(--t-dense); }
  .filters { margin-left: auto; display: flex; gap: var(--sp-4); }
  label { display: flex; gap: var(--sp-2); align-items: center; color: var(--k-text-2); font-size: var(--t-dense); }
  select, input { background: var(--k-bg); border: var(--line) solid var(--k-line-strong); border-radius: var(--radius-panel); padding: 2px var(--sp-2); color: var(--k-text); }
  .scroll { overflow: auto; min-height: 0; }
  table { width: 100%; border-collapse: collapse; font-size: var(--t-dense); line-height: var(--lh-dense); }
  th { position: sticky; top: 0; background: var(--k-surface); text-align: left; color: var(--k-text-2); font-weight: var(--w-regular); padding: var(--sp-2); border-bottom: var(--line) solid var(--k-line-strong); }
  td { padding: 3px var(--sp-2); border-bottom: var(--line) solid var(--k-line); white-space: nowrap; }
  .row { cursor: pointer; animation: in var(--dur-row) var(--ease-out); }
  .row:hover, .row.open { background: var(--k-surface-2); }
  .num { text-align: right; }
  .ell { max-width: 260px; overflow: hidden; text-overflow: ellipsis; }
  .sc { color: var(--k-text-3); margin-left: var(--sp-2); }
  .risk { display: flex; align-items: center; gap: var(--sp-2); }
  .r { width: 22px; text-align: right; }
  .detail td { background: var(--k-surface-2); white-space: normal; }
  .det { display: grid; grid-template-columns: 560px 1fr; gap: var(--sp-6); padding: var(--sp-2); }
  pre { margin: 0; max-height: 360px; overflow: auto; font-family: var(--font-mono); font-size: var(--t-meta); line-height: var(--lh-meta); color: var(--k-text-2); background: var(--k-bg); padding: var(--sp-3); border: var(--line) solid var(--k-line); }
  .wl { fill: var(--k-text-2); font-size: 13px; }
  .wv { fill: var(--k-text); font-size: 13px; font-family: var(--font-mono); }
  .strong { font-weight: 600; fill: var(--k-text); }
  .wb { fill: var(--k-text-2); }
  .wb.up { fill: var(--k-line-strong); }
  .note { color: var(--k-text-2); font-size: var(--t-dense); margin: var(--sp-1) 0; }
  .empty { color: var(--k-text-2); padding: var(--sp-4); }
  .fresh { position: absolute; top: 56px; left: 50%; transform: translateX(-50%); z-index: 2; background: var(--k-accent); color: var(--k-accent-ink); border: 0; border-radius: var(--radius-panel); padding: var(--sp-1) var(--sp-3); cursor: pointer; font-weight: var(--w-strong); }
  @keyframes in { from { transform: translateY(-4px); opacity: 0; } to { transform: none; opacity: 1; } }
</style>
