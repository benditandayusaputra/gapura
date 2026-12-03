// Live state of Ruang Kendali: event stream (SSE via gateway) and environment probes.

import { call, stream } from '$lib/api';
import { DOMAIN } from '$lib/auth';

export const KONSOL = `https://konsol.${DOMAIN}`;
const CAP = 5000;

type Listener = (e: any) => void;
const listeners = new Set<Listener>();

export const K = $state({
  events: [] as any[], // newest last
  env: null as any,
  connected: false,
  error: '',
  lastEventAt: 0,
  rate: 0 // events per second (last 5 s)
});

let pending: any[] = [];
let flushQueued = false;
const recent: number[] = [];

function flush() {
  flushQueued = false;
  if (!pending.length) return;
  const next = K.events.concat(pending);
  K.events = next.length > CAP ? next.slice(next.length - CAP) : next;
  pending = [];
}

function push(e: any) {
  pending.push(e);
  for (const l of listeners) l(e);
  // Rate by event time (a backlog arriving at once must not look like a burst).
  const now = Date.now();
  const t = Date.parse(e.time ?? '') || now;
  if (now - t < 5000) recent.push(t);
  while (recent.length && now - recent[0] > 5000) recent.shift();
  K.rate = recent.length / 5;
  K.lastEventAt = now;
  if (!flushQueued) {
    flushQueued = true;
    requestAnimationFrame(flush);
  }
}

export function onEvent(l: Listener) {
  listeners.add(l);
  return () => listeners.delete(l);
}

export function api<T = any>(method: string, path: string, body?: unknown) {
  return call<T>('konsol', method, `${KONSOL}${path}`, body);
}

let started = false;
export function start() {
  if (started) return;
  started = true;
  (async function connect() {
    for (;;) {
      const ac = new AbortController();
      try {
        K.connected = true;
        K.error = '';
        await stream('konsol', `${KONSOL}/api/stream?backlog=1500`, push, ac.signal);
      } catch (err: any) {
        K.error = err?.message ?? 'aliran event terputus';
      }
      K.connected = false;
      await new Promise((r) => setTimeout(r, 2000));
    }
  })();
  const env = async () => {
    try {
      K.env = (await api('GET', '/api/env')).data;
    } catch (err: any) {
      K.error = err?.message ?? '';
    }
  };
  env();
  setInterval(env, 5000);
}

/** Re-sync after a replay starts or stops: clear the local list (the stream sends what follows). */
export function clearLocal() {
  K.events = [];
}
