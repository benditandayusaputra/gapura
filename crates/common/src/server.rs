//! TLS accept loop shared by the gateway and the services. Records the negotiated
//! TLS group per connection and hands it to handlers as a request extension.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use hyper::Request;
use hyper::body::Incoming;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use rustls::ServerConfig;
use rustls::server::Acceptor;
use tokio::net::TcpListener;
use tokio_rustls::LazyConfigAcceptor;
use tower::ServiceExt;

use crate::tls::spiffe_id;

#[derive(Clone, Debug, Default)]
pub struct ConnInfo {
    pub peer: Option<SocketAddr>,
    pub sni: Option<String>,
    pub tls_version: String,
    pub tls_group: String,
    pub peer_spiffe: Option<String>,
    pub handshake_us: u64,
}

pub type Picker = Arc<dyn Fn(Option<&str>) -> Option<Arc<ServerConfig>> + Send + Sync>;
/// Called after a successful handshake; return false to drop the connection.
pub type OnConn = Arc<dyn Fn(&ConnInfo) -> bool + Send + Sync>;
/// Called when the handshake fails: (peer, sni, error).
pub type OnFail = Arc<dyn Fn(SocketAddr, Option<&str>, &str) + Send + Sync>;

pub struct Hooks {
    pub on_conn: OnConn,
    pub on_fail: OnFail,
}

impl Default for Hooks {
    fn default() -> Self {
        Self { on_conn: Arc::new(|_| true), on_fail: Arc::new(|_, _, _| {}) }
    }
}

pub async fn serve_tls(listener: TcpListener, picker: Picker, hooks: Hooks, app: Router) {
    let hooks = Arc::new(hooks);
    loop {
        let (tcp, peer) = match listener.accept().await {
            Ok(x) => x,
            Err(e) => {
                tracing::warn!("accept: {e}");
                continue;
            }
        };
        let _ = tcp.set_nodelay(true);
        let picker = picker.clone();
        let hooks = hooks.clone();
        let app = app.clone();
        tokio::spawn(async move {
            let t0 = Instant::now();
            let start = match LazyConfigAcceptor::new(Acceptor::default(), tcp).await {
                Ok(s) => s,
                Err(e) => return (hooks.on_fail)(peer, None, &e.to_string()),
            };
            let sni = start.client_hello().server_name().map(str::to_owned);
            let Some(cfg) = picker(sni.as_deref()) else {
                return (hooks.on_fail)(peer, sni.as_deref(), "unknown server name");
            };
            let tls = match start.into_stream(cfg).await {
                Ok(t) => t,
                Err(e) => return (hooks.on_fail)(peer, sni.as_deref(), &e.to_string()),
            };
            let (_, conn) = tls.get_ref();
            let info = ConnInfo {
                peer: Some(peer),
                sni,
                tls_version: conn
                    .protocol_version()
                    .map(|v| format!("{v:?}").replace("TLSv1_3", "TLSv1.3"))
                    .unwrap_or_default(),
                tls_group: conn
                    .negotiated_key_exchange_group()
                    .map(|g| format!("{:?}", g.name()))
                    .unwrap_or_default(),
                peer_spiffe: conn.peer_certificates().and_then(|c| c.first()).and_then(spiffe_id),
                handshake_us: t0.elapsed().as_micros() as u64,
            };
            if !(hooks.on_conn)(&info) {
                return;
            }
            let info = Arc::new(info);
            let svc = hyper::service::service_fn(move |mut req: Request<Incoming>| {
                req.extensions_mut().insert(info.clone());
                let app = app.clone();
                async move { app.oneshot(req.map(Body::new)).await }
            });
            let _ = auto::Builder::new(TokioExecutor::new())
                .serve_connection_with_upgrades(TokioIo::new(tls), svc)
                .await;
        });
    }
}

/// Plain HTTP (only for listeners bound to internal security-zone addresses).
pub async fn serve_plain(listener: TcpListener, app: Router) {
    let _ = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await;
}
