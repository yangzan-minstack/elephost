use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::{Child, Command};
use tokio::sync::RwLock;
use tracing::{error, info, warn};

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatus {
    pub name: String,
    pub running: bool,
    pub pid: Option<u32>,
    pub binary: Option<PathBuf>,
    pub port: Option<u16>,
    pub log_file: PathBuf,
}

struct ManagedProcess {
    child: Child,
    binary: PathBuf,
    port: Option<u16>,
    log_file: PathBuf,
}

#[derive(Clone, Default)]
pub struct Supervisor {
    inner: Arc<RwLock<BTreeMap<String, ManagedProcess>>>,
    logs_dir: PathBuf,
}

impl Supervisor {
    pub fn new(logs_dir: PathBuf) -> Self {
        Self {
            inner: Arc::new(RwLock::new(BTreeMap::new())),
            logs_dir,
        }
    }

    pub async fn start_service(
        &self,
        name: &str,
        binary: &Path,
        args: &[String],
        port: Option<u16>,
    ) -> Result<u32> {
        let mut guard = self.inner.write().await;
        if let Some(existing) = guard.get_mut(name) {
            if let Ok(None) = existing.child.try_wait() {
                if let Some(pid) = existing.child.id() {
                    return Ok(pid);
                }
            }
            guard.remove(name);
        }

        std::fs::create_dir_all(&self.logs_dir)?;
        let log_file = self.logs_dir.join(format!("{name}.log"));
        let stdout_file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_file)
            .with_context(|| format!("Failed to open log file {}", log_file.display()))?;
        let stderr_file = stdout_file.try_clone()?;

        let mut cmd = Command::new(binary);
        cmd.args(args)
            .stdout(Stdio::from(stdout_file))
            .stderr(Stdio::from(stderr_file))
            .kill_on_drop(true);

        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        if let Some(parent) = binary.parent() {
            cmd.current_dir(parent);
        }

        let mut child = cmd
            .spawn()
            .with_context(|| format!("Failed to spawn {name} ({})", binary.display()))?;

        let pid = child.id().unwrap_or(0);
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        if let Ok(Some(status)) = child.try_wait() {
            let log_tail = std::fs::read_to_string(&log_file)
                .ok()
                .and_then(|s| s.lines().last().map(|l| l.to_string()))
                .unwrap_or_default();
            anyhow::bail!(
                "{name} exited immediately ({status}). Check logs/{name}.log{}",
                if log_tail.is_empty() {
                    String::new()
                } else {
                    format!(": {log_tail}")
                }
            );
        }

        info!(service = name, pid = pid, "Service started");

        guard.insert(
            name.to_string(),
            ManagedProcess {
                child,
                binary: binary.to_path_buf(),
                port,
                log_file,
            },
        );
        Ok(pid)
    }

    pub async fn stop_service(&self, name: &str) -> Result<bool> {
        let mut guard = self.inner.write().await;
        if let Some(mut proc) = guard.remove(name) {
            if let Err(e) = proc.child.kill().await {
                warn!(service = name, error = %e, "Failed to kill service cleanly");
            }
            let _ = proc.child.wait().await;
            info!(service = name, "Service stopped");
            return Ok(true);
        }
        Ok(false)
    }

    pub async fn stop_all(&self) {
        let names: Vec<String> = {
            let guard = self.inner.read().await;
            guard.keys().cloned().collect()
        };
        for name in names {
            if let Err(e) = self.stop_service(&name).await {
                error!(service = %name, error = %e, "Error stopping service");
            }
        }
    }

    pub async fn statuses(&self) -> Vec<ServiceStatus> {
        let mut guard = self.inner.write().await;
        let mut out = Vec::with_capacity(guard.len());
        for (name, proc) in guard.iter_mut() {
            let running = matches!(proc.child.try_wait(), Ok(None));
            out.push(ServiceStatus {
                name: name.clone(),
                running,
                pid: if running { proc.child.id() } else { None },
                binary: Some(proc.binary.clone()),
                port: proc.port,
                log_file: proc.log_file.clone(),
            });
        }
        out
    }
}
