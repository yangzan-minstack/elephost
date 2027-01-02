use crate::config::{detect_lan_ip, ElephostConfig, VhostConfig};
use crate::discovery::{discover_all, resolve_preferred};
use crate::mailcatcher::MailStore;
use crate::quickapp::create_quick_app;
use crate::supervisor::Supervisor;
use crate::ui::DASHBOARD_HTML;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path as AxumPath, State};
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Json};
use axum::routing::{delete, get, post};
use axum::Router;
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::process::Command;
use tokio::sync::RwLock;
use tokio_rustls::TlsAcceptor;
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize)]
pub struct LanClientInfo {
    pub ip: String,
    pub user_agent: String,
    pub first_seen: String,
    pub last_seen: String,
    pub kicked: bool,
    pub kick_reason: Option<String>,
    pub activities: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanReport {
    pub id: String,
    pub ip: String,
    pub sender: String,
    pub is_admin: bool,
    pub category: String,
    pub message: String,
    pub reply_to_sender: Option<String>,
    pub reply_to_text: Option<String>,
    pub page: String,
    pub sent_at: String,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<RwLock<ElephostConfig>>,
    pub supervisor: Supervisor,
    pub mail_store: MailStore,
    pub lan_clients: Arc<RwLock<BTreeMap<String, LanClientInfo>>>,
    pub lan_reports: Arc<RwLock<Vec<LanReport>>>,
}

const LOGO_BYTES: &[u8] = include_bytes!("../assets/logo.jpg");
const LOGO_ICO_BYTES: &[u8] = include_bytes!("../assets/logo.ico");
const KICKED_BG_BYTES: &[u8] = include_bytes!("../assets/kicked-bg.png");

#[derive(Serialize)]
struct StatusResponse {
    version: &'static str,
    git_sha: &'static str,
    os: &'static str,
    arch: &'static str,
    root_dir: String,
    http_port: u16,
    https_port: u16,
    smtp_port: u16,
    dashboard_port: u16,
    lan_enabled: bool,
    lan_ip: Option<String>,
    lan_has_password: bool,
    lan_password: Option<String>,
    lan_floating_widget: bool,
    vhosts: Vec<VhostConfig>,
    services: Vec<ServiceItem>,
}

#[derive(Deserialize)]
struct LanUpdateReq {
    enabled: Option<bool>,
    password: Option<String>,
    clear_password: Option<bool>,
    floating_widget: Option<bool>,
}

#[derive(Deserialize)]
struct LanReportReq {
    sender: Option<String>,
    category: Option<String>,
    message: String,
    reply_to_sender: Option<String>,
    reply_to_text: Option<String>,
    page: Option<String>,
}

#[derive(Deserialize)]
struct PortsUpdateReq {
    http: Option<u16>,
    https: Option<u16>,
    dashboard: Option<u16>,
    smtp: Option<u16>,
    mysql: Option<u16>,
    redis: Option<u16>,
    service_ports: Option<std::collections::BTreeMap<String, u16>>,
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

#[derive(Deserialize, Default)]
struct KickReq {
    message: Option<String>,
}

#[derive(Deserialize)]
struct DbQueryReq {
    host: Option<String>,
    port: Option<u16>,
    user: Option<String>,
    password: Option<String>,
    database: Option<String>,
    ssl: Option<bool>,
    sql: String,
}

pub fn build_dashboard_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Html(DASHBOARD_HTML) }))
        .route("/logo.jpg", get(|| async {
            ([(axum::http::header::CONTENT_TYPE, "image/jpeg")], LOGO_BYTES)
        }))
        .route("/favicon.ico", get(|| async {
            ([(axum::http::header::CONTENT_TYPE, "image/x-icon")], LOGO_ICO_BYTES)
        }))
        .route("/manifest.webmanifest", get(|| async {
            (
                [(axum::http::header::CONTENT_TYPE, "application/manifest+json")],
                r##"{"name":"Elephost Control Panel","short_name":"Elephost","start_url":"/","display":"standalone","background_color":"#111318","theme_color":"#111318","icons":[{"src":"/logo.jpg","sizes":"512x512","type":"image/jpeg"}]}"##,
            )
        }))
        .route("/api/status", get(api_status))
        .route("/api/services/:name/:action", post(api_service_action))
        .route("/api/mail", get(api_list_mail))
        .route("/api/mail", delete(api_clear_mail))
        .route("/api/quickapp", post(api_quickapp))
        .route("/api/lan", post(api_update_lan))
        .route("/api/lan/clients", get(api_list_lan_clients))
        .route("/api/lan/clients/:ip/kick", post(api_kick_lan_client))
        .route("/api/lan/clients/:ip/unkick", post(api_unkick_lan_client))
        .route("/api/lan/reports", get(api_list_lan_reports))
        .route("/api/lan/reports", delete(api_clear_lan_reports))
        .route("/api/chat", get(api_list_lan_reports))
        .route("/api/chat", post(api_admin_send_chat))
        .route("/api/chat", delete(api_clear_lan_reports))
        .route("/api/ports", post(api_update_ports))
        .route("/api/logs", get(api_list_logs))
        .route("/api/logs/:name", get(api_read_log))
        .route("/api/logs/:name", delete(api_clear_log))
        .route("/api/vhosts/sync", post(api_sync_vhosts))
        .route("/api/db/query", post(api_db_query))
        .route("/api/update", post(api_self_update))
        .route("/api/shutdown", post(api_shutdown))
        .layer(middleware::from_fn_with_state(state.clone(), lan_auth_middleware))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn api_status(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Json<StatusResponse> {
    let is_local = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().is_loopback())
        .unwrap_or(true);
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
        version: env!("CARGO_PKG_VERSION"),
        git_sha: env!("ELEPHOST_GIT_SHA"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        root_dir: cfg.general.root_dir.display().to_string(),
        http_port: cfg.ports.http,
        https_port: cfg.ports.https,
        smtp_port: cfg.ports.smtp,
        dashboard_port: cfg.ports.dashboard,
        lan_enabled: cfg.lan.enabled,
        lan_ip: detect_lan_ip(),
        lan_has_password: cfg
            .lan
            .password
            .as_deref()
            .map(|p| !p.is_empty())
            .unwrap_or(false),
        lan_password: if is_local { cfg.lan.password.clone() } else { None },
        lan_floating_widget: cfg.lan.floating_widget,
        vhosts: cfg.vhosts.clone(),
        services,
    })
}

