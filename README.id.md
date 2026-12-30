<p align="center">
  <img src="assets/logo.jpg" alt="Elephost Logo" width="160" />
</p>

<h1 align="center">Elephost</h1>
<p align="center">
  <strong>Local server super ringan dan portabel yang dibuat pakai Rust — tanpa ribet, tanpa drama lisensi.</strong><br/>
  Terinspirasi dari Laragon &amp; XAMPP, jalan di Windows, Linux, macOS, sampai Android (Termux).
</p>

<p align="center">
  <a href="README.id.md"><img src="https://img.shields.io/badge/IND-Bahasa_Indonesia-f97316?style=for-the-badge" alt="IND" /></a>
  <a href="README.md"><img src="https://img.shields.io/badge/ENG-English-2ea44f?style=for-the-badge" alt="ENG" /></a>
</p>

---

## Tampilan

<p align="center">
  <img src="assets/control-panel.png" alt="Elephost Control Panel (Dark Mode)" width="820" />
</p>

<p align="center">
  <img src="assets/memory-usage.png" alt="Penggunaan RAM Elephost (~5.4 MB)" width="760" />
</p>

---

## Fiturnya Apa Aja?

- **Enteng Banget & Ngebut**: Cuma pakai sekitar ~5.4 MB RAM dan langsung nyala dalam sekejap.
- **Lintas Platform**: Jalan mulus di Windows, Linux, macOS, dan Android (Termux).
- **Control Panel Dark Mode**: Begitu ketik `elephost init`, langsung muncul jendela UI ala XAMPP versi gelap lengkap sama live log di bawahnya.
- **Share ke WiFi / LAN + Password Kustom**: Mau buka proyek dari HP atau laptop teman di satu WiFi? Bisa! Tinggal aktifkan LAN Sharing dan pasang password sendiri (admin bisa intip/sembunyikan password, lihat daftar perangkat yang masuk, cek aktivitasnya lewat dropdown, sampai **Kick / Allow** yang langsung ngasih layar `404` glitch).
- **Pretty URLs (`*.test`)**: Taruh folder proyek di `www/`, langsung dapet domain `.test` otomatis (termasuk folder `public/` buat Laravel/Symfony), plus `elephost vhost sync` buat nulis ke file hosts.
- **SSL / HTTPS Lokal Bawaan**: Bikin sertifikat CA & domain lokal langsung di Rust (`rcgen` + `rustls`), nggak perlu install OpenSSL lagi.
- **Auto-Deteksi Runtime**: Mendukung folder portabel ala Laragon (`bin/<tool>/<version>/`) dan otomatis mendeteksi PHP, MySQL/MariaDB, Nginx, Apache, Redis, Node, dan Python yang sudah ada di perangkat kamu.
- **Cek Logs & Ubah Port**: Bisa baca atau bersihkan file log tiap service langsung dari UI, serta ubah port HTTP, HTTPS, Dashboard, SMTP, MySQL, PHP, Nginx, dan Redis sesuka hati.
- **SMTP Mail Catcher Bawaan**: Menangkap email lokal di port `1025` biar pas testing nggak nyasar ke email asli.
- **Quick App**: Bikin proyek awal `php`, `static`, `node`, atau `python` cukup satu perintah.

---

## Install Lewat Terminal

### Windows (PowerShell)
```powershell
irm https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.ps1 | iex
```

### Linux / macOS / Android (Termux)
```sh
curl -fsSL https://raw.githubusercontent.com/yangzan-minstack/elephost/main/install.sh | sh
```

### Build dari Source (Semua OS yang ada Rust)
```sh
cargo install --path .
```

---

## Cara Pakai Cepat

```sh
# 1. Siapkan folder kerja (~/elephost) & buka Control Panel UI
elephost init

# 2. Bikin proyek baru (otomatis dapat myapp.test)
elephost new myapp --template php

# 3. Share ke WiFi / LAN pakai password sendiri
elephost lan enable --password rahasiaku

# 4. Jalankan server langsung di terminal
elephost start

# 5. Cek runtime yang terdeteksi (PHP, MySQL, Nginx, Redis, Node, Python)
elephost status

# 6. Matikan Elephost beserta semua service yang jalan
elephost stop
```
