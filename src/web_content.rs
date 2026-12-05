// 由 web/static/index.html 转换而来，前端页面以原始字符串内联，避免外部文件依赖。
#[allow(dead_code)]
pub const INDEX_HTML: &str = r###"<!DOCTYPE html>
<html lang="zh">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>ProcMan — 进程管理器</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@300;400;500;600;700&family=Syne:wght@400;600;700;800&display=swap" rel="stylesheet">
<style>
  :root {
    --bg:      #080b10;
    --bg1:     #0e131b;
    --bg2:     #141b26;
    --bg3:     #1c2634;
    --bg4:     #243141;
    --border:  #263244;
    --border-lt:#33445c;
    --text:    #d3e2f0;
    --muted:   #6b8296;
    --muted2:  #475c6e;
    --accent:  #00d4ff;
    --accent2: #7b5cff;
    --green:   #00e676;
    --red:     #ff3d57;
    --yellow:  #ffd740;
    --orange:  #ff8c42;
    --purple:  #b388ff;
    --mono: 'JetBrains Mono', monospace;
    --sans: 'Syne', sans-serif;
    --grad: linear-gradient(135deg, var(--accent), var(--accent2));
    --shadow: 0 8px 32px rgba(0,0,0,.45);
    --hdr-h: 60px;
    --sidebar-w: 248px;
    --r: 8px;
  }

  *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

  html { -webkit-text-size-adjust: 100%; }

  body {
    background: var(--bg);
    color: var(--text);
    font-family: var(--mono);
    min-height: 100vh;
    overflow-x: hidden;
    line-height: 1.5;
    -webkit-font-smoothing: antialiased;
  }

  body::before {
    content: '';
    position: fixed; inset: 0;
    background-image:
      linear-gradient(rgba(0,212,255,.028) 1px, transparent 1px),
      linear-gradient(90deg, rgba(0,212,255,.028) 1px, transparent 1px);
    background-size: 44px 44px;
    background-position: center top;
    pointer-events: none;
    z-index: 0;
  }
  /* 顶部辉光 */
  body::after {
    content: '';
    position: fixed; top: -260px; left: 50%; transform: translateX(-50%);
    width: 900px; height: 520px;
    background: radial-gradient(ellipse, rgba(0,212,255,.10), rgba(123,92,255,.06) 45%, transparent 70%);
    pointer-events: none; z-index: 0;
  }

  /* 自定义滚动条 */
  ::-webkit-scrollbar { width: 9px; height: 9px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb { background: var(--border-lt); border-radius: 8px; border: 2px solid var(--bg); }
  ::-webkit-scrollbar-thumb:hover { background: var(--muted); }

  /* ── LOGIN OVERLAY ─────────────────────────────── */
  #login-overlay {
    position: fixed; inset: 0; z-index: 9999;
    background: rgba(10,12,15,.96);
    display: flex; align-items: center; justify-content: center;
    backdrop-filter: blur(8px);
  }
  #login-overlay.hidden { display: none; }

  .login-box {
    background: var(--bg2);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 40px 36px;
    width: 340px;
    box-shadow: 0 24px 64px rgba(0,0,0,.6), 0 0 0 1px rgba(0,212,255,.08);
    position: relative;
  }
  .login-logo {
    font-family: var(--sans);
    font-size: 22px; font-weight: 800;
    color: var(--accent);
    text-align: center;
    margin-bottom: 6px;
    letter-spacing: -.5px;
  }
  .login-subtitle {
    font-size: 11px; color: var(--muted);
    text-align: center; margin-bottom: 28px;
  }
  .login-label {
    font-size: 11px; color: var(--muted);
    text-transform: uppercase; letter-spacing: .08em;
    margin-bottom: 6px;
  }
  .login-input {
    width: 100%;
    background: var(--bg3);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text);
    font-family: var(--mono);
    font-size: 13px;
    padding: 10px 12px;
    outline: none;
    transition: border-color .2s;
    margin-bottom: 18px;
  }
  .login-input:focus { border-color: var(--accent); }
  .login-btn {
    width: 100%;
    background: var(--accent);
    color: #000;
    font-family: var(--mono);
    font-size: 13px; font-weight: 600;
    padding: 11px;
    border: none; border-radius: 6px;
    cursor: pointer;
    transition: opacity .15s;
  }
  .login-btn:hover { opacity: .85; }
  .login-err {
    font-size: 11px; color: var(--red);
    text-align: center; margin-top: 10px;
    min-height: 16px;
  }
  .login-scan {
    position: absolute; top: 0; left: 0; right: 0;
    height: 2px; background: var(--accent);
    border-radius: 12px 12px 0 0;
    animation: scan 2s ease-in-out infinite;
  }
  @keyframes scan {
    0%   { opacity: 1; transform: translateX(-100%); }
    50%  { opacity: .6; transform: translateX(0); }
    100% { opacity: 1; transform: translateX(100%); }
  }

  /* ── HEADER ─────────────────────────────────────── */
  header {
    position: sticky; top: 0; z-index: 100;
    background: rgba(8,11,16,.9);
    backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px);
    border-bottom: 1px solid var(--border);
    display: flex; align-items: center; gap: 14px;
    padding: 0 22px; height: var(--hdr-h);
    box-shadow: 0 1px 0 rgba(0,212,255,.05);
  }
  /* 汉堡按钮（仅移动端显示） */
  .menu-toggle {
    display: none;
    background: var(--bg2); border: 1px solid var(--border-lt);
    color: var(--accent); width: 38px; height: 38px; flex-shrink: 0;
    border-radius: var(--r); cursor: pointer; font-size: 17px;
    align-items: center; justify-content: center; transition: all .15s;
  }
  .menu-toggle:hover { background: var(--bg3); border-color: var(--accent); }

  .logo {
    font-family: var(--sans);
    font-size: 19px; font-weight: 800;
    letter-spacing: -.5px;
    display: flex; align-items: center; gap: 9px;
    background: var(--grad); -webkit-background-clip: text; background-clip: text;
    -webkit-text-fill-color: transparent;
    white-space: nowrap;
  }
  .logo-icon {
    font-size: 21px; -webkit-text-fill-color: var(--accent);
    filter: drop-shadow(0 0 8px rgba(0,212,255,.5));
  }

  .header-nav {
    display: flex; gap: 2px; margin-left: 20px;
  }
  .nav-btn {
    background: none; border: none;
    color: var(--muted); font-family: var(--mono);
    font-size: 11px; padding: 5px 12px;
    border-radius: 4px; cursor: pointer;
    transition: all .15s;
    text-transform: uppercase; letter-spacing: .06em;
  }
  .nav-btn.active { color: var(--accent); background: rgba(0,212,255,.08); }
  .nav-btn:hover:not(.active) { color: var(--text); }

  .header-stats {
    margin-left: auto;
    display: flex; gap: 20px; align-items: center;
  }
  .stat-pill {
    display: flex; align-items: center; gap: 6px;
    font-size: 11px; color: var(--muted);
  }
  .stat-dot {
    width: 8px; height: 8px; border-radius: 50%;
    animation: pulse-dot 2s infinite;
  }
  .stat-dot.green  { background: var(--green); }
  .stat-dot.red    { background: var(--red); }
  .stat-dot.yellow { background: var(--yellow); }

  @keyframes pulse-dot {
    0%,100% { opacity: 1; }
    50%      { opacity: .4; }
  }

  .ws-indicator {
    font-size: 10px; padding: 3px 8px;
    border-radius: 3px; border: 1px solid;
  }
  .ws-indicator.connected    { color: var(--green);  border-color: var(--green); }
  .ws-indicator.disconnected { color: var(--red);    border-color: var(--red); }

  .logout-btn {
    background: none; border: 1px solid var(--border);
    color: var(--muted); font-family: var(--mono);
    font-size: 10px; padding: 4px 10px; border-radius: 4px;
    cursor: pointer; transition: all .15s;
  }
  .logout-btn:hover { border-color: var(--red); color: var(--red); }

  /* ── LAYOUT ─────────────────────────────────────── */
  .layout {
    display: grid;
    grid-template-columns: 240px 1fr;
    height: calc(100vh - 56px);
    position: relative; z-index: 1;
  }

  /* ── SIDEBAR ────────────────────────────────────── */
  .sidebar {
    background: var(--bg1);
    border-right: 1px solid var(--border);
    display: flex; flex-direction: column;
    overflow: hidden;
  }
  .sidebar-header {
    padding: 16px;
    border-bottom: 1px solid var(--border);
    display: flex; align-items: center; justify-content: space-between;
  }
  .sidebar-title {
    font-size: 10px; font-weight: 600;
    text-transform: uppercase; letter-spacing: .1em;
    color: var(--muted);
  }
  .btn-add {
    background: rgba(0,212,255,.1);
    border: 1px solid rgba(0,212,255,.3);
    color: var(--accent); font-family: var(--mono);
    font-size: 11px; padding: 4px 10px; border-radius: 4px;
    cursor: pointer; transition: all .15s;
  }
  .btn-add:hover { background: rgba(0,212,255,.2); }

  .service-list { overflow-y: auto; flex: 1; padding: 8px; }

  .svc-item {
    padding: 11px 12px; border-radius: var(--r);
    cursor: pointer; display: flex; align-items: center; gap: 11px;
    transition: all .15s; margin-bottom: 3px;
    border: 1px solid transparent; position: relative;
  }
  .svc-item:hover  { background: var(--bg2); }
  .svc-item.active {
    background: linear-gradient(90deg, rgba(0,212,255,.1), rgba(0,212,255,.02));
    border-color: rgba(0,212,255,.25);
  }
  .svc-item.active::before {
    content: ''; position: absolute; left: 0; top: 20%; bottom: 20%;
    width: 3px; border-radius: 0 3px 3px 0; background: var(--accent);
    box-shadow: 0 0 10px var(--accent);
  }

  .svc-status-dot {
    width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0;
  }
  .s-running  { background: var(--green); box-shadow: 0 0 9px var(--green); }
  .s-stopped  { background: var(--muted2); }
  .s-starting { background: var(--yellow); box-shadow: 0 0 8px var(--yellow); animation: pulse-dot 1s infinite; }
  .s-stopping { background: var(--orange); box-shadow: 0 0 8px var(--orange); }
  .s-failed   { background: var(--red); box-shadow: 0 0 9px var(--red); }

  .svc-info { flex: 1; min-width: 0; }
  .svc-name { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .svc-cmd  { font-size: 10px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 2px; }

  .svc-badge {
    font-size: 9px; padding: 2px 6px; border-radius: 3px;
    text-transform: uppercase; letter-spacing: .04em; flex-shrink: 0;
  }
  .badge-running  { background: rgba(0,230,118,.12); color: var(--green); }
  .badge-stopped  { background: rgba(90,112,128,.12); color: var(--muted); }
  .badge-starting { background: rgba(255,215,64,.12); color: var(--yellow); }
  .badge-stopping { background: rgba(255,140,66,.12); color: var(--orange); }
  .badge-failed   { background: rgba(255,61,87,.12);  color: var(--red); }

  /* ── MAIN PANEL ─────────────────────────────────── */
  .main {
    overflow: hidden;
    display: flex; flex-direction: column;
  }

  .empty-state {
    display: flex; flex-direction: column; align-items: center;
    justify-content: center; height: 100%;
    gap: 12px; color: var(--muted);
  }
  .empty-icon { font-size: 40px; opacity: .2; }
  .empty-text { font-size: 12px; }

  /* ── DETAIL ─────────────────────────────────────── */
  .detail { display: flex; flex-direction: column; height: 100%; width: 100%; }

  .detail-header {
    padding: 15px 22px;
    border-bottom: 1px solid var(--border);
    display: flex; align-items: center; gap: 12px;
    flex-shrink: 0; flex-wrap: wrap;
    background: linear-gradient(180deg, rgba(0,212,255,.025), transparent);
  }
  .detail-name { font-size: 17px; font-weight: 700; letter-spacing: -.2px; }
  .pid-tag {
    font-size: 10px; padding: 3px 8px;
    background: rgba(0,212,255,.1);
    border: 1px solid rgba(0,212,255,.2);
    border-radius: 3px; color: var(--accent);
  }

  .action-bar { display: flex; gap: 6px; flex-wrap: wrap; }
  .btn {
    font-family: var(--mono); font-size: 11px;
    padding: 5px 12px; border-radius: 4px; border: 1px solid;
    cursor: pointer; transition: all .15s;
  }
  .btn:disabled { opacity: .3; cursor: not-allowed; }
  .btn-start   { color: var(--green);  border-color: rgba(0,230,118,.3);  background: rgba(0,230,118,.06); }
  .btn-stop    { color: var(--red);    border-color: rgba(255,61,87,.3);   background: rgba(255,61,87,.06); }
  .btn-restart { color: var(--yellow); border-color: rgba(255,215,64,.3);  background: rgba(255,215,64,.06); }
  .btn-edit    { color: var(--muted);  border-color: var(--border);        background: transparent; }
  .btn-delete  { color: var(--red);    border-color: rgba(255,61,87,.2);   background: transparent; }
  .btn-cancel  { color: var(--muted);  border-color: var(--border);        background: transparent; }
  .btn-save    { color: #000;          border-color: var(--accent);        background: var(--accent); }

  .btn-start:not(:disabled):hover   { background: rgba(0,230,118,.15); }
  .btn-stop:not(:disabled):hover    { background: rgba(255,61,87,.15); }
  .btn-restart:not(:disabled):hover { background: rgba(255,215,64,.15); }
  .btn-edit:hover    { border-color: var(--accent); color: var(--accent); }
  .btn-delete:hover  { background: rgba(255,61,87,.1); }
  .btn-save:hover    { opacity: .85; }

  .tabs {
    display: flex; gap: 0;
    border-bottom: 1px solid var(--border);
    padding: 0 24px; flex-shrink: 0;
  }
  .tab {
    font-size: 11px; padding: 10px 16px;
    cursor: pointer; color: var(--muted);
    border-bottom: 2px solid transparent;
    transition: all .15s;
    text-transform: uppercase; letter-spacing: .06em;
  }
  .tab.active { color: var(--accent); border-bottom-color: var(--accent); }
  .tab:hover:not(.active) { color: var(--text); }

  .tab-content {
    flex: 1; overflow: auto;
    padding: 16px 24px;
  }

  /* ── INFO GRID ──────────────────────────────────── */
  .info-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px; margin-bottom: 16px;
  }
  .info-card {
    background: linear-gradient(145deg, var(--bg2), var(--bg1));
    border: 1px solid var(--border);
    border-radius: var(--r); padding: 13px 15px;
    transition: border-color .2s, transform .2s, box-shadow .2s;
    position: relative; overflow: hidden;
  }
  .info-card::after {
    content: ''; position: absolute; top: 0; left: 0; width: 100%; height: 1px;
    background: linear-gradient(90deg, rgba(0,212,255,.25), transparent);
  }
  .info-card:hover { border-color: var(--border-lt); transform: translateY(-2px); box-shadow: var(--shadow); }
  .info-label { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: .1em; margin-bottom: 7px; }
  .info-value { font-size: 13px; word-break: break-all; font-weight: 500; }
  .info-value.mono { font-family: var(--mono); font-size: 12px; color: var(--accent); }

  .env-table { width: 100%; border-collapse: collapse; font-size: 12px; }
  .env-table th, .env-table td { text-align: left; padding: 6px 10px; border-bottom: 1px solid var(--border); }
  .env-table th { color: var(--muted); font-size: 10px; text-transform: uppercase; letter-spacing: .06em; }

  /* ── LOG ────────────────────────────────────────── */
  .log-container {
    background: var(--bg1); border-radius: 6px;
    padding: 12px; font-size: 11px; line-height: 1.6;
    height: 100%; overflow-y: auto;
    border: 1px solid var(--border);
  }
  .log-line { display: flex; gap: 10px; padding: 1px 0; }
  .log-time { color: var(--muted); flex-shrink: 0; font-size: 10px; padding-top: 1px; }
  .log-text { white-space: pre-wrap; word-break: break-all; }
  .log-text.err { color: var(--red); }
  .log-text.sys { color: var(--yellow); }

  /* ── TERMINAL ───────────────────────────────────── */
  #terminal-page {
    display: none;
    flex-direction: column;
    height: 100%;
  }
  #terminal-page.active { display: flex; }

  .term-toolbar {
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    display: flex; align-items: center; gap: 10px;
    flex-shrink: 0;
  }
  .term-status {
    font-size: 10px; padding: 3px 8px; border-radius: 3px; border: 1px solid;
  }
  .term-status.connected    { color: var(--green);  border-color: var(--green); }
  .term-status.disconnected { color: var(--muted);  border-color: var(--border); }

  .term-btn {
    font-family: var(--mono); font-size: 11px;
    padding: 4px 12px; border-radius: 4px; border: 1px solid var(--border);
    color: var(--muted); background: transparent; cursor: pointer;
    transition: all .15s;
  }
  .term-btn:hover { border-color: var(--accent); color: var(--accent); }
  .term-btn.danger:hover { border-color: var(--red); color: var(--red); }

  .term-wrap {
    flex: 1; overflow: hidden;
    display: flex; flex-direction: column;
    padding: 12px;
    gap: 0;
  }

  #term-output {
    flex: 1; overflow-y: auto;
    background: var(--bg1);
    border: 1px solid var(--border);
    border-bottom: none;
    border-radius: 6px 6px 0 0;
    padding: 12px;
    font-family: var(--mono); font-size: 12px; line-height: 1.65;
    color: var(--text);
    white-space: pre-wrap; word-break: break-all;
  }
  #term-output .t-err  { color: var(--red); }
  #term-output .t-sys  { color: var(--yellow); }
  #term-output .t-info { color: var(--accent); }

  .term-input-row {
    display: flex; align-items: center;
    background: var(--bg2);
    border: 1px solid var(--border);
    border-radius: 0 0 6px 6px;
    padding: 0 12px;
  }
  .term-prompt { color: var(--accent); font-size: 12px; margin-right: 8px; user-select: none; }
  #term-input {
    flex: 1; background: none; border: none;
    color: var(--text); font-family: var(--mono); font-size: 12px;
    padding: 10px 0; outline: none;
  }
  .term-send-btn {
    background: none; border: none; color: var(--muted);
    font-size: 14px; cursor: pointer; padding: 0 4px;
    transition: color .15s;
  }
  .term-send-btn:hover { color: var(--accent); }

  /* ── TOAST ──────────────────────────────────────── */
  .toast-container { position: fixed; bottom: 24px; right: 24px; z-index: 10000; display: flex; flex-direction: column; gap: 8px; }
  .toast {
    font-size: 12px; padding: 10px 16px; border-radius: 6px;
    border: 1px solid; animation: slideIn .2s ease;
    max-width: 320px;
  }
  @keyframes slideIn { from { transform: translateX(20px); opacity: 0; } }
  .toast.success { background: rgba(0,230,118,.1); border-color: rgba(0,230,118,.3); color: var(--green); }
  .toast.error   { background: rgba(255,61,87,.1);  border-color: rgba(255,61,87,.3);  color: var(--red); }
  .toast.info    { background: rgba(0,212,255,.1);  border-color: rgba(0,212,255,.3);  color: var(--accent); }

  /* ── MODAL ──────────────────────────────────────── */
  .modal-bg {
    position: fixed; inset: 0; z-index: 1000;
    background: rgba(0,0,0,.6); backdrop-filter: blur(4px);
    display: none; align-items: center; justify-content: center;
  }
  .modal-bg.open { display: flex; }
  .modal {
    background: var(--bg2); border: 1px solid var(--border);
    border-radius: 10px; padding: 24px; width: 520px; max-width: 95vw;
    max-height: 90vh; overflow-y: auto;
  }
  .modal-title { font-size: 15px; font-weight: 600; margin-bottom: 20px; }

  .form-group { margin-bottom: 14px; }
  .form-row   { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .form-label { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: .08em; margin-bottom: 5px; display: block; }
  .form-input {
    width: 100%; background: var(--bg3); border: 1px solid var(--border);
    border-radius: 5px; color: var(--text); font-family: var(--mono);
    font-size: 12px; padding: 8px 10px; outline: none;
    transition: border-color .2s;
  }
  .form-input:focus { border-color: var(--accent); }
  .form-check { display: flex; align-items: center; gap: 8px; font-size: 12px; cursor: pointer; }

  .env-editor { display: flex; flex-direction: column; gap: 6px; }
  .env-row { display: flex; gap: 6px; align-items: center; }
  .env-key, .env-val { flex: 1; }
  .btn-icon {
    background: var(--bg3); border: 1px solid var(--border);
    color: var(--muted); font-size: 12px;
    width: 28px; height: 28px; border-radius: 4px;
    cursor: pointer; display: flex; align-items: center; justify-content: center;
    transition: all .15s;
  }
  .btn-icon:hover { border-color: var(--red); color: var(--red); }
  .btn-icon-add:hover { border-color: var(--accent); color: var(--accent); }

  .modal-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 20px; }

  /* ── ADVANCED (systemd-style) ───────────────────── */
  details.adv { margin-top: 6px; border-top: 1px solid var(--border); padding-top: 12px; }
  details.adv > summary {
    cursor: pointer; font-size: 11px; color: var(--accent); letter-spacing: .05em;
    text-transform: uppercase; list-style: none; display: flex; align-items: center; gap: 6px;
  }
  details.adv > summary::-webkit-details-marker { display: none; }
  details.adv > summary::before { content: '▸'; font-size: 12px; }
  details.adv[open] > summary::before { content: '▾'; }
  details.adv .adv-body { margin-top: 14px; }
  textarea.form-input { resize: vertical; min-height: 54px; line-height: 1.5; }

  /* ── SERVICES PAGE ──────────────────────────────── */
  #services-page { display: flex; height: 100%; }
  #services-page > * { flex: 1; min-width: 0; }  /* 子项占满宽度，避免被内容撑窄 */
  #services-page.hidden { display: none; }

  /* ── 抽屉遮罩 & 返回按钮（桌面隐藏） ────────────── */
  .drawer-backdrop {
    display: none; position: fixed; inset: 0; z-index: 150;
    background: rgba(0,0,0,.6); backdrop-filter: blur(2px);
    opacity: 0; pointer-events: none; transition: opacity .25s;
  }
  .drawer-backdrop.show { opacity: 1; pointer-events: auto; }
  .mobile-back {
    display: none; background: var(--bg3); border: 1px solid var(--border-lt);
    color: var(--accent); border-radius: var(--r); cursor: pointer;
    font-size: 16px; width: 34px; height: 34px; flex-shrink: 0;
    align-items: center; justify-content: center;
  }
  /* 抽屉内导航（移动端专用，桌面隐藏） */
  .drawer-nav { display: none; }

  /* ══════════════════════════════════════════════════
     响应式：平板 / 手机 / 小屏
     ══════════════════════════════════════════════════ */

  /* ── 平板：≤1024px 收窄侧栏、精简统计 ──────────── */
  @media (max-width: 1024px) {
    :root { --sidebar-w: 212px; }
    header { padding: 0 16px; }
    .header-nav { margin-left: 8px; }
    .header-stats { gap: 12px; }
  }

  /* ── 手机：≤720px 侧栏改抽屉 ────────────────────── */
  @media (max-width: 720px) {
    :root { --hdr-h: 56px; }

    /* 汉堡按钮出现 */
    .menu-toggle { display: flex; }

    /* header：导航收进抽屉，统计只留状态点 */
    .header-nav { display: none; }
    .header-stats { gap: 10px; }
    .stat-pill { font-size: 0; gap: 0; }       /* 隐藏文字，留圆点 */
    .stat-dot { width: 9px; height: 9px; }
    .ws-indicator { font-size: 9px; padding: 2px 6px; }

    /* layout 变单列，侧栏抽屉化 */
    .layout { grid-template-columns: 1fr; height: calc(100vh - var(--hdr-h)); }

    /* 抽屉内导航条显示 */
    .drawer-nav {
      display: flex; border-bottom: 1px solid var(--border); flex-shrink: 0;
    }
    .drawer-nav button {
      flex: 1; background: none; border: none; border-bottom: 2px solid transparent;
      color: var(--muted); font-family: var(--mono); font-size: 11px;
      padding: 12px 4px; cursor: pointer; text-transform: uppercase; letter-spacing: .06em;
    }
    .drawer-nav button.active { color: var(--accent); border-bottom-color: var(--accent); }

    .sidebar {
      position: fixed; top: var(--hdr-h); left: 0; bottom: 0;
      width: min(82vw, 300px); z-index: 160;
      transform: translateX(-104%); transition: transform .28s cubic-bezier(.4,0,.2,1);
      box-shadow: 12px 0 40px rgba(0,0,0,.6);
      border-right: 1px solid var(--border-lt);
    }
    .sidebar.open { transform: translateX(0); }
    .drawer-backdrop { display: block; }

    /* detail 头部：返回按钮出现，操作栏整行换行 */
    .mobile-back { display: flex; }
    .detail-header { padding: 12px 14px; gap: 10px; }
    .action-bar { margin-left: 0 !important; width: 100%; }
    .action-bar .btn { flex: 1; min-width: 76px; text-align: center; }

    .tabs { padding: 0 14px; }
    .tab-content { padding: 14px; }
    .info-grid { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 9px; }

    /* 终端工具条换行，隐藏右侧说明 */
    .term-toolbar { padding: 9px 12px; flex-wrap: wrap; gap: 7px; }
    .term-toolbar > span:last-child { display: none; }
    .term-wrap { padding: 9px; }

    /* modal 接近全屏 */
    .modal { width: 100%; max-width: 100%; max-height: 92vh; border-radius: 12px 12px 0 0; padding: 20px 16px; }
    .modal-bg { align-items: flex-end; }
    .form-row { grid-template-columns: 1fr; gap: 0; }

    /* toast 底部居中 */
    .toast-container { left: 12px; right: 12px; bottom: 12px; align-items: stretch; }
    .toast { max-width: 100%; }

    /* 登录框适配 */
    .login-box { width: min(90vw, 340px); padding: 32px 24px; }
  }

  /* ── 小屏：≤480px 进一步压缩 ────────────────────── */
  @media (max-width: 480px) {
    header { padding: 0 12px; gap: 10px; }
    .logo { font-size: 17px; }
    .logout-btn { font-size: 9px; padding: 4px 7px; }
    .info-grid { grid-template-columns: 1fr; }
    .detail-name { font-size: 15px; }
    .action-bar .btn { font-size: 10px; padding: 6px 4px; min-width: 0; }
    .login-subtitle { font-size: 10px; }
  }

  /* 桌面端强制确保遮罩/返回隐藏 */
  @media (min-width: 721px) {
    .drawer-backdrop { display: none !important; }
  }
