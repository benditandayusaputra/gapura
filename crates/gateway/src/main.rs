//! GAPURA Gateway: the Policy Enforcement Point.
//!
//! Public listener :443 (TLS 1.3, group policy per SNI). Internal listener on the Z5 address
//! (CAEP receiver, metrics, signals, quarantine). See docs/SPEC_TEKNIS.md section 4.

mod authz;
mod risk;
mod token;

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use common::event::{Emitter, emitter_from_env, now_ms, trace_id};
use common::ident::{Assertion, H_ASSERTION, H_PRINCIPAL, H_SCENARIO, H_SESSION, Signer};
use common::server::{ConnInfo, Hooks, serve_plain, serve_tls};
use common::tls::{self, ReloadingKey};
use dashmap::DashMap;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde_json::{Value, json};
use tokio::net::TcpListener;

use authz::{Ask, Outcome, Pdp};
use risk::{Posture, RiskEngine};
use token::{DpopError, JtiCache, Jwks};

const API_HOST: &str = "api.gapura.localhost";
const NIAGA_ORIGIN: &str = "https://niaga.gapura.localhost";
const ISSUER: &str = "https://auth.gapura.localhost/realms/nusaniaga";
const SESSION_REVOKED: &str = "https://schemas.openid.net/secevent/caep/event-type/session-revoked";

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Profile {
    Gapura,
    Baseline,
}

struct Gw {
    emitter: Emitter,
    jwks: Jwks,
    jti: JtiCache,
    risk: RiskEngine,
    pdp: Pdp,
    signer: Signer,
    caep_key: DecodingKey,
    upstream: reqwest::Client,
    plain: reqwest::Client,
    wazuh: reqwest::Client,
    services: HashMap<&'static str, String>,
    keycloak: String,
    wazuh_url: String,
    revoked: DashMap<String, i64>,
    stepup: DashMap<String, i64>,
    quarantined: DashMap<String, Value>,
    principals: DashMap<String, String>,
    meta: DashMap<String, Value>,
    rate: DashMap<String, (i64, u32)>,
    profile: RwLock<Profile>,
    bench_enabled: bool,
    ioc_file: PathBuf,
    counters: DashMap<String, AtomicU64>,
    stage_sum: DashMap<&'static str, (AtomicU64, AtomicU64)>,
    rate_ip: u32,
    rate_session: u32,
}

type G = Arc<Gw>;

