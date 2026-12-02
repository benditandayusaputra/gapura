//! TLS helpers: hybrid post-quantum providers, reloading SVID key pairs, mTLS configs.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use arc_swap::ArcSwap;
use rustls::client::ResolvesClientCert;
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::{ClientHello, ResolvesServerCert, WebPkiClientVerifier};
use rustls::sign::CertifiedKey;
use rustls::{ClientConfig, RootCertStore, ServerConfig, SignatureScheme};

pub const GROUP_HYBRID: &str = "X25519MLKEM768";

/// Install aws-lc-rs as the process default provider (needed when several are linked).
pub fn install_default_provider() {
    let _ = aws_lc_rs::default_provider().install_default();
}

pub fn provider_hybrid_only() -> Arc<CryptoProvider> {
    let mut p = aws_lc_rs::default_provider();
    p.kx_groups = vec![aws_lc_rs::kx_group::X25519MLKEM768];
    Arc::new(p)
}

/// Browser-facing hosts: hybrid preferred, classic X25519 kept for compatibility.
pub fn provider_hybrid_then_classic() -> Arc<CryptoProvider> {
    let mut p = aws_lc_rs::default_provider();
    p.kx_groups = vec![aws_lc_rs::kx_group::X25519MLKEM768, aws_lc_rs::kx_group::X25519];
    Arc::new(p)
}

/// Benchmark baseline profile only.
pub fn provider_classic_only() -> Arc<CryptoProvider> {
    let mut p = aws_lc_rs::default_provider();
    p.kx_groups = vec![aws_lc_rs::kx_group::X25519];
    Arc::new(p)
}

pub fn load_certs(path: &Path) -> Result<Vec<CertificateDer<'static>>> {
    CertificateDer::pem_file_iter(path)
        .with_context(|| format!("read certs {}", path.display()))?
        .collect::<Result<Vec<_>, _>>()
        .with_context(|| format!("parse certs {}", path.display()))
}

pub fn load_key(path: &Path) -> Result<PrivateKeyDer<'static>> {
    PrivateKeyDer::from_pem_file(path).with_context(|| format!("read key {}", path.display()))
}

pub fn root_store(ca: &Path) -> Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    for c in load_certs(ca)? {
        roots.add(c)?;
    }
    Ok(roots)
}

/// A certificate/key pair re-read from disk when the files change (SVID rotation).
#[derive(Debug)]
pub struct ReloadingKey {
    cert: PathBuf,
    key: PathBuf,
    stamp: ArcSwap<Option<SystemTime>>,
    current: ArcSwap<CertifiedKey>,
}

impl ReloadingKey {
    pub fn new(cert: impl Into<PathBuf>, key: impl Into<PathBuf>) -> Result<Arc<Self>> {
        let cert = cert.into();
        let key = key.into();
        let ck = Self::load(&cert, &key)?;
        let rk = Arc::new(Self {
            stamp: ArcSwap::from_pointee(mtime(&cert)),
            current: ArcSwap::from_pointee(ck),
            cert,
            key,
        });
        let weak = Arc::downgrade(&rk);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                let Some(rk) = weak.upgrade() else { break };
                rk.reload_if_changed();
            }
        });
        Ok(rk)
    }

    /// For a dir laid out by pki-tool: <dir>/<name>.crt and <dir>/<name>.key
    pub fn svid(dir: &Path, name: &str) -> Result<Arc<Self>> {
        Self::new(dir.join(format!("{name}.crt")), dir.join(format!("{name}.key")))
    }

    fn load(cert: &Path, key: &Path) -> Result<CertifiedKey> {
        let certs = load_certs(cert)?;
        let key = load_key(key)?;
        let signing = aws_lc_rs::default_provider()
            .key_provider
            .load_private_key(key)
            .context("load private key")?;
        Ok(CertifiedKey::new(certs, signing))
    }

    fn reload_if_changed(&self) {
        let now = mtime(&self.cert);
        if now != **self.stamp.load() {
            match Self::load(&self.cert, &self.key) {
                Ok(ck) => {
                    self.current.store(Arc::new(ck));
                    self.stamp.store(Arc::new(now));
                    tracing::info!(cert = %self.cert.display(), "svid reloaded");
                }
                Err(e) => tracing::warn!("svid reload failed: {e:#}"),
            }
        }
    }

    pub fn certified(&self) -> Arc<CertifiedKey> {
        self.current.load_full()
    }
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl ResolvesServerCert for ReloadingKey {
    fn resolve(&self, _hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        Some(self.certified())
    }
}

impl ResolvesClientCert for ReloadingKey {
    fn resolve(&self, _hints: &[&[u8]], _schemes: &[SignatureScheme]) -> Option<Arc<CertifiedKey>> {
        Some(self.certified())
    }
    fn has_certs(&self) -> bool {
        true
    }
}

fn alpn() -> Vec<Vec<u8>> {
    vec![b"h2".to_vec(), b"http/1.1".to_vec()]
}

/// Server side of an internal hop: TLS 1.3, hybrid only, client certificate required.
pub fn mtls_server_config(key: Arc<ReloadingKey>, ca: &Path) -> Result<Arc<ServerConfig>> {
    let provider = provider_hybrid_only();
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(root_store(ca)?), provider.clone())
        .build()?;
    let mut cfg = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_cert_resolver(key);
    cfg.alpn_protocols = alpn();
    Ok(Arc::new(cfg))
}

/// Public listener config with a given provider (group policy) and server key.
pub fn public_server_config(key: Arc<ReloadingKey>, provider: Arc<CryptoProvider>) -> Result<Arc<ServerConfig>> {
    let mut cfg = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_no_client_auth()
        .with_cert_resolver(key);
    cfg.alpn_protocols = alpn();
    Ok(Arc::new(cfg))
}

/// Client side of an internal hop: TLS 1.3, hybrid only, presents our SVID.
pub fn mtls_client_config(key: Arc<ReloadingKey>, ca: &Path) -> Result<ClientConfig> {
    let mut cfg = ClientConfig::builder_with_provider(provider_hybrid_only())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(root_store(ca)?)
        .with_client_cert_resolver(key);
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(cfg)
}

/// reqwest client for internal mTLS calls.
pub fn mtls_http_client(key: Arc<ReloadingKey>, ca: &Path) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .use_preconfigured_tls(mtls_client_config(key, ca)?)
        .pool_idle_timeout(Duration::from_secs(60))
        .pool_max_idle_per_host(256)
        .timeout(Duration::from_secs(30))
        .build()?)
}

/// SPIFFE ID (URI SAN starting with spiffe://) of a DER certificate.
pub fn spiffe_id(cert: &CertificateDer<'_>) -> Option<String> {
    let (_, parsed) = x509_parser::parse_x509_certificate(cert.as_ref()).ok()?;
    let san = parsed.subject_alternative_name().ok()??;
    san.value.general_names.iter().find_map(|g| match g {
        x509_parser::extensions::GeneralName::URI(u) if u.starts_with("spiffe://") => Some(u.to_string()),
        _ => None,
    })
}

pub fn spiffe(name: &str) -> String {
    format!("spiffe://nusaniaga.local/{name}")
}