</style>
</head>
<body>

<!-- Login Overlay -->
<div id="login-overlay">
  <div class="login-box">
    <div class="login-scan"></div>
    <div class="login-logo">⬡ ProcMan</div>
    <div class="login-subtitle">进程管理器 — 请输入访问密码</div>
    <div class="form-group">
      <div class="login-label">密码</div>
      <input class="login-input" id="login-pw" type="password" placeholder="••••••••" autocomplete="current-password">
    </div>
    <button class="login-btn" onclick="doLogin()">登 录</button>
    <div class="login-err" id="login-err"></div>
  </div>
</div>

<!-- Header -->
<header>
  <button class="menu-toggle" id="menu-toggle" onclick="toggleDrawer()" aria-label="打开菜单">☰</button>
  <div class="logo">
    <span class="logo-icon">⬡</span>
    ProcMan
  </div>

  <div class="header-nav">
    <button class="nav-btn active" id="nav-services" onclick="showPage('services')">Services</button>
    <button class="nav-btn" id="nav-terminal" onclick="showPage('terminal')">Terminal</button>
  </div>

  <div class="header-stats">
    <div class="stat-pill"><div class="stat-dot green"></div><span id="stat-running">0</span> 运行</div>
    <div class="stat-pill"><div class="stat-dot red"></div><span id="stat-failed">0</span> 失败</div>
    <div class="stat-pill"><div class="stat-dot yellow"></div><span id="stat-stopped">0</span> 停止</div>
    <div class="ws-indicator disconnected" id="ws-status">● WS</div>
    <button class="logout-btn" id="logout-btn" style="display:none" onclick="doLogout()">退出</button>
  </div>
