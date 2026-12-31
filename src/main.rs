mod config;
mod discovery;
mod hosts;
mod mailcatcher;
mod proxy;
mod quickapp;
mod ssl;
mod supervisor;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use config::{default_root_dir, detect_lan_ip, is_android, ElephostConfig, VhostConfig};
use discovery::discover_all;
use mailcatcher::{load_disk_emails, run_smtp_server, MailStore};
use proxy::{build_dashboard_router, build_proxy_router, run_http_server, run_https_server, AppState};
use quickapp::create_quick_app;
use ssl::{ensure_local_ca, generate_domain_cert, load_tls_config};
use std::path::PathBuf;
use std::sync::Arc;
use supervisor::Supervisor;
use tokio::sync::RwLock;
use tracing::{info, warn};

#[derive(Parser)]
#[command(
    name = "elephost",
    version,
    about = "Lightweight cross-platform local dev server (Windows, macOS, Linux, Android/Termux)"
)]
struct Cli {
    /// Override Elephost root directory (defaults to ~/elephost or $ELEPHOST_HOME)
    #[arg(long, global = true, env = "ELEPHOST_HOME")]
    home: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize Elephost workspace and open the Dark Mode Control Panel UI
    Init {
        /// Skip opening the popup Control Panel window
        #[arg(long)]
        no_ui: bool,
    },
    /// Open the Elephost Dark Mode Control Panel popup window
    Ui,
    /// Start Elephost HTTP/HTTPS proxy, Web Control Panel, Mail Catcher, and enabled services
    Start {
        /// Optional HTTP port override
        #[arg(long)]
        port: Option<u16>,
    },
    /// Stop the running Elephost server and all managed services
    Stop,
    /// Show discovered runtimes, virtual hosts, and environment status
    Status,
    /// Create a new Quick App project (php, static, node, python)
    New {
        name: String,
        #[arg(short, long, default_value = "php")]
        template: String,
    },
    /// Manage Pretty URLs / Virtual Hosts (*.test)
    Vhost {
        #[command(subcommand)]
        action: VhostAction,
    },
    /// Manage local SSL CA and domain certificates
    Ssl {
        #[command(subcommand)]
        action: SslAction,
    },
    /// Switch active runtime version (e.g. elephost service use php 8.3)
    Service {
        #[command(subcommand)]
        action: ServiceAction,
    },
    /// View captured local emails from the built-in SMTP Mail Catcher
    Mail,
    /// Configure WiFi / LAN sharing and custom access password
    Lan {
        #[command(subcommand)]
        action: LanAction,
    },
    /// Run cross-platform environment diagnostics (ports, binaries, Android/Termux check)
    Doctor,
}

