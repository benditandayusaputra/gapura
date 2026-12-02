<script lang="ts">
  import { onMount } from 'svelte';
  import { scaleBand, scaleLinear, scaleLog } from 'd3-scale';
  import { line } from 'd3-shape';
  import { dateTime, fmt1, fmt2, fmtInt } from '$lib/format';
  import { api } from './store.svelte';

  let s = $state<any>(null);
  let err = $state('');
  onMount(async () => {
    try {
      s = (await api('GET', '/api/bench')).data;
    } catch (e: any) {
      err = e.message;
    }
  });

  const PROFILES = ['baseline', 'gapura'];
  const PNAME: Record<string, string> = { baseline: 'baseline (X25519, tanpa kontrol)', gapura: 'GAPURA penuh (X25519MLKEM768)' };
  const CONN: Record<string, string> = { reuse: 'koneksi dipakai ulang', new: 'koneksi baru per permintaan' };
  const W = 640, H = 250, M = { t: 24, r: 16, b: 40, l: 56 };
  const LW = 1200, LH = 190, LM = 72;

  function chart(conn: string) {
    const rows = (s?.agg ?? []).filter((a: any) => a.conn === conn);
    const max = Math.max(1, ...rows.flatMap((r: any) => [r.p50_ms, r.p95_ms, r.p99_ms]));
    const x0 = scaleBand<string>().domain(['p50', 'p95', 'p99']).range([M.l, W - M.r]).padding(0.25);
    const x1 = scaleBand<string>().domain(PROFILES).range([0, x0.bandwidth()]).padding(0.12);
    const y = scaleLinear().domain([0, max * 1.15]).nice().range([H - M.b, M.t]);
    return { rows, x0, x1, y };
  }

  const series = $derived.by(() => {
    const out: { profile: string; conn: string; pts: [number, number][] }[] = [];
    for (const r of s?.series ?? []) out.push({ profile: r.profile, conn: r.conn, pts: r.points.map((p: any) => [p.t, p.p95_ms]) });
    return out;
  });
  const lx = $derived(scaleLinear().domain([0, Math.max(1, ...series.flatMap((x) => x.pts.map((p) => p[0])))]).range([LM, LW - 220]));
  // log scale: normal seconds (a few ms) and stalls (up to ~1 s) stay readable together
  const ly = $derived(scaleLog().domain([1, Math.max(10, ...series.flatMap((x) => x.pts.map((p) => p[1]))) * 1.2]).range([LH - 24, 10]).clamp(true));
  const LTICKS = [1, 10, 100, 1000];
  const LSTYLE: Record<string, string> = { 'baseline-reuse': 'baseline, dipakai ulang', 'gapura-reuse': 'GAPURA, dipakai ulang', 'baseline-new': 'baseline, koneksi baru', 'gapura-new': 'GAPURA, koneksi baru' };
  const mkLine = $derived(line<[number, number]>().x((p) => lx(p[0])).y((p) => ly(Math.max(1, p[1]))));
</script>