</header>

<div class="layout">
  <!-- 移动端抽屉遮罩：放在 .layout 内，与 sidebar 同一层叠上下文，确保 sidebar(z160) 在遮罩(z150) 之上 -->
  <div class="drawer-backdrop" id="drawer-backdrop" onclick="closeDrawer()"></div>

  <!-- Sidebar -->
  <aside class="sidebar" id="sidebar">
    <div class="drawer-nav">
      <button id="drawer-nav-services" class="active" onclick="showPage('services');closeDrawer();">☰ 服务</button>
      <button id="drawer-nav-terminal" onclick="showPage('terminal');closeDrawer();">⌨ 终端</button>
    </div>
    <div class="sidebar-header">
      <span class="sidebar-title">Services</span>
      <button class="btn-add" onclick="openAddModal()">+ 添加</button>
    </div>
    <div class="service-list" id="svc-list"></div>
  </aside>

  <!-- Main area -->
  <main class="main">
    <!-- Services page -->
    <div id="services-page">
      <div class="empty-state" id="main-panel">
        <div class="empty-icon">⬡</div>
        <div class="empty-text">选择一个服务或点击「添加」创建新服务</div>
      </div>
    </div>

    <!-- Terminal page -->
    <div id="terminal-page">
      <div class="term-toolbar">
        <span style="font-size:13px;font-weight:600;color:var(--accent)">⌨ Terminal</span>
        <div class="term-status disconnected" id="term-status">● 未连接</div>
        <button class="term-btn" onclick="termConnect()">连接</button>
        <button class="term-btn danger" onclick="termDisconnect()">断开</button>
        <button class="term-btn" onclick="termClear()">清屏</button>
        <span style="margin-left:auto;font-size:10px;color:var(--muted)">在容器内执行 Shell 命令</span>
      </div>
      <div class="term-wrap">
        <div id="term-output"><span style="color:var(--muted)">点击「连接」开始会话...\n</span></div>
        <div class="term-input-row">
          <span class="term-prompt">$</span>
          <input id="term-input" placeholder="输入命令..." autocomplete="off" spellcheck="false"
                 onkeydown="termKeyDown(event)" disabled>
          <button class="term-send-btn" onclick="termSend()">↵</button>
        </div>
      </div>
    </div>
  </main>
