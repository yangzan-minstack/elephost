<p align="center">
  <img src="assets/logo.jpg" alt="Elephost Logo" width="160" />
</p>

<h1 align="center">Elephost</h1>
<p align="center">
  <strong>Ultra-lightweight, portable, cross-platform local development server written in Rust.</strong><br/>
  Inspired by Laragon &amp; XAMPP — runs on Windows, Linux, macOS, and Android (Termux).
</p>

---

## Screenshots

<p align="center">
  <img src="assets/control-panel.png" alt="Elephost Control Panel (Dark Mode)" width="820" />
</p>

<p align="center">
  <img src="assets/memory-usage.png" alt="Elephost Memory Footprint (~5.4 MB RAM)" width="760" />
</p>

---

## Features

- **Ultra-Lightweight & Fast**: Single native Rust binary with ~5.4 MB RAM usage and instant startup.
- **Cross-Platform**: Works across Windows, Linux, macOS, and Android (Termux).
- **Dark Mode Control Panel**: Launches automatically on `elephost init` with a clean XAMPP-inspired popup window, service controls, and live console output.
- **WiFi / LAN Sharing with Custom Password**: Share your local server with other devices on the same router/WiFi, protected by a custom password with admin show/hide toggle, connected device list, per-device activity log dropdown, and instant **Kick / Allow** (custom glitch 404 disconnect screen).
- **Pretty URLs (`*.test`)**: Automatic Virtual Host discovery for every folder in `www/` (supports `public/` for Laravel/Symfony) plus `elephost vhost sync` for the system hosts file.
- **Zero-Dependency Local SSL/HTTPS**: Pure-Rust CA and per-domain TLS certificates (`rcgen` + `rustls`), with no external OpenSSL dependency.
- **Multi-Version Runtime Discovery**: Laragon-style `bin/<tool>/<version>/` portable layout plus automatic detection of system `PATH`, Termux, and existing local installations.
- **Service Logs & Port Settings**: Built-in log viewer/cleaner for every service and customizable ports for HTTP, HTTPS, Dashboard, SMTP, MySQL, PHP, Nginx, and Redis.
- **Built-in SMTP Mail Catcher**: Captures local emails on port `1025` without configuring external SMTP.
- **Quick App Scaffolding**: Instantly create `php`, `static`, `node`, or `python` projects via CLI or the Control Panel.

---

## Terminal Installation

### Windows (PowerShell)
```powershell
irm https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.ps1 | iex
```

### Linux / macOS / Android (Termux)
```sh
curl -fsSL https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.sh | sh
```

### Build from Source (Any Platform with Rust)
```sh
cargo install --path .
```

---

## Quick Start

```sh
# 1. Initialize workspace (~/elephost) and open the Control Panel UI
elephost init

# 2. Create a Quick App (auto-registers myapp.test)
elephost new myapp --template php

# 3. Enable WiFi / LAN sharing with a custom password
elephost lan enable --password mysecret

# 4. Start HTTP/HTTPS proxy, Dashboard, and Mail Catcher in terminal
elephost start

# 5. Check discovered runtimes (PHP, MySQL, Nginx, Redis, Node, Python)
elephost status

# 6. Stop Elephost and all running services
elephost stop
```
