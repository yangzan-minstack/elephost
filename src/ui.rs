pub const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Elephost Control Panel</title>
<link rel="icon" type="image/x-icon" href="/favicon.ico" />
<link rel="shortcut icon" type="image/x-icon" href="/favicon.ico" />
<link rel="manifest" href="/manifest.webmanifest" />
<style>
  :root {
    color-scheme: dark;
    --bg: #111318;
    --panel: #191c24;
    --panel-2: #1f2430;
    --border: #2c3242;
    --text: #e6edf3;
    --muted: #8b949e;
    --accent: #f97316;
    --green: #22c55e;
    --red: #ef4444;
    --blue: #38bdf8;
    --yellow: #eab308;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  ::-webkit-scrollbar { width: 6px; height: 6px; }
  ::-webkit-scrollbar-track { background: #111318; }
  ::-webkit-scrollbar-thumb { background: #2c3242; border-radius: 999px; }
  ::-webkit-scrollbar-thumb:hover { background: #f97316; }
  ::-webkit-scrollbar-button { display: none; width: 0; height: 0; }
  ::-webkit-scrollbar-corner { background: #111318; }
  body {
    font-family: "Segoe UI", system-ui, -apple-system, Roboto, sans-serif;
    background: var(--bg);
    color: var(--text);
    height: 100vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    font-size: 13px;
  }
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: linear-gradient(180deg, #1d212b 0%, #151821 100%);
    border-bottom: 1px solid var(--border);
    padding: 10px 16px;
    gap: 12px;
    flex-wrap: wrap;
    box-shadow: 0 4px 18px rgba(0, 0, 0, 0.35);
    flex-shrink: 0;
  }
  .brand { display: flex; align-items: center; gap: 12px; }
  .brand img {
    width: 38px; height: 38px; border-radius: 10px;
    border: 1px solid rgba(249,115,22,0.45); object-fit: cover;
    box-shadow: 0 0 14px rgba(249,115,22,0.18);
  }
  .brand h1 { font-size: 15px; font-weight: 700; letter-spacing: 0.2px; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .ver-pill {
    font-size: 11px; font-weight: 600; color: var(--blue);
    background: rgba(56,189,248,0.12); border: 1px solid rgba(56,189,248,0.35);
    padding: 1px 8px; border-radius: 999px;
  }
  .brand .sub { font-size: 11px; color: var(--muted); margin-top: 1px; }
  .badge {
    background: rgba(249,115,22,0.14);
    color: var(--accent);
    border: 1px solid rgba(249,115,22,0.5);
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
  }
  .main {
    flex: 1;
    display: flex;
    gap: 12px;
    padding: 12px;
    min-height: 0;
    overflow: hidden;
  }
  .card {
    flex: 1;
    min-width: 0;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
  }
  .card-header {
    padding: 8px 12px;
    border-bottom: 1px solid var(--border);
    font-weight: 600;
    font-size: 12px;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.6px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    flex-shrink: 0;
  }
  .table-wrap { overflow-y: auto; flex: 1; min-height: 0; }
  table { width: 100%; border-collapse: collapse; }
  th, td {
    text-align: left;
    padding: 9px 12px;
    border-bottom: 1px solid var(--border);
  }
  th { color: var(--muted); font-weight: 600; font-size: 11px; text-transform: uppercase; }
  tr:hover { background: rgba(255,255,255,0.02); }
  .pill {
    display: inline-block;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 700;
  }
  .pill.up { background: rgba(34,197,94,0.16); color: var(--green); }
  .pill.down { background: rgba(239,68,68,0.14); color: var(--red); }
  button {
    background: var(--panel-2);
    color: var(--text);
    border: 1px solid var(--border);
    padding: 5px 10px;
    border-radius: 5px;
    cursor: pointer;
    font-size: 12px;
    font-weight: 600;
    transition: 0.15s;
  }
  button:hover { border-color: var(--accent); }
  button.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  button.start { background: rgba(34,197,94,0.18); border-color: var(--green); color: var(--green); }
  button.stop { background: rgba(239,68,68,0.18); border-color: var(--red); color: var(--red); }
  .sidebar {
    width: 220px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    opacity: 1;
    transform: translateX(0);
    transition: width 0.28s cubic-bezier(0.22, 1, 0.36, 1), opacity 0.22s ease, transform 0.28s cubic-bezier(0.22, 1, 0.36, 1), margin 0.28s ease;
  }
  .main.menu-hidden .sidebar {
    width: 0;
    opacity: 0;
    transform: translateX(18px);
    margin-left: -12px;
    pointer-events: none;
    overflow: hidden;
  }
  @media (max-width: 780px) {
    body { height: auto; min-height: 100vh; overflow-y: auto; }
    .main { flex-direction: column; overflow: visible; }
    .card { min-height: 380px; }
    .sidebar {
      width: 100%;
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
      gap: 8px;
      max-height: 520px;
      transition: max-height 0.28s ease, opacity 0.22s ease, transform 0.28s ease, margin 0.28s ease;
    }
    .main.menu-hidden .sidebar {
      width: 100%;
      max-height: 0;
      margin-left: 0;
      margin-top: -12px;
      transform: translateY(-10px);
    }
    .console { height: 115px; }
  }
  .side-btn {
    width: 100%;
    text-align: left;
    padding: 9px 12px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ico { width: 14px; height: 14px; flex-shrink: 0; vertical-align: middle; }
  .btn-ico { display: inline-flex; align-items: center; gap: 6px; }
  .act-group { display: flex; gap: 6px; align-items: center; }
  .update-toast {
    position: fixed;
    right: 16px;
    bottom: 16px;
    width: 340px;
    max-width: calc(100vw - 32px);
    background: var(--panel);
    border: 1px solid var(--accent);
    border-radius: 10px;
    padding: 14px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.65);
    z-index: 999;
    display: none;
    animation: toastIn 0.35s cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }
  @keyframes toastIn {
    from { opacity: 0; transform: translateY(-14px); }
    to { opacity: 1; transform: translateY(0); }
  }
  .tabs { display: flex; gap: 4px; flex-wrap: wrap; }
  .tab {
    padding: 3px 8px; border-radius: 4px; font-size: 11px; cursor: pointer;
    background: transparent; border: 1px solid transparent; color: var(--muted);
    font-weight: 600;
  }
  .tab.active { background: var(--panel-2); border-color: var(--border); color: var(--text); }
  .console {
    height: 120px;
    flex-shrink: 0;
    background: #0b0d11;
    border-top: 1px solid var(--border);
    padding: 8px 14px;
    font-family: Consolas, "Cascadia Code", monospace;
    font-size: 12px;
    overflow-y: auto;
    color: #cbd5e1;
    line-height: 1.45;
  }
  .log-time { color: var(--muted); }
  .log-tag { color: var(--blue); font-weight: 600; }
  .modal-bg {
    position: fixed; inset: 0; background: rgba(0,0,0,0.65);
    display: none; align-items: center; justify-content: center;
  }
  .modal {
    background: var(--panel); border: 1px solid var(--border); border-radius: 10px;
    padding: 18px; width: 380px; max-width: 92vw;
  }
  .modal h3 { margin-bottom: 12px; font-size: 15px; }
  .field { margin-bottom: 10px; }
  .field label { display: block; font-size: 11px; color: var(--muted); margin-bottom: 4px; }
  input, select {
    width: 100%; background: var(--bg); color: var(--text);
    border: 1px solid var(--border); padding: 7px 10px; border-radius: 6px;
  }
  a { color: var(--blue); text-decoration: none; }
  a:hover { text-decoration: underline; }
</style>
</head>
<body>
  <div class="topbar">
    <div class="brand">
      <img src="/logo.jpg" alt="Elephost" />
      <div>
        <h1>Elephost Control Panel <span class="ver-pill" id="app-version">...</span></h1>
        <div class="sub" id="root-path">Initializing...</div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
      <span class="badge" id="platform-badge">...</span>
      <button class="btn-ico" onclick="refreshAll()">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
        Refresh
      </button>
      <button id="menu-toggle-btn" class="btn-ico" onclick="toggleMenuSidebar()" title="Show / Hide Menu">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="15" y1="3" x2="15" y2="21"/></svg>
        <span>Menu</span>
      </button>
    </div>
  </div>

  <div class="main menu-hidden" id="main-layout">
    <div class="card">
      <div class="card-header">
        <div class="tabs">
          <button class="tab active" onclick="switchTab('modules', this)">Modules</button>
          <button class="tab" onclick="switchTab('vhosts', this)">Pretty URLs</button>
          <button class="tab" onclick="switchTab('db', this)">Database</button>
          <button class="tab" onclick="switchTab('lan', this)">LAN / WiFi</button>
          <button class="tab" onclick="switchTab('logs', this)">Logs</button>
          <button class="tab" onclick="switchTab('ports', this)">Ports</button>
          <button class="tab" onclick="switchTab('mail', this)">Mail</button>
          <button class="tab" onclick="switchTab('chat', this)">Chat</button>
        </div>
        <span id="http-info" style="font-size:11px;color:var(--blue)"></span>
      </div>

      <div id="tab-modules" class="table-wrap">
        <table>
          <thead>
            <tr><th>Module</th><th>Status</th><th>PID</th><th>Port(s)</th><th>Actions</th></tr>
          </thead>
          <tbody id="services-body"></tbody>
        </table>
      </div>

      <div id="tab-vhosts" class="table-wrap" style="display:none">
        <div style="display:flex;justify-content:space-between;align-items:center;padding:8px 12px;border-bottom:1px solid var(--border);gap:8px;flex-wrap:wrap">
          <span id="vhost-sync-msg" style="font-size:11px;color:var(--muted)">Click Sync Hosts so <code>*.test</code> domains resolve in your browser.</span>
          <button class="primary" onclick="syncVhosts()">Sync Hosts (*.test)</button>
        </div>
        <table>
          <thead><tr><th>Domain</th><th>Document Root</th><th>SSL</th></tr></thead>
          <tbody id="vhosts-body"></tbody>
        </table>
      </div>

      <div id="tab-db" class="table-wrap" style="display:none;flex-direction:column;height:100%;overflow:hidden">
        <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center;padding:8px 10px;border-bottom:1px solid var(--border);background:var(--panel-2)">
          <input id="db-host" value="127.0.0.1" placeholder="Host (or *.mysql.database.azure.com)" style="width:155px;padding:4px 8px;font-size:12px" />
          <input id="db-port" type="number" value="3306" style="width:68px;padding:4px 8px;font-size:12px" />
          <input id="db-user" value="root" placeholder="User" style="width:90px;padding:4px 8px;font-size:12px" />
          <input id="db-pass" type="password" placeholder="Password" style="width:105px;padding:4px 8px;font-size:12px" />
          <label style="display:flex;align-items:center;gap:4px;font-size:11px;color:var(--muted);cursor:pointer" title="Enable SSL for Azure / Cloud MySQL">
            <input id="db-ssl" type="checkbox" style="width:auto" /> SSL
          </label>
          <button class="primary" onclick="dbLoadDatabases()" style="padding:4px 10px">Connect</button>
          <select id="db-select" onchange="dbSelectChanged()" style="max-width:140px;padding:4px 8px;font-size:12px"><option value="">(schema)</option></select>
          <input id="db-new-name" placeholder="new_db" style="width:100px;padding:4px 8px;font-size:12px" />
          <button class="start" onclick="dbCreateDatabase()" style="padding:4px 8px">+ DB</button>
        </div>

        <div style="display:grid;grid-template-columns:165px 1fr;flex:1;min-height:0;overflow:hidden">
          <div style="border-right:1px solid var(--border);display:flex;flex-direction:column;min-height:0;background:#14171f">
            <div style="padding:6px 10px;font-size:11px;font-weight:700;color:var(--muted);border-bottom:1px solid var(--border);display:flex;justify-content:space-between;align-items:center">
              <span>SCHEMAS</span>
              <button onclick="dbLoadDatabases()" style="padding:1px 6px;font-size:10px">↻</button>
            </div>
            <div id="db-schemas-tree" style="flex:1;overflow-y:auto;padding:6px;font-size:12px;color:var(--muted)">Click Connect to load schemas.</div>
          </div>

          <div style="display:flex;flex-direction:column;min-height:0;overflow:hidden">
            <div style="padding:6px 10px;border-bottom:1px solid var(--border);display:flex;gap:6px;flex-wrap:wrap;align-items:center;background:#151821">
              <button class="primary" onclick="dbRunSql()" style="padding:4px 10px">▶ Execute (Ctrl+Enter)</button>
              <button onclick="dbInsertSnippet('CREATE DATABASE IF NOT EXISTS quickstartdb;\nUSE quickstartdb;')" style="padding:3px 7px;font-size:11px">+ Create DB</button>
              <button onclick="dbInsertSnippet('CREATE TABLE IF NOT EXISTS items (\n  id INT AUTO_INCREMENT PRIMARY KEY,\n  name VARCHAR(80),\n  qty INT\n);')" style="padding:3px 7px;font-size:11px">+ Table</button>
              <button onclick="dbInsertSnippet('SELECT * FROM ')" style="padding:3px 7px;font-size:11px">SELECT</button>
              <button onclick="dbInsertSnippet('INSERT INTO  (col1, col2) VALUES (\'\', \'\');')" style="padding:3px 7px;font-size:11px">INSERT</button>
              <button onclick="dbInsertSnippet('UPDATE  SET col1 = \'\' WHERE id = 1;')" style="padding:3px 7px;font-size:11px">UPDATE</button>
              <button onclick="dbInsertSnippet('DELETE FROM  WHERE id = 1;')" style="padding:3px 7px;font-size:11px">DELETE</button>
              <button onclick="document.getElementById('db-sql').value=''" style="padding:3px 7px;font-size:11px;margin-left:auto">Clear</button>
            </div>
            <textarea id="db-sql" rows="4" placeholder="-- Write SQL queries here (supports multiple statements & comments)..." onkeydown="if(event.ctrlKey&&event.key==='Enter'){event.preventDefault();dbRunSql();}" style="width:100%;min-height:82px;background:#0b0d11;color:#e6edf3;border:none;border-bottom:1px solid var(--border);padding:8px 10px;font-family:Consolas,monospace;font-size:12px;resize:vertical;outline:none"></textarea>

            <div style="padding:4px 10px;border-bottom:1px solid var(--border);display:flex;justify-content:space-between;align-items:center;gap:8px;background:#151821">
              <span style="font-size:11px;font-weight:700;color:var(--muted)">RESULT GRID</span>
              <div style="display:flex;gap:6px;align-items:center">
                <input id="db-filter" oninput="dbFilterGrid()" placeholder="Filter rows..." style="width:140px;padding:3px 8px;font-size:11px" />
                <button onclick="dbExportCsv()" style="padding:3px 8px;font-size:11px">Export CSV</button>
              </div>
            </div>
            <div id="db-result" style="flex:1;overflow:auto;background:#0b0d11;min-height:70px"></div>

            <div style="border-top:1px solid var(--border);height:92px;overflow-y:auto;background:#090b0f">
              <table style="font-size:11px">
                <thead><tr><th>#</th><th>Time</th><th>Action</th><th>Message</th><th>Duration</th></tr></thead>
                <tbody id="db-action-log"></tbody>
              </table>
            </div>
          </div>
        </div>
      </div>

      <div id="tab-lan" class="table-wrap" style="display:none;padding:14px">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px">
          <div>
            <strong>WiFi / LAN Sharing</strong>
            <div style="font-size:11px;color:var(--muted)">Allow other devices on the same router/WiFi to access this server.</div>
          </div>
          <button id="lan-toggle-btn" class="start" onclick="toggleLan()">Enable LAN</button>
        </div>
        <div style="background:var(--bg);border:1px solid var(--border);border-radius:6px;padding:10px;margin-bottom:12px">
          <div style="font-size:11px;color:var(--muted)">LAN Share URL</div>
          <div id="lan-url" style="font-family:monospace;font-size:13px;color:var(--blue);margin-top:2px">-</div>
        </div>
        <div class="field">
          <label>Custom Access Password (optional, recommended for shared WiFi)</label>
          <div style="display:flex;gap:8px">
            <input id="lan-password" type="password" placeholder="Enter custom password..." />
            <button id="lan-pw-eye" class="btn-ico" onclick="togglePasswordVisibility()" title="Show/Hide Password">
              <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
              <span>Show</span>
            </button>
            <button class="primary" onclick="saveLanPassword()">Save</button>
            <button onclick="clearLanPassword()">Clear</button>
          </div>
          <div id="lan-pw-status" style="font-size:11px;color:var(--muted);margin-top:4px"></div>
        </div>

        <div style="display:flex;justify-content:space-between;align-items:center;margin-top:12px;padding:10px;background:var(--bg);border:1px solid var(--border);border-radius:6px">
          <div>
            <strong style="font-size:12px">Floating Group Chat Widget</strong>
            <div style="font-size:11px;color:var(--muted)">Show a draggable circular WhatsApp-style group chat button on hosted pages.</div>
          </div>
          <button id="lan-widget-btn" class="start" onclick="toggleFloatingWidget()">Enable Widget</button>
        </div>

        <div style="margin-top:16px;border-top:1px solid var(--border);padding-top:12px">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px">
            <strong style="font-size:12px">Connected LAN Devices</strong>
            <button class="btn-ico" onclick="refreshLanClients(true)">
              <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
              Refresh Devices
            </button>
          </div>
          <div id="lan-clients-list" style="font-size:12px;color:var(--muted)">No LAN devices have connected yet.</div>
        </div>
      </div>

      <div id="tab-logs" class="table-wrap" style="display:none;padding:12px">
        <div style="display:flex;gap:8px;align-items:center;margin-bottom:10px">
          <select id="log-file-select" onchange="loadSelectedLog()" style="max-width:220px"></select>
          <button class="btn-ico" onclick="loadSelectedLog()">
            <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><polyline points="21 3 21 9 15 9"/></svg>
            Refresh
          </button>
          <button class="stop" onclick="clearSelectedLog()">Clear Log</button>
        </div>
        <pre id="log-viewer" style="background:#0b0d11;border:1px solid var(--border);border-radius:6px;padding:10px;font-family:Consolas,monospace;font-size:12px;max-height:260px;overflow:auto;white-space:pre-wrap;color:#cbd5e1">Select a log file...</pre>
      </div>

      <div id="tab-ports" class="table-wrap" style="display:none;padding:12px">
        <div style="font-size:12px;color:var(--muted);margin-bottom:10px">
          Customize Elephost &amp; service ports (saved to <code>elephost.toml</code>).
        </div>
        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:10px;margin-bottom:12px">
          <div class="field"><label>HTTP Port</label><input id="port-http" type="number" /></div>
          <div class="field"><label>HTTPS Port</label><input id="port-https" type="number" /></div>
          <div class="field"><label>Dashboard Port</label><input id="port-dashboard" type="number" /></div>
          <div class="field"><label>SMTP Mail Port</label><input id="port-smtp" type="number" /></div>
        </div>
        <div id="service-ports-grid" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:10px;margin-bottom:12px"></div>
        <div style="display:flex;gap:8px;align-items:center">
          <button class="primary" onclick="savePorts()">Save Ports</button>
          <span id="ports-msg" style="font-size:11px;color:var(--muted)"></span>
        </div>
      </div>

      <div id="tab-mail" class="table-wrap" style="display:none;padding:10px">
        <div style="margin-bottom:8px;display:flex;justify-content:space-between">
          <span style="color:var(--muted)">Captured local SMTP emails</span>
          <button onclick="clearMail()">Clear Inbox</button>
        </div>
        <div id="mail-list"></div>
      </div>

      <div id="tab-chat" class="table-wrap" style="display:none;flex-direction:column;flex:1;min-height:0;overflow:hidden">
        <div style="padding:8px 12px;border-bottom:1px solid var(--border);display:flex;justify-content:space-between;align-items:center;gap:8px;background:#182229;flex-wrap:wrap;flex-shrink:0">
          <div>
            <strong style="font-size:12px;color:var(--text)">Group Chat (Admin &amp; Connected Devices)</strong>
            <div style="font-size:11px;color:var(--muted)">Ask everyone on WiFi/LAN or click any bubble to tag &amp; reply.</div>
          </div>
          <div style="display:flex;align-items:center;gap:6px">
            <input id="admin-chat-name" placeholder="Admin" value="Admin" style="width:96px;padding:4px 8px;font-size:11px" />
            <button class="stop" onclick="clearLanReports()">Clear</button>
          </div>
        </div>
        <div id="lan-reports-list" style="flex:1;min-height:0;overflow-y:auto;padding:12px;display:flex;flex-direction:column;gap:8px;background:#0b141a"></div>
        <div id="admin-reply-bar" style="display:none;padding:6px 12px;background:#182229;border-top:1px solid var(--border);font-size:11px;justify-content:space-between;align-items:center;flex-shrink:0">
          <div><strong id="admin-reply-who" style="color:var(--accent)"></strong>: <span id="admin-reply-txt" style="color:var(--muted)"></span></div>
          <button onclick="clearAdminReply()" style="padding:2px 6px;font-size:11px">✕</button>
        </div>
        <div style="padding:8px 10px;background:#202c33;border-top:1px solid var(--border);display:flex;gap:8px;align-items:center;flex-shrink:0">
          <input id="admin-chat-input" placeholder="Message everyone (@name to tag)..." onkeydown="if(event.key==='Enter')sendAdminChat()" style="flex:1;min-width:0;background:#2a3942;border:none;border-radius:18px;padding:8px 12px;color:#e9edef" />
          <button class="primary" onclick="sendAdminChat()" style="border-radius:18px;padding:7px 14px;flex-shrink:0">Send</button>
        </div>
      </div>
    </div>

    <div class="sidebar">
      <button class="side-btn primary" onclick="openModal()">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
        Quick App (New Project)
      </button>
      <button class="side-btn" onclick="openLocalUrl()">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
        Open Localhost
      </button>
      <button class="side-btn" onclick="switchTabByName('db')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M21 12c0 1.66-4 3-9 3s-9-1.34-9-3"/><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"/></svg>
        Database Manager
      </button>
      <button class="side-btn" onclick="switchTabByName('lan')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M1.42 9a16 16 0 0 1 21.16 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><line x1="12" y1="20" x2="12.01" y2="20"/></svg>
        LAN / WiFi Share
      </button>
      <button class="side-btn" onclick="switchTabByName('logs');loadLogList()">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>
        Service Logs
      </button>
      <button class="side-btn" onclick="switchTabByName('ports')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
        Port Settings
      </button>
      <button class="side-btn" onclick="switchTabByName('vhosts')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>
        Pretty URLs (*.test)
      </button>
      <button class="side-btn" onclick="switchTabByName('mail')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"/><polyline points="22,6 12,13 2,6"/></svg>
        Mail Catcher
      </button>
      <button class="side-btn" onclick="switchTabByName('chat')">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
        Group Chat
      </button>
      <button class="side-btn" onclick="refreshAll()">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/></svg>
        Refresh Status
      </button>
      <div class="card" style="padding:10px;margin-top:auto;font-size:11px;color:var(--muted)">
        <strong style="color:var(--text);margin-bottom:4px">Built-in Engine</strong>
        HTTP/HTTPS Proxy, Pure-Rust SSL, SMTP :1025 &amp; Multi-Version Supervisor.
      </div>
    </div>
  </div>

  <div class="console" id="console-box"></div>

  <div class="modal-bg" id="modal-bg">
    <div class="modal">
      <h3>Create Quick App</h3>
      <div class="field">
        <label>Project Name</label>
        <input id="app-name" placeholder="my-app" />
      </div>
      <div class="field">
        <label>Template</label>
        <select id="app-tpl">
          <option value="php">PHP</option>
          <option value="static">Static HTML</option>
          <option value="node">Node.js</option>
          <option value="python">Python</option>
        </select>
      </div>
      <div style="display:flex;gap:8px;justify-content:flex-end;margin-top:14px">
        <button onclick="closeModal()">Cancel</button>
        <button class="primary" onclick="createApp()">Create</button>
      </div>
    </div>
  </div>

  <div class="modal-bg" id="kick-modal-bg">
    <div class="modal">
      <h3>Kick Device <span id="kick-target-ip" style="color:var(--accent)"></span></h3>
      <div class="field">
        <label>Custom Message (shown below 404 — leave empty for default)</label>
        <input id="kick-reason-input" placeholder="You have been disconnected by the Elephost admin." onkeydown="if(event.key==='Enter')confirmKick()" />
      </div>
      <div style="display:flex;gap:8px;justify-content:flex-end;margin-top:14px">
        <button onclick="closeKickModal()">Cancel</button>
        <button class="stop" onclick="confirmKick()">Kick Device</button>
      </div>
    </div>
  </div>

  <div class="update-toast" id="update-toast">
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px">
      <strong class="btn-ico" style="color:var(--accent);font-size:13px">
        <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
        Update Available on GitHub
      </strong>
      <button onclick="dismissUpdate()" style="padding:2px 7px;font-size:11px">✕</button>
    </div>
    <div id="update-desc" style="font-size:12px;color:var(--muted);margin-bottom:10px;line-height:1.4"></div>
    <div style="display:flex;gap:6px;flex-wrap:wrap">
      <button id="update-now-btn" class="primary" onclick="runSelfUpdate()">Update Now</button>
      <button onclick="window.open('https://github.com/yangzan-minstack/elephost/releases/latest','_blank')">GitHub Release</button>
    </div>
  </div>

<script>
let currentHttpPort = 80;
let currentLanEnabled = false;
let currentFloatingWidget = false;
let currentOs = 'windows';
let updateChecked = false;
let latestRemoteSha = '';
const logs = [];
function addLog(tag, msg) {
  const t = new Date().toLocaleTimeString();
  logs.push(`<div><span class="log-time">${t}</span> <span class="log-tag">[${tag}]</span> ${msg}</div>`);
  if (logs.length > 60) logs.shift();
  const box = document.getElementById('console-box');
  box.innerHTML = logs.join('');
  box.scrollTop = box.scrollHeight;
}

function switchTab(name, btn) {
  ['modules','vhosts','db','lan','logs','ports','mail','chat'].forEach(t => {
    const el = document.getElementById('tab-' + t);
    if (el) el.style.display = (t === name) ? ((t === 'chat' || t === 'db') ? 'flex' : '') : 'none';
  });
  document.querySelectorAll('.tab').forEach(b => b.classList.remove('active'));
  if (btn) btn.classList.add('active');
  if (name === 'logs') loadLogList();
  if (name === 'lan') refreshLanClients();
  if (name === 'chat') refreshLanReports(true);
  if (name === 'db') dbLoadDatabases();
}
function switchTabByName(name) {
  const idx = ['modules','vhosts','db','lan','logs','ports','mail','chat'].indexOf(name);
  switchTab(name, document.querySelectorAll('.tab')[idx]);
}

function openModal() { document.getElementById('modal-bg').style.display = 'flex'; }
function closeModal() { document.getElementById('modal-bg').style.display = 'none'; }
function openLocalUrl() { window.open(`http://127.0.0.1:${currentHttpPort}`, '_blank'); }

async function refreshAll() {
  const res = await fetch('/api/status');
  const data = await res.json();
  currentHttpPort = data.http_port;
  currentLanEnabled = !!data.lan_enabled;
  currentFloatingWidget = !!data.lan_floating_widget;
  currentOs = data.os || 'windows';
  const verEl = document.getElementById('app-version');
  if (verEl && !verEl.dataset.githubSynced) {
    verEl.textContent = data.git_tag || ('v' + (data.version || '0.1.0'));
  }
  if (!updateChecked) {
    updateChecked = true;
    checkForUpdates(data.git_sha, currentOs);
  }
  document.getElementById('platform-badge').textContent = `${data.os} / ${data.arch}`;
  document.getElementById('root-path').textContent = data.root_dir || 'Elephost Workspace';
  document.getElementById('http-info').textContent = `HTTP :${data.http_port}  |  HTTPS :${data.https_port}`;

  const lanBtn = document.getElementById('lan-toggle-btn');
  lanBtn.textContent = currentLanEnabled ? 'Disable LAN' : 'Enable LAN';
  lanBtn.className = currentLanEnabled ? 'stop' : 'start';

  const widBtn = document.getElementById('lan-widget-btn');
  widBtn.textContent = currentFloatingWidget ? 'Disable Widget' : 'Enable Widget';
  widBtn.className = currentFloatingWidget ? 'stop' : 'start';
  document.getElementById('lan-url').textContent = data.lan_ip
    ? `http://${data.lan_ip}:${data.http_port}`
    : 'No active WiFi/LAN IP detected';
  document.getElementById('lan-pw-status').innerHTML = data.lan_has_password
    ? '<span class="btn-ico" style="color:var(--green)"><svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg> Password protection is ACTIVE</span>'
    : '<span class="btn-ico"><svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/></svg> No password set (open to anyone on LAN when enabled)</span>';
  const pwInput = document.getElementById('lan-password');
  if (document.activeElement !== pwInput) {
    pwInput.value = data.lan_password || '';
  }
  if (document.getElementById('tab-lan').style.display !== 'none') {
    refreshLanClients();
    refreshLanReports();
  }

  document.getElementById('port-http').value = data.http_port;
  document.getElementById('port-https').value = data.https_port;
  document.getElementById('port-dashboard').value = data.dashboard_port ?? 9090;
  document.getElementById('port-smtp').value = data.smtp_port ?? 1025;
  const spg = document.getElementById('service-ports-grid');
  spg.innerHTML = '';
  for (const s of data.services) {
    spg.innerHTML += `<div class="field"><label>${s.name} Port</label><input class="svc-port-input" data-svc="${s.name}" type="number" value="${s.port ?? ''}" /></div>`;
  }

  const sb = document.getElementById('services-body');
  sb.innerHTML = '';
  // Built-in Elephost Proxy row (always running)
  const builtin = document.createElement('tr');
  builtin.innerHTML = `
    <td><strong>Elephost Proxy</strong></td>
    <td><span class="pill up">RUNNING</span></td>
    <td>built-in</td>
    <td>${data.http_port}, ${data.https_port}</td>
    <td><button onclick="openLocalUrl()">Open</button></td>`;
  sb.appendChild(builtin);

  for (const s of data.services) {
    const tr = document.createElement('tr');
    const pill = s.running ? '<span class="pill up">RUNNING</span>' : '<span class="pill down">STOPPED</span>';
    const btn = s.running
      ? `<button class="stop" onclick="toggleService('${s.name}','stop')">Stop</button>`
      : `<button class="start" onclick="toggleService('${s.name}','start')">Start</button>`;
    const extraBtn = (s.name === 'mysql')
      ? `<button onclick="switchTabByName('db')">DB</button>`
      : '';
    if (s.name === 'mysql' && s.port) document.getElementById('db-port').value = s.port;
    tr.innerHTML = `<td><strong>${s.name}</strong></td><td>${pill}</td><td>${s.pid ?? '-'}</td><td>${s.port ?? '-'}</td><td><div class="act-group">${btn}${extraBtn}<button onclick="openServiceLog('${s.name}')">Logs</button></div></td>`;
    sb.appendChild(tr);
  }

  const vb = document.getElementById('vhosts-body');
  vb.innerHTML = '';
  for (const v of data.vhosts) {
    const tr = document.createElement('tr');
    const portSuffix = (data.http_port === 80) ? '' : `:${data.http_port}`;
    const url = `http://${v.domain}${portSuffix}`;
    tr.innerHTML = `<td><a href="${url}" target="_blank">${v.domain}</a></td><td style="font-size:12px;color:var(--muted)">${v.document_root}</td><td>${v.ssl ? '<svg class="ico" style="color:var(--green)" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>' : '-'}</td>`;
    vb.appendChild(tr);
  }

  const mres = await fetch('/api/mail');
  const mails = await mres.json();
  const ml = document.getElementById('mail-list');
  if (!mails.length) {
    ml.innerHTML = '<span style="color:var(--muted)">No emails captured yet.</span>';
  } else {
    ml.innerHTML = mails.slice(0, 15).map(m =>
      `<div style="border-bottom:1px solid var(--border);padding:6px 0">
        <strong>${m.subject}</strong><br/>
        <span style="color:var(--muted)">From: ${m.from} → ${m.to.join(', ')}</span>
      </div>`
    ).join('');
  }
}

async function toggleService(name, action) {
  addLog(name, `Requesting ${action}...`);
  const res = await fetch(`/api/services/${name}/${action}`, { method: 'POST' });
  const data = await res.json();
  if (data.ok) {
    addLog(name, `Service ${action}ed successfully.`);
  } else {
    addLog(name, `Error: ${data.error}`);
  }
  setTimeout(refreshAll, 400);
}

async function createApp() {
  const name = document.getElementById('app-name').value.trim();
  const template = document.getElementById('app-tpl').value;
  if (!name) return;
  const res = await fetch('/api/quickapp', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name, template })
  });
  const data = await res.json();
  addLog('quickapp', data.message || JSON.stringify(data));
  closeModal();
  refreshAll();
}

async function clearMail() {
  await fetch('/api/mail', { method: 'DELETE' });
  addLog('mail', 'Cleared captured inbox.');
  refreshAll();
}

async function toggleLan() {
  const res = await fetch('/api/lan', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ enabled: !currentLanEnabled })
  });
  const data = await res.json();
  addLog('lan', data.lan_enabled ? `LAN sharing enabled at http://${data.lan_ip}:${currentHttpPort}` : 'LAN sharing disabled.');
  refreshAll();
}

