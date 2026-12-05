//! Web Shell：每个 WebSocket 连接启动一个 /bin/sh 会话。
//! 与 Go 版协议一致：客户端发 input/resize，服务端回 output/error/exit。

use axum::extract::ws::{Message, WebSocket};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};

#[derive(Debug, Serialize, Deserialize)]
struct ShellMessage {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cols: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u16>,
}

/// 处理终端 WebSocket 连接。
pub async fn handle_ws(mut socket: WebSocket) {
    let mut cmd = Command::new("/bin/sh");
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child: Child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = send_text(
                &mut socket,
                &encode_message("error", &format!("failed to start shell: {}", e)),
            )
            .await;
            return;
        }
    };

    let mut stdin = match child.stdin.take() {
        Some(s) => s,
        None => return,
    };
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    // 子进程输出汇聚到单一通道，避免多个任务同时写 socket。
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(64);
    if let Some(out) = stdout {
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(out).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if tx.send(line).await.is_err() {
                    break;
                }
            }
        });
    }
    if let Some(err) = stderr {
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(err).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if tx.send(line).await.is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);

    // 子进程退出通知。
    let (exit_tx, exit_rx) = tokio::sync::oneshot::channel::<String>();
    tokio::spawn(async move {
        let msg = match child.wait().await {
            Ok(status) => format!("Process exited: {}", status),
            Err(e) => format!("Process exited: {}", e),
        };
        let _ = exit_tx.send(msg);
    });
    let mut exit_rx = exit_rx;

    loop {
        tokio::select! {
            Some(line) = rx.recv() => {
                let text = encode_message("output", &format!("{}\n", line));
                if send_text(&mut socket, &text).await.is_err() {
                    break;
                }
            }
            result = &mut exit_rx => {
                let msg = result.unwrap_or_else(|_| "Process exited".to_string());
                let _ = send_text(&mut socket, &encode_message("exit", &msg)).await;
                break;
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        let parsed: ShellMessage = match serde_json::from_str(&text) {
                            Ok(p) => p,
                            Err(_) => continue,
                        };
                        match parsed.kind.as_str() {
                            "input" => {
                                if let Err(e) = stdin.write_all(parsed.data.as_bytes()).await {
                                    let _ = send_text(
                                        &mut socket,
                                        &encode_message("error", &format!("stdin write failed: {}", e)),
                                    ).await;
                                } else {
                                    let _ = stdin.flush().await;
                                }
                            }
                            "ping" => {
                                let _ = send_text(&mut socket, &encode_message("pong", "")).await;
                            }
                            _ => {}
                        }
                    }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}

fn encode_message(kind: &str, data: &str) -> String {
    let msg = ShellMessage {
        kind: kind.to_string(),
        data: data.to_string(),
        cols: None,
        rows: None,
    };
    serde_json::to_string(&msg).unwrap_or_else(|_| "{}".to_string())
}

async fn send_text(socket: &mut WebSocket, text: &str) -> Result<(), ()> {
    socket
        .send(Message::Text(text.to_string()))
        .await
        .map_err(|_| ())
}
