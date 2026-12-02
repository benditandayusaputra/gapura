//! svc-customer: 500 dummy customers in JKT, YOG, SBY, MKS. NIK and phone are encrypted per
//! column (pgcrypto, key from .secrets) and returned masked. Export needs a second approver.

use std::sync::Arc;

use anyhow::Result;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use common::server::ConnInfo;
use common::svc::{Kit, env, json_err, scenario};
use serde_json::{Value, json};
use tokio_postgres::Row;

type K = Arc<Kit>;

#[tokio::main]
async fn main() -> Result<()> {
    let kit = Kit::init("svc-customer").await?;
    let main = Router::new()
        .route("/customers", get(list))
        .route("/customers/{id}", get(detail))
        .route("/customers/export", post(export))
        .route("/approvals", get(approvals).post(approve))
        .route("/internal/customers/{id}/meta", get(meta))
        .route("/internal/approvals/{id}", get(approval_meta))
        .with_state(kit.clone());
    kit.run(main, Router::new()).await
}

fn mask(s: &str, keep: usize) -> String {
    let n = s.chars().count();
    s.chars().enumerate().map(|(i, c)| if i + keep >= n { c } else { '*' }).collect()
}

const SELECT: &str = "SELECT id, name, region, email, created, pgp_sym_decrypt(nik_enc, $1) AS nik, pgp_sym_decrypt(phone_enc, $1) AS phone FROM customers";

fn customer(r: &Row) -> Value {
    json!({
        "id": r.get::<_, String>("id"), "name": r.get::<_, String>("name"), "region": r.get::<_, String>("region"),
        "email": r.get::<_, String>("email"), "since": r.get::<_, chrono::NaiveDate>("created").to_string(),
        "nik": mask(&r.get::<_, String>("nik"), 4), "phone": mask(&r.get::<_, String>("phone"), 3),
    })
}

fn colkey() -> String {
    env("COL_KEY", "")
}

async fn list(State(k): State<K>, Extension(c): Extension<Arc<ConnInfo>>, h: HeaderMap, Query(q): Query<std::collections::HashMap<String, String>>) -> Response {
    if let Err(r) = k.identity(&h) {
        return r;
    }
    k.tls_event(&c, &h);
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    let limit: i64 = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(50).min(200);
    let rows = match q.get("region").filter(|r| *r != "ALL") {
        Some(region) => db.query(&format!("{SELECT} WHERE region = $2 ORDER BY id LIMIT $3"), &[&colkey(), region, &limit]).await,
        None => db.query(&format!("{SELECT} ORDER BY id LIMIT $2"), &[&colkey(), &limit]).await,
    };
    match rows {
        Ok(rows) => Json(json!({"customers": rows.iter().map(customer).collect::<Vec<_>>()})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn detail(State(k): State<K>, Path(id): Path<String>, h: HeaderMap) -> Response {
    if let Err(r) = k.identity(&h) {
        return r;
    }
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query_opt(&format!("{SELECT} WHERE id = $2"), &[&colkey(), &id]).await {
        Ok(Some(r)) => Json(customer(&r)).into_response(),
        Ok(None) => json_err(StatusCode::NOT_FOUND, "pelanggan tidak ditemukan"),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn export(State(k): State<K>, h: HeaderMap, Json(b): Json<Value>) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    let region = b["region"].as_str().unwrap_or("ALL").to_string();
    let n: i64 = if region == "ALL" {
        db.query_one("SELECT count(*) FROM customers", &[]).await.map(|r| r.get(0)).unwrap_or(0)
    } else {
        db.query_one("SELECT count(*) FROM customers WHERE region = $1", &[&region]).await.map(|r| r.get(0)).unwrap_or(0)
    };
    k.emitter.emit(json!({"class":"authorization","activity":"export_done","severity":"medium","scenario": scenario(&h),
        "actor":{"principal": a.sub,"user": a.user},"resource":{"type":"Customer","id":"ekspor","region": region},
        "detail": format!("ekspor {n} data pelanggan (termask) dengan persetujuan {}", b["approval_id"].as_str().unwrap_or("-"))}));
    Json(json!({"exported": n, "region": region, "format": "CSV termask", "approval_id": b["approval_id"]})).into_response()
}

async fn approve(State(k): State<K>, h: HeaderMap, Json(b): Json<Value>) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let requester = b["requester"].as_str().unwrap_or_default().to_string();
    if requester.is_empty() || requester == a.user {
        return json_err(StatusCode::BAD_REQUEST, "pemohon wajib orang lain");
    }
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    let region = b["region"].as_str().unwrap_or("ALL").to_string();
    match db
        .query_one("INSERT INTO approvals (id, requester, approver, region) VALUES ('APV-' || lpad(nextval('approval_seq')::text, 4, '0'), $1, $2, $3) RETURNING id",
            &[&requester, &a.user, &region]).await
    {
        Ok(r) => (StatusCode::CREATED, Json(json!({"id": r.get::<_, String>(0), "requester": requester, "approver": a.user, "region": region}))).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn approvals(State(k): State<K>, h: HeaderMap) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query("SELECT id, requester, approver, region, created_at FROM approvals WHERE requester = $1 OR approver = $1 ORDER BY created_at DESC", &[&a.user]).await {
        Ok(rows) => Json(json!({"approvals": rows.iter().map(|r| json!({"id": r.get::<_, String>(0), "requester": r.get::<_, String>(1),
            "approver": r.get::<_, String>(2), "region": r.get::<_, String>(3),
            "created_at": r.get::<_, chrono::DateTime<chrono::Utc>>(4).with_timezone(&common::event::wib()).to_rfc3339()})).collect::<Vec<_>>()})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn meta(State(k): State<K>, Path(id): Path<String>) -> Response {
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query_opt("SELECT region FROM customers WHERE id = $1", &[&id]).await {
        Ok(Some(r)) => Json(json!({"region": r.get::<_, String>(0)})).into_response(),
        _ => json_err(StatusCode::NOT_FOUND, "tidak ada"),
    }
}

async fn approval_meta(State(k): State<K>, Path(id): Path<String>) -> Response {
    let Ok(db) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match db.query_opt("SELECT requester, approver FROM approvals WHERE id = $1", &[&id]).await {
        Ok(Some(r)) => Json(json!({"requester": r.get::<_, String>(0), "approver": r.get::<_, String>(1)})).into_response(),
        _ => json_err(StatusCode::NOT_FOUND, "tidak ada"),
    }
}