async function saveLanPassword() {
  const password = document.getElementById('lan-password').value;
  if (!password) return;
  await fetch('/api/lan', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ enabled: true, password })
  });
  addLog('lan', 'Custom LAN password updated (LAN sharing enabled).');
  refreshAll();
}

function togglePasswordVisibility() {
  const inp = document.getElementById('lan-password');
  const btn = document.getElementById('lan-pw-eye');
  if (inp.type === 'password') {
    inp.type = 'text';
    btn.innerHTML = '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94"/><path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19"/><line x1="1" y1="1" x2="23" y2="23"/></svg><span>Hide</span>';
  } else {
    inp.type = 'password';
    btn.innerHTML = '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg><span>Show</span>';
  }
}

const openClientDropdowns = new Set();
const knownClientIps = new Set();
const knownReportIds = new Set();
let lastClientsJson = '';
let lastReportsJson = '';

async function toggleFloatingWidget() {
  const res = await fetch('/api/lan', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ floating_widget: !currentFloatingWidget })
  });
  const data = await res.json();
  addLog('lan', data.lan_floating_widget ? 'Floating report widget enabled on hosted pages.' : 'Floating report widget disabled.');
  refreshAll();
}

let adminReplyTo = null;

function escHtml(s) {
  return String(s || '').replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
}
function fmtChatMsg(s) {
  return escHtml(s).replace(/(@[\w.-]+)/g, '<span style="color:#53bdeb;font-weight:600">$1</span>');
}
function chatCatIcon(c) {
  if (c === 'Bug Report') return '<svg title="Bug Report" class="ico" style="color:#f97316;margin-left:5px" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M8 2l1.88 1.88M14.12 3.88L16 2M9 7.13v-1a3 3 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6z"/><path d="M12 20v-9M6.53 9C4.6 8.8 3 7.1 3 5M6 13H2M3 21c0-2.1 1.7-3.9 3.8-4M20.97 5c0 2.1-1.6 3.8-3.5 4M22 13h-4M17.2 17c2.1.1 3.8 1.9 3.8 4"/></svg>';
  if (c === 'Suspicious Activity') return '<svg title="Suspicious Activity" class="ico" style="color:#ef4444;margin-left:5px" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>';
  return '<svg title="Chat" class="ico" style="color:#8696a0;margin-left:5px;width:12px;height:12px" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>';
}

