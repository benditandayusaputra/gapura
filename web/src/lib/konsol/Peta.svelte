<script lang="ts">
  import { onMount } from 'svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import { asDecision, STATUS } from '$lib/status';
  import { clockMs, clock, fmt1, fmt2 } from '$lib/format';
  import { K, onEvent } from './store.svelte';
  import { who } from './describe';

  // Layout follows Gambar 3.2 of the proposal: Z1 | Z2 | Z3 | Z4 on top, Z5 below, Z6-Z8 out of scope.
  type N = { id: string; label: string; x: number; y: number; w: number; h: number };
  const NODES: N[] = [
    { id: 'browser', label: 'Browser laptop', x: 16, y: 86, w: 214, h: 76 },
    { id: 'penyerang', label: 'Klien uji dan penyerang', x: 16, y: 204, w: 214, h: 76 },
    { id: 'trafik', label: 'Trafik persona', x: 16, y: 322, w: 214, h: 76 },
    { id: 'gateway', label: 'GAPURA Gateway', x: 270, y: 168, w: 236, h: 124 },
    { id: 'svc-order', label: 'svc-order', x: 544, y: 86, w: 214, h: 76 },
    { id: 'svc-customer', label: 'svc-customer', x: 544, y: 204, w: 214, h: 76 },
    { id: 'svc-hr', label: 'svc-hr', x: 544, y: 322, w: 214, h: 76 },
    { id: 'postgres', label: 'PostgreSQL 18', x: 802, y: 204, w: 224, h: 76 },
    { id: 'keycloak', label: 'Keycloak', x: 24, y: 520, w: 188, h: 76 },
    { id: 'vector', label: 'Vector', x: 228, y: 520, w: 188, h: 76 },
    { id: 'wazuh', label: 'Wazuh', x: 432, y: 520, w: 188, h: 76 },
    { id: 'soar', label: 'SOAR', x: 636, y: 520, w: 188, h: 76 },
    { id: 'ledger', label: 'Audit ledger', x: 840, y: 520, w: 188, h: 76 }
  ];
  const byId = Object.fromEntries(NODES.map((n) => [n.id, n]));
  const cx = (n: N) => n.x + n.w / 2;
  const cy = (n: N) => n.y + n.h / 2;
  const right = (id: string) => [byId[id].x + byId[id].w, cy(byId[id])] as [number, number];
  const left = (id: string) => [byId[id].x, cy(byId[id])] as [number, number];
  const G = byId.gateway;

  const IP_SOURCE: Record<string, string> = { '172.30.1.66': 'penyerang', '172.30.1.20': 'trafik', '172.30.1.30': 'trafik' };
  const sourceOf = (e: any) => IP_SOURCE[e.actor?.ip] ?? 'browser';
  const SERVICE: Record<string, string> = { Order: 'svc-order', Customer: 'svc-customer', Document: 'svc-hr' };

  const path = (a: [number, number], b: [number, number]) => `M${a[0]},${a[1]} L${b[0]},${b[1]}`;
  const edges = [
    ...['browser', 'penyerang', 'trafik'].map((s) => ({ d: path(right(s), [G.x, cy(G)]), kind: 'req' })),
    ...['svc-order', 'svc-customer', 'svc-hr'].map((s) => ({ d: path([G.x + G.w, cy(G)], left(s)), kind: 'req' })),
    ...['svc-order', 'svc-customer', 'svc-hr'].map((s) => ({ d: path(right(s), left('postgres')), kind: 'req' })),
    { d: `M${G.x + 30},${G.y + G.h} L${cx(byId.keycloak)},${byId.keycloak.y}`, kind: 'req' },
    { d: `M${cx(G) - 20},${G.y + G.h} L${cx(byId.vector)},${byId.vector.y}`, kind: 'tel' },
    { d: `M${cx(byId['svc-hr'])},${byId['svc-hr'].y + byId['svc-hr'].h} L${cx(byId.vector) + 60},${byId.vector.y}`, kind: 'tel' },
    { d: path(right('vector'), left('wazuh')), kind: 'tel' },
    { d: path(right('wazuh'), left('soar')), kind: 'tel' },
    { d: `M${cx(byId.vector)},${byId.vector.y + 76} L${cx(byId.vector)},${byId.vector.y + 100} L${cx(byId.ledger)},${byId.vector.y + 100} L${cx(byId.ledger)},${byId.ledger.y + 76}`, kind: 'tel' },
    { d: `M${cx(byId.soar)},${byId.soar.y} L${cx(byId.soar)},444 L${G.x + G.w - 36},444 L${G.x + G.w - 36},${G.y + G.h}`, kind: 'caep' }
  ];

  // Pulses: a 6 px dot per real request, 500 ms ease-out along source -> gateway (-> service -> db).
  type Pulse = { id: number; pts: [number, number][]; color: string; t0: number };
  let pulses = $state<Pulse[]>([]);
  let flash = $state<Record<string, number>>({});
  let overflow = $state(0);
  let seq = 0;
  const reduced = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  function hit(id: string) {
    flash = { ...flash, [id]: performance.now() };
  }

  function route(e: any): [number, number][] {
    const src = sourceOf(e);
    const pts: [number, number][] = [right(src), [G.x, cy(G)]];
    const svc = SERVICE[e.resource?.type];
    if (e.decision === 'allow' && svc) {
      pts.push([G.x + G.w, cy(G)], left(svc), right(svc), left('postgres'));
    }
    return pts;
  }

  onMount(() => {
    const off = onEvent((e) => {
      if (e.class === 'authorization' && e.source === 'gateway' && asDecision(e.decision) && e.resource?.type !== 'Console') {
        hit(sourceOf(e));
        hit('gateway');
        if (e.decision === 'allow' && SERVICE[e.resource?.type]) hit(SERVICE[e.resource.type]);
        // Only fresh events move; the backlog sent on connect does not animate.
        if (reduced || Date.now() - Date.parse(e.time) > 3000) return;
        if (pulses.length >= 20) {
          overflow++;
          return;
        }
        const color = `var(${STATUS[asDecision(e.decision)!].token})`;
        pulses = [...pulses, { id: seq++, pts: route(e), color, t0: performance.now() }];
      } else if (e.class === 'detection' && e.activity === 'wazuh_alert') hit('wazuh');
      else if (e.class === 'response') hit('soar');
      else if (e.class === 'ledger') hit('ledger');
      else if (e.class === 'authentication') hit('keycloak');
      else if (e.class === 'data') hit('postgres');
    });
    let raf = 0;
    const tick = () => {
      const now = performance.now();
      if (pulses.some((p) => now - p.t0 > 500)) pulses = pulses.filter((p) => now - p.t0 <= 500);
      pos = pulses.map((p) => ({ id: p.id, color: p.color, ...along(p.pts, ease((now - p.t0) / 500)) }));
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    const resetOverflow = setInterval(() => (overflowRate = overflow, overflow = 0), 1000);
    return () => {
      off();
      cancelAnimationFrame(raf);
      clearInterval(resetOverflow);
    };
  });
  let overflowRate = $state(0);
  let pos = $state<{ id: number; color: string; x: number; y: number }[]>([]);
  const ease = (t: number) => 1 - Math.pow(1 - Math.min(Math.max(t, 0), 1), 3);
  function along(pts: [number, number][], t: number) {
    const segs = pts.slice(1).map((p, i) => Math.hypot(p[0] - pts[i][0], p[1] - pts[i][1]));
    let d = t * segs.reduce((a, b) => a + b, 0);
    for (let i = 0; i < segs.length; i++) {
      if (d <= segs[i] || i === segs.length - 1) {
        const f = segs[i] ? Math.min(d / segs[i], 1) : 1;
        return { x: pts[i][0] + (pts[i + 1][0] - pts[i][0]) * f, y: pts[i][1] + (pts[i + 1][1] - pts[i][1]) * f };
      }
      d -= segs[i];
    }
    return { x: pts[0][0], y: pts[0][1] };
  }

  // Node status lines, all derived from recent events.
  const evs = $derived(K.events);
  const now = $derived(K.lastEventAt || Date.now());
  const decisions = $derived(evs.filter((e) => e.class === 'authorization' && e.source === 'gateway' && asDecision(e.decision)));
  // (console traffic is excluded from per-node rates below via resource type)
  const median = (xs: number[]) => {
    if (!xs.length) return null;
    const s = [...xs].sort((a, b) => a - b);
    return s[Math.floor(s.length / 2)];
  };
  const lastOf = (pred: (e: any) => boolean) => {
    for (let i = evs.length - 1; i >= 0; i--) if (pred(evs[i])) return evs[i];
    return null;
  };
  const perMin = (pred: (e: any) => boolean) =>
    decisions.filter((e) => e.resource?.type !== 'Console' && pred(e) && now - new Date(e.time).getTime() < 60000).length;

  const quarantined = $derived.by(() => {
    const q: Record<string, string> = {};
    for (const e of evs) {
      if (e.activity === 'service_quarantined') q[e.resource?.id] = e.time;
      if (e.activity === 'reset') for (const k of Object.keys(q)) delete q[k];
    }
    return q;
  });

  const status = $derived.by(() => {
    const s: Record<string, string[]> = {};
    const recent = decisions.slice(-200).filter((e) => e.latency_us?.total && e.latency_us?.upstream !== undefined);
    const over = median(recent.map((e) => e.latency_us.total - e.latency_us.upstream));
    const grp = lastOf((e) => e.class === 'tls' && e.source === 'gateway' && e.tls?.group)?.tls.group;
    s.gateway = [grp ?? 'menunggu handshake', `overhead p50 ${over === null ? '-' : fmt2(over / 1000) + ' ms'}`, 'JWT . DPoP . Cedar . risiko'];
    const bIp = lastOf((e) => e.class === 'authorization' && sourceOf(e) === 'browser')?.actor?.ip;
    s.browser = [bIp ?? 'Chrome di Windows', `${perMin((e) => sourceOf(e) === 'browser')} permintaan/menit`];
    s.trafik = ['172.30.1.20', `${perMin((e) => sourceOf(e) === 'trafik')} permintaan/menit`];
    const att = lastOf((e) => e.class === 'authorization' && e.source === 'gateway' && sourceOf(e) === 'penyerang' && e.decision);
    s.penyerang = ['172.30.1.66', att ? `akhir ${STATUS[asDecision(att.decision) ?? 'deny'].word} ${clock(att.time)}` : 'belum ada aktivitas'];
    for (const svc of ['svc-order', 'svc-customer', 'svc-hr']) {
      const hop = lastOf((e) => e.activity === 'internal_hop' && e.source === svc);
      const n = perMin((e) => SERVICE[e.resource?.type] === svc && e.decision === 'allow');
      s[svc] = quarantined[svc] ? ['DIKARANTINA', `sejak ${clock(quarantined[svc])} WIB`] : [`mTLS ${hop?.tls?.group ?? ''}`.trim(), `${n} permintaan/menit`];
    }
    const pg = K.env?.containers?.probed?.find((p: any) => p.name === 'postgres');
    const audits = evs.filter((e) => e.class === 'data' && now - new Date(e.time).getTime() < 300000).length;
    s.postgres = [`RLS . ${pg ? (pg.healthy ? 'sehat (probe)' : 'tidak sehat') : '-'}`, `pgAudit ${audits} event/5 mnt`];
    const kc = lastOf((e) => e.class === 'authentication');
    s.keycloak = ['passkey . DPoP', kc ? `${kc.activity} ${kc.actor?.user ?? ''}`.slice(0, 22) : 'belum ada login'];
    s.vector = ['OCSF . buffer disk', `${fmt1(K.rate)} event/dtk`];
    const wa = lastOf((e) => e.activity === 'wazuh_alert');
    s.wazuh = wa ? [`aturan ${wa.rule?.id}`, `${clock(wa.time)} WIB`] : ['single-node', 'belum ada alert'];
    const pb = lastOf((e) => e.activity === 'playbook_completed');
    s.soar = pb ? [pb.playbook, `${clock(pb.time)} WIB`] : ['playbook . CAEP', 'siaga'];
    const lg = lastOf((e) => e.class === 'ledger' && e.activity === 'append');
    s.ledger = ['ML-DSA-65', lg ? `blok #${lg.ledger?.seq}` : 'belum ada blok'];
    return s;
  });

  const flashOn = (id: string) => performance.now() - (flash[id] ?? -1e9) < 200;
  const feed = $derived(decisions.filter((e) => e.resource?.type !== 'Console').slice(-36).reverse());
</script>

<div class="peta">
  <section class="panel map" aria-label="Peta arsitektur hidup">
    <header class="ph">
      <h2>Peta Arsitektur Hidup</h2>
      <span class="legend"><span class="sw solid"></span>jalur permintaan <span class="sw dash"></span>telemetri <span class="sw caep"></span>CAEP</span>
    </header>
    <svg viewBox="0 0 1048 760" role="img" aria-label="Zona Z1 sampai Z5 dengan node dan jalur">
      <!-- zones -->
      {#each [{ x: 8, w: 238, l: 'Z1 Internet' }, { x: 262, w: 252, l: 'Z2 Ingress' }, { x: 530, w: 242, l: 'Z3 Aplikasi' }, { x: 788, w: 252, l: 'Z4 Data' }] as z (z.l)}
        <rect x={z.x} y="40" width={z.w} height="390" class="zone" />
        <text x={z.x + 12} y="66" class="zl">{z.l}</text>
      {/each}
      <rect x="8" y="458" width="1032" height="178" class="zone" />
      <text x="20" y="484" class="zl">Z5 Keamanan</text>
      <text x="8" y="22" class="zl">Jalur permintaan Z1 ke Z4</text>
      <!-- out of scope -->
      {#each [{ x: 8, l: 'Z6 Manajemen OOB' }, { x: 354, l: 'Z7 Pengguna (802.1X)' }, { x: 700, l: 'Z8 Terisolasi' }] as o (o.l)}
        <rect x={o.x} y="664" width="340" height="56" class="oos" />
        <text x={o.x + 14} y="690" class="oost">{o.l}</text>
        <text x={o.x + 14} y="710" class="oost small">di luar cakupan prototipe</text>
      {/each}

      {#each edges as e, i (i)}
        <path d={e.d} class="edge {e.kind}" />
      {/each}

      {#each NODES as n (n.id)}
        {@const q = quarantined[n.id]}
        <g class="node" class:flash={flashOn(n.id)} class:quarantine={!!q}>
          <rect x={n.x} y={n.y} width={n.w} height={n.h} />
          <text x={n.x + 12} y={n.y + 24} class="nl">{n.label}</text>
          {#each status[n.id] ?? [] as line, li (li)}
            <text x={n.x + 12} y={n.y + 46 + li * 20} class="ns">{line}</text>
          {/each}
          {#if n.id === 'gateway'}<text x={n.x + 12} y={n.y + 106} class="ns">PEP . terminasi TLS 1.3</text>{/if}
        </g>
      {/each}

      {#each pos as p (p.id)}
        <circle cx={p.x} cy={p.y} r="3" fill={p.color} />
      {/each}
      {#if overflowRate > 0}
        <text x="236" y="186" class="rate">+{overflowRate}/dtk</text>
      {/if}
    </svg>
  </section>

  <aside class="panel feed" aria-label="Aliran keputusan">
    <header class="ph"><h2>Aliran keputusan</h2><span class="hint">tanpa trafik Ruang Kendali sendiri</span></header>
    {#if feed.length === 0}
      <p class="empty">Belum ada event. Jalankan skenario dari Mode Juri atau nyalakan generator trafik di Sinyal.</p>
    {:else}
      <ol tabindex="0" aria-label="Daftar keputusan terbaru">
        {#each feed as e, i (e.trace_id + i)}
          <li>
            <span class="t mono">{clockMs(e.time)}</span>
            <StatusBadge decision={asDecision(e.decision)!} compact />
            <span class="who">{who(e.actor?.principal)}</span>
            <span class="what mono">{e.action ?? e.reason} {e.resource?.id ?? ''}</span>
          </li>
        {/each}
      </ol>
    {/if}
  </aside>
</div>

<style>
  .peta { display: grid; grid-template-columns: 1fr 440px; gap: var(--sp-4); height: 100%; min-height: 0; }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); min-height: 0; display: flex; flex-direction: column; }
  .ph { display: flex; align-items: baseline; gap: var(--sp-4); padding: var(--sp-3) var(--sp-4); border-bottom: var(--line) solid var(--k-line); }
  h2 { margin: 0; font-size: var(--t-panel); line-height: var(--lh-panel); font-weight: var(--w-strong); }
  .legend { margin-left: auto; display: flex; gap: var(--sp-2); align-items: center; color: var(--k-text-2); font-size: var(--t-meta); }
  .sw { display: inline-block; width: 24px; height: 0; border-top: 1.5px solid var(--k-text-2); margin-left: var(--sp-2); }
  .sw.dash { border-top-style: dashed; }
  .sw.caep { border-top-color: var(--k-accent); }
  svg { width: 100%; height: 100%; min-height: 0; padding: var(--sp-2); }
  .zone { fill: none; stroke: var(--k-line-strong); }
  .zl { fill: var(--k-text-2); font-size: 14px; font-weight: 600; }
  .oos { fill: none; stroke: var(--k-line-strong); stroke-dasharray: 5 5; }
  .oost { fill: var(--k-text-3); font-size: 14px; }
  .oost.small { font-size: 13px; }
  .edge { fill: none; stroke: var(--k-line-strong); stroke-width: 1.5; }
  .edge.tel { stroke-dasharray: 5 4; }
  .edge.caep { stroke: var(--k-accent); }
  .node rect { fill: var(--k-surface-2); stroke: var(--k-line-strong); stroke-width: 1; transition: stroke-width var(--dur-flash); }
  .node.flash rect { stroke-width: 2.5; stroke: var(--k-text-2); }
  .node.quarantine rect { stroke: var(--s-tolak); stroke-width: 2; }
  .node.quarantine .ns { fill: var(--s-tolak); }
  .nl { fill: var(--k-text); font-size: 15px; font-weight: 600; }
  .ns { fill: var(--k-text-2); font-family: var(--font-mono); font-size: 13px; }
  .rate { fill: var(--k-text-2); font-family: var(--font-mono); font-size: 13px; }
  .feed ol { list-style: none; margin: 0; padding: 0 var(--sp-2); overflow: auto; }
  .feed li { display: grid; grid-template-columns: 96px auto 64px 1fr; gap: var(--sp-2); align-items: center; padding: 3px var(--sp-2); border-bottom: var(--line) solid var(--k-line); font-size: var(--t-dense); line-height: var(--lh-dense); }
  .t { color: var(--k-text-2); }
  .hint { margin-left: auto; color: var(--k-text-3); font-size: var(--t-meta); }
  .who { overflow: hidden; text-overflow: ellipsis; }
  .what { color: var(--k-text-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .empty { color: var(--k-text-2); padding: var(--sp-4); }
</style>
