<script lang="ts">
  import { onMount } from 'svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import { asDecision, STATUS, type Decision } from '$lib/status';
  import { clockMs, dateTime, fmt2, fmtInt, toMs } from '$lib/format';
  import { SCENARIOS, byId } from './scenarios';
  import { describe, isStep } from './describe';
  import { api } from './store.svelte';

  let runs = $state<Record<string, any>>({});
  let selected = $state('S8');
  let events = $state<any[]>([]);
  let busy = $state('');
  let msg = $state('');

  async function loadRuns() {
    try {
      const r = (await api('GET', '/api/scenarios')).data;
      runs = Object.fromEntries(r.scenarios.map((s: any) => [s.scenario, s]));
    } catch (e: any) {
      msg = e.message;
    }
  }

  async function loadEvents() {
    const run = runs[selected];
    if (!run?.started_at) {
      events = [];
      return;
    }
    const since = new Date(toMs(run.started_at) - 1000).toISOString();
    const r = (await api('GET', `/api/events?limit=4000&since=${encodeURIComponent(sinceWib(since))}`)).data;
    const end = run.finished_at ? toMs(run.finished_at) + 20000 : Infinity;
    events = r.events
      .filter((e: any) => toMs(e.time) <= end && belongs(e) && isStep(e))
      .sort((a: any, b: any) => toMs(a.time) - toMs(b.time));
  }

  // An event belongs to the run if it carries the scenario tag, or if it is one of the
  // infrastructure reactions that cannot carry the header (TLS handshake, mTLS rejection, watchdog).
  const UNTAGGED = new Set(['handshake_failed', 'mtls_peer_rejected', 'heartbeat_missing', 'verify_ok', 'verify_failed', 'wazuh_alert', 'service_quarantined']);
  function belongs(e: any) {
    if (e.resource?.type === 'Console') return false;
    if (e.scenario === selected) return true;
    if (e.scenario != null) return false;
    if (e.class === 'tls' && e.activity === 'handshake' && e.severity === 'medium') return selected === 'S1';
    return UNTAGGED.has(e.activity);
  }

  // console-api compares RFC 3339 strings, events carry +07:00.
  function sinceWib(iso: string) {
    const d = new Date(new Date(iso).getTime() + 7 * 3600 * 1000).toISOString().replace('Z', '+07:00');
    return d;
  }

  onMount(() => {
    loadRuns().then(loadEvents);
    const t = setInterval(async () => {
      await loadRuns();
      const r = runs[selected];
      if (r?.status === 'running' || (r?.finished_at && Date.now() - toMs(r.finished_at) < 25000)) await loadEvents();
    }, 1500);
    return () => clearInterval(t);
  });

  async function select(id: string) {
    selected = id;
    msg = '';
    await loadEvents();
  }

  async function run() {
    busy = 'run';
    msg = '';
    try {
      await api('POST', `/api/scenarios/${selected}/run`);
      await loadRuns();
      events = [];
    } catch (e: any) {
      msg = e.body?.error ?? e.message;
    }
    busy = '';
  }

  async function resetAll() {
    busy = 'reset';
    try {
      await api('POST', '/api/reset');
      runs = {};
      events = [];
      msg = 'Status gateway, SOAR, ledger, dan event dikembalikan ke kondisi awal.';
    } catch (e: any) {
      msg = e.message;
    }
    busy = '';
  }

  type Row = { text: string; decision: Decision | null; sim: boolean; t: string; n: number };
  // Ledger appends are summarised in one row at the time of the first block.
  const ledgerRows = $derived(events.filter((e) => e.class === 'ledger' && e.activity === 'append'));
  const rows = $derived.by(() => {
    const out: Row[] = [];
    let ledgerShown = false;
    for (const e of events) {
      if (e.class === 'ledger' && e.activity === 'append') {
        if (!ledgerShown && ledgerRows.length) {
          const seqs = ledgerRows.map((l) => l.ledger?.seq).filter((x) => x != null);
          out.push({ text: `Dicatat ke audit ledger: ${seqs.length} blok (#${Math.min(...seqs)} sampai #${Math.max(...seqs)}), ditandatangani ML-DSA-65`, decision: null, sim: false, t: e.time, n: 1 });
          ledgerShown = true;
        }
        continue;
      }
      const d = describe(e);
      const last = out[out.length - 1];
      if (last && last.text === d.text && last.decision === d.decision) last.n++;
      else out.push({ ...d, sim: !!d.sim, t: e.time, n: 1 });
    }
    return out;
  });
  const t0 = $derived(rows.length ? toMs(rows[0].t) : 0);
  const sc = $derived(byId(selected)!);
  const cur = $derived(runs[selected]);

  const facts = $derived.by(() => {
    const dec: Record<string, number> = {};
    const pol = new Set<string>();
    const rules = new Map<string, string>();
    const groups = new Set<string>();
    let caep: any = null;
    for (const e of events) {
      const d = asDecision(e.decision);
      if (e.class === 'authorization' && d) dec[d] = (dec[d] ?? 0) + 1;
      for (const p of e.policy ?? []) pol.add(p);
      if (e.activity === 'wazuh_alert') rules.set(e.rule.id, `level ${e.rule.level}`);
      if (e.tls?.group) groups.add(e.tls.group);
      if (e.activity === 'session_revoked' && !caep) caep = e;
    }
    const core = events.filter((e) => !(e.class === 'ledger' && e.activity === 'append'));
    const last = core.length ? toMs(core[core.length - 1].time) : 0;
    return { dec, pol: [...pol].slice(0, 8), rules: [...rules], groups: [...groups], caep, total: core.length ? (last - t0) / 1000 : null };
  });

  const statusWord = (s?: string) =>
    ({ running: 'BERJALAN', passed: 'LULUS', failed: 'GAGAL', idle: 'belum dijalankan' })[s ?? 'idle'] ?? s;