#[derive(Subcommand)]
enum LanAction {
    /// Show LAN IP, share URL, and password protection status
    Status,
    /// Enable access from other devices on the same WiFi/LAN
    Enable {
        /// Optional custom password for LAN clients
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Disable access from other devices on the LAN
    Disable,
    /// Set or clear custom LAN password
    Password {
        /// New custom password (omit when using --clear)
        value: Option<String>,
        /// Remove password protection
        #[arg(long)]
        clear: bool,
    },
}

#[derive(Subcommand)]
enum VhostAction {
    List,
    Add { domain: String, root: PathBuf },
    Remove { domain: String },
    Sync,
}

#[derive(Subcommand)]
enum SslAction {
    Ca,
    Generate { domain: String },
}

#[derive(Subcommand)]
enum ServiceAction {
    Use { tool: String, version: String },
    List,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "elephost=info".into()),
        )
        .without_time()
        .init();

    let cli = Cli::parse();
    let root = cli.home.unwrap_or_else(default_root_dir);

    match cli.command {
        Commands::Init { no_ui } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            let added = cfg.scan_auto_vhosts();
            cfg.save()?;
            let domains: Vec<String> = cfg.vhosts.iter().map(|v| v.domain.clone()).collect();
            let hosts_synced = hosts::sync_hosts(&domains).is_ok();
            println!(
                "{} Elephost initialized at {}",
                "✔".green().bold(),
                root.display()
            );
            println!("  www/      -> {}", cfg.general.www_dir.display());
            println!("  bin/      -> {}", cfg.general.bin_dir.display());
            println!("  Auto-vhosts discovered: {added}");
            if !domains.is_empty() && !hosts_synced {
                println!(
                    "  {} To use *.test URLs, click 'Sync Hosts' in Pretty URLs tab or run 'elephost vhost sync' as Admin.",
                    "!".yellow().bold()
                );
            }
            if !no_ui {
                prompt_shortcuts(&root);
                if is_port_open(cfg.ports.dashboard) {
                    let _ = send_http_post_shutdown(cfg.ports.dashboard);
                }
                ensure_daemon_and_open_ui(&root, cfg.ports.dashboard);
            }
        }
        Commands::Ui => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            ensure_daemon_and_open_ui(&root, cfg.ports.dashboard);
        }
        Commands::Start { port } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            if let Some(p) = port {
                cfg.ports.http = p;
            }
            cfg.scan_auto_vhosts();
            cfg.save()?;

            let http_port = cfg.ports.http;
            let https_port = cfg.ports.https;
            let dash_port = cfg.ports.dashboard;
            let smtp_port = cfg.ports.smtp;

            let supervisor = Supervisor::new(cfg.general.logs_dir.clone());
            let mail_store = MailStore::new(cfg.general.data_dir.join("mail"));

            // Generate local SSL cert for localhost / default vhosts
            let cert_pair = if cfg.general.auto_ssl {
                match generate_domain_cert(&cfg.general.ssl_dir, "localhost") {
                    Ok((c, k)) => load_tls_config(&c, &k).ok(),
                    Err(e) => {
                        warn!("SSL generation skipped: {e}");
                        None
                    }
                }
            } else {
                None
            };

            let lan_enabled = cfg.lan.enabled;
            let lan_has_pw = cfg
                .lan
                .password
                .as_deref()
                .map(|p| !p.is_empty())
                .unwrap_or(false);

            let state = AppState {
                config: Arc::new(RwLock::new(cfg)),
                supervisor: supervisor.clone(),
                mail_store: mail_store.clone(),
                lan_clients: Arc::new(RwLock::new(std::collections::BTreeMap::new())),
                lan_reports: Arc::new(RwLock::new(Vec::new())),
            };

            println!("{}", "🐘 Elephost Local Dev Server".bold().cyan());
            println!(
                "  Dashboard : {}",
                format!("http://127.0.0.1:{dash_port}").green()
            );
            println!(
                "  HTTP Proxy: {}",
                format!("http://127.0.0.1:{http_port}").green()
            );
            if lan_enabled {
                if let Some(ip) = detect_lan_ip() {
                    let lock = if lan_has_pw { "🔒 password-protected" } else { "🔓 no password" };
                    println!(
                        "  WiFi/LAN  : {} ({lock})",
                        format!("http://{ip}:{http_port}").cyan()
                    );
                }
            }
            if cert_pair.is_some() {
                println!(
                    "  HTTPS     : {}",
                    format!("https://127.0.0.1:{https_port}").green()
                );
            }
            println!(
                "  Mail SMTP : {}",
                format!("127.0.0.1:{smtp_port}").green()
            );
            println!("  Press Ctrl+C to stop.\n");

            let dash_app = build_dashboard_router(state.clone());
            let proxy_app = build_proxy_router(state.clone());

            let dash_handle = tokio::spawn(async move {
                if let Err(e) = run_http_server(dash_port, dash_app).await {
                    warn!("Dashboard server exited: {e}");
                }
            });
            let http_handle = tokio::spawn(async move {
                if let Err(e) = run_http_server(http_port, proxy_app.clone()).await {
                    warn!("HTTP proxy exited (try --port 8080 if permission denied): {e}");
                }
            });
            let smtp_handle = tokio::spawn(async move {
                if let Err(e) = run_smtp_server(smtp_port, mail_store).await {
                    warn!("SMTP server exited: {e}");
                }
            });

            let https_handle = if let Some(tls_cfg) = cert_pair {
                let https_app = build_proxy_router(state.clone());
                Some(tokio::spawn(async move {
                    if let Err(e) = run_https_server(https_port, https_app, tls_cfg).await {
                        warn!("HTTPS server exited: {e}");
                    }
                }))
            } else {
                None
            };

            tokio::signal::ctrl_c().await?;
            info!("Shutting down Elephost...");
            supervisor.stop_all().await;
            dash_handle.abort();
            http_handle.abort();
            smtp_handle.abort();
            if let Some(h) = https_handle {
                h.abort();
            }
        }
        Commands::Stop => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            let dash_port = cfg.ports.dashboard;
            if !is_port_open(dash_port) {
                println!("Elephost is not running (port {dash_port} is closed).");
            } else if send_http_post_shutdown(dash_port) {
                println!("{} Elephost stopped.", "✔".green().bold());
            } else {
                println!(
                    "{} Could not stop Elephost cleanly via port {dash_port}.",
                    "!".yellow().bold()
                );
            }
        }
        Commands::Status => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            let discovered = discover_all(&cfg.general.bin_dir);
            println!("{}", "🐘 Elephost Status".bold().cyan());
            println!(
                "Platform: {}/{} (Android/Termux: {})",
                std::env::consts::OS,
                std::env::consts::ARCH,
                is_android()
            );
            println!("Root    : {}", cfg.general.root_dir.display());
            println!("\n{}", "Discovered Runtimes:".bold());
            for (tool, bins) in &discovered {
                if bins.is_empty() {
                    println!("  {tool:<10} {}", "(not found)".dimmed());
                } else {
                    for b in bins {
                        println!(
                            "  {tool:<10} {} [{}] -> {}",
                            b.version.green(),
                            b.source,
                            b.path.display()
                        );
                    }
                }
            }
            println!("\n{}", "Virtual Hosts:".bold());
            if cfg.vhosts.is_empty() {
                println!("  (none)");
            } else {
                for v in &cfg.vhosts {
                    println!("  {} -> {}", v.domain.cyan(), v.document_root.display());
                }
            }
        }
        Commands::New { name, template } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            let msg = create_quick_app(&mut cfg, &name, &template)?;
            let domains: Vec<String> = cfg.vhosts.iter().map(|v| v.domain.clone()).collect();
            let _ = hosts::sync_hosts(&domains);
            println!("{} {msg}", "✔".green().bold());
        }
        Commands::Vhost { action } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            match action {
                VhostAction::List => {
                    for v in &cfg.vhosts {
                        println!("{} -> {}", v.domain.cyan(), v.document_root.display());
                    }
                }
                VhostAction::Add { domain, root: doc_root } => {
                    cfg.vhosts.push(VhostConfig {
                        domain: domain.clone(),
                        document_root: doc_root,
                        upstream: None,
                        ssl: cfg.general.auto_ssl,
                    });
                    cfg.save()?;
                    println!("{} Added vhost {domain}", "✔".green().bold());
                }
                VhostAction::Remove { domain } => {
                    cfg.vhosts.retain(|v| v.domain != domain);
                    cfg.save()?;
                    println!("{} Removed vhost {domain}", "✔".green().bold());
                }
                VhostAction::Sync => {
                    let domains: Vec<String> =
                        cfg.vhosts.iter().map(|v| v.domain.clone()).collect();
                    let count = hosts::sync_hosts(&domains)?;
                    println!("{} Synced {count} domains to hosts file", "✔".green().bold());
                }
            }
        }
        Commands::Ssl { action } => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            match action {
                SslAction::Ca => {
                    let (crt, key) = ensure_local_ca(&cfg.general.ssl_dir)?;
                    println!("{} Local CA ready:", "✔".green().bold());
                    println!("  Cert: {}", crt.display());
                    println!("  Key : {}", key.display());
                }
                SslAction::Generate { domain } => {
                    let (crt, key) = generate_domain_cert(&cfg.general.ssl_dir, &domain)?;
                    println!("{} Certificate generated for {domain}:", "✔".green().bold());
                    println!("  Cert: {}", crt.display());
                    println!("  Key : {}", key.display());
                }
            }
        }
        Commands::Service { action } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            match action {
                ServiceAction::Use { tool, version } => {
                    cfg.versions.insert(tool.clone(), version.clone());
                    cfg.save()?;
                    println!("{} Pinned {tool} -> {version}", "✔".green().bold());
                }
                ServiceAction::List => {
                    for (name, svc) in &cfg.services {
                        println!(
                            "  {name:<10} enabled={} port={:?}",
                            svc.enabled, svc.port
                        );
                    }
                }
            }
        }
        Commands::Mail => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            let emails = load_disk_emails(&cfg.general.data_dir.join("mail"));
            if emails.is_empty() {
                println!("No captured emails.");
            } else {
                for m in emails.iter().take(20) {
                    println!(
                        "[{}] {} | From: {} -> {:?}",
                        m.received_at.format("%H:%M:%S"),
                        m.subject.bold(),
                        m.from,
                        m.to
                    );
                }
            }
        }
        Commands::Lan { action } => {
            let mut cfg = ElephostConfig::load_or_create(&root)?;
            match action {
                LanAction::Status => {
                    let ip = detect_lan_ip().unwrap_or_else(|| "unknown".to_string());
                    let has_pw = cfg
                        .lan
                        .password
                        .as_deref()
                        .map(|p| !p.is_empty())
                        .unwrap_or(false);
                    println!("{}", "📡 Elephost WiFi / LAN Sharing".bold().cyan());
                    println!("  Enabled  : {}", cfg.lan.enabled);
                    println!("  LAN URL  : http://{ip}:{}", cfg.ports.http);
                    println!("  Password : {}", if has_pw { "set (protected)" } else { "none" });
                }
                LanAction::Enable { password } => {
                    cfg.lan.enabled = true;
                    if let Some(pw) = password {
                        let trimmed = pw.trim().to_string();
                        cfg.lan.password = if trimmed.is_empty() { None } else { Some(trimmed) };
                    }
                    cfg.save()?;
                    let ip = detect_lan_ip().unwrap_or_else(|| "<your-lan-ip>".to_string());
                    println!(
                        "{} LAN sharing enabled -> http://{ip}:{}",
                        "✔".green().bold(),
                        cfg.ports.http
                    );
                }
                LanAction::Disable => {
                    cfg.lan.enabled = false;
                    cfg.save()?;
                    println!("{} LAN sharing disabled", "✔".green().bold());
                }
                LanAction::Password { value, clear } => {
                    if clear {
                        cfg.lan.password = None;
                        cfg.save()?;
                        println!("{} LAN password cleared", "✔".green().bold());
                    } else if let Some(pw) = value {
                        let trimmed = pw.trim().to_string();
                        cfg.lan.password = if trimmed.is_empty() { None } else { Some(trimmed) };
                        cfg.save()?;
                        println!("{} Custom LAN password saved", "✔".green().bold());
                    } else {
                        println!("Provide a password or pass --clear.");
                    }
                }
            }
        }
        Commands::Doctor => {
            let cfg = ElephostConfig::load_or_create(&root)?;
            println!("{}", "🩺 Elephost Doctor".bold().cyan());
            println!(
                "  OS/Arch      : {}/{}",
                std::env::consts::OS,
                std::env::consts::ARCH
            );
            println!("  Android/Termux: {}", is_android());
            println!("  HTTP Port    : {}", cfg.ports.http);
            println!("  HTTPS Port   : {}", cfg.ports.https);
            println!("  Dashboard    : {}", cfg.ports.dashboard);
            if is_android() && cfg.ports.http < 1024 {
                println!(
                    "  {} On Android without root, use --port 8080",
                    "!".yellow().bold()
                );
            } else {
                println!("  {} Port configuration looks good.", "✔".green().bold());
            }
        }
    }

    Ok(())
}

