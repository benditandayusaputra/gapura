// Indonesian number and time formatting. Time is always WIB (Asia/Jakarta).

const TZ = 'Asia/Jakarta';
const num = new Intl.NumberFormat('id-ID');
const dec1 = new Intl.NumberFormat('id-ID', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const dec2 = new Intl.NumberFormat('id-ID', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const rp = new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 });

export const fmtInt = (n: number) => num.format(n);
export const fmt1 = (n: number) => dec1.format(n);
export const fmt2 = (n: number) => dec2.format(n);
export const rupiah = (n: number) => rp.format(n).replace(/ /g, ' ');

/** microseconds -> "1,8 ms" */
export const ms = (us: number) => `${dec2.format(us / 1000)} ms`;
export const msShort = (us: number) => `${dec1.format(us / 1000)} ms`;
export const sec = (s: number) => `${dec2.format(s)} dtk`;

function parts(d: Date) {
  const f = new Intl.DateTimeFormat('id-ID', {
    timeZone: TZ, hour12: false, year: 'numeric', month: '2-digit', day: '2-digit',
    hour: '2-digit', minute: '2-digit', second: '2-digit'
  }).formatToParts(d);
  const g = (t: string) => f.find((p) => p.type === t)?.value ?? '';
  return { y: g('year'), mo: g('month'), d: g('day'), h: g('hour'), mi: g('minute'), s: g('second') };
}

/** 22:41:07 */
export function clock(d: Date | string | number): string {
  const p = parts(new Date(d));
  return `${p.h}:${p.mi}:${p.s}`;
}

/** 22:41:07.112 */
export function clockMs(d: Date | string | number): string {
  const t = new Date(d);
  return `${clock(t)}.${String(t.getMilliseconds()).padStart(3, '0')}`;
}

/** 05-12-2026 22:41:07 */
export function dateTime(d: Date | string | number): string {
  const p = parts(new Date(d));
  return `${p.d}-${p.mo}-${p.y} ${p.h}:${p.mi}:${p.s}`;
}

export function dateOnly(d: Date | string | number): string {
  const p = parts(new Date(d));
  return `${p.d}-${p.mo}-${p.y}`;
}

export const toMs = (t: string) => new Date(t).getTime();