</div>

<!-- Toast -->
<div class="toast-container" id="toasts"></div>

<!-- Modal: Add/Edit Service -->
<div class="modal-bg" id="modal-bg">
  <div class="modal">
    <div class="modal-title" id="modal-title">添加服务</div>
    <div class="form-group">
      <label class="form-label">服务名称 *</label>
      <input class="form-input" id="f-name" placeholder="my-service">
    </div>
    <div class="form-group">
      <label class="form-label">描述</label>
      <input class="form-input" id="f-desc" placeholder="服务描述（可选）">
    </div>
    <div class="form-group">
      <label class="form-label">可执行文件路径 *</label>
      <input class="form-input" id="f-cmd" placeholder="/usr/local/bin/myapp">
    </div>
    <div class="form-group">
      <label class="form-label">启动参数</label>
      <input class="form-input" id="f-args" placeholder="--port 8080 --config /etc/app.conf">
    </div>
    <div class="form-group">
      <label class="form-label">工作目录</label>
      <input class="form-input" id="f-workdir" placeholder="/app（留空使用默认）">
    </div>
    <div class="form-row">
      <div class="form-group">
        <label class="form-check">
          <input type="checkbox" id="f-autorestart" checked>
          崩溃后自动重启
        </label>
      </div>
      <div class="form-group">
        <label class="form-label">重启延迟（秒）</label>
        <input class="form-input" id="f-delay" type="number" value="3" min="0">
      </div>
    </div>
    <div class="form-group">
      <label class="form-label">最大重启次数</label>
      <input class="form-input" id="f-maxr" type="number" value="10" min="0">
    </div>
    <div class="form-group">
      <label class="form-label">环境变量</label>
      <div class="env-editor" id="env-editor"></div>
      <button class="btn btn-icon btn-icon-add" style="margin-top:8px;width:auto;padding:5px 12px;font-size:11px;gap:4px;" onclick="addEnvRow()">
        + 添加变量
      </button>
    </div>
    <details class="adv" id="adv-panel">
      <summary>高级运行参数（systemd 风格）</summary>
      <div class="adv-body">
        <div class="form-row">
          <div class="form-group">
            <label class="form-label">运行用户</label>
            <input class="form-input" id="f-user" placeholder="留空继承当前用户，如 nobody 或 65534">
          </div>
          <div class="form-group">
            <label class="form-label">运行用户组</label>
            <input class="form-input" id="f-group" placeholder="留空随用户，如 nogroup">
          </div>
        </div>
        <div class="form-group">
          <label class="form-label">启动前执行 (ExecStartPre)</label>
          <textarea class="form-input" id="f-startpre" placeholder="启动前执行的命令，失败则不启动主进程"></textarea>
        </div>
        <div class="form-group">
          <label class="form-label">启动后执行 (ExecStartPost)</label>
          <textarea class="form-input" id="f-startpost" placeholder="主进程启动成功后执行的命令"></textarea>
        </div>
        <div class="form-group">
          <label class="form-label">停止命令 (ExecStop)</label>
          <textarea class="form-input" id="f-stop" placeholder="留空则默认发 SIGINT；非空时执行此命令停止"></textarea>
        </div>
        <div class="form-group">
          <label class="form-label">停止后执行 (ExecStopPost)</label>
          <textarea class="form-input" id="f-stoppost" placeholder="进程退出后执行的命令"></textarea>
        </div>
        <div class="form-group">
          <label class="form-label">停止超时（秒）</label>
          <input class="form-input" id="f-timeout" type="number" value="5" min="0" placeholder="0 表示默认 5 秒">
        </div>
      </div>
    </details>
    <div class="modal-actions">
      <button class="btn btn-cancel" onclick="closeModal()">取消</button>
      <button class="btn btn-save" onclick="saveService()">保存</button>
    </div>
  </div>
