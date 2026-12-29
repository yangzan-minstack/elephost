pub const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Elephost — Local Dev Server</title>
<style>
  :root {
    --bg: #0f172a; --card: #1e293b; --border: #334155;
    --text: #f1f5f9; --muted: #94a3b8; --accent: #f97316;
    --green: #22c55e; --red: #ef4444; --blue: #38bdf8;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif;
    background: var(--bg); color: var(--text); padding: 24px; line-height: 1.5;
  }
  .container { max-width: 1120px; margin: 0 auto; }
  header {
    display: flex; justify-content: space-between; align-items: center;
    border-bottom: 1px solid var(--border); padding-bottom: 16px; margin-bottom: 24px;
    flex-wrap: wrap; gap: 12px;
  }
  .brand { display: flex; align-items: center; gap: 12px; }
  .badge {
    background: rgba(249,115,22,0.15); color: var(--accent);
    border: 1px solid var(--accent); padding: 2px 10px; border-radius: 999px; font-size: 12px;
  }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 16px; }
  .card {
    background: var(--card); border: 1px solid var(--border);
    border-radius: 12px; padding: 18px;
  }
  h2 { font-size: 16px; margin-bottom: 12px; color: var(--blue); }
  table { width: 100%; border-collapse: collapse; font-size: 14px; }
  th, td { text-align: left; padding: 8px 6px; border-bottom: 1px solid var(--border); }
  .pill { padding: 2px 8px; border-radius: 6px; font-size: 12px; font-weight: 600; }
  .pill.up { background: rgba(34,197,94,0.15); color: var(--green); }
  .pill.down { background: rgba(239,68,68,0.15); color: var(--red); }
  a { color: var(--blue); text-decoration: none; }
  a:hover { text-decoration: underline; }
  button {
    background: var(--accent); color: #fff; border: none; padding: 6px 12px;
    border-radius: 6px; cursor: pointer; font-weight: 600; font-size: 13px;
  }
  button.secondary { background: #334155; }
  input, select {
    background: #0f172a; color: var(--text); border: 1px solid var(--border);
    padding: 7px 10px; border-radius: 6px; font-size: 13px;
  }
  .row { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 12px; }
  pre {
    background: #020617; padding: 10px; border-radius: 8px; font-size: 12px;
    overflow-x: auto; max-height: 220px; color: #cbd5e1;
  }
</style>
</head>
<body>
<div class="container">
  <header>
    <div class="brand">
      <h1>🐘 Elephost</h1>
      <span class="badge" id="platform-badge">Loading...</span>
    </div>
    <div>
      <button class="secondary" onclick="refreshAll()">↻ Refresh</button>
    </div>
  </header>

  <div class="grid">
    <div class="card">
      <h2>⚙️ Services & Runtimes</h2>
      <table>
        <thead><tr><th>Service</th><th>Status</th><th>Port</th><th>Action</th></tr></thead>
        <tbody id="services-body"></tbody>
      </table>
    </div>

    <div class="card">
      <h2>🌐 Pretty URLs (Virtual Hosts)</h2>
      <table>
        <thead><tr><th>Domain</th><th>Document Root</th><th>SSL</th></tr></thead>
        <tbody id="vhosts-body"></tbody>
      </table>
    </div>

    <div class="card">
      <h2>⚡ Quick App</h2>
      <div class="row">
        <input id="app-name" placeholder="my-app" />
        <select id="app-tpl">
          <option value="php">PHP</option>
          <option value="static">Static HTML</option>
          <option value="node">Node.js</option>
          <option value="python">Python</option>
        </select>
        <button onclick="createApp()">Create</button>
      </div>
      <div id="app-msg" style="font-size:13px;color:var(--muted)"></div>
    </div>

    <div class="card">
      <h2>📬 Mail Catcher (SMTP :1025)</h2>
      <div class="row">
        <button class="secondary" onclick="clearMail()">Clear Inbox</button>
      </div>
      <div id="mail-list" style="font-size:13px;color:var(--muted)">No emails yet.</div>
    </div>
  </div>
</div>

<script>
async function refreshAll() {
  const res = await fetch('/api/status');
  const data = await res.json();
  document.getElementById('platform-badge').textContent = `${data.os} / ${data.arch}`;

  const sb = document.getElementById('services-body');
  sb.innerHTML = '';
  for (const s of data.services) {
    const tr = document.createElement('tr');
    const pill = s.running ? '<span class="pill up">RUNNING</span>' : '<span class="pill down">STOPPED</span>';
    const btn = s.running
      ? `<button class="secondary" onclick="toggleService('${s.name}','stop')">Stop</button>`
      : `<button onclick="toggleService('${s.name}','start')">Start</button>`;
    tr.innerHTML = `<td>${s.name}</td><td>${pill}</td><td>${s.port ?? '-'}</td><td>${btn}</td>`;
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
    ml.innerHTML = 'No emails captured.';
  } else {
    ml.innerHTML = mails.slice(0, 10).map(m =>
      `<div style="border-bottom:1px solid var(--border);padding:6px 0">
        <strong>${m.subject}</strong><br/>
        <span style="color:var(--muted)">From: ${m.from} → ${m.to.join(', ')}</span>
      </div>`
    ).join('');
  }
}

async function toggleService(name, action) {
  await fetch(`/api/services/${name}/${action}`, { method: 'POST' });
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
  document.getElementById('app-msg').textContent = data.message || JSON.stringify(data);
  refreshAll();
}

async function clearMail() {
  await fetch('/api/mail', { method: 'DELETE' });
  refreshAll();
}

refreshAll();
</script>
</body>
</html>
"#;
