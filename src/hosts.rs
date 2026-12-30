use anyhow::{Context, Result};
use std::path::PathBuf;

const BEGIN_MARKER: &str = "# >>> ELEPHOST MANAGED HOSTS >>>";
const END_MARKER: &str = "# <<< ELEPHOST MANAGED HOSTS <<<";

pub fn hosts_file_path() -> PathBuf {
    #[cfg(windows)]
    {
        let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        PathBuf::from(windir)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/etc/hosts")
    }
}

pub fn sync_hosts(domains: &[String]) -> Result<usize> {
    let path = hosts_file_path();
    let existing = std::fs::read_to_string(&path)
        .with_context(|| format!("Cannot read hosts file at {}", path.display()))?;

    let mut cleaned_lines: Vec<&str> = Vec::new();
    let mut inside_block = false;
    for line in existing.lines() {
        if line.trim() == BEGIN_MARKER {
            inside_block = true;
            continue;
        }
        if line.trim() == END_MARKER {
            inside_block = false;
            continue;
        }
        if !inside_block {
            cleaned_lines.push(line);
        }
    }

    let mut output = cleaned_lines.join("\n");
    if !output.ends_with('\n') && !output.is_empty() {
        output.push('\n');
    }

    if !domains.is_empty() {
        output.push_str(BEGIN_MARKER);
        output.push('\n');
        for d in domains {
            output.push_str(&format!("127.0.0.1 {d}\n"));
        }
        output.push_str(END_MARKER);
        output.push('\n');
    }

    std::fs::write(&path, output).with_context(|| {
        format!(
            "Cannot write to {} (run with Administrator/sudo, or use `*.localhost` / proxy Host header on Android)",
            path.display()
        )
    })?;

    Ok(domains.len())
}
