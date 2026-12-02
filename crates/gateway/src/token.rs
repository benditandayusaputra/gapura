//! Local JWT verification (cached JWKS, pinned ES256) and DPoP proof verification (RFC 9449).

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use dashmap::DashMap;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;

pub fn sha256_b64(data: &[u8]) -> String {
    B64.encode(aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, data))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cnf {
    pub jkt: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RealmAccess {
    #[serde(default)]
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Claims {
    pub sub: String,
    #[serde(default)]
    pub sid: Option<String>,
    pub iat: i64,
    pub exp: i64,
    #[serde(default)]
    pub auth_time: Option<i64>,
    #[serde(default)]
    pub preferred_username: Option<String>,
    #[serde(default)]
    pub realm_access: RealmAccess,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub department: Option<String>,
    #[serde(default)]
    pub cnf: Option<Cnf>,
    #[serde(default)]
    pub azp: Option<String>,
}

pub const ROLES: &[&str] = &["customer", "cs-agent", "hr-staff", "data-analyst", "approver", "soc-analyst"];

impl Claims {
    pub fn username(&self) -> &str {
        self.preferred_username.as_deref().unwrap_or(&self.sub)
    }
    pub fn roles(&self) -> Vec<String> {
        self.realm_access.roles.iter().filter(|r| ROLES.contains(&r.as_str())).cloned().collect()
    }
    pub fn is_customer(&self) -> bool {
        self.realm_access.roles.iter().any(|r| r == "customer")
    }
    pub fn principal_type(&self) -> &'static str {
        if self.is_customer() { "Customer" } else { "Employee" }
    }
    pub fn principal_uid(&self) -> String {
        format!("{}::\"{}\"", self.principal_type(), self.username())
    }
    pub fn session(&self) -> String {
        self.sid.clone().unwrap_or_else(|| format!("sub:{}", self.sub))
    }
}

pub struct Jwks {
    url: String,
    validation: Validation,
    keys: RwLock<HashMap<String, DecodingKey>>,
    last_fetch: RwLock<Option<Instant>>,
    http: reqwest::Client,
}

impl Jwks {
    pub fn new(url: String, issuer: &str, audience: &str) -> Self {
        let mut v = Validation::new(Algorithm::ES256);
        v.algorithms = vec![Algorithm::ES256];
        v.set_issuer(&[issuer]);
        v.set_audience(&[audience]);
        v.leeway = 5;
        v.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        Self {
            url,
            validation: v,
            keys: RwLock::new(HashMap::new()),
            last_fetch: RwLock::new(None),
            http: reqwest::Client::builder().timeout(Duration::from_secs(5)).build().expect("client"),
        }
    }

    pub async fn refresh(&self) -> Result<usize> {
        *self.last_fetch.write().unwrap() = Some(Instant::now());
        let set: JwkSet = self.http.get(&self.url).send().await?.error_for_status()?.json().await?;
        let mut map = HashMap::new();
        for k in &set.keys {
            if let (Some(kid), Ok(dk)) = (k.common.key_id.clone(), DecodingKey::from_jwk(k)) {
                map.insert(kid, dk);
            }
        }
        let n = map.len();
        *self.keys.write().unwrap() = map;
        Ok(n)
    }

    pub async fn verify(&self, token: &str) -> Result<Claims> {
        let header = jsonwebtoken::decode_header(token).context("token header")?;
        let kid = header.kid.context("token without kid")?;
        if !self.keys.read().unwrap().contains_key(&kid) {
            let recent = self.last_fetch.read().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(10));
            if !recent {
                let _ = self.refresh().await;
            }
        }
        let key = self.keys.read().unwrap().get(&kid).cloned().context("unknown signing key")?;
        Ok(jsonwebtoken::decode::<Claims>(token, &key, &self.validation)?.claims)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DpopError {
    Missing,
    Invalid,
    KeyMismatch,
    Replay,
}

impl DpopError {
    pub fn code(self) -> &'static str {
        match self {
            DpopError::Missing => "dpop_missing",
            DpopError::Invalid => "dpop_invalid",
            DpopError::KeyMismatch => "dpop_key_mismatch",
            DpopError::Replay => "dpop_replay",
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            DpopError::Missing => "bukti DPoP tidak ada (token terikat DPoP)",
            DpopError::Invalid => "bukti DPoP tidak valid",
            DpopError::KeyMismatch => "kunci bukti DPoP tidak cocok dengan cnf.jkt token",
            DpopError::Replay => "jti bukti DPoP sudah pernah dipakai (replay)",
        }
    }
}

#[derive(Deserialize)]
struct ProofClaims {
    jti: String,
    htm: String,
    htu: String,
    iat: i64,
    #[serde(default)]
    ath: Option<String>,
}

#[derive(Default)]
pub struct JtiCache(DashMap<String, i64>);

impl JtiCache {
    pub fn sweep(&self, now: i64) {
        self.0.retain(|_, exp| *exp > now);
    }
    pub fn clear(&self) {
        self.0.clear();
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// RFC 7638 thumbprint of an EC P-256 JWK.
pub fn jwk_thumbprint(x: &str, y: &str) -> String {
    sha256_b64(format!(r#"{{"crv":"P-256","kty":"EC","x":"{x}","y":"{y}"}}"#).as_bytes())
}

/// Verify a DPoP proof; returns the thumbprint of the proof key.
pub fn verify_proof(
    proof: Option<&str>,
    method: &str,
    htu: &str,
    access_token: &str,
    expected_jkt: Option<&str>,
    jti: &JtiCache,
    now: i64,
) -> Result<String, (DpopError, Option<String>)> {
    let proof = proof.ok_or((DpopError::Missing, None))?;
    let header = jsonwebtoken::decode_header(proof).map_err(|_| (DpopError::Invalid, None))?;
    if header.typ.as_deref() != Some("dpop+jwt") || header.alg != Algorithm::ES256 {
        return Err((DpopError::Invalid, None));
    }
    let jwk = header.jwk.ok_or((DpopError::Invalid, None))?;
    let (x, y) = match &jwk.algorithm {
        jsonwebtoken::jwk::AlgorithmParameters::EllipticCurve(ec) => (ec.x.clone(), ec.y.clone()),
        _ => return Err((DpopError::Invalid, None)),
    };
    let thumb = jwk_thumbprint(&x, &y);
    let key = DecodingKey::from_ec_components(&x, &y).map_err(|_| (DpopError::Invalid, Some(thumb.clone())))?;
    let mut v = Validation::new(Algorithm::ES256);
    v.validate_exp = false;
    v.required_spec_claims.clear();
    let c = jsonwebtoken::decode::<ProofClaims>(proof, &key, &v)
        .map_err(|_| (DpopError::Invalid, Some(thumb.clone())))?
        .claims;
    let bad = |e| Err((e, Some(thumb.clone())));
    if !c.htm.eq_ignore_ascii_case(method) || c.htu != htu || (now - c.iat).abs() > 60 {
        return bad(DpopError::Invalid);
    }
    if c.ath.as_deref() != Some(&sha256_b64(access_token.as_bytes())) {
        return bad(DpopError::Invalid);
    }
    if expected_jkt != Some(thumb.as_str()) {
        return bad(DpopError::KeyMismatch);
    }
    if jti.0.insert(c.jti, now + 300).is_some() {
        return bad(DpopError::Replay);
    }
    Ok(thumb)
}