function setAdminReply(who, txt) {
  adminReplyTo = { sender: who, text: txt };
  document.getElementById('admin-reply-who').textContent = '@' + who;
  document.getElementById('admin-reply-txt').textContent = txt;
  document.getElementById('admin-reply-bar').style.display = 'flex';
  const inp = document.getElementById('admin-chat-input');
  if (!inp.value.includes('@' + who)) inp.value = '@' + who + ' ' + inp.value;
  inp.focus();
}

function clearAdminReply() {
  adminReplyTo = null;
  document.getElementById('admin-reply-bar').style.display = 'none';
}

async function sendAdminChat() {
  const inp = document.getElementById('admin-chat-input');
  const message = (inp.value || '').trim();
  if (!message) return;
  const sender = (document.getElementById('admin-chat-name').value || '').trim() || 'Admin';
  inp.value = '';
  const payload = {
    sender,
    category: 'Chat',
    message,
    reply_to_sender: adminReplyTo ? adminReplyTo.sender : null,
    reply_to_text: adminReplyTo ? adminReplyTo.text : null,
    page: 'Control Panel'
  };
  clearAdminReply();
  await fetch('/api/chat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  refreshLanReports(true);
}

async function refreshLanReports(force = false) {
  try {
    const res = await fetch('/api/chat');
    if (!res.ok) return;
    const reports = await res.json();
    for (const r of reports) {
      if (!knownReportIds.has(r.id)) {
        knownReportIds.add(r.id);
        addLog('chat', `${r.sender} (${r.ip}): ${r.message}`);
      }
    }
    const serialized = JSON.stringify(reports);
    if (!force && serialized === lastReportsJson) return;
    lastReportsJson = serialized;

    const box = document.getElementById('lan-reports-list');
    if (!reports.length) {
      box.innerHTML = '<div style="text-align:center;color:var(--muted);font-size:12px;margin-top:24px">No messages yet. Ask everyone connected on your WiFi/LAN!</div>';
      return;
    }
    box.innerHTML = reports.map(r => {
      const bg = r.is_admin ? '#005c4b' : '#202c33';
      const align = r.is_admin ? 'flex-end' : 'flex-start';
      const nameColor = r.is_admin ? '#f97316' : '#53bdeb';
      const quote = r.reply_to_sender
        ? `<div style="background:rgba(0,0,0,0.25);border-left:3px solid #f97316;padding:3px 6px;border-radius:4px;font-size:11px;margin-bottom:4px"><strong style="color:#f97316">@${escHtml(r.reply_to_sender)}</strong> ${escHtml(r.reply_to_text)}</div>`
        : '';
      const adminBadge = r.is_admin
        ? '<span style="background:rgba(249,115,22,0.22);color:#f97316;border:1px solid rgba(249,115,22,0.5);padding:0 5px;border-radius:4px;font-size:9px;margin-left:5px">ADMIN</span>'
        : '';
      const catBadge = chatCatIcon(r.category);
      const safeSender = escHtml(r.sender).replace(/'/g, "\\'");
      const safeMsg = escHtml(r.message).slice(0, 45).replace(/'/g, "\\'");
      return `<div style="display:flex;flex-direction:column;align-items:${align}">
        <div onclick="setAdminReply('${safeSender}','${safeMsg}')" title="Click to reply / tag" style="cursor:pointer;max-width:78%;background:${bg};padding:7px 11px;border-radius:10px;font-size:12px;line-height:1.4">
          <div style="font-size:11px;font-weight:700;color:${nameColor};margin-bottom:2px;display:flex;align-items:center">${escHtml(r.sender)} <span style="font-weight:400;color:#8696a0;font-size:10px;margin-left:4px">(${escHtml(r.ip)})</span>${adminBadge}${catBadge}</div>
          ${quote}
          <div style="color:#e9edef;white-space:pre-wrap">${fmtChatMsg(r.message)}</div>
          <div style="font-size:10px;color:#8696a0;text-align:right;margin-top:2px">${escHtml(r.sent_at)}</div>
        </div>
      </div>`;
    }).join('');
    box.scrollTop = box.scrollHeight;
  } catch (_) {}
}

async function clearLanReports() {
  await fetch('/api/chat', { method: 'DELETE' });
  knownReportIds.clear();
  lastReportsJson = '';
  addLog('chat', 'Cleared group chat history.');
  refreshLanReports(true);
}

function toggleClientActivity(ip) {
  if (openClientDropdowns.has(ip)) openClientDropdowns.delete(ip);
  else openClientDropdowns.add(ip);
  const el = document.getElementById('act-' + ip.replace(/[^a-zA-Z0-9]/g, '_'));
  if (el) el.style.display = openClientDropdowns.has(ip) ? 'block' : 'none';
}

async function refreshLanClients(force = false) {
  try {
    const res = await fetch('/api/lan/clients');
    if (!res.ok) return;
    const clients = await res.json();
    for (const c of clients) {
      if (!knownClientIps.has(c.ip)) {
        knownClientIps.add(c.ip);
        addLog('lan', `Device connected: ${c.ip}`);
      }
    }
    const serialized = JSON.stringify(clients);
    if (!force && serialized === lastClientsJson) return;
    lastClientsJson = serialized;

    const box = document.getElementById('lan-clients-list');
    if (!clients.length) {
      box.innerHTML = '<span style="color:var(--muted)">No LAN devices have connected yet.</span>';
      return;
    }
    box.innerHTML = clients.map(c => {
      const safeId = c.ip.replace(/[^a-zA-Z0-9]/g, '_');
      const isOpen = openClientDropdowns.has(c.ip);
      const badge = c.kicked
        ? '<span class="pill down">KICKED</span>'
        : '<span class="pill up">ACTIVE</span>';
      const kickBtn = c.kicked
        ? `<button class="start" onclick="unkickClient('${c.ip}')">Allow</button>`
        : `<button class="stop" onclick="kickClient('${c.ip}')">Kick</button>`;
      const acts = (c.activities || []).slice().reverse().join('\n') || '(no activity)';
      return `<div style="border:1px solid var(--border);border-radius:6px;padding:8px 10px;margin-bottom:8px;background:var(--bg)">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
          <div>
            <strong style="color:var(--text)">${c.ip}</strong> ${badge}
            <div style="font-size:11px;color:var(--muted);margin-top:2px">Last seen: ${c.last_seen} · ${c.user_agent.slice(0, 55)}</div>
          </div>
          <div style="display:flex;gap:6px">
            <button onclick="toggleClientActivity('${c.ip}')">▾ Activity (${c.activities.length})</button>
            ${kickBtn}
          </div>
        </div>
        <pre id="act-${safeId}" style="display:${isOpen ? 'block' : 'none'};margin-top:8px;background:#090b0f;border:1px solid var(--border);border-radius:5px;padding:8px;font-family:Consolas,monospace;font-size:11px;max-height:140px;overflow:auto;color:#cbd5e1">${acts}</pre>
      </div>`;
    }).join('');
  } catch (_) {}
}

let pendingKickIp = '';

function kickClient(ip) {
  pendingKickIp = ip;
  document.getElementById('kick-target-ip').textContent = ip;
  document.getElementById('kick-reason-input').value = '';
  document.getElementById('kick-modal-bg').style.display = 'flex';
  setTimeout(() => document.getElementById('kick-reason-input').focus(), 50);
}

function closeKickModal() {
  document.getElementById('kick-modal-bg').style.display = 'none';
  pendingKickIp = '';
}

async function confirmKick() {
  if (!pendingKickIp) return;
  const ip = pendingKickIp;
  const message = document.getElementById('kick-reason-input').value.trim();
  closeKickModal();
  await fetch(`/api/lan/clients/${encodeURIComponent(ip)}/kick`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ message: message || null })
  });
  addLog('lan', message ? `Kicked device ${ip} (${message})` : `Kicked device ${ip}`);
  refreshLanClients(true);
}

