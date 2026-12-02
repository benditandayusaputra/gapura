// Benchmark B1 (k6). Laju tetap, bukti DPoP ES256 baru per permintaan (WebCrypto di k6).
// Env: TOKEN, DPOP_JWK (JWK privat P-256), TARGET (URL), RATE, DURATION, NEW_CONN (1 = koneksi baru per permintaan), PROFILE
import http from 'k6/http';
import { check } from 'k6';
import encoding from 'k6/encoding';

const RATE = parseInt(__ENV.RATE || '500');
const TARGET = __ENV.TARGET || 'https://api.gapura.localhost/orders/ORD-2026-00106';
const PROFILE = __ENV.PROFILE || 'gapura';

export const options = {
  hosts: { 'api.gapura.localhost': __ENV.GATEWAY_IP || '172.30.1.10' },
  noConnectionReuse: __ENV.NEW_CONN === '1',
  discardResponseBodies: true,
  summaryTrendStats: ['avg', 'min', 'med', 'p(90)', 'p(95)', 'p(99)', 'max'],
  scenarios: {
    warmup: { executor: 'constant-arrival-rate', rate: RATE, timeUnit: '1s', duration: __ENV.WARMUP || '30s',
      preAllocatedVUs: 200, maxVUs: 1000, tags: { phase: 'warmup' } },
    measure: { executor: 'constant-arrival-rate', rate: RATE, timeUnit: '1s', duration: __ENV.DURATION || '120s',
      startTime: __ENV.WARMUP || '30s', preAllocatedVUs: 200, maxVUs: 1000, tags: { phase: 'measure' } },
  },
  thresholds: { 'http_req_duration{phase:measure}': ['p(95)>=0'], 'http_req_failed{phase:measure}': ['rate>=0'] },
};

const enc = (o) => encoding.b64encode(JSON.stringify(o), 'rawurl');
const b64u = (buf) => encoding.b64encode(buf, 'rawurl');
// ASCII string -> bytes (k6 WebCrypto takes ArrayBuffer/TypedArray only)
const u8 = (s) => { const a = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) a[i] = s.charCodeAt(i); return a; };
let key = null;
let ath = null;
const jwk = __ENV.DPOP_JWK ? JSON.parse(__ENV.DPOP_JWK) : null;
const pub = jwk ? { kty: jwk.kty, crv: jwk.crv, x: jwk.x, y: jwk.y } : null;
const htu = TARGET.split('?')[0];

async function proof() {
  if (!key) {
    key = await crypto.subtle.importKey('jwk', jwk, { name: 'ECDSA', namedCurve: 'P-256' }, false, ['sign']);
    ath = b64u(await crypto.subtle.digest('SHA-256', u8(__ENV.TOKEN)));
  }
  const si = enc({ typ: 'dpop+jwt', alg: 'ES256', jwk: pub }) + '.' +
    enc({ jti: crypto.randomUUID(), htm: 'GET', htu, iat: Math.floor(Date.now() / 1000), ath });
  const sig = await crypto.subtle.sign({ name: 'ECDSA', hash: 'SHA-256' }, key, u8(si));
  return si + '.' + b64u(sig);
}

export default async function () {
  const headers = { 'x-gapura-scenario': 'B1' };
  if (PROFILE === 'gapura') {
    headers['authorization'] = `DPoP ${__ENV.TOKEN}`;
    headers['dpop'] = await proof();
  }
  const r = http.get(TARGET, { headers });
  check(r, { 'status 200': (x) => x.status === 200 });
}
