//! Identity assertion signed by the gateway (ES256) and verified by services.
//! Sent as `x-gapura-assertion`, mirrored by `x-gapura-principal` / `x-gapura-session`.

use std::path::Path;

use anyhow::{Context, Result, bail};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

pub const H_ASSERTION: &str = "x-gapura-assertion";
pub const H_PRINCIPAL: &str = "x-gapura-principal";
pub const H_SESSION: &str = "x-gapura-session";
pub const H_SCENARIO: &str = "x-gapura-scenario";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assertion {
    /// Cedar principal UID, e.g. `Gapura::Customer::"sari"`.
    pub sub: String,
    /// Plain username, used for RLS (`app.principal_id`).
    pub user: String,
    pub sid: String,
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub scn: Option<String>,
    #[serde(default)]
    pub trace: Option<String>,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
}

pub struct Signer(EncodingKey);
pub struct Verifier(DecodingKey, Validation);

impl Signer {
    pub fn from_pem_file(p: &Path) -> Result<Self> {
        let pem = std::fs::read(p).with_context(|| format!("read {}", p.display()))?;
        Ok(Self(EncodingKey::from_ec_pem(&pem)?))
    }
    pub fn sign(&self, a: &Assertion) -> Result<String> {
        Ok(jsonwebtoken::encode(&Header::new(Algorithm::ES256), a, &self.0)?)
    }
}

impl Verifier {
    pub fn from_pem_file(p: &Path, aud: &str) -> Result<Self> {
        let pem = std::fs::read(p).with_context(|| format!("read {}", p.display()))?;
        let mut v = Validation::new(Algorithm::ES256);
        v.set_audience(&[aud]);
        v.leeway = 5;
        v.set_required_spec_claims(&["exp", "aud"]);
        Ok(Self(DecodingKey::from_ec_pem(&pem)?, v))
    }

    /// Verify the assertion and that the mirrored headers match it.
    pub fn verify(&self, headers: &axum::http::HeaderMap) -> Result<Assertion> {
        let tok = headers.get(H_ASSERTION).and_then(|v| v.to_str().ok()).context("missing assertion")?;
        let a = jsonwebtoken::decode::<Assertion>(tok, &self.0, &self.1)?.claims;
        let p = headers.get(H_PRINCIPAL).and_then(|v| v.to_str().ok()).unwrap_or_default();
        let s = headers.get(H_SESSION).and_then(|v| v.to_str().ok()).unwrap_or_default();
        if p != a.sub || s != a.sid {
            bail!("identity headers do not match assertion");
        }
        Ok(a)
    }
}
