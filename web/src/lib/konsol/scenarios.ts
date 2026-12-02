// Scenario catalogue (text from docs/SKENARIO.md). Mapping is the planned ATT&CK/OWASP mapping;
// everything else on screen comes from events.

export interface Scenario {
  id: string;
  title: string;
  claim: string;
  narrative: string;
  mapping: string;
  priority: 'Wajib' | 'Should' | 'Could';
}

export const SCENARIOS: Scenario[] = [
  { id: 'S1', title: 'Kanal hibrida pascakuantum', claim: '100% kanal hibrida PQ (P7)', priority: 'Wajib',
    narrative: 'Setiap koneksi ke GAPURA memakai kunci hibrida. Bagian klasiknya X25519, bagian pascakuantumnya ML-KEM. Klien yang hanya bisa kriptografi lama kami tolak di jalur API. Rekaman lalu lintas hari ini tetap aman walaupun komputer kuantum datang nanti.',
    mapping: 'T1040 Network Sniffing (harvest now, decrypt later)' },
  { id: 'S2', title: 'Login passkey dan akses sah', claim: 'verifikasi eksplisit setiap permintaan', priority: 'Wajib',
    narrative: 'Sari masuk tanpa kata sandi, cukup sidik jari atau PIN. Tokennya terikat ke kunci di perangkatnya. Setiap permintaan tetap diperiksa: siapa dia, dari perangkat apa, dan seberapa berisiko.',
    mapping: 'alur normal' },
  { id: 'S3', title: 'Phishing AiTM gagal', claim: 'passkey menolak origin palsu', priority: 'Should',
    narrative: 'Situs palsu ini terlihat mirip. Tapi passkey terikat ke alamat asli, jadi browser menolak memberikannya. Penyerang pulang dengan tangan kosong.',
    mapping: 'T1557 Adversary-in-the-Middle, T1566 Phishing' },
  { id: 'S4', title: 'BOLA: membaca order orang lain', claim: 'Cedar dan RLS menolak', priority: 'Wajib',
    narrative: 'Tokennya sah, tapi order ini milik Budi. Cedar memeriksa kepemilikan setiap objek, jadi permintaan ditolak. Kalaupun gateway terlewati, basis data tetap hanya mengembalikan data milik Sari.',
    mapping: 'OWASP API1:2023 Broken Object Level Authorization' },
  { id: 'S5', title: 'Token dicuri dan dipakai ulang', claim: 'DPoP menolak, UEBA memicu CAEP', priority: 'Wajib',
    narrative: 'Malware mencuri token Sari. Tapi token ini terikat ke kunci di laptop Sari. Penyerang tidak punya kuncinya, jadi semua percobaannya ditolak. Sistem juga mencabut sesi Sari untuk berjaga-jaga.',
    mapping: 'T1528 Steal Application Access Token, T1550.001 Application Access Token' },
  { id: 'S6', title: 'Risiko adaptif', claim: 'ambang 40/60/80 bekerja', priority: 'Wajib',
    narrative: 'Kepercayaan di GAPURA tidak pernah permanen. Saat perangkat Tono berubah status dan alamatnya masuk daftar ancaman, sistem meminta verifikasi ulang. Saat risikonya terus naik, aksesnya menyempit jadi baca-saja. Di atas 80, sesinya diputus.',
    mapping: 'T1078 Valid Accounts' },
  { id: 'S7', title: 'Gerak lateral dan segmentasi', claim: 'jaringan tidak datar, mTLS antarlayanan', priority: 'Should',
    narrative: 'Penyerang yang masuk dari internet hanya bisa melihat gerbang. Basis data tidak terlihat sama sekali. Bahkan layanan di dalam pun tidak bisa saling memanggil tanpa izin eksplisit.',
    mapping: 'T1021 Remote Services, TA0008 Lateral Movement' },
  { id: 'S8', title: 'Honeytoken memicu respons otomatis', claim: 'penahanan < 1 menit, MTTD <= 5 menit', priority: 'Wajib',
    narrative: 'Berkas ini tidak pernah dibuka siapa pun dalam pekerjaan normal. Begitu disentuh, alarm menyala. Dalam hitungan detik, sesi penyerang diputus otomatis tanpa menunggu analis.',
    mapping: 'T1005 Data from Local System, T1083 File and Directory Discovery, TA0009 Collection' },
  { id: 'S9', title: 'Agen telemetri dimatikan', claim: 'deteksi Defense Impairment', priority: 'Should',
    narrative: 'Sebelum mengenkripsi, penyerang biasanya mematikan pengawas dulu. Di GAPURA, sunyinya log justru jadi alarm. Layanan yang diam langsung dikarantina.',
    mapping: 'T1562.001 Impair Defenses: Disable or Modify Tools' },
  { id: 'S10', title: 'Ledger dirusak', claim: 'log anti-rekayasa ML-DSA-65', priority: 'Wajib',
    narrative: 'Setiap catatan audit dirantai dan ditandatangani dengan ML-DSA-65, algoritma tanda tangan pascakuantum. Kami ubah satu baris. Verifikasi langsung menunjuk blok yang dirusak.',
    mapping: 'T1070 Indicator Removal' },
  { id: 'S11', title: 'Image tanpa tanda tangan', claim: 'rantai pasok terverifikasi', priority: 'Could',
    narrative: 'Image yang tidak ditandatangani pipeline kami tidak akan pernah jalan.',
    mapping: 'T1195.002 Compromise Software Supply Chain' }
];

export const byId = (id: string) => SCENARIOS.find((s) => s.id === id);
