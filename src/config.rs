use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElephostConfig {
    pub general: GeneralConfig,
    pub ports: PortsConfig,
    #[serde(default)]
    pub lan: LanConfig,
    pub versions: BTreeMap<String, String>,
    pub vhosts: Vec<VhostConfig>,
    pub services: BTreeMap<String, ServiceConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanConfig {
    pub enabled: bool,
    pub password: Option<String>,
    #[serde(default)]
    pub floating_widget: bool,
}

impl Default for LanConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            password: None,
            floating_widget: false,
        }
    }
}

pub fn detect_lan_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let addr = socket.local_addr().ok()?;
    Some(addr.ip().to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub root_dir: PathBuf,
    pub www_dir: PathBuf,
    pub bin_dir: PathBuf,
    pub data_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub ssl_dir: PathBuf,
    pub tld: String,
    pub auto_vhost: bool,
    pub auto_ssl: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortsConfig {
    pub http: u16,
    pub https: u16,
    pub dashboard: u16,
    pub smtp: u16,
    pub mysql: u16,
    pub redis: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VhostConfig {
    pub domain: String,
    pub document_root: PathBuf,
    pub upstream: Option<String>,
    pub ssl: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub enabled: bool,
    pub binary: Option<PathBuf>,
    pub args: Vec<String>,
    pub port: Option<u16>,
}

pub fn is_android() -> bool {
    cfg!(target_os = "android")
        || std::env::var("TERMUX_VERSION").is_ok()
        || Path::new("/data/data/com.termux").exists()
}

pub fn default_root_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("ELEPHOST_HOME") {
        return PathBuf::from(custom);
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("elephost")
}

impl ElephostConfig {
    pub fn default_for_root(root: &Path) -> Self {
        let android = is_android();
        // Android (non-root) cannot bind privileged ports < 1024.
        let (http, https) = if android { (8080, 8443) } else { (80, 443) };

        let mut services = BTreeMap::new();
        services.insert(
            "php".to_string(),
            ServiceConfig {
                enabled: true,
                binary: None,
                args: vec![
                    "-S".into(),
                    "127.0.0.1:9000".into(),
                    "-t".into(),
                    root.join("www").display().to_string(),
                ],
                port: Some(9000),
            },
        );
        services.insert(
            "mysql".to_string(),
            ServiceConfig {
                enabled: false,
                binary: None,
                args: vec![],
                port: Some(3306),
            },
        );
        services.insert(
            "nginx".to_string(),
            ServiceConfig {
                enabled: false,
                binary: None,
                args: vec![],
                port: Some(8088),
            },
        );
        services.insert(
            "redis".to_string(),
            ServiceConfig {
                enabled: false,
                binary: None,
                args: vec!["--port".into(), "6379".into()],
                port: Some(6379),
            },
        );

        Self {
            general: GeneralConfig {
                root_dir: root.to_path_buf(),
                www_dir: root.join("www"),
                bin_dir: root.join("bin"),
                data_dir: root.join("data"),
                logs_dir: root.join("logs"),
                ssl_dir: root.join("ssl"),
                tld: "test".to_string(),
                auto_vhost: true,
                auto_ssl: true,
            },
            ports: PortsConfig {
                http,
                https,
                dashboard: 9090,
                smtp: 1025,
                mysql: 3306,
                redis: 6379,
            },
            lan: LanConfig::default(),
            versions: BTreeMap::new(),
            vhosts: Vec::new(),
            services,
        }
    }

    pub fn config_path(root: &Path) -> PathBuf {
        root.join("elephost.toml")
    }

    pub fn load_or_create(root: &Path) -> Result<Self> {
        let path = Self::config_path(root);
        if path.exists() {
            let raw = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config at {}", path.display()))?;
            let cfg: Self = toml::from_str(&raw)
                .with_context(|| format!("Failed to parse TOML at {}", path.display()))?;
            Ok(cfg)
        } else {
            let cfg = Self::default_for_root(root);
            cfg.ensure_dirs()?;
            cfg.save()?;
            Ok(cfg)
        }
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        for dir in [
            &self.general.root_dir,
            &self.general.www_dir,
            &self.general.bin_dir,
            &self.general.data_dir,
            &self.general.logs_dir,
            &self.general.ssl_dir,
            &self.general.data_dir.join("mail"),
        ] {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("Failed to create directory {}", dir.display()))?;
        }
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path(&self.general.root_dir);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write config to {}", path.display()))?;
        Ok(())
    }

    /// Auto-scan `www/` subdirectories and build virtual hosts for Pretty URLs (*.test).
    pub fn scan_auto_vhosts(&mut self) -> usize {
        if !self.general.auto_vhost || !self.general.www_dir.exists() {
            return 0;
        }
        let mut added = 0;
        if let Ok(entries) = std::fs::read_dir(&self.general.www_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if name.starts_with('.') {
                    continue;
                }
                let domain = format!("{}.{}", name.to_lowercase(), self.general.tld);
                if self.vhosts.iter().any(|v| v.domain == domain) {
                    continue;
                }
                // Laravel/Symfony convention: prefer `public/` if present.
                let public_dir = path.join("public");
                let doc_root = if public_dir.is_dir() {
                    public_dir
                } else {
                    path
                };
                self.vhosts.push(VhostConfig {
                    domain,
                    document_root: doc_root,
                    upstream: None,
                    ssl: self.general.auto_ssl,
                });
                added += 1;
            }
        }
        added
    }
}