#[tokio::main]
async fn main() -> Result<()> {
    tls::install_default_provider();
    tracing_subscriber::fmt().with_env_filter(env("RUST_LOG", "info")).init();

    let svid_dir = PathBuf::from(env("GAPURA_SVID_DIR", "/run/svid"));
    let ca = svid_dir.join("ca.crt");
    let svid = ReloadingKey::svid(&svid_dir, "gateway")?;
    let upstream = tls::mtls_http_client(svid.clone(), &ca)?;
    let emitter = emitter_from_env("gateway", Some(upstream.clone()));
    let web_key = ReloadingKey::new(env("GATEWAY_WEB_CERT", "/run/pki/web.crt"), env("GATEWAY_WEB_KEY", "/run/pki/web.key"))?;

    let kc = env("KC_INTERNAL", "http://keycloak:8080");
    let caep_pem = std::fs::read(env("CAEP_PUB", "/run/keys/soar-caep.pub"))?;
    let wazuh_ca = PathBuf::from(env("WAZUH_CA", "/run/wazuh/root-ca.pem"));
    let wazuh = if wazuh_ca.exists() {
        let cfg = rustls::ClientConfig::builder_with_provider(tls::provider_hybrid_then_classic())
            .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])?
            .with_root_certificates(tls::root_store(&wazuh_ca)?)
            .with_no_client_auth();
        reqwest::Client::builder().use_preconfigured_tls(cfg).redirect(reqwest::redirect::Policy::none()).build()?
    } else {
        reqwest::Client::new()
    };

    let gw: G = Arc::new(Gw {
        jwks: Jwks::new(format!("{kc}/realms/nusaniaga/protocol/openid-connect/certs"), ISSUER, "gapura-api"),
        jti: JtiCache::default(),
        risk: RiskEngine::default(),
        pdp: Pdp::load(&PathBuf::from(env("POLICY_DIR", "/etc/gapura/policies")))?,
        signer: Signer::from_pem_file(&PathBuf::from(env("GAPURA_ASSERT_KEY", "/run/keys/gateway-assert.key")))?,
        caep_key: DecodingKey::from_ec_pem(&caep_pem)?,
        plain: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build()?,
        upstream: reqwest::Client::builder()
            .use_preconfigured_tls(tls::mtls_client_config(svid.clone(), &ca)?)
            .redirect(reqwest::redirect::Policy::none())
            .pool_max_idle_per_host(256)
            .build()?,
        wazuh,
        services: HashMap::from([
            ("svc-order", env("UP_ORDER", "https://svc-order:8443")),
            ("svc-customer", env("UP_CUSTOMER", "https://svc-customer:8443")),
            ("svc-hr", env("UP_HR", "https://svc-hr:8443")),
            ("console-api", env("UP_CONSOLE", "https://console-api:8443")),
        ]),
        keycloak: kc,
        wazuh_url: env("UP_WAZUH", "https://wazuh-dashboard:5601"),
        revoked: DashMap::new(),
        stepup: DashMap::new(),
        quarantined: DashMap::new(),
        principals: DashMap::new(),
        meta: DashMap::new(),
        rate: DashMap::new(),
        profile: RwLock::new(Profile::Gapura),
        bench_enabled: env("GAPURA_BENCH", "0") == "1",
        ioc_file: PathBuf::from(env("IOC_FILE", "/etc/gapura/threatintel/ioc.json")),
        counters: DashMap::new(),
        stage_sum: DashMap::new(),
        rate_ip: env("RATE_IP", "3000").parse()?,
        rate_session: env("RATE_SESSION", "2000").parse()?,
        emitter,
    });
    tracing::info!("cedar: {} policies loaded, strict validation passed", gw.pdp.policy_count());
    gw.load_ioc();

    // JWKS cache: initial fetch (Keycloak may still be starting) and periodic refresh.
    {
        let gw = gw.clone();
        tokio::spawn(async move {
            loop {
                match gw.jwks.refresh().await {
                    Ok(n) => {
                        tracing::info!("jwks refreshed ({n} keys)");
                        tokio::time::sleep(Duration::from_secs(300)).await;
                    }
                    Err(e) => {
                        tracing::warn!("jwks fetch failed: {e}");
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        });
    }
    {
        let gw = gw.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                gw.jti.sweep(now_ms() / 1000);
            }
        });
    }

    let api_hybrid = tls::public_server_config(web_key.clone(), tls::provider_hybrid_only())?;
    let api_classic = tls::public_server_config(web_key.clone(), tls::provider_classic_only())?;
    let browser = tls::public_server_config(web_key.clone(), tls::provider_hybrid_then_classic())?;
    let picker_gw = gw.clone();
    let picker: common::server::Picker = Arc::new(move |sni: Option<&str>| match sni {
        Some(API_HOST) => Some(if *picker_gw.profile.read().unwrap() == Profile::Baseline {
            api_classic.clone()
        } else {
            api_hybrid.clone()
        }),
        Some(h) if h.ends_with(".gapura.localhost") || h == "phish.localhost" => Some(browser.clone()),
        _ => None,
    });
    let g1 = gw.clone();
    let g2 = gw.clone();
    let hooks = Hooks {
        on_conn: Arc::new(move |c: &ConnInfo| {
            let classic_fallback = c.tls_group != tls::GROUP_HYBRID;
            if *g1.profile.read().unwrap() == Profile::Gapura || classic_fallback {
                g1.emitter.emit(json!({"class":"tls","activity":"handshake",
                    "severity": if classic_fallback { "medium" } else { "info" },
                    "actor":{"ip": c.peer.map(|p| p.ip().to_string())},
                    "resource":{"type":"Host","id": c.sni},
                    "tls":{"version": c.tls_version,"group": c.tls_group},
                    "latency_us":{"tls": c.handshake_us},
                    "detail": if classic_fallback { "koneksi jatuh ke grup klasik (cadangan kompatibilitas)" } else { "" }}));
            }
            g1.count(&format!("tls_group_{}", c.tls_group));
            true
        }),
        on_fail: Arc::new(move |peer, sni, err| {
            g2.count("tls_handshake_failed");
            g2.emitter.emit(json!({"class":"tls","activity":"handshake_failed","severity":"medium",
                "decision":"deny","actor":{"ip": peer.ip().to_string()},"resource":{"type":"Host","id": sni},
                "detail": format!("handshake ditolak: {err}"),
                "attack":{"mitre":"T1040"}}));
        }),
    };

    let public = Router::new().fallback(entry).with_state(gw.clone());
    let internal = Router::new()
        .route("/ssf/v1/events", post(caep_receive))
        .route("/internal/metrics", get(metrics))
        .route("/internal/profile", post(set_profile))
        .route("/internal/signals", post(set_signals))
        .route("/internal/state", get(state))
        .route("/internal/quarantine", post(quarantine))
        .route("/internal/release", post(release))
        .route("/internal/reset", post(reset))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(gw.clone());

    let pub_addr = env("PUBLIC_ADDR", "0.0.0.0:443");
    let int_addr = env("INTERNAL_ADDR", "0.0.0.0:8081");
    tracing::info!("public {pub_addr}, internal {int_addr}, bench_enabled={}", gw.bench_enabled);
    let l1 = TcpListener::bind(&pub_addr).await?;
    let l2 = TcpListener::bind(&int_addr).await?;
    tokio::join!(serve_tls(l1, picker, hooks, public), serve_plain(l2, internal));
    Ok(())
}

impl Gw {
    fn count(&self, k: &str) {
        self.counters.entry(k.to_string()).or_insert_with(|| AtomicU64::new(0)).fetch_add(1, Ordering::Relaxed);
    }

    fn stage(&self, k: &'static str, us: u64) {
        let e = self.stage_sum.entry(k).or_insert_with(|| (AtomicU64::new(0), AtomicU64::new(0)));
        e.0.fetch_add(us, Ordering::Relaxed);
        e.1.fetch_add(1, Ordering::Relaxed);
    }

    fn load_ioc(&self) {
        let ips: Vec<IpAddr> = std::fs::read_to_string(&self.ioc_file)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("indicators").cloned())
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|i| i.get("ip").and_then(Value::as_str).and_then(|s| s.parse().ok()))
            .collect();
        tracing::info!("ioc list loaded: {} entries (simulasi umpan MISP)", ips.len());
        self.risk.set_ioc(ips);
    }
}

// ---------------------------------------------------------------- dispatch

fn host_of(req: &Request) -> String {
    let h = req
        .uri()
        .authority()
        .map(|a| a.as_str().to_string())
        .or_else(|| req.headers().get(header::HOST).and_then(|v| v.to_str().ok()).map(str::to_owned))
        .unwrap_or_default();
    h.split(':').next().unwrap_or_default().to_ascii_lowercase()
}