<div class="kin">
  {#if err}
    <p class="empty">{err}</p>
  {:else if !s}
    <p class="empty">Memuat hasil benchmark.</p>
  {:else if s.available === false}
    <section class="panel"><p class="empty">{s.message}</p></section>
  {:else}
    <section class="panel head">
      <h2>Kinerja: baseline dibanding GAPURA penuh</h2>
      <div class="delta top">
        {#each s.delta as d (d.conn)}
          <div>
            <div class="muted">Tambahan p95 akibat kontrol GAPURA, {CONN[d.conn]}</div>
            <div class="fig mono">{fmt2(d.p95_delta_ms)} ms</div>
            <div class="muted">target proposal &lt;= {d.target_ms} ms: {d.met ? 'tercapai' : 'tidak tercapai'}</div>
          </div>
        {/each}
        {#if s.gateway_stages_ms}
          <div>
            <div class="muted">Biaya kontrol di dalam gateway (rata-rata, {fmtInt(s.gateway_stages_ms.requests)} permintaan GAPURA)</div>
            <div class="fig mono">{fmt2(s.gateway_stages_ms.controls)} ms</div>
            <div class="muted mono">JWT {fmt2(s.gateway_stages_ms.jwt)} . DPoP {fmt2(s.gateway_stages_ms.dpop)} . PIP {fmt2(s.gateway_stages_ms.pip)} . risiko {fmt2(s.gateway_stages_ms.risk)} . Cedar {fmt2(s.gateway_stages_ms.cedar)}</div>
          </div>
        {/if}
        {#if s.handshake}
          <div>
            <div class="muted">Selisih ukuran handshake (ClientHello + ServerHello)</div>
            <div class="fig mono">{fmtInt(s.handshake.delta_bytes)} byte</div>
            <div class="muted">angka proposal {fmtInt(s.handshake.proposal_bytes)} byte (klien {fmtInt(s.handshake.delta_client)}, server {fmtInt(s.handshake.delta_server)})</div>
          </div>
        {/if}
      </div>
      <p class="muted">Alat: {s.tool}. Laju tetap {fmtInt(s.config.rate)} permintaan/detik, pemanasan {s.config.warmup_s} detik, durasi {s.config.duration_s} detik, {s.config.repeats} kali per profil. Angka adalah median dari pengulangan.</p>
    </section>
    <div class="charts">
      {#each ['reuse', 'new'] as conn (conn)}
        {@const c = chart(conn)}
        <section class="panel">
          <h3>{CONN[conn]}</h3>
          <svg width={W} height={H} role="img" aria-label="Latensi p50, p95, p99 {CONN[conn]}">
            {#each c.y.ticks(5) as t (t)}
              <line x1={M.l} x2={W - M.r} y1={c.y(t)} y2={c.y(t)} class="grid" />
              <text x={M.l - 8} y={c.y(t) + 4} text-anchor="end" class="ax">{fmt1(t)}</text>
            {/each}
            <text x={M.l - 40} y={M.t - 8} class="ax">ms</text>
            {#each ['p50', 'p95', 'p99'] as q (q)}
              <text x={(c.x0(q) ?? 0) + c.x0.bandwidth() / 2} y={H - M.b + 22} text-anchor="middle" class="axl">{q}</text>
              {#each c.rows as r (r.profile)}
                {@const v = r[`${q}_ms`]}
                {@const bx = (c.x0(q) ?? 0) + (c.x1(r.profile) ?? 0)}
                <rect x={bx} y={c.y(v)} width={c.x1.bandwidth()} height={c.y(0) - c.y(v)} class="bar {r.profile}" />
                <text x={bx + c.x1.bandwidth() / 2} y={c.y(v) - 6} text-anchor="middle" class="val">{fmt2(v)}</text>
              {/each}
            {/each}
          </svg>
          <div class="leg"><span class="sw baseline"></span>{PNAME.baseline} <span class="sw gapura"></span>{PNAME.gapura}</div>
        </section>
      {/each}
    </div>
    {#if series.length}
      <section class="panel">
        <h3>Latensi p95 per detik selama pengukuran (pengulangan pertama, skala logaritmik)</h3>
        <svg width={LW} height={LH} role="img" aria-label="Garis p95 per detik, skala logaritmik">
          {#each LTICKS as t (t)}
            <line x1={LM} x2={LW - 220} y1={ly(t)} y2={ly(t)} class="grid" />
            <text x={LM - 8} y={ly(t) + 4} text-anchor="end" class="ax">{fmtInt(t)} ms</text>
          {/each}
          {#each series as sr, i (sr.profile + sr.conn)}
            <path d={mkLine(sr.pts) ?? ''} class="ln {sr.profile} {sr.conn}" />
            <line x1={LW - 200} x2={LW - 170} y1={20 + i * 22} y2={20 + i * 22} class="ln {sr.profile} {sr.conn}" />
            <text x={LW - 162} y={24 + i * 22} class="val">{LSTYLE[`${sr.profile}-${sr.conn}`]}</text>
          {/each}
          <text x={LW - 220} y={LH - 4} text-anchor="end" class="ax">detik ke-</text>
        </svg>
      </section>
    {/if}
    <section class="panel">
      <table>
        <thead><tr><th>Profil</th><th>Pola koneksi</th><th class="n">p50</th><th class="n">p95</th><th class="n">p99</th><th class="n">Throughput</th><th class="n">Galat</th><th class="n">CPU gateway</th><th class="n">RAM gateway</th></tr></thead>
        <tbody>
          {#each s.agg as a (a.profile + a.conn)}
            <tr>
              <td>{PNAME[a.profile]}</td><td>{CONN[a.conn]}</td>
              <td class="n mono">{fmt2(a.p50_ms)} ms</td><td class="n mono">{fmt2(a.p95_ms)} ms</td><td class="n mono">{fmt2(a.p99_ms)} ms</td>
              <td class="n mono">{fmt1(a.rps)}/dtk</td><td class="n mono">{fmt2(a.errors_pct)}%</td>
              <td class="n mono">{a.cpu_pct == null ? '-' : fmt1(a.cpu_pct) + '%'}</td><td class="n mono">{a.mem_mb == null ? '-' : fmt1(a.mem_mb) + ' MB'}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="muted env">Lingkungan: {s.env.cpu}, RAM {s.env.ram}, {s.env.containers} container di satu laptop (gateway, layanan, basis data, SIEM, dan k6 berbagi CPU yang sama). Hasil diolah {dateTime(s.generated_at)} WIB.</p>
    </section>
  {/if}
</div>

<style>
  .kin { display: flex; flex-direction: column; gap: var(--sp-4); }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); padding: var(--sp-4); }
  .charts { display: grid; grid-template-columns: 1fr 1fr; gap: var(--sp-4); }
  h2 { margin: 0; font-size: var(--t-screen); font-weight: var(--w-strong); }
  h3 { margin: 0 0 var(--sp-2); font-size: var(--t-panel); font-weight: var(--w-strong); }
  .muted { color: var(--k-text-2); font-size: var(--t-dense); }
  .grid { stroke: var(--k-line); }
  .ax { fill: var(--k-text-3); font-size: 13px; font-family: var(--font-mono); }
  .axl { fill: var(--k-text-2); font-size: 14px; }
  .val { fill: var(--k-text); font-size: 13px; font-family: var(--font-mono); }
  .bar.baseline, .sw.baseline { fill: var(--k-line-strong); background: var(--k-line-strong); }
  .bar.gapura, .sw.gapura { fill: var(--k-text-2); background: var(--k-text-2); }
  .leg { display: flex; gap: var(--sp-2); align-items: center; color: var(--k-text-2); font-size: var(--t-dense); }
  .sw { display: inline-block; width: 12px; height: 12px; margin-left: var(--sp-3); }
  .ln { fill: none; stroke-width: 1.5; }
  .ln.baseline { stroke: var(--k-line-strong); }
  .ln.gapura { stroke: var(--k-text-2); }
  .ln.new { stroke-dasharray: 5 4; }
  table { width: 100%; border-collapse: collapse; font-size: var(--t-dense); }
  th { text-align: left; color: var(--k-text-2); font-weight: var(--w-regular); border-bottom: var(--line) solid var(--k-line-strong); padding: var(--sp-2); }
  td { border-bottom: var(--line) solid var(--k-line); padding: var(--sp-2); }
  .n { text-align: right; }
  .delta { display: flex; gap: var(--sp-12); margin-top: var(--sp-4); flex-wrap: wrap; }
  .delta.top { margin: var(--sp-4) 0; }
  .fig { font-size: var(--t-figure); line-height: var(--lh-figure); font-weight: var(--w-strong); }
  .env { margin-top: var(--sp-4); }
  .empty { color: var(--k-text-2); padding: var(--sp-4); }
</style>
