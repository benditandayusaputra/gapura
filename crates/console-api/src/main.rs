//! console-api: backend of Ruang Kendali (and static host for the Nusa Niaga app).
//! Every number shown in the UI comes from events ingested here (from Vector) or from
//! result files (benchmark, ledger verification). See docs/SPEC_TEKNIS.md section 12.

use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use anyhow::Result;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use common::event::{Emitter, emitter_from_env, now_ms, now_wib};
use common::ident::Verifier;
use common::server::{ConnInfo, Hooks, serve_tls};
use common::tls::{self, ReloadingKey, spiffe};
use futures_util::Stream;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use tower_http::services::{ServeDir, ServeFile};

const RING: usize = 60_000;

struct Recording {
    file: std::fs::File,
    path: PathBuf,
    count: u64,
}

struct Replay {
    label: String,
    recorded_at: String,
    stop: tokio::sync::watch::Sender<bool>,
}

struct App {
    events: RwLock<VecDeque<Arc<Value>>>,
    tx: broadcast::Sender<Arc<Value>>,
    verifier: Verifier,
    mtls: reqwest::Client,
    plain: reqwest::Client,
    emitter: Emitter,
    runs: Mutex<HashMap<String, Value>>,
    history: Mutex<Vec<Value>>,
    recording: Mutex<Option<Recording>>,
    replay: Mutex<Option<Replay>>,
    rec_dir: PathBuf,
    bench_dir: PathBuf,
    gateway: String,
    commit: String,
}
type A = Arc<App>;

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    tls::install_default_provider();
    tracing_subscriber::fmt().with_env_filter(env("RUST_LOG", "info")).init();
    let svid_dir = PathBuf::from(env("GAPURA_SVID_DIR", "/run/svid"));
    let ca = svid_dir.join("ca.crt");
    let svid = ReloadingKey::svid(&svid_dir, "console-api")?;
    let mtls = tls::mtls_http_client(svid.clone(), &ca)?;
    let (tx, _) = broadcast::channel(8192);
    let app: A = Arc::new(App {
        events: RwLock::new(VecDeque::with_capacity(RING)),
        tx,
        verifier: Verifier::from_pem_file(&PathBuf::from(env("GAPURA_ASSERT_PUB", "/run/keys/gateway-assert.pub")), "console-api")?,
        emitter: emitter_from_env("console-api", Some(mtls.clone())),
        mtls,
        plain: reqwest::Client::builder().timeout(Duration::from_secs(300)).build()?,
        runs: Mutex::new(HashMap::new()),
        history: Mutex::new(Vec::new()),
        recording: Mutex::new(None),
        replay: Mutex::new(None),
        rec_dir: PathBuf::from(env("RECORDINGS_DIR", "/recordings")),
        bench_dir: PathBuf::from(env("BENCH_DIR", "/bench")),
        gateway: env("GATEWAY_INTERNAL", "http://172.30.5.10:8081"),
        commit: env("GIT_COMMIT", "dev"),
    });

    let api = Router::new()
        .route("/api/stream", get(stream))
        .route("/api/events", get(events))
        .route("/api/scenarios", get(scenarios))
        .route("/api/scenarios/{id}/run", post(run_scenario))
        .route("/api/scenarios/{id}/status", get(scenario_status))
        .route("/api/signals", get(get_signals).post(post_signals))
        .route("/api/bench", get(bench))
        .route("/api/ledger/verify", get(ledger_verify))
        .route("/api/ledger/blocks", get(ledger_blocks))
        .route("/api/ledger/info", get(ledger_info))
        .route("/api/recordings", get(list_recordings).post(recordings))
        .route("/api/replay", post(replay))
        .route("/api/env", get(env_info))
        .route("/api/sim/{service}/{action}", post(sim))
        .route("/api/reset", post(reset))
        .route("/api/observe", post(observe))
        .route("/api/quarantine/release", post(release))
        .route("/api/me", get(me))
        .layer(axum::middleware::from_fn_with_state(app.clone(), require_assertion));
    let web = PathBuf::from(env("WEB_DIR", "/srv/web"));
    let statics = ServeDir::new(&web).fallback(ServeFile::new(web.join("index.html")));
    let router = Router::new()
        .merge(api)
        .route("/ingest", post(ingest))
        .fallback_service(statics)
        .with_state(app.clone());

    let cfg = tls::mtls_server_config(svid, &ca)?;
    let allowed = vec![spiffe("gateway"), spiffe("vector")];
    let hooks = Hooks { on_conn: Arc::new(move |c| c.peer_spiffe.as_ref().is_some_and(|p| allowed.contains(p))), ..Default::default() };
    tracing::info!("console-api on :8443 (gateway, vector)");
    serve_tls(TcpListener::bind("0.0.0.0:8443").await?, Arc::new(move |_| Some(cfg.clone())), hooks, router).await;
    Ok(())
}

