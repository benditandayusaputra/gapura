// Kebijakan otorisasi GAPURA (prototipe). Perluasan dari Lampiran B proposal.
// Prinsip: deny-by-default, permit sempit, forbid selalu menang.
// Ambang trust algorithm (40/60/80) dinyatakan sebagai kebijakan forbid.

// Pelanggan hanya boleh membaca dan membuat order miliknya sendiri dengan token terikat DPoP.
// Dilonggarkan dari Lampiran B: syarat risk_score < 60 dipindah ke "read-only-band",
// sehingga order:read tetap boleh di pita 60-79 (baca-saja).
@id("customer-own-orders")
permit (
  principal is Gapura::Customer,
  action in [Gapura::Action::"order:read", Gapura::Action::"order:create"],
  resource is Gapura::Order
)
when { resource.owner == principal && context.dpop_bound };

// Agen layanan pelanggan hanya melihat pelanggan di regionnya, dari perangkat terkelola, AAL2+.
@id("cs-agent-read-region")
permit (
  principal in Gapura::Role::"cs-agent",
  action == Gapura::Action::"customer:read",
  resource is Gapura::Customer
)
when {
  principal is Gapura::Employee &&
  principal.region == resource.region &&
  context.device.managed &&
  context.authn.aal >= 2 &&
  context.dpop_bound
};

// Analis data boleh membaca data pelanggan (termask) untuk analisis.
@id("analyst-read-customers")
permit (
  principal in Gapura::Role::"data-analyst",
  action == Gapura::Action::"customer:read",
  resource is Gapura::Customer
)
when { context.authn.aal >= 2 && context.dpop_bound };

// Ekspor hanya untuk analis data, tetap tunduk pada aturan 4-mata dan pita risiko.
// Postur perangkat tidak dicek di sini: perangkat tidak terkelola menaikkan skor risiko
// (S_perangkat) sehingga ditangani oleh pita step-up / baca-saja.
@id("analyst-export")
permit (
  principal in Gapura::Role::"data-analyst",
  action == Gapura::Action::"customer:export",
  resource is Gapura::Customer
)
when { context.authn.aal >= 2 && context.dpop_bound };

// Penyetuju orang kedua untuk ekspor.
@id("approver-approve-export")
permit (
  principal in Gapura::Role::"approver",
  action == Gapura::Action::"customer:approve-export",
  resource is Gapura::Customer
)
when { context.authn.aal >= 2 && context.dpop_bound };

// Pemohon (analis data) dan penyetuju melihat daftar persetujuan ekspor yang melibatkan mereka
// (svc-customer hanya mengembalikan persetujuan dengan pengguna itu sebagai pemohon atau penyetuju).
@id("export-participants-read-approvals")
permit (
  principal,
  action == Gapura::Action::"approval:read",
  resource is Gapura::Customer
)
when {
  (principal in Gapura::Role::"data-analyst" || principal in Gapura::Role::"approver") &&
  context.dpop_bound
};

// Staf SDM membaca dokumen SDM. Honeytoken sengaja tidak diblokir: akses diizinkan lalu dideteksi.
@id("hr-read-documents")
permit (
  principal in Gapura::Role::"hr-staff",
  action in [Gapura::Action::"document:read", Gapura::Action::"document:list"],
  resource is Gapura::Document
)
when { context.dpop_bound };

// Ruang Kendali pun tunduk pada Zero Trust: hanya soc-analyst, AAL2+, token terikat DPoP.
@id("soc-console")
permit (
  principal in Gapura::Role::"soc-analyst",
  action in [Gapura::Action::"console:read", Gapura::Action::"console:operate"],
  resource is Gapura::Console
)
when { context.authn.aal >= 2 && context.dpop_bound };

// R >= 80: tolak semua akses apa pun perannya (sesi dicabut lewat CAEP oleh SOAR).
@id("deny-high-risk")
forbid (principal, action, resource)
when { context.risk_score >= 80 };

// R 60-79: baca-saja, tanpa aksi tulis dan ekspor.
@id("read-only-band")
forbid (
  principal,
  action in [
    Gapura::Action::"order:create",
    Gapura::Action::"customer:export",
    Gapura::Action::"customer:approve-export"
  ],
  resource
)
when { context.risk_score >= 60 };

// R 40-59: aksi sensitif butuh step-up passkey yang segar (5 menit).
// Gateway mengubah penolakan oleh kebijakan ini menjadi tantangan step-up (RFC 9470).
@id("step-up-band")
forbid (
  principal,
  action in [Gapura::Action::"customer:export", Gapura::Action::"customer:approve-export"],
  resource
)
when { context.risk_score >= 40 && !context.step_up_fresh };

// Ekspor massal wajib persetujuan orang kedua yang berbeda dari pemohon.
@id("export-four-eyes")
forbid (
  principal is Gapura::Employee,
  action == Gapura::Action::"customer:export",
  resource
)
unless { context has approval && context.approval.approver != principal };
