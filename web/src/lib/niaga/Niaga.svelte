<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { clearTokens, deviceKey, getTokens, handleCallback, login, logout } from '$lib/auth';
  import { API, ApiError, call } from '$lib/api';
  import { dateOnly, fmtInt, rupiah } from '$lib/format';

  let ready = $state(false);
  let tokens = $state(getTokens('niaga'));
  let tls = $state<string | null>(null);
  let risk = $state<number | null>(null);
  let jkt = $state('');
  let notice = $state<{ kind: string; text: string } | null>(null);
  let stepUp = $state<{ text: string; action: () => Promise<void> } | null>(null);

  const claims = $derived(tokens?.claims ?? {});
  const roles: string[] = $derived(claims.realm_access?.roles ?? []);
  const isCustomer = $derived(roles.includes('customer'));
  const name = $derived(`${claims.given_name ?? claims.preferred_username ?? ''}`);
  const path = $derived(page.url.pathname);
  const bound = $derived(!!jkt && claims.cnf?.jkt === jkt);

  onMount(async () => {
    document.title = 'Nusa Niaga';
    if (location.pathname === '/callback') {
      try {
        const to = await handleCallback('niaga');
        tokens = getTokens('niaga');
        await goto(to, { replaceState: true });
      } catch (e: any) {
        notice = { kind: 'err', text: e.message };
      }
    }
    tokens = getTokens('niaga');
    jkt = (await deviceKey('niaga')).jkt;
    ready = true;
    const pending = sessionStorage.getItem('gapura.pending');
    if (pending && tokens) {
      sessionStorage.removeItem('gapura.pending');
      const p = JSON.parse(pending);
      notice = { kind: 'ok', text: 'Verifikasi passkey berhasil. Aksi dilanjutkan.' };
      runPending = p;
    }
  });
  let runPending = $state<any>(null);

  async function req(method: string, url: string, body?: unknown) {
    try {
      const r = await call('niaga', method, url, body);
      tls = r.tlsGroup;
      risk = r.risk;
      return r.data;
    } catch (e) {
      if (e instanceof ApiError) {
        if (e.tlsGroup) tls = e.tlsGroup;
        if (e.risk !== null) risk = e.risk;
        if (e.kind === 'revoked') {
          clearTokens('niaga');
          tokens = null;
          notice = { kind: 'err', text: 'Sesi Anda dihentikan karena aktivitas mencurigakan. Masuk lagi dengan passkey.' };
        } else if (e.kind === 'login') {
          clearTokens('niaga');
          tokens = null;
        } else if (e.kind === 'step_up') {
          stepUp = {
            text: 'Aksi ini butuh verifikasi ulang. Konfirmasi dengan passkey untuk melanjutkan.',
            action: async () => {
              sessionStorage.setItem('gapura.pending', JSON.stringify({ method, url, body }));
              await login('niaga', { stepUp: true, returnTo: location.pathname });
            }
          };
        }
      }
      throw e;
    }
  }

  const nav = $derived(
    isCustomer
      ? [{ href: '/pesanan', label: 'Pesanan saya' }]
      : [
          ...(roles.includes('hr-staff') ? [{ href: '/karyawan/dokumen', label: 'Dokumen SDM' }] : []),
          ...(roles.some((r) => r === 'cs-agent' || r === 'data-analyst') ? [{ href: '/karyawan/pelanggan', label: 'Data pelanggan' }] : []),
          ...(roles.some((r) => r === 'data-analyst' || r === 'approver') ? [{ href: '/karyawan/ekspor', label: 'Ekspor dan persetujuan' }] : [])
        ]
  );
  $effect(() => {
    if (ready && tokens && (path === '/' || path === '/callback') && nav.length) goto(nav[0].href, { replaceState: true });
  });

  // ---- views
  let orders = $state<any[] | null>(null);
  let order = $state<any>(null);
  let docs = $state<any[] | null>(null);
  let doc = $state<any>(null);
  let customers = $state<any[] | null>(null);
  let approvals = $state<any[] | null>(null);
  let region = $state('ALL');
  let viewErr = $state('');
  let viewKind = $state('');
  function showErr(e: any) {
    if (e?.kind === 'step_up') return;
    viewErr = e.message;
    viewKind = e?.kind ?? '';
  }
  let exportResult = $state<any>(null);
  let requester = $state('tono');

  async function load() {
    viewErr = '';
    viewKind = '';
    exportResult = null;
    try {
      if (path === '/pesanan') orders = (await req('GET', `${API}/orders`)).orders;
      else if (path.startsWith('/pesanan/')) order = await req('GET', `${API}/orders/${path.split('/')[2]}`);
      else if (path === '/karyawan/dokumen') docs = (await req('GET', `${API}/documents`)).documents;
      else if (path.startsWith('/karyawan/dokumen/')) doc = await req('GET', `${API}/documents/${path.split('/')[3]}`);
      else if (path === '/karyawan/pelanggan') {
        if (roles.includes('cs-agent')) region = claims.region ?? 'ALL';
        customers = (await req('GET', `${API}/customers?region=${region}&limit=25`)).customers;
      } else if (path === '/karyawan/ekspor') approvals = (await req('GET', `${API}/approvals`)).approvals;
    } catch (e: any) {
      showErr(e);
    }
  }
  $effect(() => {
    if (ready && tokens && path) {
      order = doc = null;
      load();
    }
  });
  $effect(() => {
    if (runPending && ready) {
      const p = runPending;
      runPending = null;
      req(p.method, p.url, p.body).then((d) => (exportResult = d)).catch((e) => showErr(e));
    }
  });

  async function doExport(id: string) {
    viewErr = '';
    exportResult = null;
    try {
      exportResult = await req('POST', `${API}/customers/export`, { approval_id: id, region: 'ALL' });
    } catch (e: any) {
      showErr(e);
    }
  }
  async function approve() {
    viewErr = '';
    try {
      await req('POST', `${API}/approvals`, { requester, region: 'ALL' });
      approvals = (await req('GET', `${API}/approvals`)).approvals;
    } catch (e: any) {
      showErr(e);
    }
  }
