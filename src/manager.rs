//! 进程管理核心：服务 CRUD、JSON 文件持久化、进程生命周期、自动重启与日志环形缓冲。
//!
//! 与 Go 版的行为差异仅在并发原语（broadcast / watch 替代 chan + sync.Map），
//! 对外 API、JSON 字段与状态机完全一致。

use crate::model::{Event, LogEntry, ServiceConfig, ServiceState, ServiceStatus};
use chrono::Utc;
use std::collections::HashMap;
use std::ffi::CString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{broadcast, watch, Mutex, RwLock};

const EVENT_CHANNEL_CAP: usize = 256;
const MAX_LOGS: usize = 500;
const DEFAULT_STOP_TIMEOUT: i64 = 5;

/// 进程退出结果：stopped 为 true 表示由停止信号主动终止，否则为自然退出。
struct Outcome {
    code: i32,
    stopped: bool,
}

/// 单个服务实例。state 与 logs 分离，对齐 Go 版行为。
pub struct ServiceInstance {
    name: String,
    state: Mutex<ServiceState>,
    logs: Mutex<Vec<LogEntry>>,
    stop_tx: Mutex<Option<watch::Sender<bool>>>,
}

impl ServiceInstance {
    fn new(cfg: ServiceConfig) -> Self {
        let name = cfg.name.clone();
        ServiceInstance {
            name,
            state: Mutex::new(ServiceState {
                config: cfg,
                status: ServiceStatus::Stopped,
                pid: 0,
                started_at: None,
                stopped_at: None,
                restarts: 0,
                exit_code: 0,
                logs: Vec::new(),
            }),
            logs: Mutex::new(Vec::new()),
            stop_tx: Mutex::new(None),
        }
    }

    /// 追加一条日志并广播事件，保持最多 MAX_LOGS 条。
    async fn append_log(&self, line: String, is_error: bool, events: &broadcast::Sender<Event>) {
        let entry = LogEntry {
            time: Utc::now(),
            line,
            is_error,
        };
        {
            let mut buf = self.logs.lock().await;
            buf.push(entry.clone());
            let len = buf.len();
            if len > MAX_LOGS {
                buf.drain(..len - MAX_LOGS);
            }
        }
        let _ = events.send(Event::log(&self.name, &entry));
    }

    async fn set_status(&self, status: ServiceStatus, events: &broadcast::Sender<Event>) {
        {
            let mut st = self.state.lock().await;
            st.status = status;
            if status == ServiceStatus::Stopped || status == ServiceStatus::Failed {
                st.stopped_at = Some(Utc::now());
            }
        }
        let _ = events.send(Event::status(&self.name, status));
    }
}

/// 进程管理器。可被 Clone 后在各异步任务间共享。
#[derive(Clone)]
pub struct Manager {
    services: Arc<RwLock<HashMap<String, Arc<ServiceInstance>>>>,
    data_dir: PathBuf,
    events: broadcast::Sender<Event>,
}

impl Manager {
    pub async fn new(data_dir: PathBuf) -> Result<Self, String> {
        tokio::fs::create_dir_all(&data_dir)
            .await
            .map_err(|e| format!("create data dir: {}", e))?;
        let (events, _) = broadcast::channel(EVENT_CHANNEL_CAP);
        let mgr = Manager {
            services: Arc::new(RwLock::new(HashMap::new())),
            data_dir,
            events,
        };
        if let Err(e) = mgr.load_all().await {
            eprintln!("warn: load services: {}", e);
        }
        mgr.start_auto_start_services();
        Ok(mgr)
    }

    /// 订阅全局事件（每个 WebSocket 客户端持有一个 receiver）。
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    fn emit(&self, ev: Event) {
        let _ = self.events.send(ev);
    }

    // ── persistence ────────────────────────────────────────────────────────

    fn config_path(&self, name: &str) -> PathBuf {
        self.data_dir.join(format!("{}.json", name))
    }

