# ProcMan（Rust 版）

基于 Web 的进程管理器，原项目为 Go 编写，本仓库为 **Rust 重写版**。功能与 API 与原版逐条对齐：服务增删改查、启动/停止/重启、崩溃自动重启、日志环形缓冲、JSON 文件持久化、密码登录、WebSocket 事件推送与 Web Shell 终端。

## 技术栈

| 组件 | Go 原版 | Rust 版 |
|------|---------|---------|
| Web 框架 | net/http + gorilla/websocket | axum 0.7 + tokio |
| 事件广播 | chan + sync.Map 遍历客户端 | tokio broadcast channel |
| 停止信号 | chan struct{} | tokio watch channel |
| 进程管理 | os/exec | tokio::process::Command |
| 数据格式 | encoding/json | serde / serde_json |
| 日志 | 标准 log | tracing |

## 运行

### 本地（命令行参数）

```bash
cargo build --release
./target/release/procman -d ./data -p :8080 -password your-password
./target/release/procman --help
```

参数支持 `-x 值` 与 `-x=值` 两种写法。

### Docker（环境变量）

```bash
docker build -t procman .
docker run -d -p 8080:8080 \
  -e PROCMAN_DATA=/data \
  -e WEB_PASSWORD=your-password \
  -v procman-data:/data \
  procman
```

## 运行参数

优先级：**命令行 > 环境变量 > 默认值**。

| 命令行参数 | 对应环境变量 | 默认值 | 说明 |
|---|---|---|---|
| `-d`, `--data <目录>` | `PROCMAN_DATA` | `/data/services` | 服务配置 JSON 存放目录 |
| `-p`, `--addr <地址>` | `PROCMAN_ADDR` | `:8080` | 监听地址 |
| `-password <密码>` | `WEB_PASSWORD` | 空 | Web 登录密码；为空则免认证 |
| `-h`, `--help` | — | — | 显示帮助 |

## API

与 Go 原版路径与字段完全一致，前端 `index.html` 可直接复用。

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/auth/login` | 登录，返回 token，设置 `pm_token` Cookie |
| POST | `/api/auth/logout` | 登出 |
| GET | `/api/auth/check` | 检查认证状态 |
| GET | `/api/services` | 服务列表 |
| POST | `/api/services` | 新增服务 |
| GET | `/api/services/:name` | 服务详情 |
| PUT | `/api/services/:name` | 更新服务 |
| DELETE | `/api/services/:name` | 删除服务（需先停止） |
| GET | `/api/services/:name/logs` | 服务日志 |
| POST | `/api/services/:name/start` | 启动 |
| POST | `/api/services/:name/stop` | 停止 |
| POST | `/api/services/:name/restart` | 重启 |
| POST | `/api/services/:name/autostart` | 切换开机自启 |
| GET | `/api/ws` | 事件推送 WebSocket |
| GET | `/api/terminal` | Web Shell WebSocket |

## 目录结构

```
src/
  main.rs       入口：读取环境变量，启动服务
  model.rs      数据模型（与 Go 版 JSON 字段一一对应）
  manager.rs    进程管理：CRUD、持久化、生命周期、自动重启、日志
  auth.rs       认证：登录/登出/检查 + 中间件
  api.rs        HTTP 路由与 WebSocket
  terminal.rs   Web Shell
  web_content.rs 前端页面 HTML（内联为 Rust 原始字符串常量）
```

## 校验

```bash
cargo build --release --locked
cargo clippy -- -D warnings
```