</script>

<div class="theme-niaga root">
  <header>
  <div class="demo">Aplikasi demo fiktif untuk prototipe GAPURA</div>
  <div class="top">
    <a href="/" class="word">Nusa Niaga</a>
    {#if tokens}
      <nav>{#each nav as n (n.href)}<a href={n.href} class:active={path.startsWith(n.href)}>{n.label}</a>{/each}</nav>
      <div class="me">{name} <button class="ghost" onclick={() => logout('niaga')}>Keluar</button></div>
    {/if}
  </div>
  </header>

  <main>
    {#if notice}<p class="notice {notice.kind}" role="status">{notice.text}</p>{/if}
    {#if !ready}
      <p class="muted">Memuat.</p>
    {:else if !tokens}
      <section class="card login">
        <h1>Masuk</h1>
        <p>Gunakan sidik jari, wajah, atau PIN perangkat Anda.</p>
        <button class="primary" onclick={() => login('niaga', { returnTo: '/' })}>Masuk dengan passkey</button>
      </section>
    {:else if path === '/pesanan'}
      <h1>Pesanan saya</h1>
      {#if viewErr}<p class="err {viewKind}">{viewErr}</p>{/if}
      {#if orders}
        <table>
          <thead><tr><th>Nomor pesanan</th><th>Tanggal</th><th class="n">Total</th><th>Status</th></tr></thead>
          <tbody>
            {#each orders as o (o.id)}
              <tr><td><a href="/pesanan/{o.id}" class="mono">{o.id}</a></td><td>{dateOnly(o.placed_at)}</td><td class="n">{rupiah(o.total)}</td><td>{o.status}</td></tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if path.startsWith('/pesanan/')}
      <p><a href="/pesanan">Kembali ke Pesanan saya</a></p>
      {#if viewErr}
        <section class="card"><h1>Pesanan {path.split('/')[2]}</h1><p class="err">{viewErr}</p></section>
      {:else if order}
        <h1>Pesanan <span class="mono">{order.id}</span></h1>
        <p class="muted">{dateOnly(order.placed_at)} . {order.status}</p>
        <table>
          <thead><tr><th>Produk</th><th class="n">Jumlah</th><th class="n">Harga</th></tr></thead>
          <tbody>
            {#each order.items as it, i (i)}<tr><td>{it.product}</td><td class="n">{it.qty}</td><td class="n">{rupiah(it.price)}</td></tr>{/each}
            <tr class="tot"><td>Total</td><td></td><td class="n">{rupiah(order.total)}</td></tr>
          </tbody>
        </table>
      {/if}
    {:else if path === '/karyawan/dokumen'}
      <h1>Dokumen SDM</h1>
      {#if viewErr}<p class="err {viewKind}">{viewErr}</p>{/if}
      {#if docs}
        <table>
          <thead><tr><th>Dokumen</th><th>Sensitivitas</th><th>Diperbarui</th></tr></thead>
          <tbody>{#each docs as d (d.id)}<tr><td><a href="/karyawan/dokumen/{d.id}">{d.title}</a></td><td>{d.sensitivity}</td><td>{dateOnly(d.updated)}</td></tr>{/each}</tbody>
        </table>
      {/if}
    {:else if path.startsWith('/karyawan/dokumen/')}
      <p><a href="/karyawan/dokumen">Kembali ke Dokumen SDM</a></p>
      {#if viewErr}<p class="err">{viewErr}</p>{:else if doc}<section class="card"><h1>{doc.title}</h1><p class="muted mono">{doc.filename}</p><p>{doc.summary}</p></section>{/if}
    {:else if path === '/karyawan/pelanggan'}
      <h1>Data pelanggan</h1>
      {#if roles.includes('data-analyst')}
        <label>Region
          <select bind:value={region} onchange={load}>
            {#each ['ALL', 'JKT', 'YOG', 'SBY', 'MKS'] as r (r)}<option value={r}>{r === 'ALL' ? 'semua' : r}</option>{/each}
          </select>
        </label>
      {:else}<p class="muted">Region Anda: {claims.region}</p>{/if}
      {#if viewErr}<p class="err {viewKind}">{viewErr}</p>{/if}
      {#if customers}
        <table>
          <thead><tr><th>ID</th><th>Nama</th><th>Region</th><th>Email</th><th>NIK</th><th>Telepon</th></tr></thead>
          <tbody>{#each customers as c (c.id)}<tr><td class="mono">{c.id}</td><td>{c.name}</td><td>{c.region}</td><td>{c.email}</td><td class="mono">{c.nik}</td><td class="mono">{c.phone}</td></tr>{/each}</tbody>
        </table>
        <p class="muted">NIK dan telepon disimpan terenkripsi per kolom dan ditampilkan termask.</p>
      {/if}
    {:else if path === '/karyawan/ekspor'}
      <h1>Ekspor dan persetujuan</h1>
      {#if viewErr}<p class="err {viewKind}">{viewErr}</p>{/if}
      {#if exportResult}<p class="ok">{fmtInt(exportResult.exported)} data pelanggan diekspor ({exportResult.format}), persetujuan {exportResult.approval_id}.</p>{/if}
      {#if roles.includes('approver')}
        <section class="card">
          <h2>Setujui ekspor (orang kedua)</h2>
          <label>Pemohon <select bind:value={requester}><option value="tono">tono (analis data)</option></select></label>
          <button class="primary" onclick={approve}>Setujui ekspor seluruh region</button>
        </section>
      {/if}
      {#if approvals}
        <table>
          <thead><tr><th>Persetujuan</th><th>Pemohon</th><th>Penyetuju</th><th>Region</th><th></th></tr></thead>
          <tbody>
            {#each approvals as a (a.id)}
              <tr>
                <td class="mono">{a.id}</td><td>{a.requester}</td><td>{a.approver}</td><td>{a.region}</td>
                <td>{#if roles.includes('data-analyst') && a.requester === claims.preferred_username}<button class="primary small" onclick={() => doExport(a.id)}>Ekspor data pelanggan</button>{/if}</td>
              </tr>
            {:else}<tr><td colspan="5" class="muted">Belum ada persetujuan.</td></tr>{/each}
          </tbody>
        </table>
      {/if}
    {/if}
  </main>

  {#if tokens}
    <aside class="sec" aria-label="Info keamanan koneksi">
      <div class="st">Info keamanan koneksi</div>
      <div>Grup TLS: <span class="mono">{tls ?? 'menunggu permintaan pertama'}</span></div>
      <div>DPoP: {bound ? 'token terikat ke kunci perangkat ini' : 'tidak terikat'} {#if jkt}<span class="mono">({jkt.slice(0, 10)})</span>{/if}</div>
      {#if risk !== null}<div>Skor risiko permintaan terakhir: <span class="mono">{risk}</span></div>{/if}
    </aside>
  {/if}

  {#if stepUp}
    <div class="scrim">
      <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="su-title">
        <h2 id="su-title">Konfirmasi dengan passkey</h2>
        <p>{stepUp.text}</p>
        <div class="row">
          <button class="primary" onclick={() => stepUp?.action()}>Konfirmasi dengan passkey</button>
          <button class="ghost" onclick={() => (stepUp = null)}>Batal</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .root { min-height: 100vh; }
  .demo { background: var(--n-text); color: var(--n-surface); text-align: center; font-size: var(--t-meta); line-height: 24px; }
  .top { display: flex; align-items: center; gap: var(--sp-8); padding: var(--sp-4) var(--sp-8); background: var(--n-surface); border-bottom: var(--line) solid var(--n-line); }
  .word { font-family: var(--font-serif); font-weight: var(--w-strong); font-size: 22px; color: var(--n-brand); text-decoration: none; }
  nav { display: flex; gap: var(--sp-6); }
  nav a { color: var(--n-text-2); text-decoration: none; padding-bottom: 2px; border-bottom: 2px solid transparent; }
  nav a.active { color: var(--n-text); border-bottom-color: var(--n-brand); }
  .me { margin-left: auto; display: flex; align-items: center; gap: var(--sp-3); }
  main { max-width: 1080px; margin: 0 auto; padding: var(--sp-8); padding-bottom: 120px; }
  h1 { font-size: 24px; line-height: 32px; font-weight: var(--w-strong); margin: 0 0 var(--sp-4); }
  h2 { font-size: var(--t-panel); font-weight: var(--w-strong); margin: 0 0 var(--sp-3); }
  a { color: var(--n-brand); }
  .card { background: var(--n-surface); border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: var(--sp-6); margin-bottom: var(--sp-4); }
  .login { max-width: 420px; margin: var(--sp-12) auto; }
  table { width: 100%; border-collapse: collapse; background: var(--n-surface); border: var(--line) solid var(--n-line); margin-bottom: var(--sp-4); }
  th { text-align: left; font-weight: var(--w-strong); color: var(--n-text-2); padding: var(--sp-2) var(--sp-3); border-bottom: var(--line) solid var(--n-line); }
  td { padding: var(--sp-2) var(--sp-3); border-bottom: var(--line) solid var(--n-line); }
  .n { text-align: right; }
  .tot td { font-weight: var(--w-strong); }
  .muted { color: var(--n-text-2); }
  .err { color: var(--s-tolak); font-weight: var(--w-strong); }
  .err.read_only { color: var(--s-baca); }
  .ok { color: var(--s-izin); font-weight: var(--w-strong); }
  .notice { padding: var(--sp-3) var(--sp-4); border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); background: var(--n-surface); }
  .notice.err { border-color: var(--s-tolak); }
  .notice.ok { border-color: var(--s-izin); color: var(--n-text); }
  .primary { background: var(--n-brand); color: var(--n-brand-ink); border: 0; border-radius: var(--radius-panel); padding: var(--sp-2) var(--sp-4); font-weight: var(--w-strong); cursor: pointer; }
  .primary.small { padding: var(--sp-1) var(--sp-3); }
  .ghost { background: none; border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: var(--sp-1) var(--sp-3); cursor: pointer; color: var(--n-text); }
  label { display: inline-flex; gap: var(--sp-2); align-items: center; margin: 0 var(--sp-4) var(--sp-4) 0; color: var(--n-text-2); }
  select { border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: 2px var(--sp-2); background: var(--n-surface); }
  .sec { position: fixed; right: var(--sp-6); bottom: var(--sp-6); background: var(--n-surface); border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: var(--sp-3) var(--sp-4); font-size: var(--t-dense); line-height: var(--lh-dense); max-width: 440px; }
  .st { font-weight: var(--w-strong); margin-bottom: var(--sp-1); }
  .scrim { position: fixed; inset: 0; background: color-mix(in srgb, var(--n-text) 40%, transparent); display: grid; place-items: center; }
  .dialog { background: var(--n-surface); border: var(--line) solid var(--n-line); border-radius: var(--radius-panel); padding: var(--sp-6); width: 440px; }
  .row { display: flex; gap: var(--sp-3); }
</style>
