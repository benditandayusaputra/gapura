//! OCSF-style NDJSON events, shipped asynchronously to Vector.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use chrono::{FixedOffset, SecondsFormat, Utc};
use serde_json::{Value, json};
use tokio::sync::mpsc;

pub fn wib() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).expect("valid offset")
}

/// Current time in WIB, RFC 3339 with milliseconds.
pub fn now_wib() -> String {
    Utc::now().with_timezone(&wib()).to_rfc3339_opts(SecondsFormat::Millis, false)
}

pub fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

pub fn trace_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

#[derive(Clone)]
pub struct Emitter {
    tx: mpsc::Sender<Value>,
    source: Arc<str>,
    pub dropped: Arc<AtomicU64>,
}

impl Emitter {
    /// `sink`: Vector HTTP source URL. `None` logs to stdout only (tools, tests).
    pub fn new(source: &str, sink: Option<(String, reqwest::Client)>) -> Self {
        let (tx, mut rx) = mpsc::channel::<Value>(20_000);
        let echo = std::env::var("GAPURA_EVENT_ECHO").map(|v| v == "1").unwrap_or(true);
        tokio::spawn(async move {
            let mut buf: Vec<Value> = Vec::with_capacity(512);
            while let Some(first) = rx.recv().await {
                buf.push(first);
                // Small batching window keeps the pipeline near real time.
                let deadline = tokio::time::sleep(Duration::from_millis(50));
                tokio::pin!(deadline);
                loop {
                    tokio::select! {
                        _ = &mut deadline => break,
                        v = rx.recv() => match v { Some(v) => { buf.push(v); if buf.len() >= 500 { break } } None => break },
                    }
                }
                let body: String = buf.iter().map(|v| format!("{v}\n")).collect();
                if echo {
                    for v in &buf {
                        if v.get("class").and_then(Value::as_str) != Some("authorization") {
                            println!("{v}");
                        }
                    }
                }
                buf.clear();
                if let Some((url, client)) = &sink {
                    for attempt in 0..3 {
                        match client.post(url).header("content-type", "application/x-ndjson").body(body.clone()).send().await {
                            Ok(r) if r.status().is_success() => break,
                            Ok(r) => tracing::warn!("event sink status {}", r.status()),
                            Err(e) => tracing::warn!("event sink error (attempt {attempt}): {e}"),
                        }
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                }
            }
        });
        Self { tx, source: source.into(), dropped: Arc::new(AtomicU64::new(0)) }
    }

    pub fn emit(&self, mut ev: Value) {
        if let Some(o) = ev.as_object_mut() {
            o.entry("time").or_insert_with(|| json!(now_wib()));
            o.entry("source").or_insert_with(|| json!(&*self.source));
            o.entry("severity").or_insert_with(|| json!("info"));
            o.entry("simulated").or_insert(json!(false));
            o.entry("trace_id").or_insert_with(|| json!(trace_id()));
        }
        if self.tx.try_send(ev).is_err() {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Build the standard Vector sink from env: GAPURA_VECTOR_URL plus mTLS SVID.
pub fn emitter_from_env(source: &str, client: Option<reqwest::Client>) -> Emitter {
    let url = std::env::var("GAPURA_VECTOR_URL").ok().filter(|s| !s.is_empty());
    match (url, client) {
        (Some(u), Some(c)) => Emitter::new(source, Some((u, c))),
        _ => Emitter::new(source, None),
    }
}