async fn entry(State(gw): State<G>, req: Request) -> Response {
    let host = host_of(&req);
    let console = gw.services["console-api"].clone();
    match host.as_str() {
        API_HOST => api(gw, req, false).await,
        "konsol.gapura.localhost" if req.uri().path().starts_with("/api/") => api(gw, req, true).await,
        "konsol.gapura.localhost" | "niaga.gapura.localhost" | "phish.localhost" => {
            forward(&gw.upstream, &console, req, HeaderMap::new()).await
        }
        "auth.gapura.localhost" => {
            let mut extra = HeaderMap::new();
            if let Some(ip) = req.extensions().get::<Arc<ConnInfo>>().and_then(|c| c.peer) {
                extra.insert("x-forwarded-for", HeaderValue::from_str(&ip.ip().to_string()).unwrap());
            }
            extra.insert("x-forwarded-proto", HeaderValue::from_static("https"));
            extra.insert("x-forwarded-host", HeaderValue::from_static("auth.gapura.localhost"));
            extra.insert("x-forwarded-port", HeaderValue::from_static("443"));
            let kc = gw.keycloak.clone();
            forward(&gw.plain, &kc, req, extra).await
        }
        "wazuh.gapura.localhost" => {
            let u = gw.wazuh_url.clone();
            forward(&gw.wazuh, &u, req, HeaderMap::new()).await
        }
        _ => (StatusCode::MISDIRECTED_REQUEST, "host tidak dikenal").into_response(),
    }
}

fn is_hop(h: &HeaderName) -> bool {
    matches!(
        h.as_str(),
        "connection" | "keep-alive" | "proxy-connection" | "te" | "trailer" | "transfer-encoding" | "upgrade" | "host"
    )
}

/// Stream a request to `base` and the response back. `extra` headers are added.
async fn forward(client: &reqwest::Client, base: &str, req: Request, extra: HeaderMap) -> Response {
    let (parts, body) = req.into_parts();
    let pq = parts.uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
    let mut rb = client.request(parts.method.clone(), format!("{base}{pq}"));
    for (k, v) in parts.headers.iter() {
        if !is_hop(k) {
            rb = rb.header(k, v);
        }
    }
    for (k, v) in extra.iter() {
        rb = rb.header(k, v);
    }
    let rb = rb.body(reqwest::Body::wrap_stream(body.into_data_stream()));
    match rb.send().await {
        Ok(r) => to_response(r, HeaderMap::new()),
        Err(e) => (StatusCode::BAD_GATEWAY, format!("upstream tidak terjangkau: {e}")).into_response(),
    }
}

fn to_response(r: reqwest::Response, extra: HeaderMap) -> Response {
    let mut b = Response::builder().status(r.status().as_u16());
    for (k, v) in r.headers() {
        if !is_hop(k) {
            b = b.header(k, v);
        }
    }
    for (k, v) in extra.iter() {
        b = b.header(k, v);
    }
    b.body(Body::from_stream(r.bytes_stream())).unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
}

// ---------------------------------------------------------------- API pipeline

struct Target {
    service: &'static str,
    action: String,
    rtype: &'static str,
    rid: String,
    attrs: Value,
    approval: Option<Value>,
}

/// Per-request record that becomes the authorization event.
struct Rec {
    t0: Instant,
    lat: serde_json::Map<String, Value>,
    ev: serde_json::Map<String, Value>,
}

impl Rec {
    fn lap(&mut self, gw: &Gw, k: &'static str, since: Instant) -> Instant {
        let us = since.elapsed().as_micros() as u64;
        self.lat.insert(k.into(), json!(us));
        gw.stage(k, us);
        Instant::now()
    }
    fn set(&mut self, k: &str, v: Value) {
        self.ev.insert(k.into(), v);
    }
}

fn cors(h: &mut HeaderMap, origin: Option<&HeaderValue>) {
    if origin.is_some_and(|o| o == NIAGA_ORIGIN) {
        h.insert("access-control-allow-origin", HeaderValue::from_static(NIAGA_ORIGIN));
        h.insert("vary", HeaderValue::from_static("origin"));
        h.insert(
            "access-control-expose-headers",
            HeaderValue::from_static("www-authenticate, x-gapura-decision, x-gapura-risk, x-gapura-tls-group, x-gapura-trace"),
        );
    }
}

fn json_resp(code: StatusCode, body: Value, extra: HeaderMap) -> Response {
    let mut r = (code, axum::Json(body)).into_response();
    r.headers_mut().extend(extra);
    r
}

