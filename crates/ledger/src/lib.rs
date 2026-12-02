//! Audit ledger: hash chain in SQLite, every block signed with ML-DSA-65 (FIPS 204, aws-lc-rs).
//!
//! payload_hash = SHA-256(payload)
//! block_hash   = SHA-256(seq_be8 || ts || prev_hash || payload_hash)
//! signature    = ML-DSA-65(block_hash)

use std::path::Path;

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::encoding::AsDer;
use aws_lc_rs::signature::{KeyPair, ML_DSA_65, ML_DSA_65_SIGNING, PqdsaKeyPair, UnparsedPublicKey};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub const ALG: &str = "ML-DSA-65";
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub fn sha256_hex(b: &[u8]) -> String {
    hex::encode(digest(&SHA256, b))
}

pub fn block_hash(seq: i64, ts: &str, prev: &str, payload_hash: &str) -> String {
    let mut m = Vec::with_capacity(8 + ts.len() + 128);
    m.extend_from_slice(&seq.to_be_bytes());
    m.extend_from_slice(ts.as_bytes());
    m.extend_from_slice(prev.as_bytes());
    m.extend_from_slice(payload_hash.as_bytes());
    sha256_hex(&m)
}

pub struct Keys {
    pub pair: PqdsaKeyPair,
}

impl Keys {
    /// Load the PKCS#8 private key, or create it (and the public key files) on first start.
    pub fn load_or_create(dir: &Path) -> Result<Self> {
        let p = dir.join("ledger_mldsa65.pk8");
        let pair = if p.exists() {
            PqdsaKeyPair::from_pkcs8(&ML_DSA_65_SIGNING, &std::fs::read(&p)?).map_err(|e| anyhow::anyhow!("key: {e:?}"))?
        } else {
            let k = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING).map_err(|_| anyhow::anyhow!("keygen"))?;
            std::fs::create_dir_all(dir)?;
            std::fs::write(&p, k.to_pkcs8().map_err(|_| anyhow::anyhow!("pkcs8"))?.as_ref())?;
            k
        };
        let keys = Self { pair };
        std::fs::write(dir.join("ledger_mldsa65.pub"), keys.public_pem()?)?;
        std::fs::write(dir.join("ledger_mldsa65.pub.raw"), keys.public_raw())?;
        Ok(keys)
    }

    pub fn public_raw(&self) -> Vec<u8> {
        self.pair.public_key().as_ref().to_vec()
    }

    /// SubjectPublicKeyInfo PEM (readable by OpenSSL 3.5).
    pub fn public_pem(&self) -> Result<String> {
        let der = self.pair.public_key().as_der().map_err(|_| anyhow::anyhow!("spki"))?;
        Ok(pem("PUBLIC KEY", der.as_ref()))
    }

    pub fn fingerprint(&self) -> String {
        sha256_hex(&self.public_raw())
    }

    pub fn sign(&self, msg: &[u8]) -> Result<Vec<u8>> {
        let mut sig = vec![0u8; ML_DSA_65_SIGNING.signature_len()];
        let n = self.pair.sign(msg, &mut sig).map_err(|_| anyhow::anyhow!("sign"))?;
        sig.truncate(n);
        Ok(sig)
    }
}

pub fn verify_sig(public_raw: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    UnparsedPublicKey::new(&ML_DSA_65, public_raw).verify(msg, sig).is_ok()
}

pub fn pem(label: &str, der: &[u8]) -> String {
    let b = STANDARD.encode(der);
    let lines: Vec<&str> = b.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap()).collect();
    format!("-----BEGIN {label}-----\n{}\n-----END {label}-----\n", lines.join("\n"))
}

/// Read raw ML-DSA-65 public key bytes from the SPKI PEM written above.
pub fn public_raw_from_pem(pem_text: &str) -> Result<Vec<u8>> {
    let b64: String = pem_text.lines().filter(|l| !l.starts_with("-----")).collect();
    let der = STANDARD.decode(b64.trim()).context("pem base64")?;
    let len = 1952; // ML-DSA-65 public key size (FIPS 204)
    if der.len() < len {
        bail!("spki too short");
    }
    Ok(der[der.len() - len..].to_vec())
}

pub struct Ledger {
    pub db: Connection,
}

#[derive(Debug, Clone)]
pub struct Verification {
    pub ok: bool,
    pub blocks: i64,
    pub first_bad: Option<i64>,
    pub reason: Option<String>,
}

impl Verification {
    pub fn to_json(&self) -> Value {
        json!({"ok": self.ok, "blocks": self.blocks, "first_bad": self.first_bad, "reason": self.reason})
    }
}