/// /api/* is reachable only through the gateway (Cedar: soc-analyst), proven by its signed assertion.
async fn require_assertion(State(a): State<A>, req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    match a.verifier.verify(req.headers()) {
        Ok(_) => next.run(req).await,
        Err(e) => (StatusCode::UNAUTHORIZED, Json(json!({"error": e.to_string()}))).into_response(),
    }
}

async fn me(State(a): State<A>, h: HeaderMap) -> Json<Value> {
    let who = a.verifier.verify(&h).ok();
    Json(json!({"user": who.as_ref().map(|w| &w.user), "roles": who.as_ref().map(|w| &w.roles), "principal": who.as_ref().map(|w| &w.sub)}))
}

// ---------------------------------------------------------------- events

async fn ingest(State(a): State<A>, Extension(c): Extension<Arc<ConnInfo>>, body: String) -> StatusCode {
    if c.peer_spiffe.as_deref() != Some(&spiffe("vector")) {
        return StatusCode::FORBIDDEN;
    }
    let replaying = a.replay.lock().unwrap().is_some();
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        if let Some(r) = a.recording.lock().unwrap().as_mut() {
            use std::io::Write;
            let _ = writeln!(r.file, "{line}");
            r.count += 1;
        }
        let v = Arc::new(v);
        {
            let mut ev = a.events.write().unwrap();
            if ev.len() >= RING {
                ev.pop_front();
            }
            ev.push_back(v.clone());
        }
        if !replaying {
            let _ = a.tx.send(v);
        }
    }
    StatusCode::OK
}

fn matches(v: &Value, q: &HashMap<String, String>) -> bool {
    let f = |k: &str, field: &Value| q.get(k).is_none_or(|want| want.split(',').any(|w| field.as_str() == Some(w)));
    f("scenario", &v["scenario"]) && f("class", &v["class"]) && f("decision", &v["decision"]) && f("activity", &v["activity"])
        && q.get("since").is_none_or(|s| v["time"].as_str().is_some_and(|t| t >= s.as_str()))
        && q.get("principal").is_none_or(|p| v["actor"]["principal"].as_str().is_some_and(|x| x.contains(p.as_str())))
        && q.get("trace").is_none_or(|t| v["trace_id"].as_str() == Some(t))
}

async fn events(State(a): State<A>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let limit: usize = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(500);
    let ev = a.events.read().unwrap();
    let out: Vec<&Value> = ev.iter().rev().filter(|v| matches(v, &q)).take(limit).map(|v| v.as_ref()).collect();
    Json(json!({"events": out, "total": ev.len()}))
}

async fn stream(State(a): State<A>, Query(q): Query<HashMap<String, String>>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let backlog: usize = q.get("backlog").and_then(|l| l.parse().ok()).unwrap_or(300);
    let snapshot: Vec<Arc<Value>> = if a.replay.lock().unwrap().is_some() {
        vec![]
    } else {
        let ev = a.events.read().unwrap();
        ev.iter().rev().take(backlog).rev().cloned().collect()
    };
    let rx = BroadcastStream::new(a.tx.subscribe()).filter_map(|r| r.ok());
    let s = tokio_stream::iter(snapshot).chain(rx).map(|v| Ok(Event::default().data(v.to_string())));
    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(10)))
}

