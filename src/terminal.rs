//! Web Shell：每个 WebSocket 连接启动一个 /bin/sh 会话。
//! 与 Go 版协议一致：客户端发 input/resize，服务端回 output/error/exit。
//!
//! 输出读取用「按字节块 + UTF-8 安全边界」而非按行：
//! 按行读取会吞掉没有换行的输出（如 printf、交互式程序提示符），
//! 且进程退出与输出读取存在竞态，短命令的输出可能在 exit 之后被丢弃。
//! 这里改为：stdout/stderr 各自的读取任务在 EOF 后发 EOF 信号，
//! 主循环收齐所有 EOF（即所有输出已推送）后才发送 exit。

use axum::extract::ws::{Message, WebSocket};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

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

/// 输出流事件：Some(字节) 为数据，None 表示该流 EOF。
type StreamEvent = Option<Vec<u8>>;

/// 启动一个任务读取输出流：按字节块读取、保证 UTF-8 完整边界后推送，
/// 流结束（EOF）时发送 None 信号。
fn spawn_reader<R>(mut reader: R, tx: mpsc::Sender<StreamEvent>)
where
    R: AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut buf = [0u8; 8192];
        // 跨读取块的 UTF-8 残留字节（末尾可能被截断的多字节字符）。
        let mut pending: Vec<u8> = Vec::new();
        loop {
            match reader.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    pending.extend_from_slice(&buf[..n]);
                    // 只发送「完整 UTF-8」前缀，不足的尾巴留到下一块。
                    match std::str::from_utf8(&pending) {
                        Ok(_) => {
                            if !pending.is_empty()
                                && tx.send(Some(std::mem::take(&mut pending))).await.is_err()
                            {
                                break;
                            }
                        }
                        Err(e) => {
                            let valid = e.valid_up_to();
                            if valid > 0 {
                                let head = pending.drain(..valid).collect::<Vec<u8>>();
                                if tx.send(Some(head)).await.is_err() {
                                    break;
                                }
                            }
                            if e.error_len().is_some() {
                                // 真非法字节，无法靠拼接修复：丢弃一个字节避免死等。
                                if !pending.is_empty() {
                                    pending.remove(0);
                                }
                            }
                            // error_len()==None 表示尾部截断，保留 pending 等待下一块。
                        }
                    }
                }
            }
        }
        if !pending.is_empty() {
            let _ = tx.send(Some(pending)).await; // EOF 时残留尽力送出
        }
        // 该流 EOF 信号：数据已全部推送完毕。
        let _ = tx.send(None).await;
    });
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

    // 输出流数量：用于判断何时所有流都 EOF。
    let stream_count = usize::from(stdout.is_some()) + usize::from(stderr.is_some());

    // 所有流汇聚到单通道，由主循环串行写 socket，避免并发写冲突。
    let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);
    if let Some(reader) = stdout {
        spawn_reader(reader, tx.clone());
    }
    if let Some(reader) = stderr {
        spawn_reader(reader, tx.clone());
    }
    drop(tx);

    // 子进程退出状态，仅用于 exit 消息内容，不参与循环退出判定。
    let (exit_tx, exit_rx) = tokio::sync::oneshot::channel::<String>();
    tokio::spawn(async move {
        let msg = match child.wait().await {
            Ok(status) => format!("Process exited: {}", status),
            Err(e) => format!("Process exited: {}", e),
        };
        let _ = exit_tx.send(msg);
    });

    let mut eof_count = 0usize;
    loop {
        tokio::select! {
            event = rx.recv() => {
                match event {
                    Some(Some(bytes)) => {
                        let data = String::from_utf8_lossy(&bytes).to_string();
                        let text = encode_message("output", &data);
                        if send_text(&mut socket, &text).await.is_err() {
                            break;
                        }
                    }
                    Some(None) => {
                        eof_count += 1;
                        // 所有输出流 EOF：数据已全部推送，此时才发 exit。
                        if eof_count >= stream_count {
                            let msg = exit_rx.await.unwrap_or_else(|_| "Process exited".to_string());
                            let _ = send_text(&mut socket, &encode_message("exit", &msg)).await;
                            break;
                        }
                    }
                    None => break, // 通道关闭
                }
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
