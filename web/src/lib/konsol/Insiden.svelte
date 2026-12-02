<script lang="ts">
  import { onMount } from 'svelte';
  import { clockMs, dateTime, fmt2, toMs } from '$lib/format';
  import { api } from './store.svelte';
  import { STEP_NAMES } from './describe';

  let incidents = $state<any[]>([]);
  let related = $state<any[]>([]);
  let sel = $state<string | null>(null);
  let now = $state(Date.now());

  const PLAYBOOK: Record<string, string> = {
    honeytoken: 'Honeytoken diakses',
    'dpop-replay': 'Token dipakai ulang atau dengan kunci lain',
    'high-risk': 'Skor risiko di atas 80',
    'defense-impairment': 'Agen telemetri berhenti (Defense Impairment)',
    'ledger-tamper': 'Integritas audit ledger rusak'
  };

  async function load() {
    const r = (await api('GET', '/api/events?activity=playbook_completed&limit=200')).data;
    incidents = r.events;
    if (!sel && incidents.length) sel = incidents[0].incident.id;
    if (sel) {
      const rel = (await api('GET', `/api/events?trace=${sel}&limit=500`)).data;
      related = rel.events.reverse();
    }
  }
  onMount(() => {
    load();
    const t = setInterval(load, 3000);
    const c = setInterval(() => (now = Date.now()), 1000);
    return () => (clearInterval(t), clearInterval(c));
  });

  const inc = $derived(incidents.find((i) => i.incident.id === sel));
  const detail = $derived(inc?.incident);
  const revoked = $derived(related.find((e) => e.activity === 'session_revoked' || e.activity === 'service_quarantined'));
  const ledgerRows = $derived(related.filter((e) => e.class === 'ledger' && e.activity === 'append'));
  const start = $derived(detail?.source_time ? toMs(detail.source_time) : detail ? toMs(detail.steps[0].time) : 0);
  const containment = $derived(revoked && start ? (toMs(revoked.time) - start) / 1000 : null);
  const detected = $derived(detail?.alert_time ? toMs(detail.alert_time) : 0);
  const pdpDeadline = $derived(detected ? detected + 72 * 3600 * 1000 : 0);
  const left = $derived(pdpDeadline ? Math.max(0, pdpDeadline - now) : 0);
  const hms = (ms: number) => {
    const s = Math.floor(ms / 1000);
    return `${Math.floor(s / 3600)} jam ${String(Math.floor((s % 3600) / 60)).padStart(2, '0')} menit`;
  };
  const TIMER: Record<string, string> = {
    honeytoken: 'Akses honeytoken sampai sesi dicabut',
    'dpop-replay': 'Percobaan token curian sampai sesi dicabut',
    'high-risk': 'Penolakan R >= 80 sampai sesi dicabut',
    'defense-impairment': 'Heartbeat dinyatakan hilang sampai layanan dikarantina',
    'ledger-tamper': 'Verifikasi gagal sampai insiden dinaikkan'
  };
  const timerLabel = $derived(TIMER[inc?.playbook] ?? 'Event pemicu sampai respons');
  const allSteps = $derived(
    [...(detail?.steps ?? []).map((s: any) => ({ time: s.time, ok: s.ok, name: STEP_NAMES[s.step] ?? s.step, detail: s.detail })),
     ...(revoked ? [{ time: revoked.time, ok: true, name: 'Gateway', detail: revoked.detail }] : [])]
      .sort((a, b) => toMs(a.time) - toMs(b.time))
  );
</script>

