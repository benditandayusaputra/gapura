//! Ledger server (Z5). Appends selected events from Vector as signed blocks.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use common::event::{Emitter, emitter_from_env, now_wib};
use common::server::{Hooks, serve_tls};
use common::tls::{self, ReloadingKey, spiffe};
use ledger::{ALG, Keys, Ledger};
use serde_json::{Value, json};
use tokio::net::TcpListener;

struct St {
    ledger: Mutex<Ledger>,
    keys: Keys,
    emitter: Emitter,
}
type S = Arc<St>;

#[tokio::main]
async fn main() -> Result<()> {
    tls::install_default_provider();
    let data = PathBuf::from(std::env::var("LEDGER_DIR").unwrap_or("/data".into()));
    let keys = Keys::load_or_create(&data)?;
    if let Ok(export) = std::env::var("LEDGER_EXPORT_DIR") {
        let _ = std::fs::create_dir_all(&export);
        let _ = std::fs::write(PathBuf::from(&export).join("ledger_mldsa65.pub"), keys.public_pem()?);
    }
    let svid_dir = PathBuf::from(std::env::var("GAPURA_SVID_DIR").unwrap_or("/run/svid".into()));
    let ca = svid_dir.join("ca.crt");
    let svid = ReloadingKey::svid(&svid_dir, "ledger")?;
    let emitter = emitter_from_env("ledger", Some(tls::mtls_http_client(svid.clone(), &ca)?));
    tracing::info!("ledger {ALG} key fingerprint sha256:{}", keys.fingerprint());
    let st: S = Arc::new(St { ledger: Mutex::new(Ledger::open(&data.join("ledger.db"))?), keys, emitter });

    let app = Router::new()
        .route("/append", post(append))
        .route("/blocks", get(blocks))
        .route("/verify", get(verify))
        .route("/info", get(info))
        .route("/reset", post(reset))
        .route("/sim/tamper", post(sim_tamper))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(st);
    let cfg = tls::mtls_server_config(svid, &ca)?;
    let allowed: Vec<String> = ["vector", "soar", "console-api"].iter().map(|s| spiffe(s)).collect();
    let hooks = Hooks { on_conn: Arc::new(move |c| c.peer_spiffe.as_ref().is_some_and(|s| allowed.contains(s))), ..Default::default() };
    serve_tls(TcpListener::bind("0.0.0.0:8443").await?, Arc::new(move |_| Some(cfg.clone())), hooks, app).await;
    Ok(())
}

async fn append(State(s): State<S>, body: String) -> Response {
    let mut out = vec![];
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let ts = v["time"].as_str().map(str::to_owned).unwrap_or_else(now_wib);
        let payload = v.to_string();
        let r = s.ledger.lock().unwrap().append(&s.keys, &ts, &payload);
        match r {
            Ok((seq, bh)) => {
                s.emitter.emit(json!({"class":"ledger","activity":"append","scenario": v["scenario"],
                    "trace_id": v["trace_id"], "ledger": {"seq": seq, "block_hash": bh, "alg": ALG,
                    "ref": {"class": v["class"], "activity": v["activity"], "decision": v["decision"]}},
                    "detail": format!("blok #{seq} ditandatangani {ALG}")}));
                out.push(seq);
            }
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        }
    }
    Json(json!({"appended": out})).into_response()
}

async fn blocks(State(s): State<S>, Query(q): Query<std::collections::HashMap<String, String>>) -> Response {
    let limit = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(60);
    match s.ledger.lock().unwrap().blocks(limit) {
        Ok(b) => Json(json!({"blocks": b})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn verify(State(s): State<S>) -> Response {
    let t = std::time::Instant::now();
    let r = s.ledger.lock().unwrap().verify(&s.keys.public_raw());
    match r {
        Ok(v) => {
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let mut ev = json!({"class":"ledger","activity": if v.ok { "verify_ok" } else { "verify_failed" },
                "severity": if v.ok { "info" } else { "critical" }, "ledger": v.to_json(),
                "detail": if v.ok { format!("{} blok valid ({ALG})", v.blocks) }
                    else { format!("verifikasi gagal di blok #{}: {}", v.first_bad.unwrap_or(0), v.reason.clone().unwrap_or_default()) }});
            if !v.ok {
                ev["attack"] = json!({"mitre":"T1070","mitre_name":"Indicator Removal"});
            }
            s.emitter.emit(ev);
            let mut body = v.to_json();
            body["alg"] = json!(ALG);
            body["fingerprint"] = json!(s.keys.fingerprint());
            body["duration_ms"] = json!(ms);
            body["verified_at"] = json!(now_wib());
            Json(body).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn info(State(s): State<S>) -> Json<Value> {
    let count = s.ledger.lock().unwrap().count().unwrap_or(0);
    Json(json!({"alg": ALG, "fingerprint": s.keys.fingerprint(), "public_key_pem": s.keys.public_pem().unwrap_or_default(),
        "public_key_bytes": s.keys.public_raw().len(), "blocks": count}))
}

async fn reset(State(s): State<S>) -> Json<Value> {
    let _ = s.ledger.lock().unwrap().reset();
    Json(json!({"reset": true}))
}

/// Simulation control (S10): an attacker with host access edits one block directly in SQLite.
async fn sim_tamper(State(s): State<S>, body: String) -> Response {
    let seq = serde_json::from_str::<Value>(&body).ok().and_then(|v| v["seq"].as_i64());
    let r = s.ledger.lock().unwrap().tamper(seq);
    match r {
        Ok(n) => {
            s.emitter.emit(json!({"class":"system","activity":"ledger_tampered","simulated": true,"severity":"high",
                "scenario":"S10","ledger": {"seq": n},
                "detail": format!("simulasi penyerang: blok #{n} diubah langsung di SQLite (deny menjadi allow), tanpa tanda tangan ulang")}));
            Json(json!({"tampered": n})).into_response()
        }
        Err(e) => (StatusCode::CONFLICT, Json(json!({"error": e.to_string()}))).into_response(),
    }
}
