//! 认证模块：与 Go 版行为一致。
//! WEB_PASSWORD 为空时免认证；否则登录发放 16 字节随机 token（24h 有效），
//! 支持从 Cookie / Authorization: Bearer / query 参数 token 中提取。

use crate::api::AppState;
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use rand::RngCore;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

const SESSION_TTL: Duration = Duration::from_secs(24 * 3600);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// 认证状态：密码 + token 会话表。可共享。
#[derive(Clone)]
pub struct AuthState {
    web_password: Option<String>,
    sessions: Arc<RwLock<HashMap<String, Instant>>>,
}

impl AuthState {
    pub fn new(password: Option<String>) -> Self {
        let password = password.filter(|s| !s.is_empty());
        let state = AuthState {
            web_password: password,
            sessions: Arc::new(RwLock::new(HashMap::new())),
        };
        state.spawn_cleanup();
        state
    }

    fn password_required(&self) -> bool {
        self.web_password.is_some()
    }

    fn generate_token() -> String {
        let mut bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut bytes);
        hex::encode(bytes)
    }

    fn token_from_request(req: &Request) -> String {
        // 1) Cookie: pm_token
        if let Some(cookie) = req.headers().get(header::COOKIE).and_then(|v| v.to_str().ok()) {
            for pair in cookie.split(';') {
                if let Some((k, v)) = pair.trim().split_once('=') {
                    if k == "pm_token" {
                        return v.to_string();
                    }
                }
            }
        }
        // 2) Authorization: Bearer <token>
        if let Some(auth) = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
        {
            if let Some(token) = auth.strip_prefix("Bearer ") {
                return token.to_string();
            }
        }
        // 3) query 参数 token
        if let Some(query) = req.uri().query() {
            for pair in query.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    if k == "token" {
                        return v.to_string();
                    }
                }
            }
        }
        String::new()
    }

    fn is_valid_token(&self, token: &str) -> bool {
        if token.is_empty() {
            return false;
        }
        let mut sessions = self.sessions.write().unwrap();
        match sessions.get(token) {
            Some(expiry) if Instant::now() < *expiry => true,
            Some(_) => {
                sessions.remove(token);
                false
            }
            None => false,
        }
    }

    fn spawn_cleanup(&self) {
        let sessions = self.sessions.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
            interval.tick().await; // 首次立即触发的 tick 跳过
            loop {
                interval.tick().await;
                let mut map = sessions.write().unwrap();
                let now = Instant::now();
                map.retain(|_, expiry| now < *expiry);
            }
        });
    }
}

/// 认证中间件：无密码时直接放行；否则校验 token。
pub async fn auth_middleware(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let auth = &state.auth;
    if !auth.password_required() {
        return next.run(req).await;
    }
    let token = AuthState::token_from_request(&req);
    if !auth.is_valid_token(&token) {
        let is_ws = req
            .headers()
            .get(header::UPGRADE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
        if is_ws {
            return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        }
        return error_response(StatusCode::UNAUTHORIZED, "unauthorized");
    }
    next.run(req).await
}

pub async fn login(State(state): State<AppState>, Json(body): Json<LoginRequest>) -> Response {
    let auth = &state.auth;
    let password = match &auth.web_password {
        None => {
            return json_response(StatusCode::OK, json!({"status": "ok", "token": "noauth"}))
        }
        Some(p) => p,
    };
    let ok: bool = body.password.as_bytes().ct_eq(password.as_bytes()).into();
    if !ok {
        return error_response(StatusCode::UNAUTHORIZED, "wrong password");
    }
    let token = AuthState::generate_token();
    auth.sessions
        .write()
        .unwrap()
        .insert(token.clone(), Instant::now() + SESSION_TTL);
    let mut resp = json_response(StatusCode::OK, json!({"status": "ok", "token": token}));
    let cookie = format!(
        "pm_token={}; Path=/; Max-Age={}; HttpOnly; SameSite=Lax",
        token,
        SESSION_TTL.as_secs()
    );
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, value);
    }
    resp
}

pub async fn logout(State(state): State<AppState>, req: Request) -> Response {
    let auth = &state.auth;
    let token = AuthState::token_from_request(&req);
    if !token.is_empty() {
        auth.sessions.write().unwrap().remove(&token);
    }
    let mut resp = json_response(StatusCode::OK, json!({"status": "ok"}));
    if let Ok(value) = HeaderValue::from_str("pm_token=; Path=/; Max-Age=0") {
        resp.headers_mut().insert(header::SET_COOKIE, value);
    }
    resp
}

pub async fn check(State(state): State<AppState>, req: Request) -> Response {
    let auth = &state.auth;
    if !auth.password_required() {
        return json_response(
            StatusCode::OK,
            json!({"authenticated": true, "required": false}),
        );
    }
    let token = AuthState::token_from_request(&req);
    json_response(
        StatusCode::OK,
        json!({
            "authenticated": auth.is_valid_token(&token),
            "required": true,
        }),
    )
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    #[serde(default)]
    pub password: String,
}

pub fn json_response(code: StatusCode, data: Value) -> Response {
    (code, Json(data)).into_response()
}

pub fn error_response(code: StatusCode, msg: &str) -> Response {
    json_response(code, json!({"error": msg}))
}