    async fn save_config(&self, cfg: &ServiceConfig) -> Result<(), String> {
        let data = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
        tokio::fs::write(self.config_path(&cfg.name), data)
            .await
            .map_err(|e| e.to_string())
    }

    async fn load_all(&self) -> Result<(), String> {
        let mut dir = tokio::fs::read_dir(&self.data_dir)
            .await
            .map_err(|e| e.to_string())?;
        let mut services = self.services.write().await;
        while let Some(entry) = dir.next_entry().await.map_err(|e| e.to_string())? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let data = match tokio::fs::read_to_string(&path).await {
                Ok(d) => d,
                Err(_) => continue,
            };
            let cfg: ServiceConfig = match serde_json::from_str(&data) {
                Ok(c) => c,
                Err(_) => continue,
            };
            if cfg.name.is_empty() {
                continue;
            }
            services.insert(
                cfg.name.clone(),
                Arc::new(ServiceInstance::new(cfg)),
            );
        }
        Ok(())
    }

    fn start_auto_start_services(&self) {
        let mgr = self.clone();
        tokio::spawn(async move {
            let names: Vec<String> = {
                let services = mgr.services.read().await;
                let mut v = Vec::new();
                for (name, inst) in services.iter() {
                    let st = inst.state.lock().await;
                    if st.config.auto_start {
                        v.push(name.clone());
                    }
                }
                v
            };
            for name in names {
                if let Err(e) = mgr.start(&name).await {
                    eprintln!("warn: auto start {}: {}", name, e);
                }
            }
        });
    }

    // ── CRUD ───────────────────────────────────────────────────────────────

    pub async fn add_service(&self, cfg: ServiceConfig) -> Result<(), String> {
        if cfg.name.is_empty() {
            return Err("service name is required".to_string());
        }
        let mut services = self.services.write().await;
        if services.contains_key(&cfg.name) {
            return Err(format!("service {:?} already exists", cfg.name));
        }
        self.save_config(&cfg).await?;
        services.insert(
            cfg.name.clone(),
            Arc::new(ServiceInstance::new(cfg.clone())),
        );
        self.emit(Event::new("added", &cfg.name, serde_json::Value::Null));
        Ok(())
    }

    pub async fn update_service(&self, cfg: ServiceConfig) -> Result<(), String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(&cfg.name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", cfg.name))?
        };
        {
            let mut st = inst.state.lock().await;
            st.config = cfg.clone();
        }
        self.save_config(&cfg).await?;
        self.emit(Event::new("updated", &cfg.name, serde_json::Value::Null));
        Ok(())
    }

    pub async fn remove_service(&self, name: &str) -> Result<(), String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", name))?
        };
        {
            let st = inst.state.lock().await;
            if matches!(st.status, ServiceStatus::Running | ServiceStatus::Starting) {
                return Err(format!("stop service {:?} before removing", name));
            }
        }
        let mut services = self.services.write().await;
        services.remove(name);
        drop(services);
        let _ = tokio::fs::remove_file(self.config_path(name)).await;
        self.emit(Event::new("removed", name, serde_json::Value::Null));
        Ok(())
    }

    // ── lifecycle ──────────────────────────────────────────────────────────

    pub async fn start(&self, name: &str) -> Result<(), String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", name))?
        };
        {
            let mut st = inst.state.lock().await;
            if matches!(st.status, ServiceStatus::Running | ServiceStatus::Starting) {
                return Err("already running".to_string());
            }
            st.status = ServiceStatus::Starting;
            st.restarts = 0;
        }
        let (stop_tx, stop_rx) = watch::channel(false);
        *inst.stop_tx.lock().await = Some(stop_tx);
        inst.set_status(ServiceStatus::Starting, &self.events).await;

        let events = self.events.clone();
        tokio::spawn(supervise(inst, stop_rx, events));
        Ok(())
    }

    pub async fn stop(&self, name: &str) -> Result<(), String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", name))?
        };
        {
            let st = inst.state.lock().await;
            if !matches!(st.status, ServiceStatus::Running | ServiceStatus::Starting) {
                return Err("not running".to_string());
            }
        }
        {
            let mut st = inst.state.lock().await;
            st.status = ServiceStatus::Stopping;
        }
        if let Some(tx) = inst.stop_tx.lock().await.as_ref() {
            let _ = tx.send(true);
        }
        inst.set_status(ServiceStatus::Stopping, &self.events).await;
        Ok(())
    }

    pub async fn restart(&self, name: &str) -> Result<(), String> {
        let _ = self.stop(name).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        self.start(name).await
    }

    // ── query ──────────────────────────────────────────────────────────────

    pub async fn list(&self) -> Vec<ServiceState> {
        let services = self.services.read().await;
        let mut out = Vec::with_capacity(services.len());
        for inst in services.values() {
            out.push(inst.state.lock().await.clone());
        }
        out
    }

    pub async fn get(&self, name: &str) -> Result<ServiceState, String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", name))?
        };
        let state = inst.state.lock().await.clone();
        Ok(state)
    }

    pub async fn get_logs(&self, name: &str) -> Result<Vec<LogEntry>, String> {
        let inst = {
            let services = self.services.read().await;
            services
                .get(name)
                .cloned()
                .ok_or_else(|| format!("service {:?} not found", name))?
        };
        let logs = inst.logs.lock().await.clone();
        Ok(logs)
    }
}

