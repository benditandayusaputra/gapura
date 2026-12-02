//! SOAR mini (Z5): Wazuh alert -> playbook -> CAEP / Keycloak Admin API / gateway quarantine.
//! Every step is emitted as a `response` event with its timestamp (S8 timeline, S9).
//! Heartbeat watchdog: a service silent for more than 15 s raises `heartbeat_missing`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use common::event::{Emitter, emitter_from_env, now_ms, now_wib};
use common::server::{Hooks, serve_plain, serve_tls};
use common::tls::{self, ReloadingKey, spiffe};
use dashmap::DashMap;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};
use tokio::net::TcpListener;

const ISSUER_KC: &str = "https://auth.gapura.localhost/realms/nusaniaga";
const WATCHED: &[&str] = &["svc-order", "svc-customer", "svc-hr"];

struct Soar {
    emitter: Emitter,
    caep_key: EncodingKey,
    http: reqwest::Client,
    gateway: String,
    kc: String,
    kc_secret: String,
    last_beat: DashMap<String, Instant>,
    missing: DashMap<String, bool>,
    dedupe: DashMap<String, Instant>,
}
type S = Arc<Soar>;

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    tls::install_default_provider();
    tracing_subscriber::fmt().with_env_filter(env("RUST_LOG", "info")).init();
    let svid_dir = PathBuf::from(env("GAPURA_SVID_DIR", "/run/svid"));
    let ca = svid_dir.join("ca.crt");
    let svid = ReloadingKey::svid(&svid_dir, "soar")?;
    let s: S = Arc::new(Soar {
        emitter: emitter_from_env("soar", Some(tls::mtls_http_client(svid.clone(), &ca)?)),
        caep_key: EncodingKey::from_ec_pem(&std::fs::read(env("CAEP_KEY", "/run/keys/soar-caep.key"))?)?,
        http: reqwest::Client::builder().timeout(Duration::from_secs(10)).build()?,
        gateway: env("GATEWAY_INTERNAL", "http://172.30.5.10:8081"),
        kc: env("KC_INTERNAL", "http://keycloak:8080"),
        kc_secret: env("SOAR_CLIENT_SECRET", ""),
        last_beat: DashMap::new(),
        missing: DashMap::new(),
        dedupe: DashMap::new(),
    });

    let w = s.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            for svc in WATCHED {
                let Some(t) = w.last_beat.get(*svc).map(|t| *t) else { continue };
                let silent = t.elapsed();
                if silent > Duration::from_secs(15) && !w.missing.get(*svc).map(|v| *v).unwrap_or(false) {
                    w.missing.insert(svc.to_string(), true);
                    w.emitter.emit(json!({"class":"heartbeat","activity":"heartbeat_missing","severity":"critical",
                        "resource":{"type":"Service","id": svc},
                        "detail": format!("heartbeat {svc} hilang {:.1} detik (batas 15 detik)", silent.as_secs_f64()),
                        "heartbeat": {"silent_s": silent.as_secs_f64(), "threshold_s": 15},
                        "attack":{"mitre":"T1562.001","mitre_name":"Impair Defenses: Disable or Modify Tools","tactic":"Defense Impairment"}}));
                }
            }
        }
    });

    // Telemetry from Vector (mTLS, vector SVID only).
    let tel = Router::new().route("/events", post(events)).route("/healthz", get(|| async { "ok" })).with_state(s.clone());
    let cfg = tls::mtls_server_config(svid, &ca)?;
    let allowed = vec![spiffe("vector"), spiffe("console-api")];
    let hooks = Hooks { on_conn: Arc::new(move |c| c.peer_spiffe.as_ref().is_some_and(|p| allowed.contains(p))), ..Default::default() };
    // Wazuh integration webhook (custom-gapura), plain HTTP inside Z5.
    let hook = Router::new()
        .route("/wazuh", post(wazuh))
        .route("/reset", post(reset))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(s.clone());
    tracing::info!("soar: telemetry :8443 (mTLS), wazuh webhook :8080");
    tokio::join!(
        serve_tls(TcpListener::bind("0.0.0.0:8443").await?, Arc::new(move |_| Some(cfg.clone())), hooks, tel),
        serve_plain(TcpListener::bind("0.0.0.0:8080").await?, hook)
    );
    Ok(())
}

async fn events(State(s): State<S>, body: String) -> &'static str {
    for line in body.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        if v["class"] == "heartbeat" && v["activity"] == "beat" {
            if let Some(svc) = v["service"].as_str() {
                s.last_beat.insert(svc.to_string(), Instant::now());
                if s.missing.insert(svc.to_string(), false) == Some(true) {
                    s.emitter.emit(json!({"class":"heartbeat","activity":"heartbeat_restored","resource":{"type":"Service","id": svc}}));
                }
            }
        }
    }
    "ok"
}