async fn api_update_lan(
    State(state): State<AppState>,
    Json(req): Json<LanUpdateReq>,
) -> impl IntoResponse {
    let mut cfg = state.config.write().await;
    if let Some(enabled) = req.enabled {
        cfg.lan.enabled = enabled;
    }
    if let Some(fw) = req.floating_widget {
        cfg.lan.floating_widget = fw;
    }
    if req.clear_password.unwrap_or(false) {
        cfg.lan.password = None;
    } else if let Some(pw) = req.password {
        let trimmed = pw.trim().to_string();
        cfg.lan.password = if trimmed.is_empty() { None } else { Some(trimmed) };
    }
    if let Err(e) = cfg.save() {
        return Json(serde_json::json!({ "ok": false, "error": e.to_string() }));
    }
    Json(serde_json::json!({
        "ok": true,
        "lan_enabled": cfg.lan.enabled,
        "lan_floating_widget": cfg.lan.floating_widget,
        "lan_ip": detect_lan_ip(),
        "lan_has_password": cfg.lan.password.as_deref().map(|p| !p.is_empty()).unwrap_or(false)
    }))
}

async fn api_list_lan_reports(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.lan_reports.read().await.clone())
}

async fn api_admin_send_chat(
    State(state): State<AppState>,
    Json(payload): Json<LanReportReq>,
) -> impl IntoResponse {
    let msg = payload.message.trim().to_string();
    if msg.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "Empty message" }));
    }
    let sender = payload
        .sender
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Admin")
        .to_string();
    let now = chrono::Local::now().format("%H:%M").to_string();
    let item = LanReport {
        id: format!("{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
        ip: "127.0.0.1".to_string(),
        sender,
        is_admin: true,
        category: payload.category.unwrap_or_else(|| "Chat".to_string()),
        message: msg,
        reply_to_sender: payload.reply_to_sender,
        reply_to_text: payload.reply_to_text,
        page: "Control Panel".to_string(),
        sent_at: now,
    };
    let mut guard = state.lan_reports.write().await;
    guard.push(item);
    if guard.len() > 200 {
        let excess = guard.len() - 200;
        guard.drain(0..excess);
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn api_clear_lan_reports(State(state): State<AppState>) -> impl IntoResponse {
    state.lan_reports.write().await.clear();
    Json(serde_json::json!({ "ok": true }))
}

async fn api_list_lan_clients(State(state): State<AppState>) -> impl IntoResponse {
    let guard = state.lan_clients.read().await;
    let list: Vec<LanClientInfo> = guard.values().cloned().collect();
    Json(list)
}

async fn api_kick_lan_client(
    State(state): State<AppState>,
    AxumPath(ip): AxumPath<String>,
    body: Option<Json<KickReq>>,
) -> impl IntoResponse {
    let custom_msg = body
        .and_then(|b| b.0.message)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let mut guard = state.lan_clients.write().await;
    if let Some(client) = guard.get_mut(&ip) {
        client.kicked = true;
        client.kick_reason = custom_msg.clone();
        let note = custom_msg
            .as_deref()
            .map(|m| format!(" ({m})"))
            .unwrap_or_default();
        client.activities.push(format!(
            "[{}] ⛔ Kicked by admin{note}",
            chrono::Local::now().format("%H:%M:%S")
        ));
        return Json(serde_json::json!({ "ok": true }));
    }
    Json(serde_json::json!({ "ok": false, "error": "Client not found" }))
}

async fn api_unkick_lan_client(
    State(state): State<AppState>,
    AxumPath(ip): AxumPath<String>,
) -> impl IntoResponse {
    let mut guard = state.lan_clients.write().await;
    if let Some(client) = guard.get_mut(&ip) {
        client.kicked = false;
        client.kick_reason = None;
        client.activities.push(format!(
            "[{}] ✔ Unblocked by admin",
            chrono::Local::now().format("%H:%M:%S")
        ));
        return Json(serde_json::json!({ "ok": true }));
    }
    Json(serde_json::json!({ "ok": false, "error": "Client not found" }))
}

async fn api_shutdown(State(state): State<AppState>) -> impl IntoResponse {
    let sup = state.supervisor.clone();
    tokio::spawn(async move {
        sup.stop_all().await;
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        std::process::exit(0);
    });
    Json(serde_json::json!({ "ok": true, "message": "Elephost shutting down..." }))
}

async fn api_self_update(State(state): State<AppState>) -> impl IntoResponse {
    let Ok(exe) = std::env::current_exe() else {
        return Json(serde_json::json!({ "ok": false, "message": "Cannot resolve current executable path." }));
    };
    let root = state.config.read().await.general.root_dir.clone();
    let pid = std::process::id();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const DETACHED_PROCESS: u32 = 0x00000008;

        let exe_s = exe.display().to_string().replace('\'', "''");
        let root_s = root.display().to_string().replace('\'', "''");
        let url = "https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-windows-x86_64.exe";
        let ps = format!(
            "Start-Sleep -Milliseconds 500; \
             $tmp = '{exe_s}.tmp'; \
             $old = '{exe_s}.old'; \
             & curl.exe -fsSL '{url}' -o $tmp; \
             if ($LASTEXITCODE -eq 0 -and (Test-Path $tmp) -and (Get-Item $tmp).Length -gt 0) {{ \
               Stop-Process -Id {pid} -Force -ErrorAction SilentlyContinue; \
               Start-Sleep -Milliseconds 400; \
               Move-Item -Path '{exe_s}' -Destination $old -Force -ErrorAction SilentlyContinue; \
               Move-Item -Path $tmp -Destination '{exe_s}' -Force; \
               Start-Process -FilePath '{exe_s}' -ArgumentList '--home \"{root_s}\" start' -WindowStyle Hidden; \
             }} else {{ \
               Remove-Item $tmp -Force -ErrorAction SilentlyContinue; \
             }}"
        );
        let mut cmd = std::process::Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
        if let Err(e) = cmd.spawn() {
            return Json(serde_json::json!({ "ok": false, "message": format!("Failed to launch updater: {e}") }));
        }
    }

    #[cfg(not(windows))]
    {
        let root_s = root.display().to_string();
        let sh = format!(
            "sleep 1; \
             curl -fsSL https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.sh | sh && \
             kill -9 {pid} 2>/dev/null || true; \
             nohup elephost --home \"{root_s}\" start >/dev/null 2>&1 &"
        );
        if let Err(e) = std::process::Command::new("sh").args(["-c", &sh]).spawn() {
            return Json(serde_json::json!({ "ok": false, "message": format!("Failed to launch updater: {e}") }));
        }
    }

    let sup = state.supervisor.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        sup.stop_all().await;
    });

    Json(serde_json::json!({
        "ok": true,
        "message": "Downloading latest Elephost update and restarting..."
    }))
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
        if let Some(mut sc) = svc {
            let bin = sc.binary.or_else(|| {
                resolve_preferred(&discovered, &cfg.versions, &name).map(|b| b.path)
            });
            if let Some(bin_path) = bin {
                if name == "php" {
                    let is_cgi = bin_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.to_lowercase().contains("php-cgi"))
                        .unwrap_or(false);
                    if !is_cgi && (sc.args.is_empty() || sc.args.iter().any(|a| a == "-b")) {
                        let p = sc.port.unwrap_or(9000);
                        sc.args = vec![
                            "-S".into(),
                            format!("127.0.0.1:{p}"),
                            "-t".into(),
                            cfg.general.www_dir.display().to_string(),
                        ];
                    }
                }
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

async fn api_update_ports(
    State(state): State<AppState>,
    Json(req): Json<PortsUpdateReq>,
) -> impl IntoResponse {
    let mut cfg = state.config.write().await;
    if let Some(p) = req.http {
        cfg.ports.http = p;
    }
    if let Some(p) = req.https {
        cfg.ports.https = p;
    }
    if let Some(p) = req.dashboard {
        cfg.ports.dashboard = p;
    }
    if let Some(p) = req.smtp {
        cfg.ports.smtp = p;
    }
    if let Some(p) = req.mysql {
        cfg.ports.mysql = p;
    }
    if let Some(p) = req.redis {
        cfg.ports.redis = p;
    }
    if let Some(svc_ports) = req.service_ports {
        let www_dir = cfg.general.www_dir.display().to_string();
        for (name, p) in svc_ports {
            if let Some(svc) = cfg.services.get_mut(&name) {
                svc.port = Some(p);
                if name == "php" {
                    svc.args = vec!["-S".into(), format!("127.0.0.1:{p}"), "-t".into(), www_dir.clone()];
                } else if name == "redis" {
                    svc.args = vec!["--port".into(), p.to_string()];
                }
            }
        }
    }
    match cfg.save() {
        Ok(_) => Json(serde_json::json!({
            "ok": true,
            "message": "Ports saved to elephost.toml. Restart Elephost for HTTP/HTTPS/SMTP changes to take effect."
        })),
        Err(e) => Json(serde_json::json!({ "ok": false, "message": e.to_string() })),
    }
}

async fn api_list_logs(State(state): State<AppState>) -> impl IntoResponse {
    let logs_dir = state.config.read().await.general.logs_dir.clone();
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&logs_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    files.push(name.to_string());
                }
            }
        }
    }
    files.sort();
    Json(files)
}