async function unkickClient(ip) {
  await fetch(`/api/lan/clients/${encodeURIComponent(ip)}/unkick`, { method: 'POST' });
  addLog('lan', `Allowed device ${ip}`);
  refreshLanClients(true);
}

let lastDbResult = { columns: [], rows: [] };
let dbActionCounter = 0;

async function dbExec(sql, database) {
  const payload = {
    host: document.getElementById('db-host').value.trim() || '127.0.0.1',
    port: parseInt(document.getElementById('db-port').value, 10) || 3306,
    user: document.getElementById('db-user').value.trim() || 'root',
    password: document.getElementById('db-pass').value,
    ssl: document.getElementById('db-ssl').checked,
    database: database ?? (document.getElementById('db-select').value || null),
    sql
  };
  const res = await fetch('/api/db/query', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  const data = await res.json();
  dbAppendAction(sql, data);
  return data;
}

function dbAppendAction(sql, data) {
  dbActionCounter++;
  const tbody = document.getElementById('db-action-log');
  if (!tbody) return;
  const t = new Date().toLocaleTimeString();
  const shortSql = sql.replace(/\s+/g, ' ').trim().slice(0, 60);
  const icon = data.ok ? '<span style="color:var(--green)">✔</span>' : '<span style="color:var(--red)">✖</span>';
  const msg = data.ok ? (data.message || 'OK') : (data.error || 'Error');
  const dur = (data.duration_ms != null) ? `${(data.duration_ms / 1000).toFixed(3)} sec` : '-';
  const tr = document.createElement('tr');
  tr.innerHTML = `<td>${icon} ${dbActionCounter}</td><td>${t}</td><td style="font-family:Consolas,monospace">${escHtml(shortSql)}</td><td style="color:${data.ok ? 'var(--text)' : 'var(--red)'}">${escHtml(msg)}</td><td>${dur}</td>`;
  tbody.prepend(tr);
}

function renderDbTable(data) {
  const box = document.getElementById('db-result');
  if (!data.ok) {
    lastDbResult = { columns: [], rows: [] };
    box.innerHTML = `<div style="padding:10px;font-size:12px;color:var(--red)">${escHtml(data.error || 'Query failed')}</div>`;
    return;
  }
  if (!data.columns || !data.columns.length) {
    lastDbResult = { columns: [], rows: [] };
    box.innerHTML = '<div style="padding:10px;font-size:12px;color:var(--muted)">Query executed successfully.</div>';
    return;
  }
  lastDbResult = { columns: data.columns, rows: data.rows || [] };
  dbFilterGrid();
}

function dbFilterGrid() {
  const box = document.getElementById('db-result');
  if (!lastDbResult.columns.length) return;
  const q = (document.getElementById('db-filter').value || '').toLowerCase();
  const rows = q
    ? lastDbResult.rows.filter(r => r.some(c => String(c).toLowerCase().includes(q)))
    : lastDbResult.rows;
  const head = lastDbResult.columns.map(c => `<th>${escHtml(c)}</th>`).join('');
  const body = rows.map(r => `<tr>${r.map(v => `<td>${escHtml(v)}</td>`).join('')}</tr>`).join('');
  box.innerHTML = `<table style="font-size:12px"><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table>`;
}

function dbExportCsv() {
  if (!lastDbResult.columns.length) return;
  const escCsv = v => `"${String(v ?? '').replace(/"/g, '""')}"`;
  const lines = [lastDbResult.columns.map(escCsv).join(',')].concat(
    lastDbResult.rows.map(r => r.map(escCsv).join(','))
  );
  const blob = new Blob([lines.join('\n')], { type: 'text/csv;charset=utf-8;' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = 'query_result.csv';
  a.click();
}

function dbInsertSnippet(snippet) {
  const ta = document.getElementById('db-sql');
  ta.value = snippet;
  ta.focus();
}

async function dbLoadDatabases() {
  const data = await dbExec('SHOW DATABASES;', '');
  renderDbTable(data);
  const tree = document.getElementById('db-schemas-tree');
  if (data.ok && data.rows) {
    const sel = document.getElementById('db-select');
    const prev = sel.value;
    const dbs = data.rows.map(r => r[0]);
    sel.innerHTML = '<option value="">(schema)</option>' +
      dbs.map(d => `<option value="${escHtml(d)}">${escHtml(d)}</option>`).join('');
    if (prev && dbs.includes(prev)) sel.value = prev;
    tree.innerHTML = dbs.map(d =>
      `<div style="margin-bottom:4px">
        <div onclick="dbExpandSchema('${escHtml(d).replace(/'/g, "\\'")}')" style="cursor:pointer;padding:3px 4px;border-radius:4px;color:var(--text);font-weight:600" title="Click to view tables">▸ ${escHtml(d)}</div>
        <div id="schema-tbl-${escHtml(d).replace(/[^a-zA-Z0-9_]/g, '_')}" style="padding-left:12px;font-size:11px"></div>
      </div>`
    ).join('');
  } else {
    tree.innerHTML = `<span style="color:var(--red)">${escHtml(data.error || 'Connection failed')}</span>`;
  }
}

async function dbExpandSchema(db) {
  document.getElementById('db-select').value = db;
  const data = await dbExec('SHOW TABLES;', db);
  renderDbTable(data);
  const box = document.getElementById('schema-tbl-' + db.replace(/[^a-zA-Z0-9_]/g, '_'));
  if (box && data.ok && data.rows) {
    box.innerHTML = data.rows.length
      ? data.rows.map(r => `<div onclick="dbPreviewTable('${escHtml(db).replace(/'/g, "\\'")}','${escHtml(r[0]).replace(/'/g, "\\'")}')" style="cursor:pointer;padding:2px 4px;color:var(--blue)">• ${escHtml(r[0])}</div>`).join('')
      : '<div style="color:var(--muted)">(no tables)</div>';
  }
}

async function dbPreviewTable(db, table) {
  document.getElementById('db-select').value = db;
  const sql = `SELECT * FROM \`${table}\` LIMIT 1000;`;
  document.getElementById('db-sql').value = sql;
  const data = await dbExec(sql, db);
  renderDbTable(data);
}

async function dbSelectChanged() {
  const db = document.getElementById('db-select').value;
  if (db) await dbExpandSchema(db);
}

async function dbShowTables() {
  const db = document.getElementById('db-select').value;
  if (!db) return dbLoadDatabases();
  await dbExpandSchema(db);
}

async function dbCreateDatabase() {
  const raw = document.getElementById('db-new-name').value.trim();
  const clean = raw.replace(/[^a-zA-Z0-9_]/g, '');
  if (!clean) return;
  const data = await dbExec(`CREATE DATABASE IF NOT EXISTS \`${clean}\`;`, '');
  renderDbTable(data);
  if (data.ok) {
    document.getElementById('db-new-name').value = '';
    addLog('db', `Created database '${clean}'`);
    await dbLoadDatabases();
    document.getElementById('db-select').value = clean;
  }
}

async function dbRunSql() {
  const sql = document.getElementById('db-sql').value.trim();
  if (!sql) return;
  const data = await dbExec(sql);
  renderDbTable(data);
}

async function clearLanPassword() {
  await fetch('/api/lan', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ clear_password: true })
  });
  addLog('lan', 'LAN password cleared.');
  refreshAll();
}

