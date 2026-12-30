pub const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Elephost Control Panel</title>
<link rel="icon" type="image/jpeg" href="/logo.jpg" />
<link rel="shortcut icon" type="image/jpeg" href="/logo.jpg" />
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
    background: var(--panel);
    border-bottom: 1px solid var(--border);
    padding: 10px 16px;
  }
  .brand { display: flex; align-items: center; gap: 10px; }
  .brand img {
    width: 34px; height: 34px; border-radius: 8px;
    border: 1px solid var(--border); object-fit: cover;
  }
  .brand h1 { font-size: 15px; font-weight: 700; letter-spacing: 0.2px; }
  .brand .sub { font-size: 11px; color: var(--muted); }
  .badge {
    background: rgba(249,115,22,0.14);
    color: var(--accent);
    border: 1px solid rgba(249,115,22,0.5);
    padding: 3px 10px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
  }
  .main {
    flex: 1;
    display: grid;
    grid-template-columns: 1fr 220px;
    gap: 12px;
    padding: 12px;
    min-height: 0;
  }
  @media (max-width: 720px) {
    .main { grid-template-columns: 1fr; overflow-y: auto; }
  }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    min-height: 0;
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
  }
  .table-wrap { overflow-y: auto; flex: 1; }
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
  .sidebar { display: flex; flex-direction: column; gap: 8px; }
  .side-btn {
    width: 100%;
    text-align: left;
    padding: 9px 12px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tabs { display: flex; gap: 4px; flex-wrap: wrap; }
  .tab {
    padding: 3px 8px; border-radius: 4px; font-size: 11px; cursor: pointer;
    background: transparent; border: 1px solid transparent; color: var(--muted);
    font-weight: 600;
  }
  .tab.active { background: var(--panel-2); border-color: var(--border); color: var(--text); }
  .console {
    height: 155px;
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
        <h1>Elephost Control Panel <span style="font-weight:400;color:var(--muted)">v0.1.0</span></h1>
        <div class="sub" id="root-path">Initializing...</div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:8px">
      <span class="badge" id="platform-badge">...</span>
      <button onclick="refreshAll()">↻ Refresh</button>
    </div>
  </div>

  <div class="main">
    <div class="card">
      <div class="card-header">
        <div class="tabs">
          <button class="tab active" onclick="switchTab('modules', this)">Modules</button>
          <button class="tab" onclick="switchTab('vhosts', this)">Pretty URLs</button>
          <button class="tab" onclick="switchTab('lan', this)">LAN / WiFi</button>
          <button class="tab" onclick="switchTab('logs', this)">Logs</button>
          <button class="tab" onclick="switchTab('ports', this)">Ports</button>
          <button class="tab" onclick="switchTab('mail', this)">Mail</button>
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
        <table>
          <thead><tr><th>Domain</th><th>Document Root</th><th>SSL</th></tr></thead>
          <tbody id="vhosts-body"></tbody>
        </table>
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
            <button id="lan-pw-eye" onclick="togglePasswordVisibility()" title="Show/Hide Password">👁 Show</button>
            <button class="primary" onclick="saveLanPassword()">Save</button>
            <button onclick="clearLanPassword()">Clear</button>
          </div>
          <div id="lan-pw-status" style="font-size:11px;color:var(--muted);margin-top:4px"></div>
        </div>

        <div style="margin-top:16px;border-top:1px solid var(--border);padding-top:12px">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:8px">
            <strong style="font-size:12px">Connected LAN Devices</strong>
            <button onclick="refreshLanClients()">↻ Refresh Devices</button>
          </div>
          <div id="lan-clients-list" style="font-size:12px;color:var(--muted)">No LAN devices have connected yet.</div>
        </div>
      </div>

      <div id="tab-logs" class="table-wrap" style="display:none;padding:12px">
        <div style="display:flex;gap:8px;align-items:center;margin-bottom:10px">
          <select id="log-file-select" onchange="loadSelectedLog()" style="max-width:220px"></select>
          <button onclick="loadSelectedLog()">↻ Refresh</button>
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
    </div>

    <div class="sidebar">
      <button class="side-btn primary" onclick="openModal()">⚡ Quick App (New Project)</button>
      <button class="side-btn" onclick="openLocalUrl()">🌐 Open Localhost</button>
      <button class="side-btn" onclick="switchTabByName('lan')">📡 LAN / WiFi Share</button>
      <button class="side-btn" onclick="switchTabByName('logs');loadLogList()">📄 Service Logs</button>
      <button class="side-btn" onclick="switchTabByName('ports')">⚙️ Port Settings</button>
      <button class="side-btn" onclick="switchTabByName('vhosts')">🔗 Pretty URLs (*.test)</button>
      <button class="side-btn" onclick="switchTabByName('mail')">📬 Mail Catcher</button>
      <button class="side-btn" onclick="refreshAll()">🩺 Refresh Status</button>
      <div class="card" style="padding:10px;margin-top:auto;font-size:11px;color:var(--muted)">
        <strong style="color:var(--text);margin-bottom:4px">Built-in Engine</strong>
        HTTP/HTTPS Proxy, Pure-Rust SSL, SMTP :1025 &amp; Multi-Version Supervisor.
      </div>
    </div>
  </div>

  <div class="console" id="console-box"></div>

  <div class="modal-bg" id="modal-bg">
    <div class="modal">
      <h3>⚡ Create Quick App</h3>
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

<script>
let currentHttpPort = 80;
let currentLanEnabled = false;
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
  ['modules','vhosts','lan','logs','ports','mail'].forEach(t => {
    document.getElementById('tab-' + t).style.display = (t === name) ? '' : 'none';
  });
  document.querySelectorAll('.tab').forEach(b => b.classList.remove('active'));
  if (btn) btn.classList.add('active');
  if (name === 'logs') loadLogList();
  if (name === 'lan') refreshLanClients();
}
function switchTabByName(name) {
  const idx = ['modules','vhosts','lan','logs','ports','mail'].indexOf(name);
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
  document.getElementById('platform-badge').textContent = `${data.os} / ${data.arch}`;
  document.getElementById('root-path').textContent = data.root_dir || 'Elephost Workspace';
  document.getElementById('http-info').textContent = `HTTP :${data.http_port}  |  HTTPS :${data.https_port}`;

  const lanBtn = document.getElementById('lan-toggle-btn');
  lanBtn.textContent = currentLanEnabled ? 'Disable LAN' : 'Enable LAN';
  lanBtn.className = currentLanEnabled ? 'stop' : 'start';
  document.getElementById('lan-url').textContent = data.lan_ip
    ? `http://${data.lan_ip}:${data.http_port}`
    : 'No active WiFi/LAN IP detected';
  document.getElementById('lan-pw-status').textContent = data.lan_has_password
    ? '🔒 Password protection is ACTIVE'
    : '🔓 No password set (open to anyone on LAN when enabled)';
  const pwInput = document.getElementById('lan-password');
  if (document.activeElement !== pwInput) {
    pwInput.value = data.lan_password || '';
  }
  if (document.getElementById('tab-lan').style.display !== 'none') {
    refreshLanClients();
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
    tr.innerHTML = `<td><strong>${s.name}</strong></td><td>${pill}</td><td>${s.pid ?? '-'}</td><td>${s.port ?? '-'}</td><td style="display:flex;gap:6px">${btn}<button onclick="openServiceLog('${s.name}')">Logs</button></td>`;
    sb.appendChild(tr);
  }

  const vb = document.getElementById('vhosts-body');
  vb.innerHTML = '';
  for (const v of data.vhosts) {
    const tr = document.createElement('tr');
    const url = `http://${v.domain}:${data.http_port}`;
    tr.innerHTML = `<td><a href="${url}" target="_blank">${v.domain}</a></td><td style="font-size:12px;color:var(--muted)">${v.document_root}</td><td>${v.ssl ? '🔒' : '-'}</td>`;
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
    btn.textContent = '🙈 Hide';
  } else {
    inp.type = 'password';
    btn.textContent = '👁 Show';
  }
}

const openClientDropdowns = new Set();

function toggleClientActivity(ip) {
  if (openClientDropdowns.has(ip)) openClientDropdowns.delete(ip);
  else openClientDropdowns.add(ip);
  const el = document.getElementById('act-' + ip.replace(/[^a-zA-Z0-9]/g, '_'));
  if (el) el.style.display = openClientDropdowns.has(ip) ? 'block' : 'none';
}

async function refreshLanClients() {
  const res = await fetch('/api/lan/clients');
  const clients = await res.json();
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
}

async function kickClient(ip) {
  await fetch(`/api/lan/clients/${encodeURIComponent(ip)}/kick`, { method: 'POST' });
  addLog('lan', `Kicked device ${ip}`);
  refreshLanClients();
}

async function unkickClient(ip) {
  await fetch(`/api/lan/clients/${encodeURIComponent(ip)}/unkick`, { method: 'POST' });
  addLog('lan', `Allowed device ${ip}`);
  refreshLanClients();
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

addLog('main', 'Elephost Control Panel initialized (Dark Mode).');
refreshAll();
</script>
</body>
</html>
"#;
