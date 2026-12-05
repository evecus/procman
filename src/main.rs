//! ProcMan — Web 进程管理器（Rust 版）。
//!
//! 运行参数（优先级：命令行 > 环境变量 > 默认值）：
//!   -d,  --data <目录>       服务配置目录（env: PROCMAN_DATA，默认 /data/services）
//!   -p,  --addr <地址>       监听地址（env: PROCMAN_ADDR，默认 :8080）
//!   -password <密码>         登录密码（env: WEB_PASSWORD，默认空=免认证）
//!   -h,  --help              显示帮助

mod api;
mod auth;
mod manager;
mod model;
mod terminal;
mod web_content;

use crate::auth::AuthState;
use crate::manager::Manager;
use std::path::PathBuf;

/// 解析后的运行参数。
struct Cli {
    data_dir: PathBuf,
    addr: String,
    password: Option<String>,
}

fn print_usage() {
    eprintln!(
        "用法: procman [选项]\n\n\
         \x20 -d, --data <目录>     服务配置目录 (env PROCMAN_DATA, 默认 /data/services)\n\
         \x20 -p, --addr <地址>     监听地址 (env PROCMAN_ADDR, 默认 :8080)\n\
         \x20 -password <密码>      登录密码 (env WEB_PASSWORD, 默认空=免认证)\n\
         \x20 -h, --help            显示帮助"
    );
}

/// 手写参数解析：仅 3 个参数，无需引入 clap。支持 `-x value` 与 `-x=value` 两种形式。
fn parse_args() -> Cli {
    let mut data_dir: Option<String> = None;
    let mut addr: Option<String> = None;
    let mut password: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (key, inline) = match arg.split_once('=') {
            Some((k, v)) => (k, Some(v.to_string())),
            None => (arg.as_str(), None),
        };
        match key {
            "-h" | "--help" => {
                print_usage();
                std::process::exit(0);
            }
            "-d" | "--data" | "-p" | "--addr" | "-password" => {
                let value = match inline {
                    Some(v) => v,
                    None => match args.next() {
                        Some(v) => v,
                        None => {
                            eprintln!("参数 {} 缺少值", key);
                            print_usage();
                            std::process::exit(2);
                        }
                    },
                };
                match key {
                    "-d" | "--data" => data_dir = Some(value),
                    "-p" | "--addr" => addr = Some(value),
                    _ => password = Some(value),
                }
            }
            _ => {
                eprintln!("未知参数: {}", arg);
                print_usage();
                std::process::exit(2);
            }
        }
    }

    // 命令行 > 环境变量 > 默认值
    let data_dir = data_dir
        .or_else(|| std::env::var("PROCMAN_DATA").ok())
        .unwrap_or_else(|| "/data/services".to_string());
    let addr = addr
        .or_else(|| std::env::var("PROCMAN_ADDR").ok())
        .unwrap_or_else(|| ":8080".to_string());
    let password = password.or_else(|| std::env::var("WEB_PASSWORD").ok());

    Cli {
        data_dir: PathBuf::from(data_dir),
        addr,
        password,
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let cli = parse_args();

    let manager = match Manager::new(cli.data_dir).await {
        Ok(m) => m,
        Err(e) => {
            eprintln!("init manager: {}", e);
            std::process::exit(1);
        }
    };
    let auth = AuthState::new(cli.password);

    let app = api::build_router(manager, auth);

    // musl 静态链接下 getaddrinfo 不接受空主机名（":8080" 会报 Name does not resolve），
    // 需显式补成通配地址，与 Go 版 http.ListenAndServe(":8080") 行为对齐。
    let bind_addr = if cli.addr.starts_with(':') {
        format!("0.0.0.0{}", cli.addr)
    } else {
        cli.addr.clone()
    };
    let listener = match tokio::net::TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("bind {}: {}", bind_addr, e);
            std::process::exit(1);
        }
    };
    tracing::info!("Starting server on {}", bind_addr);
    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("server: {}", e);
        std::process::exit(1);
    }
}
