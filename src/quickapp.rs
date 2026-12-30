use crate::config::{ElephostConfig, VhostConfig};
use anyhow::{bail, Result};

pub fn create_quick_app(cfg: &mut ElephostConfig, name: &str, template: &str) -> Result<String> {
    let clean_name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean_name.is_empty() {
        bail!("Invalid project name");
    }

    let project_dir = cfg.general.www_dir.join(&clean_name);
    if project_dir.exists() {
        bail!("Project directory {} already exists", project_dir.display());
    }
    std::fs::create_dir_all(&project_dir)?;

    let (doc_root, files): (std::path::PathBuf, Vec<(&str, String)>) = match template {
        "php" => (
            project_dir.clone(),
            vec![(
                "index.php",
                format!(
                    "<?php\n\
                     echo '<h1>🐘 Elephost — {clean_name}</h1>';\n\
                     echo '<p>PHP ' . phpversion() . ' on ' . PHP_OS_FAMILY . '</p>';\n"
                ),
            )],
        ),
        "node" => (
            project_dir.clone(),
            vec![
                (
                    "index.html",
                    format!("<h1>🐘 {clean_name} (Node.js Ready)</h1><p>Run <code>node server.js</code></p>"),
                ),
                (
                    "server.js",
                    "const http = require('http');\n\
                     http.createServer((req, res) => {\n\
                       res.writeHead(200, { 'Content-Type': 'text/plain' });\n\
                       res.end('Hello from Elephost Node.js!');\n\
                     }).listen(3000, () => console.log('Listening on :3000'));\n"
                        .to_string(),
                ),
            ],
        ),
        "python" => (
            project_dir.clone(),
            vec![
                (
                    "index.html",
                    format!("<h1>🐘 {clean_name} (Python Ready)</h1><p>Run <code>python3 app.py</code></p>"),
                ),
                (
                    "app.py",
                    "from http.server import HTTPServer, SimpleHTTPRequestHandler\n\
                     print('Serving on :8000')\n\
                     HTTPServer(('127.0.0.1', 8000), SimpleHTTPRequestHandler).serve_forever()\n"
                        .to_string(),
                ),
            ],
        ),
        _ => (
            project_dir.clone(),
            vec![(
                "index.html",
                format!(
                    "<!DOCTYPE html><html><head><meta charset='utf-8'><title>{clean_name}</title></head>\
                     <body style='font-family:system-ui;padding:40px'>\
                     <h1>🐘 {clean_name}</h1><p>Served by Elephost.</p></body></html>"
                ),
            )],
        ),
    };

    for (rel, content) in files {
        std::fs::write(project_dir.join(rel), content)?;
    }

    let domain = format!("{}.{}", clean_name.to_lowercase(), cfg.general.tld);
    if !cfg.vhosts.iter().any(|v| v.domain == domain) {
        cfg.vhosts.push(VhostConfig {
            domain: domain.clone(),
            document_root: doc_root,
            upstream: None,
            ssl: cfg.general.auto_ssl,
        });
    }
    cfg.save()?;

    Ok(format!(
        "Created '{clean_name}' ({template}) at {} -> http://{domain}:{}",
        project_dir.display(),
        cfg.ports.http
    ))
}