/// 监督任务：运行进程、处理退出后的自动重启与停止信号。
async fn supervise(
    inst: Arc<ServiceInstance>,
    mut stop_rx: watch::Receiver<bool>,
    events: broadcast::Sender<Event>,
) {
    let mut restarts = 0i64;
    loop {
        // ExecStartPre：启动前命令，失败则不启动主进程。
        let pre = { inst.state.lock().await.config.exec_start_pre.clone() };
        if !pre.trim().is_empty() {
            match run_hook(&pre, &inst, &events).await {
                Ok(()) => inst
                    .append_log("[procman] exec_start_pre: ok".to_string(), false, &events)
                    .await,
                Err(e) => {
                    inst.append_log(
                        format!("[procman] exec_start_pre failed: {}", e),
                        true,
                        &events,
                    )
                    .await;
                    inst.set_status(ServiceStatus::Failed, &events).await;
                    return;
                }
            }
        }

        let outcome = run_process(&inst, &mut stop_rx, &events).await;

        {
            let mut st = inst.state.lock().await;
            st.exit_code = outcome.code;
        }

        if outcome.stopped {
            inst.set_status(ServiceStatus::Stopped, &events).await;
            return;
        }

        let (auto_restart, max_restarts, mut delay) = {
            let st = inst.state.lock().await;
            (
                st.config.auto_restart,
                st.config.max_restarts,
                st.config.restart_delay_seconds,
            )
        };
        let max_r = if max_restarts == 0 { 10 } else { max_restarts };
        if delay == 0 {
            delay = 3;
        }

        if !auto_restart || restarts >= max_r {
            inst.set_status(ServiceStatus::Failed, &events).await;
            return;
        }

        restarts += 1;
        {
            let mut st = inst.state.lock().await;
            st.restarts = restarts;
        }
        inst.append_log(
            format!(
                "[procman] restarting in {}s (attempt {}/{})",
                delay, restarts, max_r
            ),
            false,
            &events,
        )
        .await;
        inst.set_status(ServiceStatus::Starting, &events).await;

        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(delay.max(0) as u64)) => {}
            result = stop_rx.changed() => {
                if result.is_ok() && *stop_rx.borrow() {
                    inst.set_status(ServiceStatus::Stopped, &events).await;
                    return;
                }
            }
        }
    }
}

