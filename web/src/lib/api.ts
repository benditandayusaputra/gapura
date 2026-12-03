// API calls through the GAPURA gateway with a fresh DPoP proof per request.

import { type App, DOMAIN, dpopProof, freshToken } from './auth';

export const API = `https://api.${DOMAIN}`;

export class ApiError extends Error {
  constructor(
    public status: number,
    public body: any,
    public kind: 'step_up' | 'revoked' | 'read_only' | 'forbidden' | 'login' | 'quarantined' | 'other',
    public tlsGroup: string | null = null,
    public risk: number | null = null
  ) {
    super(body?.message ?? `HTTP ${status}`);
  }
}

export interface ApiResult<T = any> {
  status: number;
  data: T;
  tlsGroup: string | null;
  decision: string | null;
  risk: number | null;
}

export async function call<T = any>(app: App, method: string, url: string, body?: unknown): Promise<ApiResult<T>> {
  const token = await freshToken(app);
  if (!token) throw new ApiError(401, { message: 'Belum masuk.' }, 'login');
  const headers: Record<string, string> = { authorization: `DPoP ${token}`, dpop: await dpopProof(app, method, url, token) };
  if (body !== undefined) headers['content-type'] = 'application/json';
  const r = await fetch(url, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  const data = await r.json().catch(() => ({}));
  if (!r.ok) {
    const auth = r.headers.get('www-authenticate') ?? '';
    let kind: ApiError['kind'] = 'other';
    if (r.status === 401 && auth.includes('insufficient_user_authentication')) kind = 'step_up';
    else if (r.status === 401 && data?.reason === 'session_revoked') kind = 'revoked';
    else if (r.status === 401) kind = 'login';
    else if (r.status === 403 && data?.error === 'read_only') kind = 'read_only';
    else if (r.status === 403) kind = 'forbidden';
    else if (r.status === 503 && data?.error === 'quarantined') kind = 'quarantined';
    throw new ApiError(r.status, data, kind, r.headers.get('x-gapura-tls-group'),
      r.headers.has('x-gapura-risk') ? Number(r.headers.get('x-gapura-risk')) : null);
  }
  return {
    status: r.status,
    data,
    tlsGroup: r.headers.get('x-gapura-tls-group'),
    decision: r.headers.get('x-gapura-decision'),
    risk: r.headers.has('x-gapura-risk') ? Number(r.headers.get('x-gapura-risk')) : null
  };
}

/** Server-sent events over fetch (EventSource cannot send the DPoP headers). */
export async function stream(app: App, url: string, onEvent: (e: any) => void, signal: AbortSignal) {
  const token = await freshToken(app);
  if (!token) throw new ApiError(401, { message: 'Belum masuk.' }, 'login');
  const r = await fetch(url, { headers: { authorization: `DPoP ${token}`, dpop: await dpopProof(app, 'GET', url, token) }, signal });
  if (!r.ok || !r.body) throw new ApiError(r.status, {}, 'other');
  const reader = r.body.pipeThrough(new TextDecoderStream()).getReader();
  let buf = '';
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    buf += value;
    let i;
    while ((i = buf.indexOf('\n\n')) >= 0) {
      const chunk = buf.slice(0, i);
      buf = buf.slice(i + 2);
      const data = chunk
        .split('\n')
        .filter((l) => l.startsWith('data:'))
        .map((l) => l.slice(5).trimStart())
        .join('\n');
      if (data) {
        try {
          onEvent(JSON.parse(data));
        } catch {
          /* keep-alive or partial line */
        }
      }
    }
  }
}