async fn reset(State(s): State<S>) -> Json<Value> {
    s.dedupe.clear();
    s.missing.clear();
    s.last_beat.clear();
    Json(json!({"reset": true}))
}

/// One incident run: emits every step with absolute time and offset from the alert.
struct Run<'a> {
    s: &'a Soar,
    incident: String,
    playbook: &'static str,
    scenario: Value,
    t0: i64,
    steps: Vec<Value>,
}

impl Run<'_> {
    fn step(&mut self, name: &str, ok: bool, detail: String) {
        let t = now_ms();
        let step = json!({"step": name, "ok": ok, "time": now_wib(), "offset_ms": t - self.t0, "detail": detail});
        self.s.emitter.emit(json!({"class":"response","activity":"playbook_step","severity": if ok { "high" } else { "critical" },
            "trace_id": self.incident, "scenario": self.scenario, "playbook": self.playbook, "step": step,
            "detail": format!("{}: {}", self.playbook, step["detail"].as_str().unwrap_or(""))}));
        self.steps.push(step);
    }
}

async fn wazuh(State(s): State<S>, Json(alert): Json<Value>) -> Json<Value> {
    let rule = alert["rule"]["id"].as_str().unwrap_or("").to_string();
    let data = alert.get("data").cloned().unwrap_or(json!({}));
    let playbook: &'static str = match rule.as_str() {
        "100100" => "honeytoken",
        "100110" => "dpop-replay",
        "100130" => "high-risk",
        "100140" => "defense-impairment",
        "100150" => "ledger-tamper",
        _ => return Json(json!({"ignored": rule})),
    };
    let user = data["actor"]["user"].as_str().map(str::to_owned)
        .or_else(|| data["actor"]["principal"].as_str().and_then(|p| p.split('"').nth(1)).map(str::to_owned));
    let service = data["resource"]["id"].as_str().map(str::to_owned);
    let key = format!("{playbook}:{}", user.clone().or(service.clone()).unwrap_or_default());
    if s.dedupe.get(&key).is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
        return Json(json!({"deduplicated": key}));
    }
    s.dedupe.insert(key, Instant::now());

    let incident = format!("INC-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    let mut run = Run { s: &s, incident: incident.clone(), playbook, scenario: data["scenario"].clone(), t0: now_ms(), steps: vec![] };
    let alert_wib = alert["timestamp"].as_str()
        .and_then(|t| chrono::DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.3f%z").ok())
        .map(|t| t.with_timezone(&common::event::wib()).format("%H:%M:%S%.3f WIB").to_string())
        .unwrap_or_else(|| "-".into());
    run.step("alert_received", true, format!("alert Wazuh aturan {rule} level {} diterima (alert dibuat {alert_wib})",
        alert["rule"]["level"]));
    let severity = match playbook { "honeytoken" | "defense-impairment" | "ledger-tamper" => "critical", _ => "high" };

    match playbook {
        "honeytoken" | "dpop-replay" | "high-risk" => {
            let Some(u) = user.clone() else {
                run.step("subject_missing", false, "alert tanpa subjek pengguna".into());
                return Json(json!({"incident": incident}));
            };
            match s.kc_user(&u).await {
                Ok((id, _)) => {
                    let reason = match playbook {
                        "honeytoken" => "Akses honeytoken: akun dianggap dibobol",
                        "dpop-replay" => "Token dipakai dengan kunci DPoP lain atau diputar ulang",
                        _ => "Skor risiko di atas 80",
                    };
                    match s.caep(&id, reason, &incident, &run.scenario).await {
                        Ok(jti) => run.step("caep_sent", true, format!("CAEP session-revoked (SET ES256, jti {jti}) diterima gateway untuk {u}")),
                        Err(e) => run.step("caep_sent", false, format!("CAEP gagal: {e:#}")),
                    }
                    match s.kc_logout(&id).await {
                        Ok(()) => run.step("keycloak_logout", true, format!("semua sesi {u} di Keycloak di-logout")),
                        Err(e) => run.step("keycloak_logout", false, format!("logout Keycloak gagal: {e:#}")),
                    }
                    if playbook == "honeytoken" {
                        match s.kc_disable(&id).await {
                            Ok(()) => run.step("user_quarantined", true, format!("akun {u} dinonaktifkan (karantina) sampai triase")),
                            Err(e) => run.step("user_quarantined", false, format!("karantina akun gagal: {e:#}")),
                        }
                    }
                }
                Err(e) => run.step("subject_lookup", false, format!("pengguna {u} tidak ditemukan: {e:#}")),
            }
        }
        "defense-impairment" => {
            let svc = service.clone().unwrap_or_default();
            let r = s.http.post(format!("{}/internal/quarantine", s.gateway))
                .json(&json!({"service": svc, "reason": "heartbeat telemetri hilang (Defense Impairment)", "by": "soar", "incident": incident, "scenario": run.scenario}))
                .send().await;
            match r {
                Ok(r) if r.status().is_success() => run.step("service_quarantined", true, format!("{svc} dikarantina di gateway: permintaan ke {svc} dijawab 503")),
                Ok(r) => run.step("service_quarantined", false, format!("gateway menjawab {}", r.status())),
                Err(e) => run.step("service_quarantined", false, e.to_string()),
            }
            run.step("incident_escalated", true, "insiden dinaikkan ke kritis, tim krisis diberi tahu (simulasi)".into());
        }
        _ => {
            run.step("incident_escalated", true, "integritas ledger rusak: insiden kritis, bukti dibekukan untuk forensik".into());
        }
    }

    let total = now_ms() - run.t0;
    s.emitter.emit(json!({"class":"response","activity":"playbook_completed","severity": severity,
        "trace_id": incident, "scenario": run.scenario, "playbook": playbook,
        "incident": {"id": incident, "rule": rule, "level": alert["rule"]["level"], "alert_time": alert["timestamp"],
            "alert_id": alert["id"], "subject": user, "service": service, "severity": severity,
            "source_trace": data["trace_id"], "source_time": data["time"], "steps": run.steps, "duration_ms": total,
            "mitre": data["attack"]},
        "detail": format!("playbook {playbook} selesai dalam {total} ms")}));
    Json(json!({"incident": incident, "playbook": playbook}))
}

impl Soar {
    async fn caep(&self, sub: &str, reason: &str, incident: &str, scenario: &Value) -> Result<String> {
        let jti = uuid::Uuid::new_v4().simple().to_string();
        let now = now_ms() / 1000;
        let set = json!({
            "iss": "https://soar.gapura.internal", "aud": "https://gateway.gapura.internal", "iat": now, "jti": jti,
            "sub_id": {"format": "iss_sub", "iss": ISSUER_KC, "sub": sub},
            "events": {"https://schemas.openid.net/secevent/caep/event-type/session-revoked": {
                "event_timestamp": now, "initiating_entity": "policy", "reason_admin": {"id": reason}}},
            "gapura_incident": incident, "gapura_scenario": scenario,
        });
        let mut h = Header::new(Algorithm::ES256);
        h.typ = Some("secevent+jwt".into());
        h.kid = Some("soar-caep".into());
        let token = jsonwebtoken::encode(&h, &set, &self.caep_key)?;
        let r = self.http.post(format!("{}/ssf/v1/events", self.gateway))
            .header("content-type", "application/secevent+jwt").body(token).send().await?;
        if r.status() != reqwest::StatusCode::ACCEPTED {
            bail!("gateway menjawab {}", r.status());
        }
        Ok(jti)
    }

    async fn kc_token(&self) -> Result<String> {
        let r: Value = self.http.post(format!("{}/realms/nusaniaga/protocol/openid-connect/token", self.kc))
            .form(&[("grant_type", "client_credentials"), ("client_id", "soar"), ("client_secret", &self.kc_secret)])
            .send().await?.error_for_status()?.json().await?;
        r["access_token"].as_str().map(str::to_owned).context("no token")
    }

    async fn kc_user(&self, username: &str) -> Result<(String, Value)> {
        let t = self.kc_token().await?;
        let users: Vec<Value> = self.http.get(format!("{}/admin/realms/nusaniaga/users", self.kc))
            .query(&[("username", username), ("exact", "true")]).bearer_auth(&t)
            .send().await?.error_for_status()?.json().await?;
        let u = users.into_iter().next().context("user not found")?;
        Ok((u["id"].as_str().unwrap_or_default().to_string(), u))
    }

    async fn kc_logout(&self, id: &str) -> Result<()> {
        let t = self.kc_token().await?;
        self.http.post(format!("{}/admin/realms/nusaniaga/users/{id}/logout", self.kc)).bearer_auth(&t)
            .send().await?.error_for_status()?;
        Ok(())
    }

    async fn kc_disable(&self, id: &str) -> Result<()> {
        let t = self.kc_token().await?;
        let mut u: Value = self.http.get(format!("{}/admin/realms/nusaniaga/users/{id}", self.kc)).bearer_auth(&t)
            .send().await?.error_for_status()?.json().await?;
        u["enabled"] = json!(false);
        let mut attrs = u["attributes"].as_object().cloned().unwrap_or_default();
        attrs.insert("gapura_quarantine".into(), json!([now_wib()]));
        u["attributes"] = Value::Object(attrs);
        self.http.put(format!("{}/admin/realms/nusaniaga/users/{id}", self.kc)).bearer_auth(&t).json(&u)
            .send().await?.error_for_status()?;
        Ok(())
    }
}