async function loadLogList(preferred) {
  const res = await fetch('/api/logs');
  const files = await res.json();
  const sel = document.getElementById('log-file-select');
  const prev = preferred || sel.value;
  sel.innerHTML = files.length
    ? files.map(f => `<option value="${f}">${f}</option>`).join('')
    : '<option value="">(no logs yet)</option>';
  if (prev && files.includes(prev)) sel.value = prev;
  await loadSelectedLog();
}

async function loadSelectedLog() {
  const name = document.getElementById('log-file-select').value;
  const viewer = document.getElementById('log-viewer');
  if (!name) { viewer.textContent = 'No log files found yet. Start a service to generate logs.'; return; }
  const res = await fetch(`/api/logs/${encodeURIComponent(name)}`);
  const data = await res.json();
  viewer.textContent = data.content || '(empty log)';
  viewer.scrollTop = viewer.scrollHeight;
}

async function clearSelectedLog() {
  const name = document.getElementById('log-file-select').value;
  if (!name) return;
  await fetch(`/api/logs/${encodeURIComponent(name)}`, { method: 'DELETE' });
  addLog('logs', `Cleared ${name}`);
  loadSelectedLog();
}

async function syncVhosts() {
  const msgEl = document.getElementById('vhost-sync-msg');
  msgEl.textContent = 'Syncing hosts file...';
  const res = await fetch('/api/vhosts/sync', { method: 'POST' });
  const data = await res.json();
  msgEl.textContent = data.message;
  addLog('vhosts', data.message);
  refreshAll();
}