async fn api_read_log(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> impl IntoResponse {
    let safe_name = sanitize_rel_path(&name);
    let log_path = state.config.read().await.general.logs_dir.join(safe_name);
    let content = std::fs::read_to_string(&log_path).unwrap_or_default();
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(150);
    Json(serde_json::json!({
        "name": name,
        "content": lines[start..].join("\n")
    }))
}

fn resolve_mysql_client(cfg: &ElephostConfig) -> Option<PathBuf> {
    let discovered = discover_all(&cfg.general.bin_dir);
    if let Some(bin) = resolve_preferred(&discovered, &cfg.versions, "mysql") {
        let exe_ext = if cfg!(windows) { ".exe" } else { "" };
        for client_name in [format!("mysql{exe_ext}"), format!("mariadb{exe_ext}")] {
            let candidate = bin.path.with_file_name(client_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    which::which("mysql")
        .or_else(|_| which::which("mariadb"))
        .ok()
}

async fn api_db_query(
    State(state): State<AppState>,
    Json(req): Json<DbQueryReq>,
) -> impl IntoResponse {
    let cfg = state.config.read().await.clone();
    let Some(mysql_cli) = resolve_mysql_client(&cfg) else {
        return Json(serde_json::json!({
            "ok": false,
            "error": "MySQL/MariaDB client binary not found. Install MySQL/MariaDB or place it in bin/mysql/."
        }));
    };

    let host = req.host.unwrap_or_else(|| "127.0.0.1".to_string());
    let port = req.port.unwrap_or(cfg.ports.mysql);
    let user = req.user.unwrap_or_else(|| "root".to_string());
    let password = req.password.unwrap_or_default();
    let sql = req.sql.trim().to_string();
    if sql.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "SQL query is empty." }));
    }

    let mut cmd = Command::new(&mysql_cli);
    cmd.arg("-h")
        .arg(&host)
        .arg("-P")
        .arg(port.to_string())
        .arg("-u")
        .arg(&user)
        .arg("--batch")
        .arg("--raw");
    if req.ssl.unwrap_or(false) {
        cmd.arg("--ssl-mode=REQUIRED");
    }
    if !password.is_empty() {
        cmd.arg(format!("-p{password}"));
    }
    if let Some(db) = req.database.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        cmd.arg(db);
    }
    cmd.arg("-e").arg(&sql);

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let started = std::time::Instant::now();
    match cmd.output().await {
        Ok(out) => {
            let duration_ms = started.elapsed().as_millis();
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                return Json(serde_json::json!({
                    "ok": false,
                    "duration_ms": duration_ms,
                    "error": if err.is_empty() { "Query failed. Is MySQL running?" } else { &err }
                }));
            }
            let stdout = String::from_utf8_lossy(&out.stdout);
            let mut lines = stdout.lines();
            if let Some(header_line) = lines.next() {
                let columns: Vec<String> = header_line.split('\t').map(|s| s.to_string()).collect();
                let rows: Vec<Vec<String>> = lines
                    .map(|l| l.split('\t').map(|s| s.to_string()).collect())
                    .collect();
                Json(serde_json::json!({
                    "ok": true,
                    "columns": columns,
                    "rows": rows,
                    "duration_ms": duration_ms,
                    "message": format!("{} row(s) returned", rows.len())
                }))
            } else {
                Json(serde_json::json!({
                    "ok": true,
                    "columns": [],
                    "rows": [],
                    "duration_ms": duration_ms,
                    "message": "Query executed successfully."
                }))
            }
        }
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "duration_ms": 0,
            "error": format!("Failed to run mysql client: {e}")
        })),
    }
}

