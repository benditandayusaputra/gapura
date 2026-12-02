// One status language for every screen, the app and the report.
export type Decision = 'allow' | 'step_up' | 'read_only' | 'deny';

export const STATUS: Record<Decision, { word: string; token: string; label: string }> = {
  allow: { word: 'DIIZINKAN', token: '--s-izin', label: 'Diizinkan' },
  step_up: { word: 'STEP-UP', token: '--s-stepup', label: 'Step-up' },
  read_only: { word: 'BACA-SAJA', token: '--s-baca', label: 'Baca-saja' },
  deny: { word: 'DITOLAK', token: '--s-tolak', label: 'Ditolak' }
};

export function asDecision(d: unknown): Decision | null {
  return d === 'allow' || d === 'step_up' || d === 'read_only' || d === 'deny' ? d : null;
}