async function openServiceLog(svc) {
  switchTabByName('logs');
  await loadLogList(`${svc}.log`);
}

async function savePorts() {
  const service_ports = {};
  document.querySelectorAll('.svc-port-input').forEach(el => {
    const v = parseInt(el.value, 10);
    if (!isNaN(v) && v > 0) service_ports[el.dataset.svc] = v;
  });
  const payload = {
    http: parseInt(document.getElementById('port-http').value, 10) || undefined,
    https: parseInt(document.getElementById('port-https').value, 10) || undefined,
    dashboard: parseInt(document.getElementById('port-dashboard').value, 10) || undefined,
    smtp: parseInt(document.getElementById('port-smtp').value, 10) || undefined,
    service_ports
  };
  const res = await fetch('/api/ports', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  const data = await res.json();
  document.getElementById('ports-msg').textContent = data.message;
  addLog('ports', data.message);
  refreshAll();
}

function applyMenuState(hidden) {
  const layout = document.getElementById('main-layout');
  const btn = document.getElementById('menu-toggle-btn');
  if (hidden) {
    layout.classList.add('menu-hidden');
    btn.classList.remove('primary');
  } else {
    layout.classList.remove('menu-hidden');
    btn.classList.add('primary');
  }
}

function toggleMenuSidebar() {
  const layout = document.getElementById('main-layout');
  const nextHidden = !layout.classList.contains('menu-hidden');
  localStorage.setItem('elephost_menu_hidden', nextHidden ? '1' : '0');
  applyMenuState(nextHidden);
}

applyMenuState(localStorage.getItem('elephost_menu_hidden') !== '0');

async function checkForUpdates(localSha, os) {
  try {
    const relRes = await fetch('https://api.github.com/repos/yangzan-minstack/elephost/releases/latest', {
      headers: { 'Accept': 'application/vnd.github+json' }
    });
    if (relRes.ok) {
      const rel = await relRes.json();
      if (rel.tag_name) {
        const verEl = document.getElementById('app-version');
        if (verEl) {
          verEl.textContent = rel.tag_name;
          verEl.dataset.githubSynced = '1';
        }
      }
    }
  } catch (_) {}

  try {
    const res = await fetch('https://api.github.com/repos/yangzan-minstack/elephost/commits/main', {
      headers: { 'Accept': 'application/vnd.github+json' }
    });
    if (!res.ok) return;
    const commit = await res.json();
    const remoteSha = (commit.sha || '').slice(0, 7);
    if (!remoteSha || !localSha || localSha === 'unknown' || remoteSha === localSha) return;
    if (localStorage.getItem('elephost_dismissed_sha') === remoteSha) return;

    latestRemoteSha = remoteSha;
    const msg = (commit.commit && commit.commit.message ? commit.commit.message.split('\n')[0] : 'New update committed');
    document.getElementById('update-desc').innerHTML =
      `New commit <code style="color:var(--text)">${remoteSha}</code> (current: <code>${localSha}</code>)<br/>${msg}`;
    document.getElementById('update-toast').style.display = 'block';
    addLog('update', `New GitHub commit detected: ${remoteSha} — ${msg}`);
  } catch (_) {}
}

function dismissUpdate() {
  if (latestRemoteSha) localStorage.setItem('elephost_dismissed_sha', latestRemoteSha);
  document.getElementById('update-toast').style.display = 'none';
}

async function runSelfUpdate() {
  const btn = document.getElementById('update-now-btn');
  const desc = document.getElementById('update-desc');
  btn.disabled = true;
  btn.textContent = 'Updating...';
  desc.textContent = 'Downloading latest version from GitHub & restarting Elephost...';
  addLog('update', 'Starting 1-click self-update from GitHub...');
  try {
    const res = await fetch('/api/update', { method: 'POST' });
    const data = await res.json();
    if (!data.ok) {
      btn.disabled = false;
      btn.textContent = 'Update Now';
      desc.textContent = data.message || 'Update failed.';
      addLog('update', `Error: ${data.message}`);
      return;
    }
    if (latestRemoteSha) localStorage.setItem('elephost_dismissed_sha', latestRemoteSha);
    setTimeout(() => {
      const poll = setInterval(async () => {
        try {
          const r = await fetch('/api/status');
          if (r.ok) {
            clearInterval(poll);
            window.location.reload();
          }
        } catch (_) {}
      }, 1000);
    }, 2500);
  } catch (e) {
    btn.disabled = false;
    btn.textContent = 'Update Now';
    addLog('update', `Update request failed: ${e}`);
  }
}

addLog('main', 'Elephost Control Panel initialized (Dark Mode).');
refreshAll();
setInterval(() => {
  refreshLanClients(false);
  refreshLanReports(false);
}, 2000);
</script>
</body>
</html>
"#;