fn www_auth(error: &str, desc: &str) -> HeaderValue {
    HeaderValue::from_str(&format!(r#"DPoP error="{error}", error_description="{desc}", algs="ES256""#)).unwrap()
}

async fn api(gw: G, req: Request, console: bool) -> Response {
    let conn = req.extensions().get::<Arc<ConnInfo>>().cloned().unwrap_or_default();
    let origin = req.headers().get(header::ORIGIN).cloned();
    let mut extra = HeaderMap::new();
    cors(&mut extra, origin.as_ref());

    if req.method() == Method::OPTIONS {
        extra.insert("access-control-allow-methods", HeaderValue::from_static("GET, POST, OPTIONS"));
        extra.insert(
            "access-control-allow-headers",
            HeaderValue::from_static("authorization, dpop, content-type, x-gapura-scenario"),
        );
        extra.insert("access-control-max-age", HeaderValue::from_static("600"));
        return (StatusCode::NO_CONTENT, extra).into_response();
    }

    if !console && *gw.profile.read().unwrap() == Profile::Baseline {
        return baseline(gw, req).await;
    }

    let t0 = Instant::now();
    let trace = trace_id();
    let ip = conn.peer.map(|p| p.ip());
    let scenario = req.headers().get(H_SCENARIO).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let mut rec = Rec { t0, lat: serde_json::Map::new(), ev: serde_json::Map::new() };
    rec.set("trace_id", json!(trace));
    rec.set("scenario", json!(scenario));
    rec.set("tls", json!({"version": conn.tls_version, "group": conn.tls_group}));
    rec.set("http", json!({"method": req.method().as_str(), "host": host_of(&req), "path": req.uri().path()}));
    rec.lat.insert("tls".into(), json!(0));
    extra.insert("x-gapura-tls-group", HeaderValue::from_str(&conn.tls_group).unwrap_or(HeaderValue::from_static("-")));
    extra.insert("x-gapura-trace", HeaderValue::from_str(&trace).unwrap());

    let resp = pipeline(&gw, req, &conn, ip, scenario.as_deref(), &trace, &mut rec, extra, console).await;

    let total = rec.t0.elapsed().as_micros() as u64;
    rec.lat.insert("total".into(), json!(total));
    gw.stage("total", total);
    let lat = std::mem::take(&mut rec.lat);
    rec.set("latency_us", Value::Object(lat));
    rec.set("status", json!(resp.status().as_u16()));
    rec.set("class", json!("authorization"));
    rec.ev.entry("activity").or_insert(json!("decide"));
    rec.ev.entry("actor").or_insert(json!({"ip": ip.map(|i| i.to_string())}));
    if let Some(d) = rec.ev.get("decision").and_then(Value::as_str) {
        gw.count(&format!("decision_{d}"));
    }
    gw.emitter.emit(Value::Object(rec.ev));
    resp
}

#[allow(clippy::too_many_arguments)]
async fn pipeline(
    gw: &G,
    req: Request,
    conn: &ConnInfo,
    ip: Option<IpAddr>,
    scenario: Option<&str>,
    trace: &str,
    rec: &mut Rec,
    mut extra: HeaderMap,
    console: bool,
) -> Response {
    let now = now_ms() / 1000;
    let (parts, body) = req.into_parts();
    let host = parts.headers.get(header::HOST).and_then(|v| v.to_str().ok()).map(str::to_owned)
        .or_else(|| parts.uri.authority().map(|a| a.to_string()))
        .unwrap_or_default();
    let htu = format!("https://{host}{}", parts.uri.path());

    // 2. rate limit per IP
    if let Some(ip) = ip {
        if !gw.allow_rate(&format!("ip:{ip}"), gw.rate_ip) {
            rec.set("decision", json!("deny"));
            rec.set("reason", json!("rate_limit_ip"));
            return json_resp(StatusCode::TOO_MANY_REQUESTS, json!({"error":"rate_limited"}), extra);
        }
    }

    // 3. JWT
    let mut t = Instant::now();
    let auth = parts.headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let (scheme, tok) = auth.split_once(' ').unwrap_or(("", ""));
    if tok.is_empty() {
        rec.set("decision", json!("deny"));
        rec.set("reason", json!("no_token"));
        extra.insert(header::WWW_AUTHENTICATE, HeaderValue::from_static(r#"DPoP algs="ES256""#));
        return json_resp(StatusCode::UNAUTHORIZED, json!({"error":"unauthorized","message":"token tidak ada"}), extra);
    }
    let claims = match gw.jwks.verify(tok).await {
        Ok(c) => c,
        Err(e) => {
            rec.lap(gw, "jwt", t);
            rec.set("decision", json!("deny"));
            rec.set("reason", json!("invalid_token"));
            rec.set("detail", json!(e.to_string()));
            extra.insert(header::WWW_AUTHENTICATE, www_auth("invalid_token", "token tidak valid"));
            return json_resp(StatusCode::UNAUTHORIZED, json!({"error":"invalid_token","message": e.to_string()}), extra);
        }
    };
    t = rec.lap(gw, "jwt", t);
    let user = claims.username().to_string();
    let principal = claims.principal_uid();
    let session = claims.session();
    gw.principals.insert(claims.sub.clone(), principal.clone());
    rec.set("actor", json!({"principal": principal, "user": user, "session": session, "ip": ip.map(|i| i.to_string()),
        "roles": claims.roles()}));

    if !gw.allow_rate(&format!("sid:{session}"), gw.rate_session) {
        rec.set("decision", json!("deny"));
        rec.set("reason", json!("rate_limit_session"));
        return json_resp(StatusCode::TOO_MANY_REQUESTS, json!({"error":"rate_limited"}), extra);
    }

    // 4. revoked sessions (filled by CAEP)
    if let Some(at) = gw.revoked.get(&claims.sub).map(|v| *v) {
        if claims.iat <= at {
            rec.set("decision", json!("deny"));
            rec.set("reason", json!("session_revoked"));
            rec.set("policy", json!(["caep:session-revoked"]));
            extra.insert(header::WWW_AUTHENTICATE, www_auth("invalid_token", "sesi dicabut"));
            return json_resp(StatusCode::UNAUTHORIZED,
                json!({"error":"invalid_token","reason":"session_revoked","message":"Sesi Anda dihentikan karena aktivitas mencurigakan. Masuk lagi dengan passkey."}), extra);
        }
    }

    // 5. DPoP
    let proof = if scheme.eq_ignore_ascii_case("dpop") {
        parts.headers.get("dpop").and_then(|v| v.to_str().ok())
    } else {
        None
    };
    let jkt = claims.cnf.as_ref().map(|c| c.jkt.as_str());
    let proof_key = match token::verify_proof(proof, parts.method.as_str(), &htu, tok, jkt, &gw.jti, now) {
        Ok(k) => k,
        Err((e, key)) => {
            rec.lap(gw, "dpop", t);
            if e == DpopError::KeyMismatch {
                gw.risk.note_mismatch(&user);
            }
            rec.set("activity", json!("dpop_reject"));
            rec.set("severity", json!("medium"));
            rec.set("decision", json!("deny"));
            rec.set("reason", json!(e.code()));
            rec.set("policy", json!([format!("dpop: {}", e.message())]));
            rec.set("dpop", json!({"expected_jkt": jkt, "proof_jkt": key}));
            rec.set("attack", json!({"mitre": "T1550.001", "mitre_name": "Use Alternate Authentication Material: Application Access Token"}));
            extra.insert(header::WWW_AUTHENTICATE, www_auth("invalid_dpop_proof", e.message()));
            return json_resp(StatusCode::UNAUTHORIZED, json!({"error":"invalid_dpop_proof","reason": e.code(),"message": e.message()}), extra);
        }
    };
    if let Some(a) = rec.ev.get_mut("actor") {
        a["dpop_jkt"] = json!(proof_key);
    }
    gw.risk.note_key(&user, &proof_key);
    t = rec.lap(gw, "dpop", t);

    // A quarantined service is not contacted at all (not even for PIP lookups).
    let early_service = if console { "console-api" } else { service_for_path(parts.uri.path()) };
    if let Some(q) = gw.quarantined.get(early_service) {
        rec.set("decision", json!("deny"));
        rec.set("reason", json!("service_quarantined"));
        rec.set("policy", json!(["soar: layanan dikarantina"]));
        rec.set("resource", json!({"type": "Service", "id": early_service}));
        let since = q.get("time").and_then(Value::as_str).unwrap_or("").to_string();
        return json_resp(StatusCode::SERVICE_UNAVAILABLE, json!({"error":"quarantined",
            "message": format!("{early_service} dikarantina oleh SOAR sejak {since}.")}), extra);
    }

    // Resolve target (route + PIP attributes).
    let body = match axum::body::to_bytes(body, 1 << 20).await {
        Ok(b) => b,
        Err(_) => return json_resp(StatusCode::PAYLOAD_TOO_LARGE, json!({"error":"body too large"}), extra),
    };
    let target = if console {
        Target {
            service: "console-api",
            action: if parts.method == Method::GET { "console:read".into() } else { "console:operate".into() },
            rtype: "Console",
            rid: "ruang-kendali".into(),
            attrs: json!({}),
            approval: None,
        }
    } else {
        match resolve(gw, &parts.method, parts.uri.path(), parts.uri.query(), &body, &user).await {
            Ok(t) => t,
            Err(r) => {
                rec.set("decision", json!("deny"));
                rec.set("reason", json!("unknown_route"));
                let mut r = r;
                r.headers_mut().extend(extra);
                return r;
            }
        }
    };
    t = rec.lap(gw, "pip", t);
    rec.set("action", json!(target.action));
    rec.set("resource", {
        let mut r = json!({"type": target.rtype, "id": target.rid});
        if let Some(o) = target.attrs.as_object() {
            for (k, v) in o {
                r[k] = v.get("__entity").and_then(|e| e.get("id")).map(|id| json!(format!("Customer::\"{}\"", id.as_str().unwrap_or("")))).unwrap_or(v.clone());
            }
        }
        r
    });

    // 6. risk score
    let score = gw.risk.score(&user, claims.is_customer(), ip, &target.action);
    t = rec.lap(gw, "risk", t);
    rec.set("risk", score.to_json());
    extra.insert("x-gapura-risk", HeaderValue::from_str(&score.r.to_string()).unwrap());

    // 7. Cedar
    let challenged = gw.stepup.get(&claims.sub).map(|v| *v);
    let step_up_fresh = match (challenged, claims.auth_time) {
        (Some(c), Some(a)) => a > c && now - a < 300,
        _ => false,
    };
    let posture_managed = claims.is_customer() || gw.risk.postures().get(&user).and_then(Value::as_str).map(|p| p != "unmanaged").unwrap_or(true);
    let mut ctx = json!({"risk_score": score.r, "dpop_bound": true, "step_up_fresh": step_up_fresh,
        "device": {"managed": posture_managed}, "authn": {"aal": 2}});
    if let Some(a) = &target.approval {
        ctx["approval"] = a.clone();
    }
    let principal_attrs = if claims.is_customer() {
        json!({"region": claims.region.clone().unwrap_or_default()})
    } else {
        json!({"region": claims.region.clone().unwrap_or_default(), "department": claims.department.clone().unwrap_or_default()})
    };
    let roles = claims.roles();
    // Display-only attributes (title) are not part of the Cedar schema.
    let mut cedar_attrs = target.attrs.clone();
    if let Some(o) = cedar_attrs.as_object_mut() {
        o.remove("title");
    }
    let verdict = gw.pdp.decide(&Ask {
        principal_type: claims.principal_type(),
        principal_id: &user,
        principal_attrs,
        roles: &roles,
        action: &target.action,
        resource_type: target.rtype,
        resource_id: &target.rid,
        resource_attrs: cedar_attrs,
        context: ctx,
    });
    t = rec.lap(gw, "cedar", t);
    rec.set("policy", json!(verdict.policies));
    rec.set("decision", json!(verdict.outcome.as_str()));
    extra.insert("x-gapura-decision", HeaderValue::from_static(verdict.outcome.as_str()));
    if target.rtype == "Document" && target.attrs.get("is_honeytoken").and_then(Value::as_bool) == Some(true) {
        rec.set("honeytoken", json!(true));
    }

    match verdict.outcome {
        Outcome::Allow => {}
        Outcome::StepUp => {
            gw.stepup.insert(claims.sub.clone(), now);
            rec.set("severity", json!("low"));
            extra.insert(
                header::WWW_AUTHENTICATE,
                HeaderValue::from_static(r#"DPoP error="insufficient_user_authentication", error_description="aksi ini butuh verifikasi ulang", acr_values="gapura:passkey-stepup", max_age="300""#),
            );
            return json_resp(StatusCode::UNAUTHORIZED, json!({"error":"insufficient_user_authentication",
                "acr_values":"gapura:passkey-stepup","max_age":300,"risk": score.r,
                "message":"Aksi ini butuh verifikasi ulang. Konfirmasi dengan passkey untuk melanjutkan."}), extra);
        }
        Outcome::ReadOnly => {
            rec.set("severity", json!("low"));
            return json_resp(StatusCode::FORBIDDEN, json!({"error":"read_only","risk": score.r,
                "message":"Akses sementara dibatasi ke baca-saja. Ekspor tidak tersedia."}), extra);
        }
        Outcome::Deny => {
            if verdict.policies.iter().any(|p| p == "deny-high-risk") {
                rec.set("severity", json!("high"));
                rec.set("attack", json!({"mitre":"T1078","mitre_name":"Valid Accounts"}));
            } else if target.rtype == "Order" || target.rtype == "Customer" {
                if verdict.policies.iter().any(|p| p.ends_with("(tidak cocok)")) && !target.rid.starts_with("own:") {
                    gw.risk.note_bola_denial(&user);
                    rec.set("activity", json!("bola_deny"));
                    rec.set("attack", json!({"owasp_api":"API1:2023","owasp_name":"Broken Object Level Authorization"}));
                }
            }
            let msg = if target.rtype == "Order" { "Anda tidak punya akses ke pesanan ini." } else { "Akses ditolak oleh kebijakan." };
            return json_resp(StatusCode::FORBIDDEN, json!({"error":"forbidden","risk": score.r,"policy": verdict.policies,"message": msg}), extra);
        }
    }

    // 9. forward over hybrid mTLS with a signed identity assertion
    let assertion = Assertion {
        sub: principal.clone(),
        user: user.clone(),
        sid: session.clone(),
        roles,
        region: claims.region.clone(),
        scn: scenario.map(str::to_owned),
        trace: Some(trace.to_string()),
        aud: target.service.to_string(),
        iat: now,
        exp: now + 30,
    };
    let Ok(signed) = gw.signer.sign(&assertion) else {
        return json_resp(StatusCode::INTERNAL_SERVER_ERROR, json!({"error":"assertion"}), extra);
    };
    let base = &gw.services[target.service];
    let pq = parts.uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
    let mut rb = gw.upstream.request(parts.method.clone(), format!("{base}{pq}"))
        .header(H_ASSERTION, signed)
        .header(H_PRINCIPAL, &principal)
        .header(H_SESSION, &session)
        .header("x-gapura-trace", trace)
        .header("x-gapura-risk", score.r.to_string());
    if let Some(s) = scenario {
        rb = rb.header(H_SCENARIO, s);
    }
    if let Some(ct) = parts.headers.get(header::CONTENT_TYPE) {
        rb = rb.header(header::CONTENT_TYPE, ct);
    }
    if let Some(a) = parts.headers.get(header::ACCEPT) {
        rb = rb.header(header::ACCEPT, a);
    }
    let res = rb.body(body).send().await;
    rec.lap(gw, "upstream", t);
    let _ = conn;
    match res {
        Ok(r) => to_response(r, extra),
        Err(e) => json_resp(StatusCode::BAD_GATEWAY, json!({"error":"upstream","message": e.to_string()}), extra),
    }
}

impl Gw {
    fn allow_rate(&self, key: &str, limit: u32) -> bool {
        let sec = now_ms() / 1000;
        let mut e = self.rate.entry(key.to_string()).or_insert((sec, 0));
        if e.0 != sec {
            *e = (sec, 0);
        }
        e.1 += 1;
        e.1 <= limit
    }

    /// Policy Information Point: resource attributes from the owning service (cached).
    async fn pip(&self, service: &'static str, path: &str, cache: bool) -> Option<Value> {
        let key = format!("{service}{path}");
        if cache {
            if let Some(v) = self.meta.get(&key) {
                return Some(v.clone());
            }
        }
        let r = self.upstream.get(format!("{}{path}", self.services[service])).send().await.ok()?;
        if !r.status().is_success() {
            return None;
        }
        let v: Value = r.json().await.ok()?;
        if cache {
            self.meta.insert(key, v.clone());
        }
        Some(v)
    }
}

fn service_for_path(path: &str) -> &'static str {
    match path.trim_start_matches('/').split('/').next().unwrap_or("") {
        "orders" => "svc-order",
        "customers" | "approvals" => "svc-customer",
        "documents" => "svc-hr",
        _ => "",
    }
}

fn entity(t: &str, id: &str) -> Value {
    json!({"__entity": {"type": format!("Gapura::{t}"), "id": id}})
}

async fn resolve(gw: &Gw, m: &Method, path: &str, query: Option<&str>, body: &Bytes, user: &str) -> Result<Target, Response> {
    let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
    let q: HashMap<String, String> = query
        .unwrap_or("")
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let not_found = || Err((StatusCode::FORBIDDEN, axum::Json(json!({"error":"forbidden","message":"Akses ditolak oleh kebijakan."}))).into_response());
    let t = |service, action: &str, rtype, rid: String, attrs| Target { service, action: action.into(), rtype, rid, attrs, approval: None };
    Ok(match (m.as_str(), seg.as_slice()) {
        ("GET", ["orders"]) => t("svc-order", "order:read", "Order", format!("own:{user}"), json!({"owner": entity("Customer", user)})),
        ("POST", ["orders"]) => t("svc-order", "order:create", "Order", "baru".into(), json!({"owner": entity("Customer", user)})),
        ("GET", ["orders", id]) => {
            let Some(meta) = gw.pip("svc-order", &format!("/internal/orders/{id}/meta"), true).await else { return not_found() };
            let owner = meta["owner"].as_str().unwrap_or_default().to_string();
            t("svc-order", "order:read", "Order", id.to_string(), json!({"owner": entity("Customer", &owner)}))
        }
        ("GET", ["customers"]) => {
            let region = q.get("region").cloned().unwrap_or_else(|| "ALL".into());
            t("svc-customer", "customer:read", "Customer", format!("region:{region}"), json!({"region": region}))
        }
        ("GET", ["customers", id]) => {
            let Some(meta) = gw.pip("svc-customer", &format!("/internal/customers/{id}/meta"), true).await else { return not_found() };
            t("svc-customer", "customer:read", "Customer", id.to_string(), json!({"region": meta["region"]}))
        }
        ("POST", ["customers", "export"]) => {
            let b: Value = serde_json::from_slice(body).unwrap_or(json!({}));
            let region = b["region"].as_str().unwrap_or("ALL").to_string();
            let mut tg = t("svc-customer", "customer:export", "Customer", "ekspor".into(), json!({"region": region}));
            if let Some(aid) = b["approval_id"].as_str() {
                if let Some(a) = gw.pip("svc-customer", &format!("/internal/approvals/{aid}"), false).await {
                    if a["requester"].as_str() == Some(user) {
                        tg.approval = Some(json!({"approver": entity("Employee", a["approver"].as_str().unwrap_or_default())}));
                    }
                }
            }
            tg
        }
        ("POST", ["approvals"]) => t("svc-customer", "customer:approve-export", "Customer", "ekspor".into(), json!({"region":"ALL"})),
        ("GET", ["approvals"]) => t("svc-customer", "customer:read", "Customer", "persetujuan".into(), json!({"region":"ALL"})),
        ("GET", ["documents"]) => t("svc-hr", "document:list", "Document", "daftar".into(), json!({"sensitivity":"rendah","is_honeytoken": false})),
        ("GET", ["documents", id]) => {
            let Some(meta) = gw.pip("svc-hr", &format!("/internal/documents/{id}/meta"), true).await else { return not_found() };
            t("svc-hr", "document:read", "Document", id.to_string(),
                json!({"sensitivity": meta["sensitivity"], "is_honeytoken": meta["is_honeytoken"], "title": meta["title"]}))
        }
        _ => return Err((StatusCode::NOT_FOUND, axum::Json(json!({"error":"not_found"}))).into_response()),
    })
}

/// Benchmark baseline: no JWT, DPoP, risk, Cedar or events. Same upstream hop.
async fn baseline(gw: G, req: Request) -> Response {
    let now = now_ms() / 1000;
    let user = env("BENCH_USER", "sari");
    let a = Assertion {
        sub: format!("Customer::\"{user}\""),
        user: user.clone(),
        sid: "bench".into(),
        roles: vec!["customer".into()],
        region: None,
        scn: Some("B1".into()),
        trace: None,
        aud: "svc-order".into(),
        iat: now,
        exp: now + 30,
    };
    let Ok(signed) = gw.signer.sign(&a) else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
    let pq = req.uri().path_and_query().map(|p| p.as_str()).unwrap_or("/").to_string();
    let r = gw.upstream.get(format!("{}{pq}", gw.services["svc-order"]))
        .header(H_ASSERTION, signed)
        .header(H_PRINCIPAL, &a.sub)
        .header(H_SESSION, "bench")
        .send()
        .await;
    match r {
        Ok(r) => to_response(r, HeaderMap::new()),
        Err(e) => (StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}

// ---------------------------------------------------------------- internal (Z5 only)

async fn caep_receive(State(gw): State<G>, body: String) -> Response {
    let mut v = Validation::new(Algorithm::ES256);
    v.validate_exp = false;
    v.set_issuer(&["https://soar.gapura.internal"]);
    v.set_audience(&["https://gateway.gapura.internal"]);
    v.set_required_spec_claims(&["iss", "aud"]);
    let header_ok = jsonwebtoken::decode_header(body.trim()).ok().and_then(|h| h.typ).as_deref() == Some("secevent+jwt");
    let set = match jsonwebtoken::decode::<Value>(body.trim(), &gw.caep_key, &v) {
        Ok(d) if header_ok => d.claims,
        Ok(_) => return (StatusCode::BAD_REQUEST, axum::Json(json!({"err":"invalid_request","description":"typ harus secevent+jwt"}))).into_response(),
        Err(e) => {
            gw.emitter.emit(json!({"class":"response","activity":"caep_rejected","severity":"high","detail": e.to_string()}));
            return (StatusCode::BAD_REQUEST, axum::Json(json!({"err":"invalid_key","description": e.to_string()}))).into_response();
        }
    };
    let now = now_ms() / 1000;
    if (now - set["iat"].as_i64().unwrap_or(0)).abs() > 300 {
        return (StatusCode::BAD_REQUEST, axum::Json(json!({"err":"invalid_request","description":"iat di luar jendela"}))).into_response();
    }
    let Some(ev) = set["events"].get(SESSION_REVOKED) else {
        return (StatusCode::BAD_REQUEST, axum::Json(json!({"err":"invalid_request","description":"tipe event tidak didukung"}))).into_response();
    };
    let subject = set.get("sub_id").or_else(|| ev.get("subject")).cloned().unwrap_or(json!({}));
    let Some(sub) = subject["sub"].as_str() else {
        return (StatusCode::BAD_REQUEST, axum::Json(json!({"err":"invalid_request","description":"subjek iss_sub tidak ada"}))).into_response();
    };
    gw.revoked.insert(sub.to_string(), now);
    let principal = gw.principals.get(sub).map(|p| p.clone()).unwrap_or_else(|| sub.to_string());
    gw.emitter.emit(json!({"class":"response","activity":"session_revoked","severity":"high",
        "scenario": set.get("gapura_scenario"), "trace_id": set.get("gapura_incident").and_then(Value::as_str).map(str::to_owned).unwrap_or_else(trace_id),
        "actor": {"principal": principal, "sub": sub},
        "detail": format!("CAEP session-revoked diterima dari SOAR (jti {}), semua sesi dicabut", set["jti"].as_str().unwrap_or("-")),
        "caep": {"jti": set["jti"], "reason": ev.get("reason_admin"), "event_type": SESSION_REVOKED}}));
    StatusCode::ACCEPTED.into_response()
}

async fn metrics(State(gw): State<G>) -> String {
    let mut out = String::new();
    for e in gw.counters.iter() {
        out.push_str(&format!("gapura_{} {}\n", e.key(), e.value().load(Ordering::Relaxed)));
    }
    for e in gw.stage_sum.iter() {
        let (sum, n) = (e.value().0.load(Ordering::Relaxed), e.value().1.load(Ordering::Relaxed));
        out.push_str(&format!("gapura_stage_us_sum{{stage=\"{}\"}} {sum}\ngapura_stage_count{{stage=\"{}\"}} {n}\n", e.key(), e.key()));
    }
    out.push_str(&format!("gapura_events_dropped {}\ngapura_jti_cache {}\n", gw.emitter.dropped.load(Ordering::Relaxed), gw.jti.len()));
    out
}

async fn set_profile(State(gw): State<G>, axum::Json(b): axum::Json<Value>) -> Response {
    if !gw.bench_enabled {
        return (StatusCode::FORBIDDEN, "GAPURA_BENCH tidak aktif").into_response();
    }
    let p = match b["profile"].as_str() {
        Some("baseline") => Profile::Baseline,
        Some("gapura") => Profile::Gapura,
        _ => return (StatusCode::BAD_REQUEST, "profile: baseline|gapura").into_response(),
    };
    *gw.profile.write().unwrap() = p;
    gw.emitter.emit(json!({"class":"system","activity":"bench_profile","detail": format!("profil benchmark: {p:?}")}));
    axum::Json(json!({"profile": b["profile"]})).into_response()
}

async fn set_signals(State(gw): State<G>, axum::Json(b): axum::Json<Value>) -> axum::Json<Value> {
    if let Some(p) = b["posture"].as_object() {
        for (user, v) in p {
            if let Ok(post) = serde_json::from_value::<Posture>(v.clone()) {
                gw.risk.set_posture(user, post);
            }
        }
    }
    if let Some(list) = b["ioc"].as_array() {
        gw.risk.set_ioc(list.iter().filter_map(|i| i.as_str()?.parse().ok()));
    }
    gw.emitter.emit(json!({"class":"system","activity":"signals_updated","simulated": true,
        "detail":"sinyal simulasi diperbarui (postur perangkat MDM / daftar IOC MISP)",
        "signals": {"posture": gw.risk.postures(), "ioc": gw.risk.ioc_list()}}));
    state(State(gw)).await
}

async fn state(State(gw): State<G>) -> axum::Json<Value> {
    axum::Json(json!({
        "posture": gw.risk.postures(),
        "ioc": gw.risk.ioc_list(),
        "quarantined": gw.quarantined.iter().map(|e| (e.key().clone(), e.value().clone())).collect::<serde_json::Map<_, _>>(),
        "revoked": gw.revoked.iter().map(|e| (gw.principals.get(e.key()).map(|p| p.clone()).unwrap_or(e.key().clone()), json!(e.value()))).collect::<serde_json::Map<_, _>>(),
        "profile": format!("{:?}", *gw.profile.read().unwrap()).to_lowercase(),
    }))
}

async fn quarantine(State(gw): State<G>, axum::Json(b): axum::Json<Value>) -> Response {
    let Some(svc) = b["service"].as_str().filter(|s| gw.services.contains_key(*s)) else {
        return (StatusCode::BAD_REQUEST, "service tidak dikenal").into_response();
    };
    let info = json!({"time": common::event::now_wib(), "reason": b["reason"], "by": b["by"]});
    gw.quarantined.insert(svc.to_string(), info.clone());
    gw.emitter.emit(json!({"class":"response","activity":"service_quarantined","severity":"critical",
        "scenario": b["scenario"], "trace_id": b["incident"].as_str().map(str::to_owned).unwrap_or_else(trace_id),
        "resource":{"type":"Service","id": svc},"detail": format!("{svc} dikarantina: gateway berhenti meneruskan permintaan")}));
    axum::Json(json!({"quarantined": svc, "info": info})).into_response()
}

async fn release(State(gw): State<G>, axum::Json(b): axum::Json<Value>) -> axum::Json<Value> {
    let svc = b["service"].as_str().unwrap_or_default();
    gw.quarantined.remove(svc);
    axum::Json(json!({"released": svc}))
}

async fn reset(State(gw): State<G>) -> axum::Json<Value> {
    gw.risk.reset();
    gw.load_ioc();
    gw.revoked.clear();
    gw.stepup.clear();
    gw.quarantined.clear();
    gw.jti.clear();
    gw.rate.clear();
    *gw.profile.write().unwrap() = Profile::Gapura;
    gw.emitter.emit(json!({"class":"system","activity":"reset","detail":"status gateway dikembalikan ke kondisi awal demo"}));
    axum::Json(json!({"reset": true}))
}