/// 启动一次子进程并等待其退出或收到停止信号。
async fn run_process(
    inst: &Arc<ServiceInstance>,
    stop_rx: &mut watch::Receiver<bool>,
    events: &broadcast::Sender<Event>,
) -> Outcome {
    let cfg = {
        let st = inst.state.lock().await;
        st.config.clone()
    };

    let mut cmd = Command::new(&cfg.command);
    cmd.args(&cfg.args);
    if !cfg.workdir.is_empty() {
        cmd.current_dir(&cfg.workdir);
    }
    for (k, v) in &cfg.env {
        cmd.env(k, v);
    }
    // 指定运行用户/组（降权），解析失败则 fail-fast 不启动。
    #[cfg(unix)]
    {
        if !cfg.user.trim().is_empty() {
            match resolve_user(&cfg.user) {
                Ok(uid) => {
                    cmd.uid(uid);
                }
                Err(e) => {
                    inst.append_log(
                        format!("[procman] invalid user {:?}: {}", cfg.user, e),
                        true,
                        events,
                    )
                    .await;
                    return Outcome { code: -1, stopped: false };
                }
            }
        }
        if !cfg.group.trim().is_empty() {
            match resolve_group(&cfg.group) {
                Ok(gid) => {
                    cmd.gid(gid);
                }
                Err(e) => {
                    inst.append_log(
                        format!("[procman] invalid group {:?}: {}", cfg.group, e),
                        true,
                        events,
                    )
                    .await;
                    return Outcome { code: -1, stopped: false };
                }
            }
        }
    }
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    let mut child: Child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            inst.append_log(format!("[procman] error: {}", e), true, events)
                .await;
            return Outcome { code: -1, stopped: false };
        }
    };

    let pid = child.id().map(|id| id as i32).unwrap_or(0);
    {
        let mut st = inst.state.lock().await;
        st.pid = pid;
        st.started_at = Some(Utc::now());
        st.status = ServiceStatus::Running;
    }
    let _ = events.send(Event::status(&inst.name, ServiceStatus::Running));

    // ExecStartPost：主进程启动后立即执行（systemd 语义）。
    let start_post = cfg.exec_start_post.clone();
    if !start_post.trim().is_empty() {
        match run_hook(&start_post, inst, events).await {
            Ok(()) => inst
                .append_log("[procman] exec_start_post: ok".to_string(), false, events)
                .await,
            Err(e) => inst
                .append_log(
                    format!("[procman] exec_start_post failed: {}", e),
                    true,
                    events,
                )
                .await,
        }
    }

    if let Some(stdout) = child.stdout.take() {
        let inst = inst.clone();
        let events = events.clone();
        tokio::spawn(stream_log(stdout, inst, false, events));
    }
    if let Some(stderr) = child.stderr.take() {
        let inst = inst.clone();
        let events = events.clone();
        tokio::spawn(stream_log(stderr, inst, true, events));
    }

    let outcome = tokio::select! {
        status = child.wait() => {
            let code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
            Outcome { code, stopped: false }
        }
        result = stop_rx.changed() => {
            let stopped = result.is_ok() && *stop_rx.borrow();
            // ExecStop：自定义停止命令优先，否则发 SIGINT。
            let stop_cmd = cfg.exec_stop.clone();
            if !stop_cmd.trim().is_empty() {
                match run_hook(&stop_cmd, inst, events).await {
                    Ok(()) => inst
                        .append_log("[procman] exec_stop: ok".to_string(), false, events)
                        .await,
                    Err(e) => inst.append_log(
                        format!("[procman] exec_stop failed: {}", e),
                        true,
                        events,
                    ).await,
                }
            } else {
                interrupt_child(&mut child);
            }
            let timeout = if cfg.timeout_stop_sec > 0 {
                cfg.timeout_stop_sec as u64
            } else {
                DEFAULT_STOP_TIMEOUT as u64
            };
            let code = tokio::select! {
                status = child.wait() => status.ok().and_then(|s| s.code()).unwrap_or(-1),
                _ = tokio::time::sleep(Duration::from_secs(timeout)) => {
                    inst.append_log(
                        format!("[procman] stop timeout ({}s), killing", timeout),
                        true,
                        events,
                    ).await;
                    let _ = child.start_kill();
                    let _ = child.wait().await;
                    -1
                }
            };
            Outcome { code, stopped }
        }
    };

    // ExecStopPost：进程退出后执行（systemd 语义）。
    let stop_post = cfg.exec_stop_post.clone();
    if !stop_post.trim().is_empty() {
        match run_hook(&stop_post, inst, events).await {
            Ok(()) => inst
                .append_log("[procman] exec_stop_post: ok".to_string(), false, events)
                .await,
            Err(e) => inst
                .append_log(
                    format!("[procman] exec_stop_post failed: {}", e),
                    true,
                    events,
                )
                .await,
        }
    }

    outcome
}

