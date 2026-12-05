//! HTTP API：路由逐条对齐 Go 版，含服务 CRUD、生命周期、事件 WebSocket 与静态页面。

use crate::auth::{error_response, json_response, AuthState};
use crate::manager::Manager;
use crate::model::ServiceConfig;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

/// 应用共享状态。
#[derive(Clone)]
pub struct AppState {
    pub manager: Manager,
    pub auth: AuthState,
}

pub fn build_router(manager: Manager, auth: AuthState) -> Router {
    let state = AppState { manager, auth };

    // 受保护路由：统一挂认证中间件（对齐 Go 的 withAuth）。
    let protected = Router::new()
        .route("/api/services", get(list_services).post(add_service))
        .route(
            "/api/services/:name",
            get(get_service).put(update_service).delete(remove_service),
        )
        .route("/api/services/:name/logs", get(get_logs))
        .route("/api/services/:name/:action", post(service_action))
        .route("/api/ws", get(ws_handler))
        .route("/api/terminal", get(terminal_handler))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::auth::auth_middleware,
        ));

    Router::new()
        .route("/api/auth/login", post(crate::auth::login))
        .route("/api/auth/logout", post(crate::auth::logout))
        .route("/api/auth/check", get(crate::auth::check))
        .route("/", get(index))
        .merge(protected)
        .with_state(state)
}

/// 静态首页：页面 HTML 已内联为 Rust 常量，无需外部文件。
async fn index() -> Response {
    let mut resp = (StatusCode::OK, crate::web_content::INDEX_HTML).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    resp
}

// ── services ───────────────────────────────────────────────────────────────

async fn list_services(State(state): State<AppState>) -> Response {
    let list = state.manager.list().await;
    json_response(
        StatusCode::OK,
        serde_json::to_value(list).unwrap_or(Value::Null),
    )
}

async fn add_service(State(state): State<AppState>, Json(cfg): Json<ServiceConfig>) -> Response {
    if let Err(e) = state.manager.add_service(cfg.clone()).await {
        return error_response(StatusCode::BAD_REQUEST, &e);
    }
    json_response(
        StatusCode::CREATED,
        serde_json::to_value(cfg).unwrap_or(Value::Null),
    )
}

async fn get_service(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    match state.manager.get(&name).await {
        Ok(s) => json_response(
            StatusCode::OK,
            serde_json::to_value(s).unwrap_or(Value::Null),
        ),
        Err(e) => error_response(StatusCode::NOT_FOUND, &e),
    }
}

async fn get_logs(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    match state.manager.get_logs(&name).await {
        Ok(logs) => json_response(
            StatusCode::OK,
            serde_json::to_value(logs).unwrap_or(Value::Null),
        ),
        Err(e) => error_response(StatusCode::NOT_FOUND, &e),
    }
}

async fn update_service(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(mut cfg): Json<ServiceConfig>,
) -> Response {
    cfg.name = name;
    if let Err(e) = state.manager.update_service(cfg.clone()).await {
        return error_response(StatusCode::BAD_REQUEST, &e);
    }
    json_response(
        StatusCode::OK,
        serde_json::to_value(cfg).unwrap_or(Value::Null),
    )
}

async fn remove_service(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    if let Err(e) = state.manager.remove_service(&name).await {
        return error_response(StatusCode::BAD_REQUEST, &e);
    }
    json_response(StatusCode::OK, json!({"status": "removed"}))
}

async fn service_action(
    State(state): State<AppState>,
    Path((name, action)): Path<(String, String)>,
) -> Response {
    let result = match action.as_str() {
        "start" => state
            .manager
            .start(&name)
            .await
            .map(|_| json!({"status": "started"})),
        "stop" => state
            .manager
            .stop(&name)
            .await
            .map(|_| json!({"status": "stopped"})),
        "restart" => state
            .manager
            .restart(&name)
            .await
            .map(|_| json!({"status": "restarted"})),
        "autostart" => toggle_autostart(&state, &name).await,
        _ => return StatusCode::METHOD_NOT_ALLOWED.into_response(),
    };
    match result {
        Ok(body) => json_response(StatusCode::OK, body),
        Err(e) => error_response(StatusCode::BAD_REQUEST, &e),
    }
}

async fn toggle_autostart(state: &AppState, name: &str) -> Result<Value, String> {
    let mut cfg = state.manager.get(name).await?.config;
    cfg.auto_start = !cfg.auto_start;
    let value = cfg.auto_start;
    state.manager.update_service(cfg).await?;
    Ok(json!({"status": "ok", "auto_start": value}))
}

// ── websocket ──────────────────────────────────────────────────────────────

async fn ws_handler(State(state): State<AppState>, ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(move |socket| handle_event_ws(socket, state.manager))
}

/// 事件广播：每个连接订阅独立 receiver，收到事件后下发 JSON 文本。
async fn handle_event_ws(mut socket: WebSocket, manager: Manager) {
    let mut rx = manager.subscribe();
    loop {
        tokio::select! {
            result = rx.recv() => {
                match result {
                    Ok(ev) => {
                        let text = serde_json::to_string(&ev).unwrap_or_default();
                        if socket.send(Message::Text(text)).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}

async fn terminal_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(crate::terminal::handle_ws)
}