async fn api_clear_log(
    State(state): State<AppState>,
    AxumPath(name): AxumPath<String>,
) -> impl IntoResponse {
    let safe_name = sanitize_rel_path(&name);
    let log_path = state.config.read().await.general.logs_dir.join(safe_name);
    let _ = std::fs::write(&log_path, "");
    Json(serde_json::json!({ "ok": true }))
}

async fn api_sync_vhosts(State(state): State<AppState>) -> impl IntoResponse {
    let mut cfg = state.config.write().await;
    cfg.scan_auto_vhosts();
    let _ = cfg.save();
    let domains: Vec<String> = cfg.vhosts.iter().map(|v| v.domain.clone()).collect();
    let root = cfg.general.root_dir.clone();
    drop(cfg);

    match crate::hosts::sync_hosts(&domains) {
        Ok(count) => Json(serde_json::json!({
            "ok": true,
            "message": format!("Synced {count} *.test domains to hosts file.")
        })),
        Err(e) => {
            #[cfg(windows)]
            {
                if let Ok(exe) = std::env::current_exe() {
                    let exe_s = exe.display().to_string().replace('\'', "''");
                    let root_s = root.display().to_string().replace('\'', "''");
                    let ps = format!(
                        "Start-Process -FilePath '{exe_s}' -ArgumentList '--home \"{root_s}\" vhost sync' -Verb RunAs -WindowStyle Hidden -Wait"
                    );
                    if let Ok(out) = std::process::Command::new("powershell.exe")
                        .args(["-NoProfile", "-Command", &ps])
                        .output()
                    {
                        if out.status.success() {
                            return Json(serde_json::json!({
                                "ok": true,
                                "message": format!("Synced {} *.test domains to Windows hosts (Admin).", domains.len())
                            }));
                        }
                    }
                }
            }
            let _ = root;
            Json(serde_json::json!({
                "ok": false,
                "message": format!("Failed to sync hosts: {e}")
            }))
        }
    }
}

pub fn build_proxy_router(state: AppState) -> Router {
    Router::new()
        .fallback(handle_vhost_request)
        .layer(middleware::from_fn_with_state(state.clone(), lan_auth_middleware))
        .with_state(state)
}

