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
    pub activities: Vec<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<RwLock<ElephostConfig>>,
    pub supervisor: Supervisor,
    pub mail_store: MailStore,
    pub lan_clients: Arc<RwLock<BTreeMap<String, LanClientInfo>>>,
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
    vhosts: Vec<VhostConfig>,
    services: Vec<ServiceItem>,
}

#[derive(Deserialize)]
struct LanUpdateReq {
    enabled: Option<bool>,
    password: Option<String>,
    clear_password: Option<bool>,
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
        .route("/api/ports", post(api_update_ports))
        .route("/api/logs", get(api_list_logs))
        .route("/api/logs/:name", get(api_read_log))
        .route("/api/logs/:name", delete(api_clear_log))
        .route("/api/vhosts/sync", post(api_sync_vhosts))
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
        "lan_ip": detect_lan_ip(),
        "lan_has_password": cfg.lan.password.as_deref().map(|p| !p.is_empty()).unwrap_or(false)
    }))
}

async fn api_list_lan_clients(State(state): State<AppState>) -> impl IntoResponse {
    let guard = state.lan_clients.read().await;
    let list: Vec<LanClientInfo> = guard.values().cloned().collect();
    Json(list)
}

async fn api_kick_lan_client(
    State(state): State<AppState>,
    AxumPath(ip): AxumPath<String>,
) -> impl IntoResponse {
    let mut guard = state.lan_clients.write().await;
    if let Some(client) = guard.get_mut(&ip) {
        client.kicked = true;
        client.activities.push(format!(
            "[{}] ⛔ Kicked by admin",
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
        for (name, p) in svc_ports {
            if let Some(svc) = cfg.services.get_mut(&name) {
                svc.port = Some(p);
                if name == "php" {
                    svc.args = vec!["-b".into(), format!("127.0.0.1:{p}")];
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

fn lan_kicked_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>404 — Disconnected</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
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
  }
  .bg-img {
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
  }
  .content {
    position: relative;
    z-index: 1;
  }
  .glitch {
    position: relative;
    font-size: clamp(72px, 18vw, 140px);
    font-weight: 900;
    letter-spacing: 8px;
    color: #fff;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.85);
    animation: skew 2.5s infinite linear alternate-reverse;
  }
  .glitch::before, .glitch::after {
    content: attr(data-text);
    position: absolute;
    inset: 0;
  }
  .glitch::before {
    left: 3px;
    text-shadow: -3px 0 #ff0055;
    animation: glitch-1 1.6s infinite linear alternate-reverse;
  }
  .glitch::after {
    left: -3px;
    text-shadow: 3px 0 #00e5ff;
    animation: glitch-2 1.2s infinite linear alternate-reverse;
  }
  .msg {
    margin-top: 14px;
    font-size: 14px;
    color: #d4d4d8;
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.9);
    letter-spacing: 0.4px;
  }
  @keyframes dropFadeIn {
    0% {
      opacity: 0;
      transform: translate(-50%, -48px);
    }
    100% {
      opacity: 0.58;
      transform: translate(-50%, 0);
    }
  }
  @keyframes glitch-1 {
    0%   { clip-path: inset(12% 0 72% 0); }
    25%  { clip-path: inset(58% 0 18% 0); }
    50%  { clip-path: inset(30% 0 45% 0); }
    75%  { clip-path: inset(75% 0 8% 0); }
    100% { clip-path: inset(5% 0 80% 0); }
  }
  @keyframes glitch-2 {
    0%   { clip-path: inset(68% 0 10% 0); }
    25%  { clip-path: inset(15% 0 60% 0); }
    50%  { clip-path: inset(48% 0 28% 0); }
    75%  { clip-path: inset(8% 0 74% 0); }
    100% { clip-path: inset(80% 0 4% 0); }
  }
  @keyframes skew {
    0%, 92%, 100% { transform: skew(0deg); }
    94% { transform: skew(4deg); }
    97% { transform: skew(-3deg); }
  }
</style>
</head>
<body>
  <img class="bg-img" src="/__elephost_kicked.png" alt="" />
  <div class="content">
    <div class="glitch" data-text="404">404</div>
    <div class="msg">You have been disconnected by the Elephost admin.</div>
  </div>
</body>
</html>"#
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
                return (StatusCode::NOT_FOUND, Html(lan_kicked_html())).into_response();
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
