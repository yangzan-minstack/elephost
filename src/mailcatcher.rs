use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedEmail {
    pub id: String,
    pub received_at: DateTime<Utc>,
    pub from: String,
    pub to: Vec<String>,
    pub subject: String,
    pub body: String,
}

#[derive(Clone)]
pub struct MailStore {
    emails: Arc<RwLock<Vec<CapturedEmail>>>,
    mail_dir: PathBuf,
}

impl MailStore {
    pub fn new(mail_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&mail_dir);
        let mut initial = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&mail_dir) {
            for entry in entries.flatten() {
                if entry.path().extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Ok(raw) = std::fs::read_to_string(entry.path()) {
                        if let Ok(email) = serde_json::from_str::<CapturedEmail>(&raw) {
                            initial.push(email);
                        }
                    }
                }
            }
        }
        initial.sort_by(|a, b| b.received_at.cmp(&a.received_at));
        Self {
            emails: Arc::new(RwLock::new(initial)),
            mail_dir,
        }
    }

    pub async fn push(&self, email: CapturedEmail) {
        let path = self.mail_dir.join(format!("{}.json", email.id));
        if let Ok(json) = serde_json::to_string_pretty(&email) {
            let _ = std::fs::write(path, json);
        }
        let mut guard = self.emails.write().await;
        guard.insert(0, email);
        if guard.len() > 200 {
            guard.truncate(200);
        }
    }

    pub async fn list(&self) -> Vec<CapturedEmail> {
        self.emails.read().await.clone()
    }

    pub async fn clear(&self) {
        let mut guard = self.emails.write().await;
        guard.clear();
        if let Ok(entries) = std::fs::read_dir(&self.mail_dir) {
            for entry in entries.flatten() {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

pub fn load_disk_emails(mail_dir: &Path) -> Vec<CapturedEmail> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(mail_dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(raw) = std::fs::read_to_string(entry.path()) {
                    if let Ok(email) = serde_json::from_str::<CapturedEmail>(&raw) {
                        out.push(email);
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| b.received_at.cmp(&a.received_at));
    out
}

pub async fn run_smtp_server(port: u16, store: MailStore) -> anyhow::Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).await?;
    info!(addr = %addr, "SMTP Mail Catcher listening");

    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let s = store.clone();
                tokio::spawn(async move {
                    if let Err(e) = handle_smtp_client(stream, s).await {
                        warn!(error = %e, "SMTP client session error");
                    }
                });
            }
            Err(e) => {
                warn!(error = %e, "SMTP accept error");
            }
        }
    }
}

async fn handle_smtp_client(stream: TcpStream, store: MailStore) -> anyhow::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    writer.write_all(b"220 elephost.local ESMTP MailCatcher\r\n").await?;

    let mut from = String::new();
    let mut to = Vec::new();
    let mut in_data = false;
    let mut data_buf = String::new();

    while let Some(line) = lines.next_line().await? {
        if in_data {
            if line == "." {
                in_data = false;
                let subject = extract_subject(&data_buf);
                let now = Utc::now();
                let id = format!("{}", now.timestamp_nanos_opt().unwrap_or(0));
                store
                    .push(CapturedEmail {
                        id,
                        received_at: now,
                        from: from.clone(),
                        to: to.clone(),
                        subject,
                        body: data_buf.clone(),
                    })
                    .await;
                data_buf.clear();
                writer.write_all(b"250 OK: message queued\r\n").await?;
            } else {
                data_buf.push_str(&line);
                data_buf.push('\n');
            }
            continue;
        }

        let upper = line.to_uppercase();
        if upper.starts_with("HELO") || upper.starts_with("EHLO") {
            writer.write_all(b"250-elephost.local\r\n250 OK\r\n").await?;
        } else if upper.starts_with("MAIL FROM:") {
            from = line[10..].trim().trim_matches(['<', '>']).to_string();
            writer.write_all(b"250 OK\r\n").await?;
        } else if upper.starts_with("RCPT TO:") {
            let addr = line[8..].trim().trim_matches(['<', '>']).to_string();
            to.push(addr);
            writer.write_all(b"250 OK\r\n").await?;
        } else if upper == "DATA" {
            in_data = true;
            writer.write_all(b"354 End data with <CR><LF>.<CR><LF>\r\n").await?;
        } else if upper == "RSET" {
            from.clear();
            to.clear();
            data_buf.clear();
            writer.write_all(b"250 OK\r\n").await?;
        } else if upper == "NOOP" {
            writer.write_all(b"250 OK\r\n").await?;
        } else if upper == "QUIT" {
            writer.write_all(b"221 Bye\r\n").await?;
            break;
        } else {
            writer.write_all(b"250 OK\r\n").await?;
        }
    }

    Ok(())
}

fn extract_subject(raw: &str) -> String {
    for line in raw.lines() {
        if line.trim().is_empty() {
            break;
        }
        if let Some(rest) = line.strip_prefix("Subject:") {
            return rest.trim().to_string();
        }
        if let Some(rest) = line.strip_prefix("subject:") {
            return rest.trim().to_string();
        }
    }
    "(no subject)".to_string()
}