</div>

<script>
// ── Auth ────────────────────────────────────────────────────────────────────
let authToken = null;

async function checkAuth() {
  const r = await fetch('/api/auth/check');
  const j = await r.json();
  if (!j.required || j.authenticated) {
    authToken = 'ok';
    document.getElementById('login-overlay').classList.add('hidden');
    if (j.required) {
      document.getElementById('logout-btn').style.display = '';
    }
    boot();
  } else {
    document.getElementById('login-overlay').classList.remove('hidden');
    setTimeout(() => document.getElementById('login-pw').focus(), 100);
    document.getElementById('login-pw').addEventListener('keydown', e => {
      if (e.key === 'Enter') doLogin();
    });
  }
}

async function doLogin() {
  const pw = document.getElementById('login-pw').value;
  const errEl = document.getElementById('login-err');
  errEl.textContent = '';
  try {
    const r = await fetch('/api/auth/login', {
      method: 'POST',
      headers: {'Content-Type': 'application/json'},
      body: JSON.stringify({password: pw})
    });
    const j = await r.json();
    if (!r.ok) {
      errEl.textContent = '密码错误，请重试';
      document.getElementById('login-pw').value = '';
      document.getElementById('login-pw').focus();
      return;
    }
    authToken = j.token;
    document.getElementById('login-overlay').classList.add('hidden');
    document.getElementById('logout-btn').style.display = '';
    boot();
  } catch(e) {
    errEl.textContent = '连接失败: ' + e.message;
  }
}

async function doLogout() {
  await fetch('/api/auth/logout', {method: 'POST'});
  authToken = null;
  location.reload();
}

// ── Mobile drawer ────────────────────────────────────────────────────────────
function toggleDrawer() {
  const sb = document.getElementById('sidebar');
  const bd = document.getElementById('drawer-backdrop');
  const open = sb.classList.toggle('open');
  bd.classList.toggle('show', open);
}
function closeDrawer() {
  document.getElementById('sidebar').classList.remove('open');
  document.getElementById('drawer-backdrop').classList.remove('show');
}
function isMobile() { return window.matchMedia('(max-width: 720px)').matches; }

