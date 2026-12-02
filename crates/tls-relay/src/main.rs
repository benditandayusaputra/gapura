//! tls-relay: terminates TLS 1.3 + X25519MLKEM768 mTLS in front of Vector, whose HTTP source
//! only offers TLS 1.2 (Vector 0.63). Runs in Vector's network namespace and forwards to
//! http://127.0.0.1:8688 (loopback, never leaves the pod-like namespace).

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use common::server::{Hooks, serve_tls};
use common::tls::{self, ReloadingKey};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    tls::install_default_provider();
    tracing_subscriber::fmt().init();
    let svid_dir = PathBuf::from(std::env::var("GAPURA_SVID_DIR").unwrap_or("/run/svid".into()));
    let svid = ReloadingKey::svid(&svid_dir, "vector")?;
    let cfg = tls::mtls_server_config(svid, &svid_dir.join("ca.crt"))?;
    let target = std::env::var("RELAY_TARGET").unwrap_or("http://127.0.0.1:8688/events".into());
    let app = Router::new().route("/events", post(fwd)).with_state((reqwest::Client::new(), Arc::new(target)));
    // Any workload SVID from GAPURA Internal CA may send telemetry.
    serve_tls(TcpListener::bind("0.0.0.0:8687").await?, Arc::new(move |_| Some(cfg.clone())), Hooks::default(), app).await;
    Ok(())
}

async fn fwd(State((c, t)): State<(reqwest::Client, Arc<String>)>, body: String) -> StatusCode {
    match c.post(t.as_str()).header("content-type", "application/x-ndjson").body(body).send().await {
        Ok(r) => StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
        Err(_) => StatusCode::BAD_GATEWAY,
    }
}