fn is_port_open(port: u16) -> bool {
    let addr: std::net::SocketAddr = ([127, 0, 0, 1], port).into();
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(150)).is_ok()
}

fn send_http_post_shutdown(port: u16) -> bool {
    use std::io::Write;
    let addr: std::net::SocketAddr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) =
        std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500))
    else {
        return false;
    };
    let req = format!(
        "POST /api/shutdown HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let _ = stream.flush();
    std::thread::sleep(std::time::Duration::from_millis(250));
    true
}

fn ensure_daemon_and_open_ui(root: &std::path::Path, dash_port: u16) {
    if !is_port_open(dash_port) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            cmd.arg("--home")
                .arg(root)
                .arg("start")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                const DETACHED_PROCESS: u32 = 0x00000008;
                cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
            }
            let _ = cmd.spawn();
            for _ in 0..20 {
                if is_port_open(dash_port) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
        }
    }

    let url = format!("http://127.0.0.1:{dash_port}");
    println!("  Control Panel UI -> {}", url.cyan());
    launch_popup_ui(&url, root);
}

fn spawn_detached(program: &str, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const DETACHED_PROCESS: u32 = 0x00000008;
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }
    cmd.spawn().is_ok()
}

#[cfg(windows)]
fn apply_windows_taskbar_icon(ico_path: &std::path::Path) {
    let ico_s = ico_path.display().to_string().replace('\'', "''");
    let ps = format!(
        "Add-Type -AssemblyName System.Drawing; \
         Add-Type @'\n\
         using System;\n\
         using System.Runtime.InteropServices;\n\
         public class WinTaskbar {{\n\
           [DllImport(\"user32.dll\")] public static extern IntPtr SendMessage(IntPtr hWnd, int Msg, IntPtr wParam, IntPtr lParam);\n\
           [DllImport(\"shell32.dll\")] static extern int SHGetPropertyStoreForWindow(IntPtr hwnd, ref Guid iid, [Out, MarshalAs(UnmanagedType.Interface)] out IPropertyStore propStore);\n\
           [StructLayout(LayoutKind.Sequential, Pack = 4)] struct PROPERTYKEY {{ public Guid fmtid; public uint pid; }}\n\
           [StructLayout(LayoutKind.Explicit)] struct PROPVARIANT {{ [FieldOffset(0)] public ushort vt; [FieldOffset(8)] public IntPtr pwszVal; }}\n\
           [ComImport, Guid(\"886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99\"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]\n\
           interface IPropertyStore {{\n\
             int GetCount(out uint cProps);\n\
             int GetAt(uint iProp, out PROPERTYKEY pkey);\n\
             int GetValue(ref PROPERTYKEY key, out PROPVARIANT pv);\n\
             int SetValue(ref PROPERTYKEY key, ref PROPVARIANT pv);\n\
             int Commit();\n\
           }}\n\
           static void SetProp(IPropertyStore store, uint pid, string val) {{\n\
             var pk = new PROPERTYKEY {{ fmtid = new Guid(\"9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3\"), pid = pid }};\n\
             var pv = new PROPVARIANT {{ vt = 31, pwszVal = Marshal.StringToCoTaskMemUni(val) }};\n\
             store.SetValue(ref pk, ref pv);\n\
             Marshal.FreeCoTaskMem(pv.pwszVal);\n\
           }}\n\
           public static void Apply(IntPtr hwnd, string icoPath, IntPtr icoHandle) {{\n\
             SendMessage(hwnd, 0x0080, (IntPtr)1, icoHandle);\n\
             SendMessage(hwnd, 0x0080, (IntPtr)0, icoHandle);\n\
             Guid iid = new Guid(\"886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99\");\n\
             IPropertyStore store;\n\
             if (SHGetPropertyStoreForWindow(hwnd, ref iid, out store) == 0 && store != null) {{\n\
               SetProp(store, 5, \"Elephost.ControlPanel\");\n\
               SetProp(store, 3, icoPath + \",0\");\n\
               SetProp(store, 4, \"Elephost Control Panel\");\n\
               store.Commit();\n\
             }}\n\
           }}\n\
         }}\n\
'@; \
         $ico = New-Object System.Drawing.Icon('{ico_s}'); \
         for ($i = 0; $i -lt 50; $i++) {{ \
           $procs = Get-Process | Where-Object {{ $_.MainWindowTitle -like '*Elephost Control Panel*' -and $_.MainWindowHandle -ne 0 }}; \
           if ($procs) {{ \
             foreach ($p in $procs) {{ \
               [WinTaskbar]::Apply($p.MainWindowHandle, '{ico_s}', $ico.Handle); \
             }} \
             break; \
           }} \
           Start-Sleep -Milliseconds 150; \
         }}"
    );
    let _ = spawn_detached(
        "powershell.exe",
        &["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps],
    );
}

fn launch_popup_ui(url: &str, root: &std::path::Path) {
    #[cfg(windows)]
    {
        let ico_path = root.join("elephost.ico");
        let _ = std::fs::write(&ico_path, LOGO_ICO_BYTES);
        let profile_dir = root.join("ui-profile");
        let _ = std::fs::create_dir_all(&profile_dir);

        let app_arg = format!("--app={url}");
        let size_arg = "--window-size=940,680";
        let data_arg = format!("--user-data-dir={}", profile_dir.display());
        let args = [
            app_arg.as_str(),
            size_arg,
            data_arg.as_str(),
            "--no-first-run",
            "--no-default-browser-check",
        ];

        let mut launched = false;
        for browser in ["msedge", "chrome"] {
            if spawn_detached(browser, &args) {
                launched = true;
                break;
            }
        }
        if !launched {
            for path in [
                r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
                r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            ] {
                if std::path::Path::new(path).exists() && spawn_detached(path, &args) {
                    launched = true;
                    break;
                }
            }
        }
        if launched {
            apply_windows_taskbar_icon(&ico_path);
        } else {
            let _ = spawn_detached("cmd", &["/C", "start", "", url]);
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = root;
        let app_arg = format!("--app={url}");
        if !spawn_detached("open", &["-na", "Google Chrome", "--args", &app_arg]) {
            let _ = spawn_detached("open", &[url]);
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = root;
        if is_android() {
            let _ = spawn_detached("termux-open-url", &[url]);
            return;
        }
        let app_arg = format!("--app={url}");
        for browser in ["google-chrome", "chromium", "chromium-browser", "microsoft-edge"] {
            if spawn_detached(browser, &[app_arg.as_str()]) {
                return;
            }
        }
        let _ = spawn_detached("xdg-open", &[url]);
    }
}

fn ask_yes_no(question: &str) -> bool {
    use std::io::{self, Write};
    print!("{question} (y/n): ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() {
        let ans = input.trim().to_lowercase();
        return ans == "y" || ans == "yes";
    }
    false
}

fn prompt_shortcuts(root: &std::path::Path) {
    if is_android() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };

    if ask_yes_no("  Add Elephost shortcut to Desktop?") {
        match create_shortcut(&exe, root, ShortcutTarget::Desktop) {
            Ok(p) => println!("  {} Desktop shortcut created: {}", "✔".green().bold(), p.display()),
            Err(e) => warn!("Failed to create Desktop shortcut: {e}"),
        }
    }

    if ask_yes_no("  Pin Elephost to Start Menu?") {
        match create_shortcut(&exe, root, ShortcutTarget::StartMenu) {
            Ok(p) => {
                println!(
                    "  {} Start Menu shortcut ready: {}",
                    "✔".green().bold(),
                    p.display()
                );
                #[cfg(windows)]
                {
                    let _ = try_pin_to_start(&p);
                    println!(
                        "  {} Note: Windows 11 blocks auto-pinning to the Pinned grid. Press Win -> search 'Elephost' -> right-click -> 'Pin to Start'.",
                        "i".cyan().bold()
                    );
                }
            }
            Err(e) => warn!("Failed to create Start Menu shortcut: {e}"),
        }
    }
}

#[cfg(windows)]
fn try_pin_to_start(lnk_path: &std::path::Path) -> bool {
    let dir = lnk_path
        .parent()
        .map(|p| p.display().to_string().replace('\'', "''"))
        .unwrap_or_default();
    let file = lnk_path
        .file_name()
        .map(|f| f.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();
    let ps = format!(
        "$sh = New-Object -ComObject Shell.Application; \
         $folder = $sh.Namespace('{dir}'); \
         if ($folder) {{ \
           $item = $folder.ParseName('{file}'); \
           if ($item) {{ \
             $v = $item.Verbs() | Where-Object {{ $_.Name -replace '&','' -match 'Pin to Start|Sematkan ke Mulai' }} | Select-Object -First 1; \
             if ($v) {{ $v.DoIt(); Write-Output 'PINNED' }} \
           }} \
         }}"
    );
    if let Ok(out) = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &ps])
        .output()
    {
        return String::from_utf8_lossy(&out.stdout).contains("PINNED");
    }
    false
}

const LOGO_ICO_BYTES: &[u8] = include_bytes!("../assets/logo.ico");

enum ShortcutTarget {
    Desktop,
    StartMenu,
}

fn create_shortcut(
    exe: &std::path::Path,
    root: &std::path::Path,
    target: ShortcutTarget,
) -> Result<PathBuf> {
    #[cfg(windows)]
    {
        let ico_path = root.join("elephost.ico");
        let _ = std::fs::write(&ico_path, LOGO_ICO_BYTES);
        let folder_expr = match target {
            ShortcutTarget::Desktop => "[Environment]::GetFolderPath('Desktop')",
            ShortcutTarget::StartMenu => "[Environment]::GetFolderPath('Programs')",
        };
        let exe_str = exe.display().to_string().replace('\'', "''");
        let root_str = root.display().to_string().replace('\'', "''");
        let ico_str = ico_path.display().to_string().replace('\'', "''");
        let ps_script = format!(
            "$dir = {folder_expr}; \
             $lnk = Join-Path $dir 'Elephost.lnk'; \
             $ws = New-Object -ComObject WScript.Shell; \
             $sc = $ws.CreateShortcut($lnk); \
             $sc.TargetPath = '{exe_str}'; \
             $sc.Arguments = '--home \"{root_str}\" ui'; \
             $sc.WorkingDirectory = '{root_str}'; \
             $sc.IconLocation = '{ico_str},0'; \
             $sc.WindowStyle = 7; \
             $sc.Description = 'Elephost Control Panel'; \
             $sc.Save(); \
             Write-Output $lnk"
        );
        let out = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &ps_script])
            .output()?;
        if !out.status.success() {
            anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr));
        }
        let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return Ok(PathBuf::from(path_str));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let dir = match target {
            ShortcutTarget::Desktop => home.join("Desktop"),
            ShortcutTarget::StartMenu => home.join(".local/share/applications"),
        };
        std::fs::create_dir_all(&dir)?;
        let desktop_file = dir.join("elephost.desktop");
        let content = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Elephost\n\
             Comment=Elephost Local Dev Server\n\
             Exec=\"{}\" --home \"{}\" ui\n\
             Terminal=false\n\
             Categories=Development;WebDevelopment;\n",
            exe.display(),
            root.display()
        );
        std::fs::write(&desktop_file, content)?;
        return Ok(desktop_file);
    }

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let dir = match target {
            ShortcutTarget::Desktop => home.join("Desktop"),
            ShortcutTarget::StartMenu => home.join("Applications"),
        };
        std::fs::create_dir_all(&dir)?;
        let launcher = dir.join("Elephost.command");
        let content = format!(
            "#!/bin/sh\n\"{}\" --home \"{}\" ui\n",
            exe.display(),
            root.display()
        );
        std::fs::write(&launcher, content)?;
        return Ok(launcher);
    }
}