// ── Page navigation ─────────────────────────────────────────────────────────
let currentPage = 'services';

function showPage(page) {
  currentPage = page;
  document.getElementById('services-page').classList.toggle('hidden', page !== 'services');
  document.getElementById('terminal-page').classList.toggle('active', page === 'terminal');
  document.getElementById('nav-services').classList.toggle('active', page === 'services');
  document.getElementById('nav-terminal').classList.toggle('active', page === 'terminal');
  // 抽屉导航高亮同步
  document.getElementById('drawer-nav-services').classList.toggle('active', page === 'services');
  document.getElementById('drawer-nav-terminal').classList.toggle('active', page === 'terminal');
  if (page === 'terminal' && !termWs) {
    setTimeout(termConnect, 300);
  }
}

// ── State ────────────────────────────────────────────────────────────────────
let services = {};
let activeService = null;
let activeTab = 'info';
let editingName = null;
let ws = null;
let logAutoScroll = true;

// ── WebSocket ─────────────────────────────────────────────────────────────────
function connectWS() {
  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  const token = authToken || '';
  ws = new WebSocket(`${proto}://${location.host}/api/ws?token=${token}`);

  ws.onopen = () => {
    document.getElementById('ws-status').className = 'ws-indicator connected';
    document.getElementById('ws-status').textContent = '● WS';
  };
  ws.onclose = () => {
    document.getElementById('ws-status').className = 'ws-indicator disconnected';
    setTimeout(connectWS, 3000);
  };
  ws.onmessage = e => {
    const msg = JSON.parse(e.data);
    if (msg.type === 'snapshot') {
      services = {};
      (msg.data || []).forEach(s => { services[s.config.name] = s; });
      renderSidebar();
      if (activeService && services[activeService]) renderDetail();
    } else if (msg.type === 'status') {
      if (services[msg.service]) {
        services[msg.service].status = msg.data;
        if (msg.data === 'running' || msg.data === 'stopped' || msg.data === 'failed') {
          fetchService(msg.service);
        } else {
          renderSidebar();
          if (activeService === msg.service) renderDetailHeader();
        }
      }
    } else if (msg.type === 'log') {
      if (services[msg.service]) {
        if (!services[msg.service].logs) services[msg.service].logs = [];
        services[msg.service].logs.push(msg.data);
        if (activeService === msg.service && activeTab === 'logs') appendLogLine(msg.data);
      }
    } else if (msg.type === 'added' || msg.type === 'removed' || msg.type === 'updated') {
      fetchAll();
    }
  };
}

async function fetchAll() {
  const r = await fetch('/api/services');
  if (r.status === 401) { location.reload(); return; }
  const list = await r.json();
  services = {};
  list.forEach(s => { services[s.config.name] = s; });
  renderSidebar();
  if (activeService && !services[activeService]) {
    activeService = null;
    renderMain();
  } else if (activeService) {
    renderDetail();
  }
  updateStats();
}

async function fetchService(name) {
  const r = await fetch(`/api/services/${name}`);
  if (!r.ok) return;
  const s = await r.json();
  services[name] = s;
  renderSidebar();
  if (activeService === name) renderDetail();
  updateStats();
}

// ── Render ────────────────────────────────────────────────────────────────────
function statusClass(s) {
  return { running:'running', stopped:'stopped', starting:'starting',
           stopping:'stopping', failed:'failed' }[s] || 'stopped';
}

function renderSidebar() {
  const list = document.getElementById('svc-list');
  const sorted = Object.values(services).sort((a,b) => a.config.name.localeCompare(b.config.name));
  list.innerHTML = sorted.map(s => {
    const st = statusClass(s.status);
    return `<div class="svc-item ${s.config.name === activeService ? 'active':''}"
                 onclick="selectService('${s.config.name}')">
      <div class="svc-status-dot s-${st}"></div>
      <div class="svc-info">
        <div class="svc-name">${esc(s.config.name)}</div>
        <div class="svc-cmd">${esc(s.config.command)} ${(s.config.args||[]).join(' ')}</div>
      </div>
      <div class="svc-badge badge-${st}">${s.status}</div>
    </div>`;
  }).join('');
  updateStats();
}

function updateStats() {
  const vals = Object.values(services);
  document.getElementById('stat-running').textContent = vals.filter(s=>s.status==='running').length;
  document.getElementById('stat-failed').textContent  = vals.filter(s=>s.status==='failed').length;
  document.getElementById('stat-stopped').textContent = vals.filter(s=>s.status==='stopped').length;
}

function selectService(name) {
  activeService = name;
  activeTab = 'info';
  renderSidebar();
  renderMain();
  if (currentPage !== 'services') showPage('services');
  closeDrawer();  // 移动端选中后收起抽屉
}

function renderMain() {
  const panel = document.getElementById('main-panel');
  if (!activeService || !services[activeService]) {
    panel.innerHTML = `<div class="empty-state">
      <div class="empty-icon">⬡</div>
      <div class="empty-text">选择一个服务或点击「添加」创建新服务</div>
    </div>`;
    panel.style = '';
    return;
  }
  panel.style = 'display:flex;flex-direction:column;height:100%;width:100%;overflow:hidden;';
  panel.innerHTML = `<div class="detail" id="detail-root" style="height:100%;width:100%">
    <div class="detail-header" id="detail-header-root"></div>
    <div class="tabs">
      <div class="tab ${activeTab==='info'?'active':''}" onclick="switchTab('info')">信息</div>
      <div class="tab ${activeTab==='logs'?'active':''}" onclick="switchTab('logs')">日志</div>
    </div>
    <div class="tab-content" id="tab-body" style="flex:1;overflow:auto;padding:16px 24px;"></div>
  </div>`;
  renderDetailHeader();
  renderTabBody();
}

function renderDetail() {
  if (document.getElementById('detail-root')) {
    renderDetailHeader();
    renderTabBody();
    renderSidebar();
  } else {
    renderMain();
  }
}

function renderDetailHeader() {
  const s = services[activeService];
  if (!s) return;
  const st = statusClass(s.status);
  const running = s.status === 'running';
  const stopped = s.status === 'stopped' || s.status === 'failed';
  const hdr = document.getElementById('detail-header-root');
  if (!hdr) return;
  hdr.innerHTML = `
    <button class="mobile-back" onclick="toggleDrawer()" aria-label="服务列表">☰</button>
    <div class="svc-status-dot s-${st}" style="width:10px;height:10px;"></div>
    <div>
      <div class="detail-name">${esc(s.config.name)}</div>
      ${s.config.description ? `<div style="font-size:11px;color:var(--muted)">${esc(s.config.description)}</div>` : ''}
    </div>
    ${running && s.pid ? `<div class="pid-tag">PID ${s.pid}</div>` : ''}
    <div class="action-bar" style="margin-left:auto;">
      <button class="btn btn-start"   ${!stopped?'disabled':''} onclick="svcAction('start')">▶ 启动</button>
      <button class="btn btn-stop"    ${!running?'disabled':''} onclick="svcAction('stop')">■ 停止</button>
      <button class="btn btn-restart" ${!running?'disabled':''} onclick="svcAction('restart')">↺ 重启</button>
      <button class="btn btn-edit"    onclick="svcToggleAutoStart()">${s.config.auto_start ? '⏻ 禁止自启' : '⏻ 设置自启'}</button>
      <button class="btn btn-edit"    onclick="openEditModal()">✎ 编辑</button>
      <button class="btn btn-delete"  onclick="deleteService()">✕</button>
    </div>`;
}

