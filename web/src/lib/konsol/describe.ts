// Turn a raw event into one short Indonesian line. No invented data: every value comes from the event.

import { asDecision, type Decision } from '$lib/status';

export interface Line {
  text: string;
  decision: Decision | null;
  sim?: boolean;
}

export function who(p: unknown): string {
  const s = String(p ?? '');
  const m = s.match(/"([^"]+)"/);
  return m ? m[1] : s || '-';
}

const STEP: Record<string, string> = {
  alert_received: 'SOAR menerima alert Wazuh',
  caep_sent: 'SOAR mengirim CAEP session-revoked',
  keycloak_logout: 'Keycloak me-logout semua sesi',
  user_quarantined: 'Akun dikarantina',
  service_quarantined: 'Layanan dikarantina di gateway',
  incident_escalated: 'Insiden dinaikkan ke kritis',
  subject_lookup: 'Pencarian subjek gagal',
  subject_missing: 'Alert tanpa subjek'
};

const DPOP: Record<string, string> = {
  dpop_key_mismatch: 'kunci DPoP lain (thumbprint tidak cocok)',
  dpop_missing: 'tanpa bukti DPoP',
  dpop_replay: 'bukti DPoP diputar ulang (jti sama)',
  dpop_invalid: 'bukti DPoP tidak valid'
};

export function describe(e: any): Line {
  const d = asDecision(e.decision);
  const a = e.activity;
  const res = e.resource ?? {};
  const actor = who(e.actor?.principal ?? e.actor?.user);
  switch (e.class) {
    case 'authorization':
      if (a === 'dpop_reject') return { text: `Token ${actor} dipakai dengan ${DPOP[e.reason] ?? e.reason}`, decision: 'deny' };
      if (a === 'mtls_peer_rejected') return { text: `${e.source} menolak koneksi mTLS: ${e.detail}`, decision: 'deny' };
      if (a === 'rls_probe') return { text: `RLS PostgreSQL: ${e.detail}`, decision: d };
      if (a === 'export_done') return { text: e.detail, decision: 'allow' };
      if (a === 'assertion_rejected') return { text: `${e.source} menolak assertion identitas`, decision: 'deny' };
      if (e.reason === 'session_revoked') return { text: `${e.action ?? e.http?.path ?? 'Permintaan'} oleh ${actor}: sesi sudah dicabut`, decision: 'deny' };
      if (e.reason === 'service_quarantined') return { text: `Permintaan ke ${res.id}: layanan dikarantina`, decision: 'deny' };
      if (e.reason && !e.action) return { text: `Permintaan ${actor} ditolak: ${e.reason}`, decision: d };
      return {
        text: `${actor} ${e.action ?? ''} ${res.id ?? ''}${res.title ? ` (${res.title})` : ''}`.trim(),
        decision: d
      };
    case 'tls':
      if (a === 'handshake_failed') return { text: `Handshake ke ${res.id ?? '-'} ditolak: ${String(e.detail ?? '').replace('handshake ditolak: ', '')}`, decision: 'deny' };
      if (a === 'internal_hop') return { text: `Hop internal ke ${res.id}: ${e.tls?.group} ${e.tls?.version}`, decision: null };
      return { text: `Handshake ${res.id ?? ''}: ${e.tls?.group}${e.severity === 'medium' ? ' (cadangan klasik)' : ''}`, decision: null };
    case 'detection':
      if (a === 'wazuh_alert') return { text: `Wazuh menyalakan aturan ${e.rule?.id} (level ${e.rule?.level})`, decision: null };
      if (a === 'honeytoken_access') return { text: `${e.source} mencatat akses honeytoken "${res.title}" oleh ${actor}`, decision: null };
      return { text: e.detail ?? a, decision: null };
    case 'response':
      if (a === 'playbook_step') return { text: `${STEP[e.step?.step] ?? e.step?.step}: ${e.step?.detail ?? ''}`, decision: null };
      if (a === 'playbook_completed') return { text: `Playbook ${e.playbook} selesai (${e.incident?.id})`, decision: null };
      if (a === 'session_revoked') return { text: `Gateway mencabut semua sesi ${actor} (CAEP diterima)`, decision: null };
      if (a === 'service_quarantined') return { text: `${res.id} dikarantina: gateway berhenti meneruskan`, decision: 'deny' };
      return { text: e.detail ?? a, decision: null };
    case 'heartbeat':
      return { text: e.detail ?? `${a} ${res.id ?? e.service ?? ''}`, decision: null };
    case 'ledger':
      if (a === 'append') return { text: `Dicatat ke ledger: blok #${e.ledger?.seq} (${e.ledger?.alg})`, decision: null };
      return { text: e.detail ?? a, decision: a === 'verify_failed' ? 'deny' : null };
    case 'authentication':
      return { text: `Keycloak ${a}: ${e.actor?.user ?? '-'}${e.error ? ` (${e.error})` : ''}`, decision: e.error ? 'deny' : null };
    case 'system':
      return { text: e.detail ?? a, decision: asDecision(e.decision), sim: e.simulated === true };
    default:
      return { text: e.detail ?? `${e.class}/${a}`, decision: d };
  }
}

/** Events that tell the story of a scenario (noise like heartbeats and pgAudit lines is left out). */
export function isStep(e: any): boolean {
  if (e.class === 'heartbeat') return e.activity === 'heartbeat_missing';
  if (e.class === 'data') return false;
  if (e.class === 'tls') return e.activity !== 'handshake' || e.severity !== 'info';
  if (e.class === 'system') return !['scenario_started', 'scenario_finished', 'reset', 'bench_profile', 'traffic_control'].includes(e.activity);
  if (e.class === 'authentication') return false;
  if (e.class === 'response' && e.activity === 'playbook_completed') return false;
  return true;
}

export const STEP_NAMES = STEP;
