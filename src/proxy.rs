use crate::config::{ElephostConfig, VhostConfig};
use crate::discovery::{discover_all, resolve_preferred};
use crate::mailcatcher::MailStore;
use crate::quickapp::create_quick_app;
use crate::supervisor::Supervisor;
use crate::ui::DASHBOARD_HTML;
use axum::body::Body;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode};
use axum::response::{Html, IntoResponse, Json};
use axum::routing::{delete, get, post};
use axum::Router;
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::process::Command;
use tokio::sync::RwLock;
use tokio_rustls::TlsAcceptor;
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<RwLock<ElephostConfig>>,
    pub supervisor: Supervisor,
    pub mail_store: MailStore,
}

const LOGO_BYTES: &[u8] = include_bytes!("../assets/logo.jpg");

#[derive(Serialize)]
struct StatusResponse {
    os: &'static str,
    arch: &'static str,
    root_dir: String,
    http_port: u16,
    https_port: u16,
    vhosts: Vec<VhostConfig>,
    services: Vec<ServiceItem>,
}

#[derive(Serialize)]
struct ServiceItem {
    name: String,
    running: bool,
    port: Option<u16>,
    pid: Option<u32>,
}

#[derive(Deserialize)]
struct QuickAppReq {
    name: String,
    template: String,
}

pub fn build_dashboard_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Html(DASHBOARD_HTML) }))
        .route("/logo.jpg", get(|| async {
            ([(axum::http::header::CONTENT_TYPE, "image/jpeg")], LOGO_BYTES)
        }))
        .route("/api/status", get(api_status))
        .route("/api/services/:name/:action", post(api_service_action))
        .route("/api/mail", get(api_list_mail))
        .route("/api/mail", delete(api_clear_mail))
        .route("/api/quickapp", post(api_quickapp))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn api_status(State(state): State<AppState>) -> Json<StatusResponse> {
    let cfg = state.config.read().await;
    let running = state.supervisor.statuses().await;
    let mut services = Vec::new();
    for (name, sc) in &cfg.services {
        let active = running.iter().find(|r| &r.name == name);
        services.push(ServiceItem {
            name: name.clone(),
            running: active.map(|a| a.running).unwrap_or(false),
            port: sc.port,
            pid: active.and_then(|a| a.pid),
        });
    }
    Json(StatusResponse {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        root_dir: cfg.general.root_dir.display().to_string(),
        http_port: cfg.ports.http,
        https_port: cfg.ports.https,
        vhosts: cfg.vhosts.clone(),
        services,
    })
}

async fn api_service_action(
    State(state): State<AppState>,
    AxumPath((name, action)): AxumPath<(String, String)>,
) -> impl IntoResponse {
    if action == "stop" {
        let _ = state.supervisor.stop_service(&name).await;
        return Json(serde_json::json!({ "ok": true, "action": "stopped" }));
    }
    if action == "start" {
        let cfg = state.config.read().await;
        let discovered = discover_all(&cfg.general.bin_dir);
        let svc = cfg.services.get(&name).cloned();
        if let Some(sc) = svc {
            let bin = sc.binary.or_else(|| {
                resolve_preferred(&discovered, &cfg.versions, &name).map(|b| b.path)
            });
            if let Some(bin_path) = bin {
                match state
                    .supervisor
                    .start_service(&name, &bin_path, &sc.args, sc.port)
                    .await
                {
                    Ok(pid) => {
                        return Json(serde_json::json!({ "ok": true, "pid": pid }));
                    }
                    Err(e) => {
                        return Json(serde_json::json!({ "ok": false, "error": e.to_string() }));
                    }
                }
            }
        }
    }
    Json(serde_json::json!({ "ok": false, "error": "Binary not found or invalid action" }))
}

async fn api_list_mail(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.mail_store.list().await)
}

async fn api_clear_mail(State(state): State<AppState>) -> impl IntoResponse {
    state.mail_store.clear().await;
    Json(serde_json::json!({ "ok": true }))
}

async fn api_quickapp(
    State(state): State<AppState>,
    Json(req): Json<QuickAppReq>,
) -> impl IntoResponse {
    let mut cfg = state.config.write().await;
    match create_quick_app(&mut cfg, &req.name, &req.template) {
        Ok(msg) => Json(serde_json::json!({ "ok": true, "message": msg })),
        Err(e) => Json(serde_json::json!({ "ok": false, "message": e.to_string() })),
    }
}

pub fn build_proxy_router(state: AppState) -> Router {
    Router::new()
        .fallback(handle_vhost_request)
        .with_state(state)
}