function switchTab(tab) {
  activeTab = tab;
  document.querySelectorAll('.tab').forEach(t => t.classList.toggle('active', t.textContent.includes(tab==='info'?'信息':'日志')));
  renderTabBody();
}

function renderTabBody() {
  const s = services[activeService];
  if (!s) return;
  const body = document.getElementById('tab-body');
  if (!body) return;
  if (activeTab === 'info') {
    const envRows = Object.entries(s.config.env || {}).map(([k,v]) =>
      `<tr><td><code>${esc(k)}</code></td><td><code>${esc(v)}</code></td></tr>`).join('');
    body.innerHTML = `
      <div class="info-grid">
        <div class="info-card"><div class="info-label">命令</div><div class="info-value mono">${esc(s.config.command)}</div></div>
        <div class="info-card"><div class="info-label">参数</div><div class="info-value mono">${esc((s.config.args||[]).join(' ') || '—')}</div></div>
        <div class="info-card"><div class="info-label">状态</div><div class="info-value"><span class="svc-badge badge-${statusClass(s.status)}">${s.status}</span></div></div>
        <div class="info-card"><div class="info-label">PID</div><div class="info-value">${s.pid || '—'}</div></div>
        <div class="info-card"><div class="info-label">启动时间</div><div class="info-value">${s.started_at ? fmtTime(s.started_at) : '—'}</div></div>
        <div class="info-card"><div class="info-label">重启次数</div><div class="info-value">${s.restarts} / ${s.config.max_restarts || 10}</div></div>
        <div class="info-card"><div class="info-label">工作目录</div><div class="info-value mono">${esc(s.config.workdir || '—')}</div></div>
        <div class="info-card"><div class="info-label">自动重启</div><div class="info-value">${s.config.auto_restart ? '✓ 启用' : '✗ 禁用'}</div></div>
        <div class="info-card"><div class="info-label">开机自启</div><div class="info-value">${s.config.auto_start ? '✓ 启用' : '✗ 禁用'}</div></div>
        ${s.config.user ? `<div class="info-card"><div class="info-label">运行用户</div><div class="info-value mono">${esc(s.config.user)}</div></div>` : ''}
        ${s.config.group ? `<div class="info-card"><div class="info-label">运行用户组</div><div class="info-value mono">${esc(s.config.group)}</div></div>` : ''}
      </div>
      ${envRows ? `<div class="info-card" style="margin-bottom:16px">
        <div class="info-label" style="margin-bottom:12px">环境变量</div>
        <table class="env-table">
          <thead><tr><th>KEY</th><th>VALUE</th></tr></thead>
          <tbody>${envRows}</tbody>
        </table>
      </div>` : ''}`;
  } else {
    const logs = s.logs || [];
    body.style.padding = '12px';
    body.innerHTML = `<div class="log-container" id="log-box" style="height:calc(100% - 0px);">
      ${logs.map(l => logLineHTML(l)).join('')}
      ${logs.length===0 ? '<span style="color:var(--muted)">暂无日志...</span>' : ''}
    </div>`;
    scrollLogsToBottom();
  }
}

function logLineHTML(l) {
  const cls = l.line.startsWith('[procman]') ? 'sys' : (l.is_error ? 'err' : '');
  return `<div class="log-line">
    <span class="log-time">${fmtTime(l.time)}</span>
    <span class="log-text ${cls}">${esc(l.line)}</span>
  </div>`;
}

function appendLogLine(l) {
  const box = document.getElementById('log-box');
  if (!box) return;
  const div = document.createElement('div');
  div.innerHTML = logLineHTML(l);
  box.appendChild(div.firstChild);
  if (logAutoScroll) scrollLogsToBottom();
}

function scrollLogsToBottom() {
  const box = document.getElementById('log-box');
  if (box) box.scrollTop = box.scrollHeight;
}

// ── Service actions ───────────────────────────────────────────────────────────
async function svcToggleAutoStart() {
  const name = activeService;
  if (!name) return;
  try {
    const r = await fetch(`/api/services/${name}/autostart`, { method: 'POST' });
    const j = await r.json();
    if (!r.ok) { toast(j.error || '操作失败', 'error'); return; }
    toast(j.auto_start ? '已设置自启' : '已禁止自启', 'success');
    await fetchService(name);
  } catch(e) { toast(e.message || '请求失败', 'error'); }
}

async function svcAction(action) {
  const name = activeService;
  try {
    const r = await fetch(`/api/services/${name}/${action}`, { method: 'POST' });
    const j = await r.json();
    if (!r.ok) { toast(j.error || '操作失败', 'error'); return; }
    toast(`${action} ${name}`, 'success');
  } catch(e) { toast(e.message, 'error'); }
}

async function deleteService() {
  if (!confirm(`确定删除服务 "${activeService}"?`)) return;
  const r = await fetch(`/api/services/${activeService}`, { method: 'DELETE' });
  const j = await r.json();
  if (!r.ok) { toast(j.error, 'error'); return; }
  toast(`已删除 ${activeService}`, 'info');
  activeService = null;
  await fetchAll();
}

// ── Modal ─────────────────────────────────────────────────────────────────────
function openAddModal() {
  editingName = null;
  document.getElementById('modal-title').textContent = '添加服务';
  document.getElementById('f-name').value = '';
  document.getElementById('f-name').disabled = false;
  document.getElementById('f-desc').value = '';
  document.getElementById('f-cmd').value = '';
  document.getElementById('f-args').value = '';
  document.getElementById('f-workdir').value = '';
  document.getElementById('f-autorestart').checked = true;
  document.getElementById('f-delay').value = 3;
  document.getElementById('f-maxr').value = 10;
  document.getElementById('f-user').value = '';
  document.getElementById('f-group').value = '';
  document.getElementById('f-startpre').value = '';
  document.getElementById('f-startpost').value = '';
  document.getElementById('f-stop').value = '';
  document.getElementById('f-stoppost').value = '';
  document.getElementById('f-timeout').value = 5;
  document.getElementById('adv-panel').open = false;
  document.getElementById('env-editor').innerHTML = '';
  closeDrawer();
  document.getElementById('modal-bg').classList.add('open');
}

function openEditModal() {
  const s = services[activeService];
  if (!s) return;
  editingName = s.config.name;
  document.getElementById('modal-title').textContent = '编辑服务';
  document.getElementById('f-name').value = s.config.name;
  document.getElementById('f-name').disabled = true;
  document.getElementById('f-desc').value = s.config.description || '';
  document.getElementById('f-cmd').value = s.config.command;
  document.getElementById('f-args').value = (s.config.args||[]).join(' ');
  document.getElementById('f-workdir').value = s.config.workdir || '';
  document.getElementById('f-autorestart').checked = !!s.config.auto_restart;
  document.getElementById('f-delay').value = s.config.restart_delay_seconds || 3;
  document.getElementById('f-maxr').value = s.config.max_restarts || 10;
  document.getElementById('f-user').value = s.config.user || '';
  document.getElementById('f-group').value = s.config.group || '';
  document.getElementById('f-startpre').value = s.config.exec_start_pre || '';
  document.getElementById('f-startpost').value = s.config.exec_start_post || '';
  document.getElementById('f-stop').value = s.config.exec_stop || '';
  document.getElementById('f-stoppost').value = s.config.exec_stop_post || '';
  document.getElementById('f-timeout').value = s.config.timeout_stop_sec || 5;
  const hasAdvanced = !!(s.config.user || s.config.group || s.config.exec_start_pre ||
    s.config.exec_start_post || s.config.exec_stop || s.config.exec_stop_post || s.config.timeout_stop_sec);
  document.getElementById('adv-panel').open = hasAdvanced;
  const envEd = document.getElementById('env-editor');
  envEd.innerHTML = '';
  Object.entries(s.config.env||{}).forEach(([k,v]) => addEnvRow(k,v));
  closeDrawer();
  document.getElementById('modal-bg').classList.add('open');
}

