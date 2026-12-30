<p align="center">
  <img src="assets/logo.jpg" alt="Elephost Logo" width="160" />
</p>

<h1 align="center">Elephost</h1>
<p align="center">
  <strong>Super lightweight, portable local dev server built with Rust — no bloat, no license drama.</strong><br/>
  Inspired by Laragon &amp; XAMPP, works on Windows, Linux, macOS, and Android (Termux).
</p>

<p align="center">
  <a href="README.id.md"><img src="https://img.shields.io/badge/IND-Bahasa_Indonesia-2ea44f?style=for-the-badge" alt="IND" /></a>
  <a href="README.md"><img src="https://img.shields.io/badge/ENG-English-f97316?style=for-the-badge" alt="ENG" /></a>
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

## What's Inside?

- **Crazy Light & Fast**: Single native Rust binary sipping ~5.4 MB of RAM with instant startup.
- **Runs Everywhere**: Works smoothly on Windows, Linux, macOS, and Android (Termux).
- **Dark Mode Control Panel**: Pops up automatically when you run `elephost init` — clean XAMPP-style UI with live logs.
- **WiFi / LAN Sharing + Custom Password**: Share your local project with your phone or friends on the same WiFi. Includes a custom password lock (with admin Show/Hide), connected devices list, per-device activity dropdown, and a **Kick / Allow** button (kicked devices get a custom glitch `404` page).
- **Pretty URLs (`*.test`)**: Drop a folder in `www/` and it automatically gets a `.test` domain (even supports `public/` for Laravel/Symfony), plus `elephost vhost sync` to update your hosts file.
- **Built-in Local SSL/HTTPS**: Pure-Rust local CA and domain certificates (`rcgen` + `rustls`), zero external OpenSSL setup needed.
- **Auto-Detects Your Runtimes**: Supports Laragon-style `bin/<tool>/<version>/` folders and automatically picks up PHP, MySQL/MariaDB, Nginx, Apache, Redis, Node, and Python already on your system.
- **Service Logs & Port Settings**: View or clear service logs right from the UI, and tweak ports for HTTP, HTTPS, Dashboard, SMTP, MySQL, PHP, Nginx, and Redis anytime.
- **Built-in SMTP Mail Catcher**: Catches local emails on port `1025` so you never spam real inboxes while testing.
- **Quick App**: Spin up a starter `php`, `static`, `node`, or `python` project in one command.

---

## Install via Terminal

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
# 1. Set up workspace (~/elephost) & open the Control Panel UI
elephost init

# 2. Create a starter project (auto-registers myapp.test)
elephost new myapp --template php

# 3. Share on WiFi / LAN with your own custom password
elephost lan enable --password mysecret

# 4. Run the server directly in your terminal
elephost start

# 5. Check detected runtimes (PHP, MySQL, Nginx, Redis, Node, Python)
elephost status

# 6. Stop Elephost and all running services
elephost stop
```
