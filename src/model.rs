//! 数据模型：与 Go 版的 JSON 字段保持一一对应，确保前后端与旧数据文件兼容。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 服务运行状态，序列化为小写字符串（stopped/running/...）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Stopped,
    Running,
    Starting,
    Stopping,
    Failed,
}

impl ServiceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ServiceStatus::Stopped => "stopped",
            ServiceStatus::Running => "running",
            ServiceStatus::Starting => "starting",
            ServiceStatus::Stopping => "stopping",
            ServiceStatus::Failed => "failed",
        }
    }
}

/// 服务配置，对应 Go 的 ServiceConfig。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub workdir: String,
    #[serde(default)]
    pub auto_restart: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub restart_delay_seconds: i64,
    #[serde(default)]
    pub max_restarts: i64,
}

/// 单条日志，对应 Go 的 LogEntry。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub time: DateTime<Utc>,
    pub line: String,
    pub is_error: bool,
}

/// 服务完整状态，对应 Go 的 ServiceState。
#[derive(Clone, Debug, Serialize)]
pub struct ServiceState {
    pub config: ServiceConfig,
    pub status: ServiceStatus,
    pub pid: i32,
    pub started_at: Option<DateTime<Utc>>,
    pub stopped_at: Option<DateTime<Utc>>,
    pub restarts: i64,
    pub exit_code: i32,
    pub logs: Vec<LogEntry>,
}

/// 事件，对应 Go 的 Event。data 为任意 JSON 值。
#[derive(Clone, Debug, Serialize)]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: String,
    pub service: String,
    pub data: Value,
}

impl Event {
    pub fn new(kind: &str, service: &str, data: Value) -> Self {
        Event {
            kind: kind.to_string(),
            service: service.to_string(),
            data,
        }
    }

    /// 状态变更事件：data 为状态字符串。
    pub fn status(service: &str, status: ServiceStatus) -> Self {
        Event::new("status", service, Value::String(status.as_str().to_string()))
    }

    /// 日志事件：data 为 LogEntry。
    pub fn log(service: &str, entry: &LogEntry) -> Self {
        Event::new(
            "log",
            service,
            serde_json::to_value(entry).unwrap_or(Value::Null),
        )
    }
}
