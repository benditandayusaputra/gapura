//! Shared scaffolding for svc-order, svc-customer, svc-hr.
//!
//! - main listener :8443, mTLS hybrid, only the gateway SVID is accepted (S7)
//! - simulation control :9444, only the console-api SVID is accepted (S7/S9)
//! - heartbeat event every 5 s through Vector (watchdog lives in SOAR)
//! - PostgreSQL over TLS 1.3 hybrid with RLS principal per transaction

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use tokio::net::TcpListener;

use crate::event::{Emitter, emitter_from_env};
use crate::ident::{Assertion, H_SCENARIO, Verifier};
use crate::server::{ConnInfo, Hooks, serve_tls};
use crate::tls::{self, ReloadingKey, spiffe};

pub type Db = deadpool_postgres::Pool;

pub struct Kit {
    pub name: String,
    pub emitter: Emitter,
    pub verifier: Verifier,
    pub db: Db,
    pub paused: AtomicBool,
    pub svid: Arc<ReloadingKey>,
    pub ca: PathBuf,
    pub http: reqwest::Client,
}

pub fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

impl Kit {
    pub async fn init(name: &str) -> Result<Arc<Self>> {
        tls::install_default_provider();
        tracing_subscriber::fmt().with_env_filter(env("RUST_LOG", "info")).init();
        let svid_dir = PathBuf::from(env("GAPURA_SVID_DIR", "/run/svid"));
        let ca = svid_dir.join("ca.crt");
        let svid = ReloadingKey::svid(&svid_dir, name)?;
        let http = tls::mtls_http_client(svid.clone(), &ca)?;
        let emitter = emitter_from_env(name, Some(http.clone()));
        let verifier = Verifier::from_pem_file(&PathBuf::from(env("GAPURA_ASSERT_PUB", "/run/keys/gateway-assert.pub")), name)?;
        let db = db_pool(name, svid.clone(), &ca)?;
        Ok(Arc::new(Self { name: name.into(), emitter, verifier, db, paused: AtomicBool::new(false), svid, ca, http }))
    }

    /// Verify the gateway assertion; on failure emit an event and return 401.
    pub fn identity(&self, headers: &HeaderMap) -> Result<Assertion, Response> {
        self.verifier.verify(headers).map_err(|e| {
            self.emitter.emit(json!({"class":"authorization","activity":"assertion_rejected","severity":"medium",
                "detail": e.to_string(), "scenario": scenario(headers)}));
            (StatusCode::UNAUTHORIZED, Json(json!({"error":"invalid gateway assertion"}))).into_response()
        })
    }

