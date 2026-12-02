//! gapura-ledger: offline verification and evidence manifest signing.
//!
//!   gapura-ledger verify <ledger.db> <ledger_mldsa65.pub>
//!   gapura-ledger tamper <ledger.db> [seq]
//!   gapura-ledger sign-manifest <ledger_mldsa65.pk8> <MANIFEST.sha256> <MANIFEST.sig>
//!   gapura-ledger verify-manifest <ledger_mldsa65.pub> <MANIFEST.sha256> <MANIFEST.sig> [root-dir]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use aws_lc_rs::signature::{ML_DSA_65_SIGNING, PqdsaKeyPair};
use base64::Engine;
use ledger::{ALG, Ledger, public_raw_from_pem, sha256_hex, verify_sig};

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("galat: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn arg(a: &[String], i: usize) -> Result<&str> {
    a.get(i).map(String::as_str).context("argumen kurang (lihat --help di kode)")
}

fn run() -> Result<bool> {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("verify") => {
            let l = Ledger::open(Path::new(arg(&a, 2)?))?;
            let pk = public_raw_from_pem(&std::fs::read_to_string(arg(&a, 3)?)?)?;
            let v = l.verify(&pk)?;
            println!("algoritma     : {ALG}");
            println!("sidik jari    : sha256:{}", sha256_hex(&pk));
            println!("jumlah blok   : {}", v.blocks);
            if v.ok {
                println!("hasil         : VALID (semua blok)");
            } else {
                println!("hasil         : GAGAL di blok #{}", v.first_bad.unwrap_or(0));
                println!("alasan        : {}", v.reason.unwrap_or_default());
            }
            Ok(v.ok)
        }
        Some("tamper") => {
            let l = Ledger::open(Path::new(arg(&a, 2)?))?;
            let seq = a.get(3).map(|s| s.parse()).transpose()?;
            let n = l.tamper(seq)?;
            println!("blok #{n} diubah langsung di SQLite: \"decision\":\"deny\" menjadi \"allow\" (tanpa tanda tangan ulang)");
            Ok(true)
        }
        Some("sign-manifest") => {
            let key = PqdsaKeyPair::from_pkcs8(&ML_DSA_65_SIGNING, &std::fs::read(arg(&a, 2)?)?).map_err(|e| anyhow::anyhow!("{e:?}"))?;
            let manifest = std::fs::read(arg(&a, 3)?)?;
            let mut sig = vec![0u8; ML_DSA_65_SIGNING.signature_len()];
            let n = key.sign(&manifest, &mut sig).map_err(|_| anyhow::anyhow!("sign"))?;
            sig.truncate(n);
            std::fs::write(arg(&a, 4)?, base64::engine::general_purpose::STANDARD.encode(&sig) + "\n")?;
            println!("manifest ditandatangani {ALG}: {} byte tanda tangan, sha256 manifest {}", n, sha256_hex(&manifest));
            Ok(true)
        }
        Some("verify-manifest") => {
            let pk = public_raw_from_pem(&std::fs::read_to_string(arg(&a, 2)?)?)?;
            let manifest = std::fs::read(arg(&a, 3)?)?;
            let sig = base64::engine::general_purpose::STANDARD.decode(std::fs::read_to_string(arg(&a, 4)?)?.trim())?;
            let sig_ok = verify_sig(&pk, &manifest, &sig);
            println!("algoritma        : {ALG}");
            println!("sidik jari kunci : sha256:{}", sha256_hex(&pk));
            println!("tanda tangan     : {}", if sig_ok { "VALID" } else { "TIDAK VALID" });
            let root = PathBuf::from(a.get(5).map(String::as_str).unwrap_or("."));
            let (mut ok, mut bad) = (0, vec![]);
            for line in String::from_utf8(manifest)?.lines().filter(|l| !l.is_empty()) {
                let (h, f) = line.split_once("  ").context("format baris manifest")?;
                match std::fs::read(root.join(f)) {
                    Ok(d) if sha256_hex(&d) == h => ok += 1,
                    _ => bad.push(f.to_string()),
                }
            }
            println!("berkas cocok     : {ok}");
            println!("berkas berbeda   : {}", bad.len());
            for b in &bad {
                println!("  - {b}");
            }
            if !sig_ok {
                bail!("tanda tangan manifest tidak valid");
            }
            Ok(bad.is_empty())
        }
        _ => {
            eprintln!("pemakaian: gapura-ledger verify|tamper|sign-manifest|verify-manifest ...");
            Ok(false)
        }
    }
}
