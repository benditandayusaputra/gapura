// OIDC authorization code + PKCE with DPoP-bound tokens (RFC 9449).
// The DPoP private key is a non-extractable WebCrypto key kept in IndexedDB:
// a stolen access token is useless without it (scenario S5).

export type App = 'konsol' | 'niaga';

// All browser-facing hosts share one base domain: the current host minus its first label
// (konsol.gapura.localhost -> gapura.localhost), so the same build runs locally and on a public domain.
export const DOMAIN = typeof location === 'undefined' ? 'gapura.localhost' : location.hostname.replace(/^[^.]+\./, '');
export const REALM = `https://auth.${DOMAIN}/realms/nusaniaga`;
const TOKEN_URL = `${REALM}/protocol/openid-connect/token`;
const CLIENT: Record<App, string> = { konsol: 'konsol-web', niaga: 'niaga-web' };

export interface Tokens {
  access: string;
  refresh?: string;
  claims: Record<string, any>;
}

const enc = new TextEncoder();

export function b64u(bytes: ArrayBuffer | Uint8Array): string {
  const b = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  let s = '';
  for (const x of b) s += String.fromCharCode(x);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function b64uJson(o: unknown): string {
  return b64u(enc.encode(JSON.stringify(o)));
}

export function decodeJwt(t: string): Record<string, any> {
  const p = t.split('.')[1].replace(/-/g, '+').replace(/_/g, '/');
  return JSON.parse(decodeURIComponent(escape(atob(p))));
}

function db(): Promise<IDBDatabase> {
  return new Promise((res, rej) => {
    const r = indexedDB.open('gapura-dpop', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('keys');
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}

async function idb<T>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest): Promise<T> {
  const d = await db();
  return new Promise((res, rej) => {
    const req = f(d.transaction('keys', mode).objectStore('keys'));
    req.onsuccess = () => res(req.result as T);
    req.onerror = () => rej(req.error);
  });
}

const keyCache: Partial<Record<App, { pair: CryptoKeyPair; jwk: JsonWebKey; jkt: string }>> = {};

/** Device key: generated once per browser profile, private part never extractable. */
export async function deviceKey(app: App) {
  const cached = keyCache[app];
  if (cached) return cached;
  let pair = await idb<CryptoKeyPair | undefined>('readonly', (s) => s.get(app));
  if (!pair) {
    pair = (await crypto.subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, false, ['sign', 'verify'])) as CryptoKeyPair;
    await idb('readwrite', (s) => s.put(pair, app));
  }
  const full = await crypto.subtle.exportKey('jwk', pair.publicKey);
  const jwk = { kty: full.kty, crv: full.crv, x: full.x, y: full.y };
  const canon = JSON.stringify({ crv: jwk.crv, kty: jwk.kty, x: jwk.x, y: jwk.y });
  const jkt = b64u(await crypto.subtle.digest('SHA-256', enc.encode(canon)));
  return (keyCache[app] = { pair, jwk, jkt });
}

export async function dpopProof(app: App, htm: string, url: string, accessToken?: string): Promise<string> {
  const { pair, jwk } = await deviceKey(app);
  const u = new URL(url);
  const payload: Record<string, unknown> = {
    jti: crypto.randomUUID(),
    htm,
    htu: `${u.protocol}//${u.host}${u.pathname}`,
    iat: Math.floor(Date.now() / 1000)
  };
  if (accessToken) payload.ath = b64u(await crypto.subtle.digest('SHA-256', enc.encode(accessToken)));
  const si = `${b64uJson({ typ: 'dpop+jwt', alg: 'ES256', jwk })}.${b64uJson(payload)}`;
  const sig = await crypto.subtle.sign({ name: 'ECDSA', hash: 'SHA-256' }, pair.privateKey, enc.encode(si));
  return `${si}.${b64u(sig)}`;
}

function store(app: App): string {
  return `gapura.tokens.${app}`;
}

export function getTokens(app: App): Tokens | null {
  const raw = sessionStorage.getItem(store(app));
  return raw ? (JSON.parse(raw) as Tokens) : null;
}

function setTokens(app: App, t: { access_token: string; refresh_token?: string }) {
  const tokens: Tokens = { access: t.access_token, refresh: t.refresh_token, claims: decodeJwt(t.access_token) };
  sessionStorage.setItem(store(app), JSON.stringify(tokens));
  return tokens;
}

export function clearTokens(app: App) {
  sessionStorage.removeItem(store(app));
}

/** Start the passkey login (redirect to Keycloak). `stepUp` forces a fresh passkey assertion. */
export async function login(app: App, opts: { stepUp?: boolean; returnTo?: string } = {}) {
  const verifier = b64u(crypto.getRandomValues(new Uint8Array(32)));
  const challenge = b64u(await crypto.subtle.digest('SHA-256', enc.encode(verifier)));
  const state = b64u(crypto.getRandomValues(new Uint8Array(12)));
  sessionStorage.setItem('gapura.pkce', JSON.stringify({ verifier, state, app, returnTo: opts.returnTo ?? location.pathname }));
  const p = new URLSearchParams({
    client_id: CLIENT[app],
    redirect_uri: `${location.origin}/callback`,
    response_type: 'code',
    scope: 'openid',
    code_challenge: challenge,
    code_challenge_method: 'S256',
    state
  });
  const hint = getTokens(app)?.claims.preferred_username;
  if (hint) p.set('login_hint', hint);
  if (opts.stepUp) {
    p.set('prompt', 'login');
    p.set('max_age', '0');
    p.set('acr_values', 'gapura:passkey-stepup');
  }
  location.href = `${REALM}/protocol/openid-connect/auth?${p}`;
}

/** Finish the login on /callback: exchange the code with a DPoP proof. Returns the path to go back to. */
export async function handleCallback(app: App): Promise<string> {
  const q = new URLSearchParams(location.search);
  const saved = JSON.parse(sessionStorage.getItem('gapura.pkce') ?? 'null');
  if (!saved || saved.state !== q.get('state') || !q.get('code')) throw new Error('Status login tidak cocok. Ulangi masuk.');
  sessionStorage.removeItem('gapura.pkce');
  const body = new URLSearchParams({
    grant_type: 'authorization_code',
    code: q.get('code')!,
    redirect_uri: `${location.origin}/callback`,
    client_id: CLIENT[app],
    code_verifier: saved.verifier
  });
  const r = await fetch(TOKEN_URL, { method: 'POST', body, headers: { dpop: await dpopProof(app, 'POST', TOKEN_URL) } });
  if (!r.ok) throw new Error(`Penukaran kode gagal (HTTP ${r.status}).`);
  setTokens(app, await r.json());
  return saved.returnTo && saved.returnTo !== '/callback' ? saved.returnTo : '/';
}

/** Refresh with a DPoP proof when the 5-minute access token is about to expire. */
export async function freshToken(app: App): Promise<string | null> {
  const t = getTokens(app);
  if (!t) return null;
  if (t.claims.exp - Date.now() / 1000 > 30) return t.access;
  if (!t.refresh) return null;
  const body = new URLSearchParams({ grant_type: 'refresh_token', refresh_token: t.refresh, client_id: CLIENT[app] });
  const r = await fetch(TOKEN_URL, { method: 'POST', body, headers: { dpop: await dpopProof(app, 'POST', TOKEN_URL) } });
  if (!r.ok) {
    clearTokens(app);
    return null;
  }
  return setTokens(app, await r.json()).access;
}

export function logout(app: App) {
  clearTokens(app);
  location.href = `${REALM}/protocol/openid-connect/logout?client_id=${CLIENT[app]}&post_logout_redirect_uri=${encodeURIComponent(location.origin + '/')}`;
}