// ---------------------------------------------------------------- scenarios

const SCENARIOS: &[&str] = &["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11"];

async fn scenarios(State(a): State<A>) -> Json<Value> {
    let runs = a.runs.lock().unwrap();
    Json(json!({"scenarios": SCENARIOS.iter().map(|s| runs.get(*s).cloned().unwrap_or(json!({"scenario": s, "status": "idle"}))).collect::<Vec<_>>(),
        "history": a.history.lock().unwrap().iter().rev().take(50).cloned().collect::<Vec<_>>()}))
}

async fn scenario_status(State(a): State<A>, Path(id): Path<String>) -> Json<Value> {
    Json(a.runs.lock().unwrap().get(&id).cloned().unwrap_or(json!({"scenario": id, "status": "idle"})))
}

async fn run_scenario(State(a): State<A>, Path(id): Path<String>) -> Response {
    if !SCENARIOS.contains(&id.as_str()) {
        return (StatusCode::NOT_FOUND, "skenario tidak dikenal").into_response();
    }
    if a.runs.lock().unwrap().values().any(|r| r["status"] == "running") {
        return (StatusCode::CONFLICT, Json(json!({"error":"skenario lain sedang berjalan"}))).into_response();
    }
    let run_id = format!("run-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    let started = now_wib();
    let rec = json!({"scenario": id, "run_id": run_id, "status": "running", "started_at": started, "started_ms": now_ms()});
    a.runs.lock().unwrap().insert(id.clone(), rec.clone());
    a.emitter.emit(json!({"class":"system","activity":"scenario_started","scenario": id,"detail": format!("runner menjalankan {id} ({run_id})")}));
    let app = a.clone();
    tokio::spawn(async move {
        let url = format!("{}/run/{id}", env("REDTEAM_AGENT", "http://redteam:8099"));
        let res = app.plain.post(&url).send().await;
        let (status, detail) = match res {
            Ok(r) => match r.json::<Value>().await {
                Ok(v) => (if v["passed"].as_bool() == Some(true) { "passed" } else { "failed" }, v),
                Err(e) => ("failed", json!({"error": e.to_string()})),
            },
            Err(e) => ("failed", json!({"error": format!("redteam-agent tidak terjangkau: {e}")})),
        };
        let start_ms = app.runs.lock().unwrap().get(&id).and_then(|r| r["started_ms"].as_i64()).unwrap_or(now_ms());
        let done = json!({"scenario": id, "run_id": run_id, "status": status, "started_at": started,
            "finished_at": now_wib(), "duration_ms": now_ms() - start_ms, "result": detail});
        app.runs.lock().unwrap().insert(id.clone(), done.clone());
        app.history.lock().unwrap().push(done);
        app.emitter.emit(json!({"class":"system","activity":"scenario_finished","scenario": id,
            "detail": format!("{id} selesai: {}", if status == "passed" { "LULUS" } else { "GAGAL" }), "status": status}));
    });
    (StatusCode::ACCEPTED, Json(rec)).into_response()
}

// ---------------------------------------------------------------- signals, sim, ledger, bench

async fn get_json(c: &reqwest::Client, url: &str) -> Value {
    match c.get(url).timeout(Duration::from_secs(5)).send().await {
        Ok(r) => r.json().await.unwrap_or(json!({"error":"respons bukan JSON"})),
        Err(e) => json!({"error": e.to_string()}),
    }
}

async fn get_signals(State(a): State<A>) -> Json<Value> {
    let gw = get_json(&a.plain, &format!("{}/internal/state", a.gateway)).await;
    let tg = get_json(&a.plain, &format!("{}/status", env("TRAFFICGEN", "http://trafficgen:8098"))).await;
    Json(json!({"gateway": gw, "trafficgen": tg, "simulated": true}))
}

async fn post_signals(State(a): State<A>, Json(b): Json<Value>) -> Json<Value> {
    let mut out = json!({});
    if b.get("posture").is_some() || b.get("ioc").is_some() {
        let r = a.plain.post(format!("{}/internal/signals", a.gateway)).json(&b).send().await;
        out["gateway"] = match r { Ok(r) => r.json().await.unwrap_or(json!(null)), Err(e) => json!({"error": e.to_string()}) };
    }
    if let Some(t) = b.get("traffic") {
        let r = a.plain.post(format!("{}/control", env("TRAFFICGEN", "http://trafficgen:8098"))).json(t).send().await;
        out["trafficgen"] = match r { Ok(r) => r.json().await.unwrap_or(json!(null)), Err(e) => json!({"error": e.to_string()}) };
        a.emitter.emit(json!({"class":"system","activity":"traffic_control","simulated": true,"detail": format!("generator trafik: {t}")}));
    }
    Json(out)
}

async fn sim(State(a): State<A>, Path((service, action)): Path<(String, String)>, h: HeaderMap, body: Option<Json<Value>>) -> Response {
    let path = match (service.as_str(), action.as_str()) {
        (s, "pause") if s.starts_with("svc-") => "/sim/heartbeat/pause",
        (s, "resume") if s.starts_with("svc-") => "/sim/heartbeat/resume",
        ("svc-order", "lateral") => "/sim/lateral",
        ("svc-order", "rls-probe") => "/sim/rls-probe",
        ("ledger", "tamper") => "/sim/tamper",
        _ => return (StatusCode::NOT_FOUND, "aksi simulasi tidak dikenal").into_response(),
    };
    let port = if service == "ledger" { 8443 } else { 9444 };
    let mut rb = a.mtls.post(format!("https://{service}:{port}{path}"));
    if let Some(s) = h.get(common::ident::H_SCENARIO) {
        rb = rb.header(common::ident::H_SCENARIO, s);
    }
    let rb = rb.json(&body.map(|b| b.0).unwrap_or(json!({})));
    match rb.send().await {
        Ok(r) => {
            let code = StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            (code, Json(r.json::<Value>().await.unwrap_or(json!({})))).into_response()
        }
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"error": e.to_string()}))).into_response(),
    }
}