impl Ledger {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS blocks (
               seq INTEGER PRIMARY KEY, ts TEXT NOT NULL, prev_hash TEXT NOT NULL,
               payload_hash TEXT NOT NULL, payload TEXT NOT NULL, signature BLOB NOT NULL);",
        )?;
        Ok(Self { db })
    }

    pub fn head(&self) -> Result<(i64, String)> {
        let r: Option<(i64, String, String, String)> = self
            .db
            .query_row("SELECT seq, ts, prev_hash, payload_hash FROM blocks ORDER BY seq DESC LIMIT 1", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .optional()?;
        Ok(match r {
            Some((seq, ts, prev, ph)) => (seq, block_hash(seq, &ts, &prev, &ph)),
            None => (0, GENESIS.to_string()),
        })
    }

    pub fn append(&self, keys: &Keys, ts: &str, payload: &str) -> Result<(i64, String)> {
        let (last, prev) = self.head()?;
        let seq = last + 1;
        let ph = sha256_hex(payload.as_bytes());
        let bh = block_hash(seq, ts, &prev, &ph);
        let sig = keys.sign(bh.as_bytes())?;
        self.db.execute(
            "INSERT INTO blocks (seq, ts, prev_hash, payload_hash, payload, signature) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![seq, ts, prev, ph, payload, sig],
        )?;
        Ok((seq, bh))
    }

    pub fn verify(&self, public_raw: &[u8]) -> Result<Verification> {
        let mut stmt = self.db.prepare("SELECT seq, ts, prev_hash, payload_hash, payload, signature FROM blocks ORDER BY seq")?;
        let mut rows = stmt.query([])?;
        let mut prev = GENESIS.to_string();
        let mut n = 0;
        while let Some(r) = rows.next()? {
            let (seq, ts, p, ph, payload, sig): (i64, String, String, String, String, Vec<u8>) =
                (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?);
            n += 1;
            let fail = |why: &str| Verification { ok: false, blocks: 0, first_bad: Some(seq), reason: Some(why.to_string()) };
            if p != prev {
                return Ok(Verification { blocks: self.count()?, ..fail("prev_hash tidak cocok dengan blok sebelumnya") });
            }
            if sha256_hex(payload.as_bytes()) != ph {
                return Ok(Verification { blocks: self.count()?, ..fail("hash isi tidak cocok: payload diubah setelah ditandatangani") });
            }
            let bh = block_hash(seq, &ts, &p, &ph);
            if !verify_sig(public_raw, bh.as_bytes(), &sig) {
                return Ok(Verification { blocks: self.count()?, ..fail("tanda tangan ML-DSA-65 tidak valid") });
            }
            prev = bh;
        }
        Ok(Verification { ok: true, blocks: n, first_bad: None, reason: None })
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM blocks", [], |r| r.get(0))?)
    }

    pub fn blocks(&self, limit: i64) -> Result<Vec<Value>> {
        let mut stmt = self.db.prepare(
            "SELECT seq, ts, prev_hash, payload_hash, payload, length(signature) FROM blocks ORDER BY seq DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], |r| {
            let seq: i64 = r.get(0)?;
            let ts: String = r.get(1)?;
            let prev: String = r.get(2)?;
            let ph: String = r.get(3)?;
            let payload: String = r.get(4)?;
            Ok(json!({"seq": seq, "ts": ts, "prev_hash": prev, "payload_hash": ph,
                "block_hash": block_hash(seq, &ts, &prev, &ph),
                "payload": serde_json::from_str::<Value>(&payload).unwrap_or(json!(payload)),
                "signature_len": r.get::<_, i64>(5)?}))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// S10 demo: change a stored payload in place (no re-signing), as an attacker would.
    pub fn tamper(&self, seq: Option<i64>) -> Result<i64> {
        let target: i64 = match seq {
            Some(s) => s,
            None => self
                .db
                .query_row("SELECT seq FROM blocks WHERE payload LIKE '%\"decision\":\"deny\"%' ORDER BY seq DESC LIMIT 1", [], |r| r.get(0))
                .optional()?
                .context("tidak ada blok keputusan deny untuk dirusak")?,
        };
        let n = self.db.execute(
            "UPDATE blocks SET payload = replace(payload, '\"decision\":\"deny\"', '\"decision\":\"allow\"') WHERE seq = ?1",
            [target],
        )?;
        if n == 0 {
            bail!("blok {target} tidak ada");
        }
        Ok(target)
    }

    pub fn reset(&self) -> Result<()> {
        self.db.execute("DELETE FROM blocks", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ledger-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn chain_verifies_and_detects_tamper() {
        let d = tmp();
        let keys = Keys::load_or_create(&d).unwrap();
        let l = Ledger::open(&d.join("l.db")).unwrap();
        for i in 0..5 {
            let p = json!({"i": i, "decision": if i == 2 { "deny" } else { "allow" }}).to_string();
            l.append(&keys, &format!("2026-12-05T10:00:0{i}+07:00"), &p).unwrap();
        }
        assert!(l.verify(&keys.public_raw()).unwrap().ok);
        assert_eq!(l.tamper(None).unwrap(), 3);
        let v = l.verify(&keys.public_raw()).unwrap();
        assert!(!v.ok);
        assert_eq!(v.first_bad, Some(3));
        assert_eq!(v.blocks, 5);
    }

    /// Independent implementation (fips204 crate, pure Rust) accepts aws-lc-rs signatures,
    /// and rejects a modified message.
    #[test]
    fn cross_check_with_fips204() {
        use fips204::ml_dsa_65;
        use fips204::traits::{SerDes, Verifier};
        let d = tmp();
        let keys = Keys::load_or_create(&d).unwrap();
        let msg = b"GAPURA ledger block hash";
        let sig = keys.sign(msg).unwrap();
        assert_eq!(sig.len(), 3309);
        let pk = ml_dsa_65::PublicKey::try_from_bytes(keys.public_raw().try_into().unwrap()).unwrap();
        let sig_arr: [u8; 3309] = sig.clone().try_into().unwrap();
        assert!(pk.verify(msg, &sig_arr, &[]));
        assert!(!pk.verify(b"GAPURA ledger block hasH", &sig_arr, &[]));
        // PEM round trip
        let raw = public_raw_from_pem(&keys.public_pem().unwrap()).unwrap();
        assert_eq!(raw, keys.public_raw());
    }
}