    pub async fn run(self: &Arc<Self>, main: Router, sim: Router) -> Result<()> {
        let k = self.clone();
        tokio::spawn(async move {
            loop {
                if !k.paused.load(Ordering::Relaxed) {
                    k.emitter.emit(json!({"class":"heartbeat","activity":"beat","service": k.name}));
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });

        let main_cfg = tls::mtls_server_config(self.svid.clone(), &self.ca)?;
        let sim_cfg = main_cfg.clone();
        let main_listener = TcpListener::bind("0.0.0.0:8443").await?;
        let sim_listener = TcpListener::bind("0.0.0.0:9444").await?;
        let ctl: Router = Router::new()
            .route("/sim/heartbeat/pause", post(pause))
            .route("/sim/heartbeat/resume", post(resume))
            .route("/healthz/db", get(dbcheck))
            .with_state(self.clone());
        let sim = sim.merge(ctl).route("/healthz", get(|| async { "ok" }));
        let main = main.route("/healthz", get(|| async { "ok" }));

        let s1 = serve_tls(main_listener, Arc::new(move |_| Some(main_cfg.clone())), self.peer_hooks(&["gateway"]), main);
        let s2 = serve_tls(sim_listener, Arc::new(move |_| Some(sim_cfg.clone())), self.peer_hooks(&["console-api"]), sim);
        tracing::info!("{} listening on :8443 (gateway only) and :9444 (sim control)", self.name);
        tokio::join!(s1, s2);
        Ok(())
    }

    fn peer_hooks(self: &Arc<Self>, allowed: &[&str]) -> Hooks {
        let allowed: Vec<String> = allowed.iter().map(|a| spiffe(a)).collect();
        let k = self.clone();
        let k2 = self.clone();
        Hooks {
            on_conn: Arc::new(move |c: &ConnInfo| {
                let ok = c.peer_spiffe.as_ref().is_some_and(|s| allowed.contains(s));
                if !ok {
                    k.emitter.emit(json!({"class":"authorization","activity":"mtls_peer_rejected","severity":"high",
                        "decision":"deny","actor":{"spiffe": c.peer_spiffe, "ip": c.peer.map(|p| p.ip().to_string())},
                        "resource":{"type":"Service","id": k.name},"tls":{"version": c.tls_version,"group": c.tls_group},
                        "detail": format!("SVID {} tidak diizinkan memanggil {}", c.peer_spiffe.as_deref().unwrap_or("-"), k.name),
                        "attack":{"mitre":"T1021"}}));
                }
                ok
            }),
            on_fail: Arc::new(move |peer, _sni, err| {
                k2.emitter.emit(json!({"class":"tls","activity":"handshake_failed","severity":"medium",
                    "actor":{"ip": peer.ip().to_string()}, "detail": err}));
            }),
        }
    }

    /// Run `f` inside a transaction with RLS principal set.
    pub async fn with_principal<T, F>(&self, principal: &str, f: F) -> Result<T>
    where
        F: for<'a> FnOnce(&'a tokio_postgres::Transaction<'a>) -> futures_util::future::BoxFuture<'a, Result<T>>,
    {
        let mut c = self.db.get().await.context("db pool")?;
        let tx = c.transaction().await?;
        tx.execute("SELECT set_config('app.principal_id', $1, true)", &[&principal]).await?;
        let out = f(&tx).await?;
        tx.commit().await?;
        Ok(out)
    }

    /// Record the TLS group of every new internal connection (S1 internal hop).
    pub fn tls_event(&self, info: &ConnInfo, headers: &HeaderMap) {
        self.emitter.emit(json!({"class":"tls","activity":"internal_hop","scenario": scenario(headers),
            "actor":{"spiffe": info.peer_spiffe},"resource":{"type":"Service","id": self.name},
            "tls":{"version": info.tls_version,"group": info.tls_group}}));
    }
}

pub fn scenario(h: &HeaderMap) -> Option<String> {
    h.get(H_SCENARIO).and_then(|v| v.to_str().ok()).map(str::to_owned)
}

async fn pause(State(k): State<Arc<Kit>>) -> Json<Value> {
    k.paused.store(true, Ordering::Relaxed);
    k.emitter.emit(json!({"class":"system","activity":"heartbeat_paused","severity":"high","simulated":true,
        "resource":{"type":"Service","id": k.name},
        "detail":"Agen telemetri dimatikan lewat kendali simulasi (penyerang dianggap menguasai host)"}));
    Json(json!({"service": k.name, "heartbeat":"paused"}))
}

async fn dbcheck(State(k): State<Arc<Kit>>) -> StatusCode {
    match k.db.get().await {
        Ok(c) if c.query_one("SELECT 1", &[]).await.is_ok() => StatusCode::OK,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

async fn resume(State(k): State<Arc<Kit>>) -> Json<Value> {
    k.paused.store(false, Ordering::Relaxed);
    k.emitter.emit(json!({"class":"system","activity":"heartbeat_resumed","simulated":true,"resource":{"type":"Service","id": k.name}}));
    Json(json!({"service": k.name, "heartbeat":"running"}))
}

fn db_pool(name: &str, svid: Arc<ReloadingKey>, ca: &std::path::Path) -> Result<Db> {
    let mut cfg = tokio_postgres::Config::new();
    cfg.host(&env("PGHOST", "postgres"))
        .port(5432)
        .dbname(&env("PGDATABASE", "nusaniaga"))
        .user(&name.replace('-', "_"))
        .password(env("PGPASSWORD", ""))
        .ssl_mode(tokio_postgres::config::SslMode::Require)
        .application_name(name);
    let mut tcfg = tls::mtls_client_config(svid, ca)?;
    tcfg.alpn_protocols.clear();
    let tls = tokio_postgres_rustls::MakeRustlsConnect::new(tcfg);
    let mgr = deadpool_postgres::Manager::from_config(
        cfg,
        tls,
        deadpool_postgres::ManagerConfig { recycling_method: deadpool_postgres::RecyclingMethod::Fast },
    );
    Ok(deadpool_postgres::Pool::builder(mgr).max_size(16).build()?)
}

pub fn json_err(code: StatusCode, msg: &str) -> Response {
    (code, Json(json!({"error": msg}))).into_response()
}
