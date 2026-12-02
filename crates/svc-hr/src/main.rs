//! svc-hr: HR documents. Holds one honeytoken ("Rekap Gaji Direksi 2026.xlsx").

use std::sync::Arc;

use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use common::server::ConnInfo;
use common::svc::{Kit, json_err, scenario};
use serde_json::{Value, json};
use tokio_postgres::Row;

type K = Arc<Kit>;

#[tokio::main]
async fn main() -> Result<()> {
    let kit = Kit::init("svc-hr").await?;
    let main = Router::new()
        .route("/documents", get(list))
        .route("/documents/{id}", get(detail))
        .route("/internal/documents/{id}/meta", get(meta))
        .with_state(kit.clone());
    kit.run(main, Router::new()).await
}

fn doc(r: &Row, with_body: bool) -> Value {
    let mut v = json!({
        "id": r.get::<_, String>("id"),
        "title": r.get::<_, String>("title"),
        "filename": r.get::<_, String>("filename"),
        "sensitivity": r.get::<_, String>("sensitivity"),
        "department": r.get::<_, String>("department"),
        "updated": r.get::<_, chrono::NaiveDate>("updated").to_string(),
    });
    if with_body {
        v["summary"] = json!(r.get::<_, String>("summary"));
    }
    v
}

async fn list(State(k): State<K>, Extension(c): Extension<Arc<ConnInfo>>, h: HeaderMap) -> Response {
    if let Err(r) = k.identity(&h) {
        return r;
    }
    k.tls_event(&c, &h);
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query("SELECT * FROM documents ORDER BY updated DESC", &[]).await {
        Ok(rows) => Json(json!({"documents": rows.iter().map(|r| doc(r, false)).collect::<Vec<_>>()})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn detail(State(k): State<K>, Path(id): Path<String>, h: HeaderMap) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    let row = match db.query_opt("SELECT * FROM documents WHERE id = $1", &[&id]).await {
        Ok(Some(r)) => r,
        Ok(None) => return json_err(StatusCode::NOT_FOUND, "dokumen tidak ditemukan"),
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };
    if row.get::<_, bool>("is_honeytoken") {
        // The trap: access is allowed, then detected. Nothing in normal work opens this file.
        k.emitter.emit(json!({"class":"detection","activity":"honeytoken_access","severity":"critical",
            "scenario": scenario(&h), "trace_id": a.trace,
            "actor":{"principal": a.sub, "user": a.user, "session": a.sid},
            "resource":{"type":"Document","id": id,"title": row.get::<_, String>("title"),"is_honeytoken": true},
            "action":"document:read","decision":"allow",
            "detail":"berkas umpan (honeytoken) dibuka: tidak dipakai proses bisnis apa pun",
            "attack":{"mitre":"T1005","mitre_name":"Data from Local System","tactic":"TA0009 Collection"}}));
    }
    Json(doc(&row, true)).into_response()
}

async fn meta(State(k): State<K>, Path(id): Path<String>) -> Response {
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query_opt("SELECT title, sensitivity, is_honeytoken FROM documents WHERE id = $1", &[&id]).await {
        Ok(Some(r)) => Json(json!({"title": r.get::<_, String>(0), "sensitivity": r.get::<_, String>(1), "is_honeytoken": r.get::<_, bool>(2)})).into_response(),
        _ => json_err(StatusCode::NOT_FOUND, "tidak ada"),
    }
}