function closeModal() { document.getElementById('modal-bg').classList.remove('open'); }

function addEnvRow(k='', v='') {
  const row = document.createElement('div');
  row.className = 'env-row';
  row.innerHTML = `<input class="form-input env-key" placeholder="KEY" value="${esc(k)}">
    <input class="form-input env-val" placeholder="VALUE" value="${esc(v)}">
    <button class="btn-icon" onclick="this.parentElement.remove()">✕</button>`;
  document.getElementById('env-editor').appendChild(row);
}

async function saveService() {
  const name = document.getElementById('f-name').value.trim();
  const cmd  = document.getElementById('f-cmd').value.trim();
  if (!name || !cmd) { toast('名称和命令为必填项', 'error'); return; }

  const argsStr = document.getElementById('f-args').value.trim();
  const args = argsStr ? argsStr.split(/\s+/) : [];

  const env = {};
  document.querySelectorAll('#env-editor .env-row').forEach(row => {
    const k = row.querySelector('.env-key').value.trim();
    const v = row.querySelector('.env-val').value.trim();
    if (k) env[k] = v;
  });

  const cfg = {
    name, command: cmd, args, env,
    description: document.getElementById('f-desc').value.trim(),
    workdir: document.getElementById('f-workdir').value.trim(),
    auto_restart: document.getElementById('f-autorestart').checked,
    restart_delay_seconds: parseInt(document.getElementById('f-delay').value)||3,
    max_restarts: parseInt(document.getElementById('f-maxr').value)||10,
    user: document.getElementById('f-user').value.trim(),
    group: document.getElementById('f-group').value.trim(),
    exec_start_pre: document.getElementById('f-startpre').value,
    exec_start_post: document.getElementById('f-startpost').value,
    exec_stop: document.getElementById('f-stop').value,
    exec_stop_post: document.getElementById('f-stoppost').value,
    timeout_stop_sec: parseInt(document.getElementById('f-timeout').value)||0,
  };

  const isEdit = !!editingName;
  const url = isEdit ? `/api/services/${editingName}` : '/api/services';
  const method = isEdit ? 'PUT' : 'POST';

  try {
    const r = await fetch(url, { method, headers:{'Content-Type':'application/json'}, body: JSON.stringify(cfg) });
    const j = await r.json();
    if (!r.ok) { toast(j.error||'保存失败', 'error'); return; }
    toast(isEdit ? '配置已更新' : `服务 "${name}" 已创建`, 'success');
    closeModal();
    await fetchAll();
    if (!isEdit) selectService(name);
  } catch(e) { toast(e.message, 'error'); }
}

// ── Terminal ──────────────────────────────────────────────────────────────────
let termWs = null;
let termHistory = [];
let termHistoryIdx = -1;

function termConnect() {
  if (termWs && termWs.readyState === WebSocket.OPEN) return;
  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  const token = authToken || '';
  termWs = new WebSocket(`${proto}://${location.host}/api/terminal?token=${token}`);

  termWs.onopen = () => {
    document.getElementById('term-status').className = 'term-status connected';
    document.getElementById('term-status').textContent = '● 已连接';
    document.getElementById('term-input').disabled = false;
    document.getElementById('term-input').focus();
    termAppend('已连接到容器 Shell\n', 'info');
  };

  termWs.onclose = () => {
    document.getElementById('term-status').className = 'term-status disconnected';
    document.getElementById('term-status').textContent = '● 已断开';
    document.getElementById('term-input').disabled = true;
    termAppend('\n[会话已关闭]\n', 'sys');
    termWs = null;
  };

  termWs.onerror = () => {
    termAppend('[WebSocket 错误]\n', 'err');
  };

  termWs.onmessage = e => {
    try {
      const msg = JSON.parse(e.data);
      if (msg.type === 'output') {
        termAppend(msg.data, '');
      } else if (msg.type === 'error') {
        termAppend(msg.data + '\n', 'err');
      } else if (msg.type === 'exit') {
        termAppend('\n[' + msg.data + ']\n', 'sys');
      }
    } catch(_) {}
  };
}

function termDisconnect() {
  if (termWs) {
    termWs.close();
    termWs = null;
  }
}

function termClear() {
  document.getElementById('term-output').innerHTML = '';
}

function termAppend(text, cls) {
  const out = document.getElementById('term-output');
  if (!out) return;
  const span = document.createElement('span');
  if (cls) span.className = 't-' + cls;
  span.textContent = text;
  out.appendChild(span);
  out.scrollTop = out.scrollHeight;
}

function termSend() {
  const input = document.getElementById('term-input');
  const cmd = input.value;
  if (!termWs || termWs.readyState !== WebSocket.OPEN) {
    toast('终端未连接', 'error');
    return;
  }
  // Echo command
  termAppend('$ ' + cmd + '\n', 'info');
  // Save history
  if (cmd.trim()) {
    termHistory.unshift(cmd);
    if (termHistory.length > 100) termHistory.pop();
  }
  termHistoryIdx = -1;
  // Send to shell
  termWs.send(JSON.stringify({ type: 'input', data: cmd + '\n' }));
  input.value = '';
}

function termKeyDown(e) {
  if (e.key === 'Enter') {
    e.preventDefault();
    termSend();
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (termHistoryIdx < termHistory.length - 1) {
      termHistoryIdx++;
      document.getElementById('term-input').value = termHistory[termHistoryIdx];
    }
  } else if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (termHistoryIdx > 0) {
      termHistoryIdx--;
      document.getElementById('term-input').value = termHistory[termHistoryIdx];
    } else {
      termHistoryIdx = -1;
      document.getElementById('term-input').value = '';
    }
  } else if (e.key === 'c' && e.ctrlKey) {
    if (termWs && termWs.readyState === WebSocket.OPEN) {
      termWs.send(JSON.stringify({ type: 'input', data: '\x03' }));
    }
  } else if (e.key === 'l' && e.ctrlKey) {
    e.preventDefault();
    termClear();
  }
}

// ── Toast ─────────────────────────────────────────────────────────────────────
function toast(msg, type='info') {
  const c = document.getElementById('toasts');
  const t = document.createElement('div');
  t.className = `toast ${type}`;
  t.textContent = msg;
  c.appendChild(t);
  setTimeout(() => t.remove(), 3000);
}

// ── Utils ─────────────────────────────────────────────────────────────────────
function esc(s) {
  return String(s||'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}
function fmtTime(t) {
  return new Date(t).toLocaleTimeString('zh-CN', {hour12:false});
}

document.getElementById('modal-bg').addEventListener('click', e => {
  if (e.target === e.currentTarget) closeModal();
});

// ── Boot ──────────────────────────────────────────────────────────────────────
function boot() {
  fetchAll().then(() => connectWS());
}

checkAuth();
</script>
</body>
</html>
"###;