<div class="ins">
  <section class="panel list" aria-label="Daftar insiden" tabindex="0">
    <header class="ph"><h2>Insiden</h2></header>
    {#if incidents.length === 0}
      <p class="empty">Belum ada insiden. Insiden dibuat SOAR saat Wazuh mengirim alert level 10 ke atas.</p>
    {:else}
      <ul>
        {#each incidents as i (i.incident.id)}
          <li>
            <button class:sel={i.incident.id === sel} onclick={() => { sel = i.incident.id; load(); }}>
              <span class="sev {i.incident.severity}">{i.incident.severity === 'critical' ? 'KRITIS' : 'TINGGI'}</span>
              <span class="mono">{i.incident.id}</span>
              <span class="pb">{PLAYBOOK[i.playbook] ?? i.playbook}</span>
              <span class="mono muted">{dateTime(i.time)} {i.scenario ? `. ${i.scenario}` : ''}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  {#if detail}
    <section class="panel main" aria-label="Detail insiden" tabindex="0">
      <header class="ph">
        <h2><span class="mono">{detail.id}</span> {PLAYBOOK[inc.playbook] ?? inc.playbook}</h2>
        <span class="sev {detail.severity}">{detail.severity === 'critical' ? 'KRITIS' : 'TINGGI'}</span>
        <span class="muted">status: ditahan otomatis oleh playbook {inc.playbook}</span>
      </header>
      <div class="timer">
        <div class="tl">{timerLabel}</div>
        <div class="tv mono">{containment === null ? '-' : `${fmt2(containment)} detik`}</div>
        <div class="muted">dari {detail.source_time ? clockMs(detail.source_time) : '-'} sampai {revoked ? clockMs(revoked.time) : '-'} WIB</div>
      </div>
      <h3>Langkah playbook</h3>
      <ol class="steps">
        {#each allSteps as s, k (k)}
          <li class:fail={!s.ok}>
            <span class="mono abs">{clockMs(s.time)}</span>
            <span class="mono rel">+{fmt2((toMs(s.time) - start) / 1000)} dtk</span>
            <span><strong>{s.name}</strong>: {s.detail}</span>
          </li>
        {/each}
      </ol>
    </section>
    <aside class="panel side" aria-label="Fakta insiden" tabindex="0">
      <dl>
        <dt>Aturan Wazuh</dt><dd class="mono">{detail.rule} (level {detail.level})</dd>
        <dt>Waktu alert</dt><dd class="mono">{detail.alert_time ? dateTime(detail.alert_time) + ' WIB' : '-'}</dd>
        <dt>Subjek</dt><dd>{detail.subject ?? detail.service ?? '-'}</dd>
        <dt>ATT&amp;CK</dt><dd class="mono">{detail.mitre ? `${detail.mitre.mitre} ${detail.mitre.mitre_name ?? ''}` : '-'}{#if detail.mitre?.tactic}<div>{detail.mitre.tactic}</div>{/if}</dd>
        <dt>Ledger</dt>
        <dd class="mono">{#each ledgerRows as l (l.ledger.seq)}<div>blok #{l.ledger.seq} {l.ledger.ref?.activity}</div>{:else}-{/each}</dd>
        <dt>Batas UU PDP Pasal 46</dt>
        <dd>
          <div class="mono">{pdpDeadline ? dateTime(pdpDeadline) + ' WIB' : '-'}</div>
          <div class="muted">waktu deteksi + 3 x 24 jam, sisa {hms(left)}</div>
        </dd>
      </dl>
    </aside>
  {/if}
</div>

<style>
  .ins { display: grid; grid-template-columns: 400px 1fr 380px; gap: var(--sp-4); height: 100%; min-height: 0; }
  .panel { background: var(--k-surface); border: var(--line) solid var(--k-line); border-radius: var(--radius-panel); display: flex; flex-direction: column; min-height: 0; overflow: auto; }
  .ph { display: flex; align-items: baseline; gap: var(--sp-3); padding: var(--sp-3) var(--sp-4); border-bottom: var(--line) solid var(--k-line); flex-wrap: wrap; }
  h2 { margin: 0; font-size: var(--t-panel); font-weight: var(--w-strong); }
  h3 { margin: var(--sp-4) var(--sp-4) var(--sp-2); font-size: var(--t-body); font-weight: var(--w-strong); }
  ul { list-style: none; margin: 0; padding: 0; }
  li button { width: 100%; display: grid; grid-template-columns: 64px 1fr; gap: 2px var(--sp-2); text-align: left; background: none; border: 0; border-bottom: var(--line) solid var(--k-line); padding: var(--sp-2) var(--sp-4); cursor: pointer; font-size: var(--t-dense); }
  li button:hover, li button.sel { background: var(--k-surface-2); }
  li button.sel { border-left: 2px solid var(--k-accent); padding-left: calc(var(--sp-4) - 2px); }
  .pb { grid-column: 2; }
  .muted { color: var(--k-text-2); font-size: var(--t-dense); }
  li .muted { grid-column: 2; }
  .sev { font-weight: var(--w-strong); font-size: var(--t-meta); color: var(--s-baca); }
  .sev.critical { color: var(--s-tolak); }
  .timer { padding: var(--sp-4); border-bottom: var(--line) solid var(--k-line); }
  .tl { color: var(--k-text-2); }
  .tv { font-size: var(--t-timer); line-height: var(--lh-timer); font-weight: var(--w-strong); }
  .steps { list-style: none; margin: 0; padding: 0 var(--sp-4) var(--sp-4); }
  .steps li { display: grid; grid-template-columns: 104px 96px 1fr; gap: var(--sp-3); padding: var(--sp-2) 0 var(--sp-2) var(--sp-3); border-left: 2px solid var(--k-line-strong); font-size: var(--t-dense); line-height: var(--lh-dense); }
  .steps li.fail { border-left-color: var(--s-tolak); }
  .abs { color: var(--k-text-2); }
  .rel { color: var(--k-text); }
  dl { margin: 0; padding: var(--sp-4); display: grid; grid-template-columns: 1fr; gap: var(--sp-1); }
  dt { color: var(--k-text-2); font-size: var(--t-dense); margin-top: var(--sp-3); }
  dd { margin: 0; font-size: var(--t-dense); }
  .empty { padding: var(--sp-4); color: var(--k-text-2); }
</style>
