<p align="center">
  <img src="assets/logo.jpg" alt="Elephost Logo" width="160" />
</p>

<h1 align="center">Elephost</h1>
<p align="center">
  <strong>Stupid light, portable local dev server built with Rust — zero bloat, zero license BS.</strong><br/>
  Inspired by Laragon &amp; XAMPP, ridin' smooth on Windows, Linux, macOS, and Android (Termux).
</p>

---

## Screenshots

<p align="center">
  <img src="assets/control-panel.png" alt="Elephost Control Panel (Dark Mode)" width="820" />
</p>

<p align="center">
  <img src="assets/memory-usage.png" alt="Elephost Memory Footprint (0.9–6 MB RAM)" width="760" />
</p>

---

## What It Do?

- **Stupid Light & Stupid Fast**: One native Rust binary sippin' only 1–6 MB of RAM and bootin' up instant.
- **Pulls Up Everywhere**: Runs clean on Windows, Linux, macOS, and Android (Termux).
- **Dark Mode Control Panel**: Pops right up when you hit `elephost init` — clean XAMPP-style UI with live logs at the bottom.
- **WiFi / LAN Sharing + Custom Password**: Put the homies or your phone on the same WiFi onto your local server. Comes with a custom password lock (admin can peep/hide it), live connected devices list, activity dropdown, and a **Kick / Allow** button (kicked devices get hit with a glitchy `404` screen).
- **Pretty URLs (`*.test`)**: Toss a folder into `www/` and boom — instant `.test` domain (even catches `public/` for Laravel/Symfony), plus `elephost vhost sync` / **Sync Hosts** button to lock it in your hosts file.
- **Built-in Local SSL/HTTPS**: Pure-Rust local CA and domain certs (`rcgen` + `rustls`), ain't no need for external OpenSSL.
- **Auto-Spots Your Runtimes**: Rocks Laragon-style `bin/<tool>/<version>/` folders and auto-detects PHP, MySQL/MariaDB, Nginx, Apache, Redis, Node, and Python already sittin' on your rig.
- **Service Logs & Port Settings**: Check or wipe service logs straight from the UI, and switch up ports for HTTP, HTTPS, Dashboard, SMTP, MySQL, PHP, Nginx, and Redis whenever.
- **Built-in SMTP Mail Catcher**: Traps local test emails on port `1025` so you ain't accidentally blastin' real inboxes.
- **Quick App**: Cook up a fresh `php`, `static`, `node`, or `python` project in one command.

---

## Releases (Direct Download)

Wanna grab the files straight up without terminal scripts? Hit the [**GitHub Releases**](https://github.com/yangzan-minstack/elephost/releases) page or snatch the latest drop below:

- **Windows (`.exe`)**: [Download `elephost-windows-x86_64.exe`](https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-windows-x86_64.exe)
- **Linux Debian/Ubuntu (`.deb`)**: [Download `elephost-linux-amd64.deb`](https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-linux-amd64.deb)
- **Linux Portable (`.tar.gz`)**: [Download `elephost-linux-x86_64.tar.gz`](https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-linux-x86_64.tar.gz)
- **Android / Termux (`aarch64`)**: [Download `elephost-android-aarch64.tar.gz`](https://github.com/yangzan-minstack/elephost/releases/latest/download/elephost-android-aarch64.tar.gz)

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
# 1. Set up your workspace (~/elephost) & pop open the Control Panel UI
elephost init

# 2. Spin up a starter project (auto-hooks myapp.test)
elephost new myapp --template php

# 3. Share on WiFi / LAN with your own custom password
elephost lan enable --password mysecret

# 4. Run the server straight in your terminal
elephost start

# 5. Peep all detected runtimes (PHP, MySQL, Nginx, Redis, Node, Python)
elephost status

# 6. Shut down Elephost and every running service
elephost stop
```

---

## Troubleshooting (If Your OS Blocks Elephost)

Since Elephost is a fresh indie open-source binary (not signed with a pricey corporate cert yet), your OS might get suspicious and block it. Here's how to tell it to chill:

### Windows (Defender / SmartScreen / Smart App Control)
- **If SmartScreen blocks it**: Run `Unblock-File "$env:LOCALAPPDATA\elephost\bin\elephost.exe"` in PowerShell, or click **More info -> Run anyway**.
- **If Windows Defender flags it**: Open **Windows Security -> Virus & threat protection -> Protection history**, allow `elephost.exe`, or add `%LOCALAPPDATA%\elephost\bin` to **Exclusions**.
- **If you see `An Application Control policy has blocked this file`**: Open **Windows Security -> App & browser control -> Smart App Control settings** and switch it to **Off** *(heads up: on Windows 11, once you turn Smart App Control off, you can't turn it back on without resetting Windows)*.

### macOS (Gatekeeper)
- If macOS says *"cannot be opened because the developer cannot be verified"*, strip the quarantine flag in Terminal:
  ```sh
  xattr -d com.apple.quarantine "$(which elephost)"
  ```
- Or go to **System Settings -> Privacy & Security** and hit **Allow Anyway**.

### Linux
- If you grabbed the portable `.tar.gz` manually and get `Permission denied`, make it executable first:
  ```sh
  chmod +x elephost
  ```

### Android (Termux)
- Make sure the binary is executable (`chmod +x $PREFIX/bin/elephost`).
- Android blocks non-root apps from using ports under `1024` — Elephost already defaults to `8080`/`8443` on Termux, or you can pass `--port 8080` manually.