fn password_token(password: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in b"elephost-lan-salt:".iter().chain(password.as_bytes().iter()) {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get("cookie")?.to_str().ok()?;
    for part in raw.split(';') {
        let mut kv = part.trim().splitn(2, '=');
        if kv.next()?.trim() == name {
            return kv.next().map(|v| v.trim().to_string());
        }
    }
    None
}

fn url_decode_form_value(raw: &str) -> String {
    let mut out = Vec::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                    if let Ok(val) = u8::from_str_radix(hex, 16) {
                        out.push(val);
                        i += 3;
                        continue;
                    }
                }
                out.push(bytes[i]);
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn lan_login_html(error: Option<&str>) -> String {
    let err_html = error
        .map(|e| format!("<div class='err'>{e}</div>"))
        .unwrap_or_default();
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Elephost — LAN Access</title>
<style>
  body {{ font-family: system-ui, sans-serif; background: #111318; color: #e6edf3;
    display: flex; align-items: center; justify-content: center; height: 100vh; margin: 0; }}
  .box {{ background: #191c24; border: 1px solid #2c3242; border-radius: 10px;
    padding: 24px; width: 340px; max-width: 90vw; }}
  h2 {{ margin: 0 0 6px; font-size: 18px; }}
  p {{ margin: 0 0 16px; color: #8b949e; font-size: 13px; }}
  input {{ width: 100%; box-sizing: border-box; padding: 10px; border-radius: 6px;
    border: 1px solid #2c3242; background: #0b0d11; color: #e6edf3; margin-bottom: 12px; }}
  button {{ width: 100%; padding: 10px; border-radius: 6px; border: none;
    background: #f97316; color: #fff; font-weight: 700; cursor: pointer; }}
  .err {{ background: rgba(239,68,68,0.16); color: #ef4444; padding: 8px 10px;
    border-radius: 6px; font-size: 12px; margin-bottom: 12px; }}
</style>
</head>
<body>
  <form class="box" method="POST" action="/__elephost_auth">
    <h2>🔒 Elephost LAN Access</h2>
    <p>Enter the custom password to access this local server from your WiFi/LAN.</p>
    {err_html}
    <input type="password" name="password" placeholder="Password" autofocus required />
    <button type="submit">Unlock</button>
  </form>
</body>
</html>"#
    )
}

async fn record_lan_activity(
    state: &AppState,
    ip: &str,
    user_agent: &str,
    method: &str,
    path: &str,
    host: &str,
) {
    let now = chrono::Local::now().format("%H:%M:%S").to_string();
    let entry = format!("[{now}] {method} {path} ({host})");
    let mut guard = state.lan_clients.write().await;
    let info = guard.entry(ip.to_string()).or_insert_with(|| LanClientInfo {
        ip: ip.to_string(),
        user_agent: user_agent.to_string(),
        first_seen: now.clone(),
        last_seen: now.clone(),
        kicked: false,
        kick_reason: None,
        activities: Vec::new(),
    });
    info.last_seen = now;
    if !user_agent.is_empty() {
        info.user_agent = user_agent.to_string();
    }
    info.activities.push(entry);
    if info.activities.len() > 50 {
        let excess = info.activities.len() - 50;
        info.activities.drain(0..excess);
    }
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn lan_kicked_html(reason: Option<&str>) -> String {
    let msg = reason
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(escape_html)
        .unwrap_or_else(|| "You have been disconnected by the Elephost admin.".to_string());
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>404 — Disconnected</title>
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    background: #000;
    color: #fff;
    font-family: "Segoe UI", system-ui, monospace;
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 24px;
    overflow: hidden;
    position: relative;
  }}
  .bg-img {{
    position: fixed;
    top: 0;
    left: 50%;
    transform: translateX(-50%);
    max-width: min(520px, 90vw);
    max-height: 75vh;
    object-fit: contain;
    pointer-events: none;
    z-index: 0;
    opacity: 0.58;
    animation: dropFadeIn 1.1s cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }}
  .content {{
    position: relative;
    z-index: 1;
  }}
  .glitch {{
    position: relative;
    font-size: clamp(72px, 18vw, 140px);
    font-weight: 900;
    letter-spacing: 8px;
    color: #fff;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.85);
    animation: skew 2.5s infinite linear alternate-reverse;
  }}
  .glitch::before, .glitch::after {{
    content: attr(data-text);
    position: absolute;
    inset: 0;
  }}
  .glitch::before {{
    left: 3px;
    text-shadow: -3px 0 #ff0055;
    animation: glitch-1 1.6s infinite linear alternate-reverse;
  }}
  .glitch::after {{
    left: -3px;
    text-shadow: 3px 0 #00e5ff;
    animation: glitch-2 1.2s infinite linear alternate-reverse;
  }}
  .msg {{
    margin-top: 14px;
    font-size: 14px;
    color: #d4d4d8;
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.9);
    letter-spacing: 0.4px;
    max-width: 460px;
  }}
  @keyframes dropFadeIn {{
    0% {{
      opacity: 0;
      transform: translate(-50%, -48px);
    }}
    100% {{
      opacity: 0.58;
      transform: translate(-50%, 0);
    }}
  }}
  @keyframes glitch-1 {{
    0%   {{ clip-path: inset(12% 0 72% 0); }}
    25%  {{ clip-path: inset(58% 0 18% 0); }}
    50%  {{ clip-path: inset(30% 0 45% 0); }}
    75%  {{ clip-path: inset(75% 0 8% 0); }}
    100% {{ clip-path: inset(5% 0 80% 0); }}
  }}
  @keyframes glitch-2 {{
    0%   {{ clip-path: inset(68% 0 10% 0); }}
    25%  {{ clip-path: inset(15% 0 60% 0); }}
    50%  {{ clip-path: inset(48% 0 28% 0); }}
    75%  {{ clip-path: inset(8% 0 74% 0); }}
    100% {{ clip-path: inset(80% 0 4% 0); }}
  }}
  @keyframes skew {{
    0%, 92%, 100% {{ transform: skew(0deg); }}
    94% {{ transform: skew(4deg); }}
    97% {{ transform: skew(-3deg); }}
  }}
</style>
</head>
<body>
  <img class="bg-img" src="/__elephost_kicked.png" alt="" />
  <div class="content">
    <div class="glitch" data-text="404">404</div>
    <div class="msg">{msg}</div>
  </div>
</body>
</html>"#
    )
}

async fn lan_auth_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response<Body> {
    if req.uri().path() == "/__elephost_kicked.png" {
        return (
            [(axum::http::header::CONTENT_TYPE, "image/png")],
            KICKED_BG_BYTES,
        )
            .into_response();
    }
    let peer_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());

    let is_loopback = peer_ip.map(|ip| ip.is_loopback()).unwrap_or(true);
    if is_loopback {
        return next.run(req).await;
    }

    let ip_str = peer_ip
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    {
        let guard = state.lan_clients.read().await;
        if let Some(c) = guard.get(&ip_str) {
            if c.kicked {
                return (StatusCode::NOT_FOUND, Html(lan_kicked_html(c.kick_reason.as_deref())))
                    .into_response();
            }
        }
    }

    let lan_cfg = state.config.read().await.lan.clone();
    if !lan_cfg.enabled {
        return (
            StatusCode::FORBIDDEN,
            "403 Forbidden — LAN/WiFi access is disabled on this Elephost server.",
        )
            .into_response();
    }

    let ua = req
        .headers()
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();
    let method_str = req.method().as_str().to_string();
    let path_str = req.uri().path().to_string();
    let host_str = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();

    let Some(expected_pw) = lan_cfg.password.filter(|p| !p.is_empty()) else {
        record_lan_activity(&state, &ip_str, &ua, &method_str, &path_str, &host_str).await;
        return next.run(req).await;
    };

    let expected_token = password_token(&expected_pw);

    if req.uri().path() == "/__elephost_auth" && req.method() == Method::POST {
        let Ok(bytes) = axum::body::to_bytes(req.into_body(), 8192).await else {
            return (StatusCode::BAD_REQUEST, "Invalid request body").into_response();
        };
        let body_str = String::from_utf8_lossy(&bytes);
        let mut submitted = String::new();
        for pair in body_str.split('&') {
            let mut kv = pair.splitn(2, '=');
            if kv.next() == Some("password") {
                submitted = url_decode_form_value(kv.next().unwrap_or(""));
            }
        }
        if submitted == expected_pw {
            record_lan_activity(&state, &ip_str, &ua, "LOGIN", "/__elephost_auth", &host_str).await;
            return Response::builder()
                .status(StatusCode::SEE_OTHER)
                .header("location", "/")
                .header(
                    "set-cookie",
                    format!("elephost_lan_auth={expected_token}; Path=/; HttpOnly; SameSite=Lax"),
                )
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
        return (
            StatusCode::UNAUTHORIZED,
            Html(lan_login_html(Some("Incorrect password."))),
        )
            .into_response();
    }

    let cookie_ok = extract_cookie(req.headers(), "elephost_lan_auth")
        .map(|v| v == expected_token)
        .unwrap_or(false);
    let header_ok = req
        .headers()
        .get("x-elephost-password")
        .and_then(|v| v.to_str().ok())
        .map(|v| v == expected_pw)
        .unwrap_or(false);

    if cookie_ok || header_ok {
        record_lan_activity(&state, &ip_str, &ua, &method_str, &path_str, &host_str).await;
        return next.run(req).await;
    }

    (StatusCode::UNAUTHORIZED, Html(lan_login_html(None))).into_response()
}

const FLOATING_WIDGET_HTML: &str = r##"
<style>
  #__ep_w_box { color-scheme: dark; }
  #__ep_w_msgs::-webkit-scrollbar { width: 6px; height: 6px; }
  #__ep_w_msgs::-webkit-scrollbar-track { background: #0b141a; }
  #__ep_w_msgs::-webkit-scrollbar-thumb { background: #2a3942; border-radius: 999px; }
  #__ep_w_msgs::-webkit-scrollbar-thumb:hover { background: #f97316; }
  #__ep_w_msgs::-webkit-scrollbar-button { display: none; width: 0; height: 0; }
</style>
<div id="__ep_w_root" style="position:fixed;right:20px;bottom:20px;z-index:2147483647;font-family:system-ui,-apple-system,Segoe UI,sans-serif">
  <div id="__ep_w_box" style="display:none;position:fixed;right:16px;bottom:84px;width:min(340px,calc(100vw - 32px));height:min(440px,70vh);background:#0b141a;color:#e9edef;border:1px solid #222e35;border-radius:14px;overflow:hidden;box-shadow:0 14px 36px rgba(0,0,0,0.7);flex-direction:column">
    <div style="background:#202c33;padding:10px 12px;display:flex;justify-content:space-between;align-items:center;border-bottom:1px solid #2a3942">
      <div style="display:flex;align-items:center;gap:8px">
        <div style="width:28px;height:28px;border-radius:50%;background:#f97316;display:flex;align-items:center;justify-content:center;font-weight:800;font-size:13px;color:#fff">E</div>
        <div>
          <div style="font-size:13px;font-weight:700;line-height:1.2">Elephost Group Chat</div>
          <div style="font-size:10px;color:#8696a0">Admin &amp; LAN Devices</div>
        </div>
      </div>
      <div style="display:flex;align-items:center;gap:6px">
        <input id="__ep_w_name" placeholder="Your name" style="width:88px;background:#111b21;color:#e9edef;border:1px solid #2a3942;border-radius:6px;padding:3px 6px;font-size:11px" onchange="localStorage.setItem('__ep_chat_name',this.value)" />
        <button type="button" onclick="window.__epToggleChat(false)" style="background:transparent;border:none;color:#8696a0;cursor:pointer;font-size:15px;padding:2px 4px">✕</button>
      </div>
    </div>
    <div id="__ep_w_msgs" style="flex:1;overflow-y:auto;padding:10px;display:flex;flex-direction:column;gap:6px;background:#0b141a"></div>
    <div id="__ep_w_reply_bar" style="display:none;background:#182229;padding:6px 10px;border-top:1px solid #2a3942;font-size:11px;justify-content:space-between;align-items:center;gap:6px">
      <div style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap"><strong id="__ep_w_reply_who" style="color:#f97316"></strong>: <span id="__ep_w_reply_txt" style="color:#8696a0"></span></div>
      <button type="button" onclick="window.__epClearReply()" style="background:transparent;border:none;color:#8696a0;cursor:pointer;font-size:12px">✕</button>
    </div>
    <div style="background:#202c33;padding:8px;display:flex;gap:6px;align-items:center;border-top:1px solid #2a3942">
      <select id="__ep_w_cat" style="background:#111b21;color:#e9edef;border:1px solid #2a3942;border-radius:6px;padding:6px 4px;font-size:11px">
        <option value="Chat">Chat</option>
        <option value="Bug Report">Bug</option>
        <option value="Suspicious Activity">Alert</option>
      </select>
      <input id="__ep_w_msg" placeholder="Type a message (@name)..." onkeydown="if(event.key==='Enter')window.__epSendChat()" style="flex:1;min-width:0;background:#2a3942;color:#e9edef;border:none;border-radius:18px;padding:7px 12px;font-size:12px;outline:none" />
      <button type="button" onclick="window.__epSendChat()" style="background:#00a884;color:#111b21;border:none;border-radius:50%;width:32px;height:32px;display:flex;align-items:center;justify-content:center;cursor:pointer;flex-shrink:0">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor"><path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"/></svg>
      </button>
    </div>
  </div>
  <button id="__ep_w_btn" type="button" title="Elephost Group Chat (Drag to move)" style="width:52px;height:52px;border-radius:50%;background:#191c24;color:#e9edef;border:2px solid #f97316;cursor:grab;box-shadow:0 6px 20px rgba(0,0,0,0.6);display:flex;align-items:center;justify-content:center;user-select:none;touch-action:none">
    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#f97316" stroke-width="2"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
  </button>
</div>
<script>
(function(){
  var btn = document.getElementById('__ep_w_btn');
  var box = document.getElementById('__ep_w_box');
  var nameInp = document.getElementById('__ep_w_name');
  nameInp.value = localStorage.getItem('__ep_chat_name') || '';
  var replyTo = null, lastJson = '', timer = null;

  function esc(s){ return String(s||'').replace(/[&<>"]/g,function(c){return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c];}); }
  function fmtMsg(s){ return esc(s).replace(/(@[\w.-]+)/g,'<span style="color:#53bdeb;font-weight:600">$1</span>'); }
  function catIcon(c) {
    if (c === 'Bug Report') return '<svg title="Bug Report" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#f97316" stroke-width="2" style="vertical-align:middle;margin-left:5px"><path d="M8 2l1.88 1.88M14.12 3.88L16 2M9 7.13v-1a3 3 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6z"/><path d="M12 20v-9M6.53 9C4.6 8.8 3 7.1 3 5M6 13H2M3 21c0-2.1 1.7-3.9 3.8-4M20.97 5c0 2.1-1.6 3.8-3.5 4M22 13h-4M17.2 17c2.1.1 3.8 1.9 3.8 4"/></svg>';
    if (c === 'Suspicious Activity') return '<svg title="Suspicious Activity" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#ef4444" stroke-width="2" style="vertical-align:middle;margin-left:5px"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>';
    return '<svg title="Chat" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="#8696a0" stroke-width="2" style="vertical-align:middle;margin-left:5px"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>';
  }

  window.__epToggleChat = function(force) {
    var open = (typeof force === 'boolean') ? force : (box.style.display === 'none');
    box.style.display = open ? 'flex' : 'none';
    if (open) { window.__epLoadChat(); if (!timer) timer = setInterval(window.__epLoadChat, 2000); }
    else if (timer) { clearInterval(timer); timer = null; }
  };
  window.__epReply = function(who, txt) {
    replyTo = { sender: who, text: txt };
    document.getElementById('__ep_w_reply_who').textContent = '@' + who;
    document.getElementById('__ep_w_reply_txt').textContent = txt;
    document.getElementById('__ep_w_reply_bar').style.display = 'flex';
    var inp = document.getElementById('__ep_w_msg');
    if (inp.value.indexOf('@'+who) === -1) inp.value = '@' + who + ' ' + inp.value;
    inp.focus();
  };
  window.__epClearReply = function() {
    replyTo = null;
    document.getElementById('__ep_w_reply_bar').style.display = 'none';
  };
  window.__epLoadChat = async function() {
    try {
      var r = await fetch('/__elephost_chat');
      if (!r.ok) return;
      var list = await r.json();
      var j = JSON.stringify(list);
      if (j === lastJson) return;
      lastJson = j;
      var myName = (nameInp.value || '').trim();
      var el = document.getElementById('__ep_w_msgs');
      if (!list.length) { el.innerHTML = '<div style="text-align:center;color:#8696a0;font-size:11px;margin-top:20px">No messages yet. Say hi!</div>'; return; }
      el.innerHTML = list.map(function(m) {
        var mine = (!m.is_admin && myName && m.sender === myName);
        var bg = mine ? '#005c4b' : '#202c33';
        var align = mine ? 'flex-end' : 'flex-start';
        var nameColor = m.is_admin ? '#f97316' : '#53bdeb';
        var quote = m.reply_to_sender ? '<div style="background:rgba(0,0,0,0.25);border-left:3px solid #f97316;padding:3px 6px;border-radius:4px;font-size:10px;margin-bottom:4px"><strong style="color:#f97316">@'+esc(m.reply_to_sender)+'</strong> '+esc(m.reply_to_text)+'</div>' : '';
        var adminBadge = m.is_admin ? '<span style="background:rgba(249,115,22,0.22);color:#f97316;border:1px solid rgba(249,115,22,0.5);padding:0 4px;border-radius:4px;font-size:9px;margin-left:5px">ADMIN</span>' : '';
        var tagBadge = catIcon(m.category);
        return '<div style="display:flex;flex-direction:column;align-items:'+align+'">'
          + '<div onclick="window.__epReply(\''+esc(m.sender).replace(/'/g,"\\'")+'\',\''+esc(m.message).slice(0,40).replace(/'/g,"\\'")+'\')" title="Click to reply/tag" style="cursor:pointer;max-width:85%;background:'+bg+';padding:6px 10px;border-radius:10px;font-size:12px;line-height:1.35">'
          + '<div style="font-size:10px;font-weight:700;color:'+nameColor+';margin-bottom:2px;display:flex;align-items:center">'+esc(m.sender)+adminBadge+tagBadge+'</div>'
          + quote + '<div>'+fmtMsg(m.message)+'</div>'
          + '<div style="font-size:9px;color:#8696a0;text-align:right;margin-top:2px">'+esc(m.sent_at)+'</div>'
          + '</div></div>';
      }).join('');
      el.scrollTop = el.scrollHeight;
    } catch (_) {}
  };
  window.__epSendChat = async function() {
    var inp = document.getElementById('__ep_w_msg');
    var msg = (inp.value || '').trim();
    if (!msg) return;
    var sender = (nameInp.value || '').trim();
    if (sender.toLowerCase() === 'admin' && location.hostname !== '127.0.0.1' && location.hostname !== 'localhost') {
      alert('Name "Admin" is reserved for the server admin only.');
      nameInp.value = '';
      localStorage.removeItem('__ep_chat_name');
      nameInp.focus();
      return;
    }
    localStorage.setItem('__ep_chat_name', sender);
    inp.value = '';
    var payload = {
      sender: sender || null,
      category: document.getElementById('__ep_w_cat').value,
      message: msg,
      reply_to_sender: replyTo ? replyTo.sender : null,
      reply_to_text: replyTo ? replyTo.text : null,
      page: location.pathname
    };
    window.__epClearReply();
    await fetch('/__elephost_chat', {
      method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify(payload)
    });
    window.__epLoadChat();
  };

  var dragging = false, moved = false, sx = 0, sy = 0, bx = 0, by = 0, activePtr = null;
  btn.addEventListener('pointerdown', function(e) {
    dragging = true; moved = false; activePtr = e.pointerId;
    sx = e.clientX; sy = e.clientY;
    var r = btn.getBoundingClientRect();
    bx = r.left; by = r.top;
    btn.style.position = 'fixed'; btn.style.right = 'auto'; btn.style.bottom = 'auto';
    btn.style.left = bx + 'px'; btn.style.top = by + 'px';
    try { btn.setPointerCapture(e.pointerId); } catch (_) {}
  });
  btn.addEventListener('pointermove', function(e) {
    if (!dragging || e.pointerId !== activePtr) return;
    if (Math.abs(e.clientX - sx) > 12 || Math.abs(e.clientY - sy) > 12) moved = true;
    if (!moved) return;
    var nx = Math.max(8, Math.min(window.innerWidth - 60, bx + (e.clientX - sx)));
    var ny = Math.max(8, Math.min(window.innerHeight - 60, by + (e.clientY - sy)));
    btn.style.left = nx + 'px'; btn.style.top = ny + 'px';
  });
  function endDrag(e) {
    if (!dragging || e.pointerId !== activePtr) return;
    dragging = false;
    try { btn.releasePointerCapture(e.pointerId); } catch (_) {}
    activePtr = null;
    if (!moved) window.__epToggleChat();
  }
  btn.addEventListener('pointerup', endDrag);
  btn.addEventListener('pointercancel', function() { dragging = false; activePtr = null; });
})();
</script>
"##;

fn inject_floating_widget(bytes: Vec<u8>) -> Vec<u8> {
    let html = String::from_utf8_lossy(&bytes);
    if let Some(idx) = html.rfind("</body>") {
        let mut out = String::with_capacity(html.len() + FLOATING_WIDGET_HTML.len());
        out.push_str(&html[..idx]);
        out.push_str(FLOATING_WIDGET_HTML);
        out.push_str(&html[idx..]);
        out.into_bytes()
    } else {
        let mut out = html.into_owned();
        out.push_str(FLOATING_WIDGET_HTML);
        out.into_bytes()
    }
}

async fn handle_vhost_request(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Response<Body> {
    if req.uri().path() == "/__elephost_chat" && req.method() == Method::GET {
        return Json(state.lan_reports.read().await.clone()).into_response();
    }
    if (req.uri().path() == "/__elephost_chat" || req.uri().path() == "/__elephost_report")
        && req.method() == Method::POST
    {
        let peer_addr_ip = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip());
        let is_loopback = peer_addr_ip.map(|ip| ip.is_loopback()).unwrap_or(true);
        let peer_ip = peer_addr_ip
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "127.0.0.1".to_string());
        let Ok(bytes) = axum::body::to_bytes(req.into_body(), 16384).await else {
            return (StatusCode::BAD_REQUEST, "Invalid body").into_response();
        };
        let Ok(payload) = serde_json::from_slice::<LanReportReq>(&bytes) else {
            return (StatusCode::BAD_REQUEST, "Invalid JSON").into_response();
        };
        let msg = payload.message.trim().to_string();
        if msg.is_empty() {
            return (StatusCode::BAD_REQUEST, "Empty message").into_response();
        }
        let requested_sender = payload
            .sender
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        if !is_loopback {
            if let Some(ref s) = requested_sender {
                if s.eq_ignore_ascii_case("admin") {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(serde_json::json!({ "ok": false, "error": "Name 'Admin' is reserved for the server admin." })),
                    )
                        .into_response();
                }
            }
        }
        let sender = requested_sender.unwrap_or_else(|| peer_ip.clone());
        let now = chrono::Local::now().format("%H:%M").to_string();
        let cat = payload.category.unwrap_or_else(|| "Chat".to_string());
        let report = LanReport {
            id: format!("{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            ip: peer_ip.clone(),
            sender: sender.clone(),
            is_admin: false,
            category: cat.clone(),
            message: msg.clone(),
            reply_to_sender: payload.reply_to_sender,
            reply_to_text: payload.reply_to_text,
            page: payload.page.unwrap_or_else(|| "/".to_string()),
            sent_at: now.clone(),
        };
        {
            let mut guard = state.lan_reports.write().await;
            guard.push(report);
            if guard.len() > 200 {
                let excess = guard.len() - 200;
                guard.drain(0..excess);
            }
        }
        {
            let mut clients = state.lan_clients.write().await;
            if let Some(c) = clients.get_mut(&peer_ip) {
                c.activities.push(format!("[{now}] CHAT ({sender}): {msg}"));
            }
        }
        return Json(serde_json::json!({ "ok": true })).into_response();
    }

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

    let inject_widget = cfg.lan.enabled && cfg.lan.floating_widget;

    if target.extension().and_then(|e| e.to_str()) == Some("php") {
        return execute_php(&cfg, &target, req.method(), req_path, inject_widget).await;
    }

    serve_static_file(&target, inject_widget).await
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
    inject_widget: bool,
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
                let body_bytes = if inject_widget {
                    inject_floating_widget(out.stdout)
                } else {
                    out.stdout
                };
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/html; charset=utf-8")
                    .body(Body::from(body_bytes))
                    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
            } else {
                let err = String::from_utf8_lossy(&out.stderr).to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, err).into_response()
            }
        }
        Err(e) => (StatusCode::BAD_GATEWAY, format!("Failed to run PHP: {e}")).into_response(),
    }
}

async fn serve_static_file(path: &Path, inject_widget: bool) -> Response<Body> {
    match tokio::fs::read(path).await {
        Ok(mut bytes) => {
            let mime = guess_mime(path);
            if inject_widget && mime.starts_with("text/html") {
                bytes = inject_floating_widget(bytes);
            }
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
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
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
        let (stream, peer_addr) = match listener.accept().await {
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
            let svc = service.clone().layer(axum::Extension(ConnectInfo(peer_addr)));
            let hyper_service = hyper_util::service::TowerToHyperService::new(svc);
            let _ = hyper_util::server::conn::auto::Builder::new(
                hyper_util::rt::TokioExecutor::new(),
            )
            .serve_connection(io, hyper_service)
            .await;
        });
    }
}
