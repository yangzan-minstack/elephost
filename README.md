<p align="center">
  <img src="assets/logo.jpg" alt="Elephost Logo" width="180" />
</p>

<h1 align="center">Elephost</h1>
<p align="center">
  <strong>Lightweight, portable, cross-platform local development server written in Rust.</strong><br/>
  Inspired by Laragon &amp; XAMPP — runs on Windows (<code>.exe</code>), Linux (<code>.deb</code>), macOS, and Android (Termux).
</p>

---

## Features

- **Ultra-Lightweight**: Single native Rust binary (~3–5 MB), minimal RAM, instant startup.
- **Cross-Platform**: Windows (`elephost.exe`), Linux (`.deb`, `.tar.gz`), macOS (`x86_64` & Apple Silicon `aarch64`), and Android/Termux (`aarch64-linux-android`).
- **Pretty URLs (`*.test`)**: Automatic Virtual Host discovery for every folder in `www/` (supports `public/` for Laravel/Symfony) + `elephost vhost sync` for `/etc/hosts` or Windows `hosts`.
- **Zero-Dependency Local SSL/HTTPS**: Pure-Rust CA and per-domain TLS certificates (`rcgen` + `rustls`), no external OpenSSL binary needed.
- **Multi-Version Runtime Discovery**: Laragon-style `bin/<tool>/<version>/` portable layout + automatic detection of system `PATH`, Termux `$PREFIX/bin`, and existing Laragon/XAMPP installations on Windows.
- **Built-in SMTP Mail Catcher**: Captures local emails on port `1025` without configuring external SMTP.
- **Quick App Scaffolding**: `elephost new myapp --template php|static|node|python`
- **Web Control Panel**: Built-in dashboard on `http://127.0.0.1:9090` to manage services, Pretty URLs, Quick Apps, and Mail Catcher.

---

## Terminal Installation

### Windows (PowerShell -> `.exe`)
```powershell
irm https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.ps1 | iex
```

### Linux / Android (Termux)
```sh
curl -fsSL https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.sh | sh
```

### MacOs
```sh
cargo install --git https://github.com/yangzan-minstack/elephost
```

### Linux Debian / Ubuntu (`.deb`)
```sh
curl -fsSL https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-linux-amd64.deb -o elephost.deb
sudo dpkg -i elephost.deb
```

### Build from Source (Any Platform with Rust)
```sh
cargo install --path .
```

---

## Quick Start

```sh
# 1. Initialize workspace (~/elephost)
elephost init

# 2. Create a Quick App (auto-registers myapp.test)
elephost new myapp --template php

# 3. Start HTTP/HTTPS proxy, Dashboard, and Mail Catcher
elephost start

# 4. Check discovered runtimes (PHP, MySQL, Nginx, Redis, Node, Python)
elephost status
```

---