async fn ledger_verify(State(a): State<A>) -> Json<Value> {
    Json(get_json(&a.mtls, "https://ledger:8443/verify").await)
}
async fn ledger_blocks(State(a): State<A>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let limit = q.get("limit").cloned().unwrap_or("60".into());
    Json(get_json(&a.mtls, &format!("https://ledger:8443/blocks?limit={limit}")).await)
}
async fn ledger_info(State(a): State<A>) -> Json<Value> {
    Json(get_json(&a.mtls, "https://ledger:8443/info").await)
}

async fn bench(State(a): State<A>) -> Json<Value> {
    let p = a.bench_dir.join("summary.json");
    match std::fs::read_to_string(&p) {
        Ok(s) => Json(serde_json::from_str(&s).unwrap_or(json!({"error":"summary.json rusak"}))),
        Err(_) => Json(json!({"available": false, "message": "Belum ada hasil benchmark. Jalankan just bench."})),
    }
}

async fn reset(State(a): State<A>) -> Json<Value> {
    let gw = a.plain.post(format!("{}/internal/reset", a.gateway)).send().await.map(|r| r.status().as_u16()).unwrap_or(0);
    let soar = a.plain.post("http://soar:8080/reset").send().await.map(|r| r.status().as_u16()).unwrap_or(0);
    let ledger = a.mtls.post("https://ledger:8443/reset").send().await.map(|r| r.status().as_u16()).unwrap_or(0);
    a.events.write().unwrap().clear();
    a.runs.lock().unwrap().clear();
    a.emitter.emit(json!({"class":"system","activity":"reset","detail":"Ruang Kendali dikembalikan ke kondisi awal demo"}));
    Json(json!({"gateway": gw, "soar": soar, "ledger": ledger}))
}