/// 执行一条 hook 命令（/bin/sh -c），stdout/stderr 写入服务日志。
/// 成功返回 Ok(())，退出码非 0 或 spawn 失败返回 Err。
async fn run_hook(
    script: &str,
    inst: &Arc<ServiceInstance>,
    events: &broadcast::Sender<Event>,
) -> Result<(), String> {
    let (cfg, workdir, env) = {
        let st = inst.state.lock().await;
        (
            st.config.clone(),
            st.config.workdir.clone(),
            st.config.env.clone(),
        )
    };
    let mut cmd = Command::new("/bin/sh");
    cmd.arg("-c").arg(script);
    if !workdir.is_empty() {
        cmd.current_dir(&workdir);
    }
    for (k, v) in &env {
        cmd.env(k, v);
    }
    // hook 也遵循 user/group 降权，与主进程一致。
    #[cfg(unix)]
    {
        if !cfg.user.trim().is_empty() {
            if let Ok(uid) = resolve_user(&cfg.user) {
                cmd.uid(uid);
            }
        }
        if !cfg.group.trim().is_empty() {
            if let Ok(gid) = resolve_group(&cfg.group) {
                cmd.gid(gid);
            }
        }
    }
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("spawn failed: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stdout.lines() {
        inst.append_log(format!("[hook] {}", line), false, events).await;
    }
    for line in stderr.lines() {
        inst.append_log(format!("[hook] {}", line), true, events).await;
    }

    if output.status.success() {
        Ok(())
    } else {
        Err(format!("exit code {}", output.status.code().unwrap_or(-1)))
    }
}

/// 解析用户名为 uid；纯数字直接返回。
#[cfg(unix)]
fn resolve_user(name: &str) -> Result<u32, String> {
    if let Ok(uid) = name.parse::<u32>() {
        return Ok(uid);
    }
    let cname = CString::new(name).map_err(|_| "invalid user name".to_string())?;
    unsafe {
        let pw = libc::getpwnam(cname.as_ptr());
        if pw.is_null() {
            Err(format!("user {:?} not found", name))
        } else {
            Ok((*pw).pw_uid)
        }
    }
}

/// 解析组名为 gid；纯数字直接返回。
#[cfg(unix)]
fn resolve_group(name: &str) -> Result<u32, String> {
    if let Ok(gid) = name.parse::<u32>() {
        return Ok(gid);
    }
    let cname = CString::new(name).map_err(|_| "invalid group name".to_string())?;
    unsafe {
        let gr = libc::getgrnam(cname.as_ptr());
        if gr.is_null() {
            Err(format!("group {:?} not found", name))
        } else {
            Ok((*gr).gr_gid)
        }
    }
}

/// 先发 SIGINT（unix），超时后由调用方 SIGKILL；Windows 直接终止。
fn interrupt_child(child: &mut Child) {
    #[cfg(unix)]
    {
        if let Some(pid) = child.id() {
            unsafe {
                libc::kill(pid as i32, libc::SIGINT);
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = child.start_kill();
    }
}

/// 逐行读取子进程输出，写入日志缓冲并广播日志事件。
async fn stream_log<R>(
    reader: R,
    inst: Arc<ServiceInstance>,
    is_error: bool,
    events: broadcast::Sender<Event>,
) where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        inst.append_log(line, is_error, &events).await;
    }
}
