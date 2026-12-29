use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredBinary {
    pub tool: String,
    pub version: String,
    pub path: PathBuf,
    pub source: String,
}

const KNOWN_TOOLS: &[(&str, &[&str])] = &[
    ("php", &["php", "php-cgi"]),
    ("mysql", &["mariadbd", "mysqld", "mysql"]),
    ("nginx", &["nginx"]),
    ("apache", &["httpd", "apache2"]),
    ("redis", &["redis-server"]),
    ("postgres", &["postgres", "pg_ctl"]),
    ("node", &["node"]),
    ("python", &["python3", "python"]),
    ("composer", &["composer"]),
    ("mailpit", &["mailpit"]),
];

fn exe_name(base: &str) -> String {
    if cfg!(windows) && !base.ends_with(".exe") && !base.ends_with(".bat") {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

/// Discover portable binaries inside `<bin_dir>/<tool>/<version>/` (Laragon-style)
/// as well as system PATH, Termux `$PREFIX/bin`, and optional Laragon/XAMPP on Windows.
pub fn discover_all(bin_dir: &Path) -> BTreeMap<String, Vec<DiscoveredBinary>> {
    let mut results: BTreeMap<String, Vec<DiscoveredBinary>> = BTreeMap::new();

    for (tool, candidates) in KNOWN_TOOLS {
        let mut found = Vec::new();

        // 1. Portable `<root>/bin/<tool>/<version>/...`
        let tool_dir = bin_dir.join(tool);
        if tool_dir.is_dir() {
            if let Ok(versions) = std::fs::read_dir(&tool_dir) {
                for ver_entry in versions.flatten() {
                    let ver_path = ver_entry.path();
                    if !ver_path.is_dir() {
                        continue;
                    }
                    let version = ver_entry.file_name().to_string_lossy().to_string();
                    for cand in *candidates {
                        let direct = ver_path.join(exe_name(cand));
                        let nested = ver_path.join("bin").join(exe_name(cand));
                        if direct.is_file() {
                            found.push(DiscoveredBinary {
                                tool: (*tool).to_string(),
                                version: version.clone(),
                                path: direct,
                                source: "portable".to_string(),
                            });
                            break;
                        } else if nested.is_file() {
                            found.push(DiscoveredBinary {
                                tool: (*tool).to_string(),
                                version: version.clone(),
                                path: nested,
                                source: "portable".to_string(),
                            });
                            break;
                        }
                    }
                }
            }
        }

        // 2. System PATH (includes Termux $PREFIX/bin, Homebrew, apt, etc.)
        for cand in *candidates {
            if let Ok(sys_path) = which::which(cand) {
                found.push(DiscoveredBinary {
                    tool: (*tool).to_string(),
                    version: "system".to_string(),
                    path: sys_path,
                    source: if crate::config::is_android() {
                        "termux/system".to_string()
                    } else {
                        "system".to_string()
                    },
                });
                break;
            }
        }

        // 3. Windows convenience: detect existing Laragon / XAMPP binaries if present
        #[cfg(windows)]
        {
            let laragon_tool = Path::new(r"C:\laragon\bin").join(tool);
            if laragon_tool.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&laragon_tool) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            for cand in *candidates {
                                let bin = p.join(exe_name(cand));
                                let nested = p.join("bin").join(exe_name(cand));
                                if bin.is_file() {
                                    found.push(DiscoveredBinary {
                                        tool: (*tool).to_string(),
                                        version: entry.file_name().to_string_lossy().to_string(),
                                        path: bin,
                                        source: "laragon".to_string(),
                                    });
                                    break;
                                } else if nested.is_file() {
                                    found.push(DiscoveredBinary {
                                        tool: (*tool).to_string(),
                                        version: entry.file_name().to_string_lossy().to_string(),
                                        path: nested,
                                        source: "laragon".to_string(),
                                    });
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        results.insert((*tool).to_string(), found);
    }

    results
}

pub fn resolve_preferred(
    discovered: &BTreeMap<String, Vec<DiscoveredBinary>>,
    preferred_versions: &BTreeMap<String, String>,
    tool: &str,
) -> Option<DiscoveredBinary> {
    let list = discovered.get(tool)?;
    if let Some(pref) = preferred_versions.get(tool) {
        if let Some(hit) = list.iter().find(|b| &b.version == pref) {
            return Some(hit.clone());
        }
    }
    list.first().cloned()
}