/// Observations reported by the attacker container (z1): what it could and could not reach.
async fn observe(State(a): State<A>, Json(mut b): Json<Value>) -> Json<Value> {
    if let Some(o) = b.as_object_mut() {
        o.insert("source".into(), json!("redteam"));
        o.entry("class").or_insert(json!("system"));
        o.entry("activity").or_insert(json!("redteam_observation"));
    }
    a.emitter.emit(b);
    Json(json!({"recorded": true}))
}

async fn release(State(a): State<A>, Json(b): Json<Value>) -> Json<Value> {
    let r = a.plain.post(format!("{}/internal/release", a.gateway)).json(&b).send().await;
    Json(json!({"status": r.map(|r| r.status().as_u16()).unwrap_or(0)}))
}

// ---------------------------------------------------------------- recordings / replay

async fn list_recordings(State(a): State<A>) -> Json<Value> {
    let mut files: Vec<Value> = std::fs::read_dir(&a.rec_dir)
        .map(|d| {
            d.filter_map(|e| e.ok())
                .filter(|e| e.path().extension().is_some_and(|x| x == "ndjson"))
                .map(|e| json!({"file": e.file_name().to_string_lossy(), "bytes": e.metadata().map(|m| m.len()).unwrap_or(0)}))
                .collect()
        })
        .unwrap_or_default();
    files.sort_by(|x, y| y["file"].as_str().cmp(&x["file"].as_str()));
    let rec = a.recording.lock().unwrap().as_ref().map(|r| json!({"file": r.path.file_name().map(|f| f.to_string_lossy().to_string()), "events": r.count}));
    Json(json!({"files": files, "recording": rec}))
}

async fn recordings(State(a): State<A>, Json(b): Json<Value>) -> Response {
    match b["action"].as_str() {
        Some("start") => {
            let label: String = b["label"].as_str().unwrap_or("sesi").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
            let stamp = chrono::Utc::now().with_timezone(&common::event::wib()).format("%Y-%m-%d_%H%M%S");
            let path = a.rec_dir.join(format!("{stamp}_{label}.ndjson"));
            let _ = std::fs::create_dir_all(&a.rec_dir);
            match std::fs::File::create(&path) {
                Ok(file) => {
                    *a.recording.lock().unwrap() = Some(Recording { file, path: path.clone(), count: 0 });
                    Json(json!({"recording": path.file_name().map(|f| f.to_string_lossy().to_string())})).into_response()
                }
                Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
            }
        }
        Some("stop") => {
            let r = a.recording.lock().unwrap().take();
            Json(json!({"stopped": r.as_ref().map(|r| r.path.file_name().map(|f| f.to_string_lossy().to_string())), "events": r.map(|r| r.count)})).into_response()
        }
        _ => (StatusCode::BAD_REQUEST, "action: start|stop").into_response(),
    }
}

