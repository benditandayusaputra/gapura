//! pki-tool: GAPURA Internal CA, demo browser CA, SVIDs (1 h TTL) and signing keys.
//!
//! pki-tool init   <out>            create everything missing, then issue SVIDs
//! pki-tool rotate <out> <seconds>  re-issue SVIDs forever (rotation simulation)

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
    PKCS_ECDSA_P256_SHA256, SanType,
};
use time::{Duration, OffsetDateTime};

/// Workloads that receive an SVID (spiffe://nusaniaga.local/<name>).
const WORKLOADS: &[&str] = &[
    "gateway", "svc-order", "svc-customer", "svc-hr", "console-api", "soar", "ledger", "vector", "postgres",
];

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("init") => {
            let out = PathBuf::from(args.get(2).context("out dir")?);
            init(&out)?;
            issue_svids(&out)
        }
        Some("rotate") => {
            let out = PathBuf::from(args.get(2).context("out dir")?);
            let every: u64 = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(1200);
            loop {
                issue_svids(&out)?;
                println!("{} svid rotated, next in {every} s", OffsetDateTime::now_utc());
                std::thread::sleep(std::time::Duration::from_secs(every));
            }
        }
        _ => bail!("usage: pki-tool init|rotate <out> [seconds]"),
    }
}

fn write(p: &Path, data: &str) -> Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, p)?;
    Ok(())
}

fn ca_params(cn: &str, years: i64) -> Result<CertificateParams> {
    let mut p = CertificateParams::new(Vec::<String>::new())?;
    p.distinguished_name.push(DnType::CommonName, cn);
    p.distinguished_name.push(DnType::OrganizationName, "GAPURA Prototipe (demo lokal)");
    p.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign, KeyUsagePurpose::DigitalSignature];
    p.not_before = OffsetDateTime::now_utc() - Duration::hours(1);
    p.not_after = OffsetDateTime::now_utc() + Duration::days(365 * years);
    Ok(p)
}

fn ensure_ca(dir: &Path, name: &str, cn: &str) -> Result<()> {
    let crt = dir.join(format!("{name}.crt"));
    if crt.exists() {
        return Ok(());
    }
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let cert = ca_params(cn, 2)?.self_signed(&key)?;
    write(&dir.join(format!("{name}.key")), &key.serialize_pem())?;
    write(&crt, &cert.pem())?;
    println!("created {cn}");
    Ok(())
}

fn load_issuer(dir: &Path, name: &str) -> Result<Issuer<'static, KeyPair>> {
    let key = KeyPair::from_pem(&fs::read_to_string(dir.join(format!("{name}.key")))?)?;
    let pem = fs::read_to_string(dir.join(format!("{name}.crt")))?;
    Ok(Issuer::from_ca_cert_pem(&pem, key)?)
}

fn leaf(dns: Vec<String>, uri: Option<String>, cn: &str, ttl: Duration) -> Result<CertificateParams> {
    let mut p = CertificateParams::new(dns)?;
    p.distinguished_name.push(DnType::CommonName, cn);
    if let Some(u) = uri {
        p.subject_alt_names.push(SanType::URI(u.try_into()?));
    }
    p.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth, ExtendedKeyUsagePurpose::ClientAuth];
    p.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    // Python 3.13+ (VERIFY_X509_STRICT) requires AKI on leaves.
    p.use_authority_key_identifier_extension = true;
    p.not_before = OffsetDateTime::now_utc() - Duration::minutes(5);
    p.not_after = OffsetDateTime::now_utc() + ttl;
    Ok(p)
}

fn init(out: &Path) -> Result<()> {
    let pki = out.join("pki");
    ensure_ca(&pki, "ca", "GAPURA Internal CA")?;
    ensure_ca(&pki, "browser-ca", "GAPURA Demo Browser CA")?;

    // Browser-facing leaf (replaces mkcert, trust only if the user installs browser-ca.crt).
    let web = pki.join("web.crt");
    if !web.exists() {
        let issuer = load_issuer(&pki, "browser-ca")?;
        let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
        let d = std::env::var("GAPURA_DOMAIN").unwrap_or_else(|_| "gapura.localhost".into());
        let names = vec![format!("*.{d}"), d.clone(), "phish.localhost".into()];
        let cert = leaf(names, None, &d, Duration::days(360))?.signed_by(&key, &issuer)?;
        write(&pki.join("web.key"), &key.serialize_pem())?;
        write(&web, &format!("{}{}", cert.pem(), fs::read_to_string(pki.join("browser-ca.crt"))?))?;
        println!("created web certificate for *.{d}");
    }

    // Signing keys: gateway identity assertions, SOAR CAEP SETs.
    for k in ["gateway-assert", "soar-caep"] {
        let p = out.join("keys").join(format!("{k}.key"));
        if !p.exists() {
            let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
            write(&p, &key.serialize_pem())?;
            write(&out.join("keys").join(format!("{k}.pub")), &key.public_key_pem())?;
            println!("created key {k}");
        }
    }
    Ok(())
}

fn issue_svids(out: &Path) -> Result<()> {
    let pki = out.join("pki");
    let issuer = load_issuer(&pki, "ca")?;
    for w in WORKLOADS {
        // One directory per workload: a container only ever sees its own key.
        let svid = out.join("svid").join(w);
        fs::create_dir_all(&svid)?;
        fs::copy(pki.join("ca.crt"), svid.join("ca.crt"))?;
        let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
        let uri = format!("spiffe://nusaniaga.local/{w}");
        // shortcut: Vector cannot hot-reload TLS files, so its SVID lives 24 h (spiffe-helper in production).
        let ttl = if *w == "vector" { Duration::hours(24) } else { Duration::hours(1) };
        let cert = leaf(vec![w.to_string()], Some(uri), w, ttl)?.signed_by(&key, &issuer)?;
        // Key first: reloaders watch the certificate file.
        write(&svid.join(format!("{w}.key")), &key.serialize_pem())?;
        write(&svid.join(format!("{w}.crt")), &cert.pem())?;
    }
    println!("issued {} SVIDs (TTL 1 h)", WORKLOADS.len());
    Ok(())
}