async fn handle_vhost_request(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Response<Body> {
    let host = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost")
        .split(':')
        .next()
        .unwrap_or("localhost")
        .to_lowercase();

    let cfg = state.config.read().await.clone();
    let vhost = cfg
        .vhosts
        .iter()
        .find(|v| v.domain.to_lowercase() == host)
        .or_else(|| cfg.vhosts.first());

    let Some(vhost) = vhost else {
        return Html(
            "<h1>Elephost is running!</h1><p>No projects in <code>www/</code> yet. Run <code>elephost new myapp</code>.</p>",
        )
        .into_response();
    };

    let req_path = req.uri().path();
    let safe_rel = sanitize_rel_path(req_path);
    let mut target = vhost.document_root.join(&safe_rel);

    if target.is_dir() {
        let idx_php = target.join("index.php");
        let idx_html = target.join("index.html");
        if idx_php.is_file() {
            target = idx_php;
        } else if idx_html.is_file() {
            target = idx_html;
        }
    }

    if !target.exists() {
        // Front-controller fallback (Laravel / SPA)
        let root_php = vhost.document_root.join("index.php");
        let root_html = vhost.document_root.join("index.html");
        if root_php.is_file() {
            target = root_php;
        } else if root_html.is_file() {
            target = root_html;
        } else {
            return (StatusCode::NOT_FOUND, "404 Not Found — Elephost").into_response();
        }
    }

    if target.extension().and_then(|e| e.to_str()) == Some("php") {
        return execute_php(&cfg, &target, req.method(), req_path).await;
    }

    serve_static_file(&target).await
}

fn sanitize_rel_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim_start_matches('/');
    let mut clean = PathBuf::new();
    for comp in Path::new(trimmed).components() {
        if let Component::Normal(c) = comp {
            clean.push(c);
        }
    }
    clean
}

async fn execute_php(
    cfg: &ElephostConfig,
    script: &Path,
    method: &Method,
    uri_path: &str,
) -> Response<Body> {
    let discovered = discover_all(&cfg.general.bin_dir);
    let Some(php) = resolve_preferred(&discovered, &cfg.versions, "php") else {
        return (
            StatusCode::BAD_GATEWAY,
            "PHP binary not found. Place PHP in bin/php/<version>/ or install php on PATH.",
        )
            .into_response();
    };

    let mut cmd = Command::new(&php.path);
    cmd.arg(script)
        .env("REQUEST_METHOD", method.as_str())
        .env("REQUEST_URI", uri_path)
        .env("SCRIPT_FILENAME", script);

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd.output().await;

    match output {
        Ok(out) => {
            if out.status.success() {
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/html; charset=utf-8")
                    .body(Body::from(out.stdout))
                    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
            } else {
                let err = String::from_utf8_lossy(&out.stderr).to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, err).into_response()
            }
        }
        Err(e) => (StatusCode::BAD_GATEWAY, format!("Failed to run PHP: {e}")).into_response(),
    }
}

async fn serve_static_file(path: &Path) -> Response<Body> {
    match tokio::fs::read(path).await {
        Ok(bytes) => {
            let mime = guess_mime(path);
            let mut headers = HeaderMap::new();
            if let Ok(val) = HeaderValue::from_str(mime) {
                headers.insert("content-type", val);
            }
            (StatusCode::OK, headers, bytes).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
    }
}

fn guess_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub async fn run_http_server(port: u16, app: Router) -> anyhow::Result<()> {
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    info!(addr = %addr, "HTTP server listening");
    axum::serve(listener, app).await?;
    Ok(())
}

pub async fn run_https_server(
    port: u16,
    app: Router,
    tls_config: Arc<rustls::ServerConfig>,
) -> anyhow::Result<()> {
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    let acceptor = TlsAcceptor::from(tls_config);
    info!(addr = %addr, "HTTPS server listening");

    loop {
        let (stream, _) = match listener.accept().await {
            Ok(pair) => pair,
            Err(e) => {
                warn!(error = %e, "HTTPS accept error");
                continue;
            }
        };
        let acceptor = acceptor.clone();
        let service = app.clone();
        tokio::spawn(async move {
            let Ok(tls_stream) = acceptor.accept(stream).await else {
                return;
            };
            let io = TokioIo::new(tls_stream);
            let hyper_service = hyper_util::service::TowerToHyperService::new(service.clone());
            let _ = hyper_util::server::conn::auto::Builder::new(
                hyper_util::rt::TokioExecutor::new(),
            )
            .serve_connection(io, hyper_service)
            .await;
        });
    }
}