async fn replay(State(a): State<A>, Json(b): Json<Value>) -> Response {
    if b["action"].as_str() == Some("stop") {
        if let Some(r) = a.replay.lock().unwrap().take() {
            let _ = r.stop.send(true);
        }
        return Json(json!({"replay": "stopped"})).into_response();
    }
    let Some(file) = b["file"].as_str().filter(|f| !f.contains('/') && !f.contains('\\') && f.ends_with(".ndjson")) else {
        return (StatusCode::BAD_REQUEST, "file wajib (nama berkas di recordings/)").into_response();
    };
    let Ok(text) = std::fs::read_to_string(a.rec_dir.join(file)) else {
        return (StatusCode::NOT_FOUND, "rekaman tidak ditemukan").into_response();
    };
    let evs: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let Some(first) = evs.first() else { return (StatusCode::BAD_REQUEST, "rekaman kosong").into_response() };
    let recorded_at = first["time"].as_str().unwrap_or("").to_string();
    let (stop_tx, mut stop_rx) = tokio::sync::watch::channel(false);
    if let Some(old) = a.replay.lock().unwrap().replace(Replay { label: file.to_string(), recorded_at: recorded_at.clone(), stop: stop_tx }) {
        let _ = old.stop.send(true);
    }
    let app = a.clone();
    let n = evs.len();
    tokio::spawn(async move {
        let t = |v: &Value| v["time"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|d| d.timestamp_millis());
        let base = t(&evs[0]).unwrap_or(0);
        let start = tokio::time::Instant::now();
        for mut v in evs {
            let due = Duration::from_millis((t(&v).unwrap_or(base) - base).max(0) as u64);
            tokio::select! {
                _ = tokio::time::sleep_until(start + due) => {}
                _ = stop_rx.changed() => return,
            }
            v["replay"] = json!(true);
            let _ = app.tx.send(Arc::new(v));
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        app.replay.lock().unwrap().take();
    });
    Json(json!({"replay": file, "events": n, "recorded_at": recorded_at})).into_response()
}

// ---------------------------------------------------------------- environment (status bar)

async fn probe_http(c: &reqwest::Client, url: &str) -> bool {
    c.get(url).timeout(Duration::from_secs(2)).send().await.map(|r| r.status().is_success()).unwrap_or(false)
}

async fn probe_tcp(addr: &str) -> bool {
    tokio::time::timeout(Duration::from_secs(2), tokio::net::TcpStream::connect(addr)).await.map(|r| r.is_ok()).unwrap_or(false)
}

async fn env_info(State(a): State<A>, h: HeaderMap) -> Json<Value> {
    let p = &a.plain;
    let m = &a.mtls;
    let gw = format!("{}/healthz", a.gateway);
    let (gateway, keycloak, order, customer, hr, vector, soar, ledger, wm, wi, wd, redteam, traffic) = tokio::join!(
        probe_http(p, &gw),
        probe_http(p, "http://keycloak:9000/health/ready"),
        probe_http(m, "https://svc-order:9444/healthz"),
        probe_http(m, "https://svc-customer:9444/healthz"),
        probe_http(m, "https://svc-hr:9444/healthz"),
        probe_http(p, "http://vector:8686/health"),
        probe_http(p, "http://soar:8080/healthz"),
        probe_http(m, "https://ledger:8443/healthz"),
        probe_tcp("wazuh-manager:55000"),
        probe_tcp("wazuh-indexer:9200"),
        probe_tcp("wazuh-dashboard:5601"),
        probe_http(p, "http://redteam:8099/healthz"),
        probe_http(p, "http://trafficgen:8098/healthz"),
    );
    // postgres is in Z4 (unreachable from here by design): svc-order's DB check answers for it.
    let postgres = a.mtls.get("https://svc-order:9444/healthz/db").timeout(Duration::from_secs(2)).send().await
        .map(|r| r.status().is_success()).unwrap_or(false);
    let list = [
        ("gateway", gateway), ("keycloak", keycloak), ("svc-order", order), ("svc-customer", customer), ("svc-hr", hr),
        ("postgres", postgres), ("vector", vector), ("soar", soar), ("ledger", ledger), ("console-api", true),
        ("wazuh-manager", wm), ("wazuh-indexer", wi), ("wazuh-dashboard", wd), ("redteam", redteam), ("trafficgen", traffic),
    ];
    let healthy = list.iter().filter(|(_, ok)| *ok).count();
    let who = a.verifier.verify(&h).ok();
    let replay = a.replay.lock().unwrap().as_ref().map(|r| json!({"file": r.label, "recorded_at": r.recorded_at}));
    let recording = a.recording.lock().unwrap().as_ref().map(|r| json!({"events": r.count}));
    Json(json!({
        "environment": "LOKAL",
        "containers": {"healthy": healthy, "total": list.len(), "probed": list.iter().map(|(n, ok)| json!({"name": n, "healthy": ok})).collect::<Vec<_>>()},
        "commit": a.commit,
        "mode": if replay.is_some() { "replay" } else { "live" },
        "replay": replay,
        "recording": recording,
        "time": now_wib(),
        "user": who.as_ref().map(|w| &w.user),
        "roles": who.as_ref().map(|w| &w.roles),
        "events_buffered": a.events.read().unwrap().len(),
    }))
}
