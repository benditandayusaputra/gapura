//! svc-order: orders of PT Nusa Niaga Digital. RLS is the second layer against BOLA.

use std::sync::Arc;

use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use common::server::ConnInfo;
use common::svc::{Kit, json_err, scenario};
use futures_util::FutureExt;
use serde_json::{Value, json};
use tokio_postgres::Row;

type K = Arc<Kit>;

#[tokio::main]
async fn main() -> Result<()> {
    let kit = Kit::init("svc-order").await?;
    let main = Router::new()
        .route("/orders", get(list).post(create))
        .route("/orders/{id}", get(detail))
        .route("/internal/orders/{id}/meta", get(meta))
        .with_state(kit.clone());
    let sim = Router::new()
        .route("/sim/lateral", post(lateral))
        .route("/sim/rls-probe", post(rls_probe))
        .with_state(kit.clone());
    kit.run(main, sim).await
}

fn order_json(r: &Row) -> Value {
    json!({
        "id": r.get::<_, String>("id"),
        "customer": r.get::<_, String>("customer_id"),
        "placed_at": r.get::<_, chrono::DateTime<chrono::Utc>>("placed_at").with_timezone(&common::event::wib()).to_rfc3339(),
        "total": r.get::<_, i64>("total"),
        "status": r.get::<_, String>("status"),
        "items": r.get::<_, Value>("items"),
    })
}

const COLS: &str = "id, customer_id, placed_at, total, status, items";

async fn list(State(k): State<K>, Extension(c): Extension<Arc<ConnInfo>>, h: HeaderMap) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    k.tls_event(&c, &h);
    let sql = format!("SELECT {COLS} FROM orders ORDER BY placed_at DESC");
    let res = k.with_principal(&a.user, |tx| async move { Ok(tx.query(&sql, &[]).await?) }.boxed()).await;
    match res {
        Ok(rows) => Json(json!({"orders": rows.iter().map(order_json).collect::<Vec<_>>()})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn detail(State(k): State<K>, Path(id): Path<String>, h: HeaderMap) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let sql = format!("SELECT {COLS} FROM orders WHERE id = $1");
    let res = k.with_principal(&a.user, |tx| async move { Ok(tx.query(&sql, &[&id]).await?) }.boxed()).await;
    match res {
        Ok(rows) if rows.is_empty() => json_err(StatusCode::NOT_FOUND, "pesanan tidak ditemukan"),
        Ok(rows) => Json(order_json(&rows[0])).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

async fn create(State(k): State<K>, h: HeaderMap, Json(b): Json<Value>) -> Response {
    let a = match k.identity(&h) { Ok(a) => a, Err(r) => return r };
    let items = b.get("items").cloned().unwrap_or(json!([]));
    let total: i64 = items.as_array().map(|v| v.iter().map(|i| i["price"].as_i64().unwrap_or(0) * i["qty"].as_i64().unwrap_or(1)).sum()).unwrap_or(0);
    if total <= 0 {
        return json_err(StatusCode::BAD_REQUEST, "items kosong");
    }
    let user = a.user.clone();
    let res = k
        .with_principal(&a.user, |tx| {
            async move {
                let id: String = tx.query_one("SELECT 'ORD-2026-' || lpad(nextval('order_seq')::text, 5, '0')", &[]).await?.get(0);
                tx.execute("INSERT INTO orders (id, customer_id, placed_at, total, status, items) VALUES ($1, $2, now(), $3, 'Diproses', $4)",
                    &[&id, &user, &total, &items]).await?;
                Ok(id)
            }
            .boxed()
        })
        .await;
    match res {
        Ok(id) => (StatusCode::CREATED, Json(json!({"id": id, "total": total}))).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// PIP for the gateway: owner of an order (SECURITY DEFINER function, bypasses RLS on purpose).
async fn meta(State(k): State<K>, Path(id): Path<String>) -> Response {
    let Ok(c) = k.db.get().await else { return json_err(StatusCode::SERVICE_UNAVAILABLE, "db") };
    match c.query_opt("SELECT gapura_order_owner($1)", &[&id]).await {
        Ok(Some(r)) => match r.get::<_, Option<String>>(0) {
            Some(owner) => Json(json!({"id": id, "owner": owner})).into_response(),
            None => json_err(StatusCode::NOT_FOUND, "tidak ada"),
        },
        _ => json_err(StatusCode::NOT_FOUND, "tidak ada"),
    }
}

/// S4 second layer: run the order query as the application role with another principal.
async fn rls_probe(State(k): State<K>, Json(b): Json<Value>) -> Response {
    let principal = b["principal"].as_str().unwrap_or_default().to_string();
    let id = b["order_id"].as_str().unwrap_or_default().to_string();
    let p2 = principal.clone();
    let id2 = id.clone();
    let res = k
        .with_principal(&principal, |tx| {
            async move {
                let role: String = tx.query_one("SELECT current_user::text", &[]).await?.get(0);
                let n: i64 = tx.query_one("SELECT count(*) FROM orders WHERE id = $1", &[&id2]).await?.get(0);
                Ok((role, n))
            }
            .boxed()
        })
        .await;
    match res {
        Ok((role, n)) => {
            k.emitter.emit(json!({"class":"authorization","activity":"rls_probe","simulated": true,
                "scenario": b["scenario"], "actor":{"principal": format!("Customer::\"{p2}\"")},
                "resource":{"type":"Order","id": id},"decision": if n == 0 { "deny" } else { "allow" },
                "policy":["postgres RLS own_orders"],
                "detail": format!("kueri langsung sebagai peran {role} dengan app.principal_id={p2}: {n} baris")}));
            Json(json!({"db_role": role, "principal_id": p2, "order_id": id, "rows": n,
                "sql": "SET LOCAL app.principal_id = $principal; SELECT count(*) FROM orders WHERE id = $order"})).into_response()
        }
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// S7 step 2: this service, assumed compromised, tries to call svc-hr with its own SVID.
async fn lateral(State(k): State<K>, h: HeaderMap) -> Response {
    let target = "https://svc-hr:8443/documents";
    let res = k.http.get(target).send().await;
    let (ok, detail) = match res {
        Ok(r) => (r.status().is_success(), format!("svc-hr menjawab HTTP {}", r.status())),
        Err(e) => (false, format!("koneksi ditolak: {e}")),
    };
    k.emitter.emit(json!({"class":"system","activity":"lateral_attempt","simulated": true,"severity":"high",
        "scenario": scenario(&h).or(Some("S7".into())), "actor":{"spiffe": common::tls::spiffe("svc-order")},
        "resource":{"type":"Service","id":"svc-hr"},"decision": if ok { "allow" } else { "deny" },
        "detail": format!("svc-order (dianggap dikuasai) mencoba memanggil svc-hr: {detail}"),"attack":{"mitre":"T1021"}}));
    Json(json!({"from":"svc-order","to":"svc-hr","succeeded": ok,"detail": detail})).into_response()
}