</script>

<div class="juri">
  <section class="panel list" aria-label="Daftar skenario">
    <header class="ph"><h2>Skenario</h2></header>
    <ul>
      {#each SCENARIOS as s (s.id)}
        {@const r = runs[s.id]}
        <li>
          <button class:sel={s.id === selected} onclick={() => select(s.id)}>
            <span class="id mono">{s.id}</span>
            <span class="tt">{s.title}</span>
            <span class="st {r?.status ?? 'idle'}">{statusWord(r?.status)}</span>
            <span class="du mono">{r?.duration_ms ? `${fmt2(r.duration_ms / 1000)} dtk` : ''}</span>
          </button>
        </li>
      {/each}
    </ul>
    <div class="actions">
      <button class="primary" onclick={run} disabled={!!busy || cur?.status === 'running'}>Jalankan</button>
      <button class="secondary" onclick={run} disabled={!!busy || !cur || cur?.status === 'running'}>Ulangi</button>
      <button class="secondary" onclick={resetAll} disabled={!!busy || cur?.status === 'running'} title="Mengembalikan status gateway, SOAR, ledger, dan event">Reset</button>
    </div>
    {#if msg}<p class="msg">{msg}</p>{/if}
  </section>

  <section class="panel center" aria-label="Langkah skenario">
    <header class="ph">
      <h2><span class="mono">{sc.id}</span> {sc.title}</h2>
      {#if cur?.status}<span class="st {cur.status}">{statusWord(cur.status)}</span>{/if}
    </header>
    <p class="narr">{sc.narrative}</p>
    <div class="steps-h"><span>Langkah</span><span>waktu</span></div>
    {#if rows.length === 0}
      <p class="empty">{cur?.status === 'running' ? 'Menunggu event pertama.' : 'Belum ada event untuk skenario ini. Tekan Jalankan.'}</p>
    {:else}
      <ol class="steps">
        {#each rows as r, i (i)}
          <li>
            <span class="n mono">{i + 1}</span>
            <span class="txt">{r.text}{#if r.n > 1}<span class="mul mono"> (x{fmtInt(r.n)})</span>{/if}{#if r.sim}<span class="simtag">SIMULASI</span>{/if}</span>
            <span class="b">{#if r.decision}<StatusBadge decision={r.decision} compact />{/if}</span>
            <span class="off mono">+{fmt2(Math.max(0, toMs(r.t) - t0) / 1000)} dtk</span>
          </li>
        {/each}
      </ol>
    {/if}
  </section>

  <aside class="panel facts" aria-label="Bukti langsung">
    <header class="ph"><h2>Bukti langsung</h2></header>
    <dl>
      <dt>Hasil tes</dt>
      <dd>{#if cur?.result}{cur.status === 'passed' ? 'LULUS' : 'GAGAL'} <span class="mono">{cur.result.summary}</span>{:else}-{/if}</dd>
      <dt>Mulai</dt>
      <dd class="mono">{cur?.started_at ? dateTime(cur.started_at) + ' WIB' : '-'}</dd>
      <dt>Keputusan</dt>
      <dd>
        {#each Object.entries(facts.dec) as [d, n] (d)}
          <span class="kv"><StatusBadge decision={d as Decision} compact /> <span class="mono">{n}</span></span>
        {:else}-{/each}
      </dd>
      <dt>Kebijakan</dt>
      <dd class="mono small">{#each facts.pol as p (p)}<div>{p}</div>{:else}-{/each}</dd>
      <dt>Aturan Wazuh</dt>
      <dd class="mono">{#each facts.rules as [id, lvl] (id)}<div>{id} ({lvl})</div>{:else}-{/each}</dd>
      <dt>CAEP</dt>
      <dd>{facts.caep ? `session-revoked pada +${fmt2((toMs(facts.caep.time) - t0) / 1000)} dtk` : '-'}</dd>
      <dt>Grup TLS</dt>
      <dd class="mono">{facts.groups.join(', ') || '-'}</dd>
      <dt>Total (tanpa blok ledger)</dt>
      <dd class="big mono">{facts.total === null ? '-' : `${fmt2(facts.total)} dtk`}</dd>
      <dt>Pemetaan</dt>
      <dd>{sc.mapping}</dd>
      <dt>Klaim proposal</dt>
      <dd>{sc.claim}</dd>
    </dl>
  </aside>
</div>

<style>
  .juri { display: grid; grid-template-columns: 420px 1fr 400px; gap: var(--sp-4); height: 100%; min-height: 0; }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); display: flex; flex-direction: column; min-height: 0; }
  .ph { display: flex; align-items: baseline; gap: var(--sp-3); padding: var(--sp-3) var(--sp-4); border-bottom: var(--line) solid var(--k-line); }
  h2 { margin: 0; font-size: var(--t-panel); line-height: var(--lh-panel); font-weight: var(--w-strong); }
  ul { list-style: none; margin: 0; padding: 0; overflow: auto; }
  li button {
    width: 100%; display: grid; grid-template-columns: 40px 1fr auto 72px; gap: var(--sp-2); align-items: center;
    padding: var(--sp-2) var(--sp-4); background: none; border: 0; border-bottom: var(--line) solid var(--k-line);
    text-align: left; cursor: pointer; font-size: var(--t-dense); line-height: var(--lh-dense);
  }
  li button:hover { background: var(--k-surface-2); }
  li button.sel { background: var(--k-surface-2); border-left: 2px solid var(--k-accent); padding-left: calc(var(--sp-4) - 2px); }
  .id { color: var(--k-text-2); }
  .du { color: var(--k-text-2); text-align: right; }
  .st { font-size: var(--t-meta); color: var(--k-text-2); white-space: nowrap; }
  .st.passed { color: var(--s-izin); font-weight: var(--w-strong); }
  .st.failed { color: var(--s-tolak); font-weight: var(--w-strong); }
  .st.running { color: var(--k-accent); font-weight: var(--w-strong); }
  .actions { display: flex; gap: var(--sp-2); padding: var(--sp-4); border-top: var(--line) solid var(--k-line); margin-top: auto; }
  button.primary, button.secondary { border-radius: var(--radius-panel); padding: var(--sp-2) var(--sp-4); cursor: pointer; font-weight: var(--w-strong); }
  button.primary { background: var(--k-accent); color: var(--k-accent-ink); border: 0; }
  button.secondary { background: none; color: var(--k-text); border: var(--line) solid var(--k-line-strong); }
  button:disabled { opacity: 0.5; cursor: default; }
  .msg { padding: 0 var(--sp-4); color: var(--k-text-2); }
  .narr { margin: 0; padding: var(--sp-4); color: var(--k-text); font-size: 15px; line-height: 24px; border-bottom: var(--line) solid var(--k-line); }
  .steps-h { display: flex; justify-content: space-between; padding: var(--sp-2) var(--sp-4); color: var(--k-text-3); font-size: var(--t-meta); }
  .steps { list-style: none; margin: 0; padding: 0; overflow: auto; }
  .steps li { display: grid; grid-template-columns: 32px 1fr auto 104px; gap: var(--sp-3); align-items: start; padding: var(--sp-2) var(--sp-4); border-top: var(--line) solid var(--k-line); animation: in var(--dur-row) var(--ease-out); }
  .n { color: var(--k-text-3); }
  .txt { line-height: 20px; }
  .mul { color: var(--k-text-2); }
  .simtag { margin-left: var(--sp-2); color: var(--k-text-2); border: var(--line) dashed var(--k-text-2); border-radius: var(--radius-badge); padding: 0 var(--sp-1); font-size: var(--t-meta); }
  .off { text-align: right; color: var(--k-text-2); }
  .empty { padding: var(--sp-4); color: var(--k-text-2); }
  dl { margin: 0; padding: var(--sp-2) var(--sp-4); overflow: auto; display: grid; grid-template-columns: 120px 1fr; gap: var(--sp-2) var(--sp-3); }
  dt { color: var(--k-text-2); font-size: var(--t-dense); }
  dd { margin: 0; font-size: var(--t-dense); line-height: var(--lh-dense); }
  .small { font-size: var(--t-meta); }
  .kv { display: inline-flex; gap: var(--sp-1); align-items: center; margin-right: var(--sp-2); }
  .big { font-size: var(--t-figure); line-height: var(--lh-figure); font-weight: var(--w-strong); }
  @keyframes in { from { transform: translateY(-4px); opacity: 0; } to { transform: none; opacity: 1; } }
</style>
