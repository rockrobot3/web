// SPDX-License-Identifier: Apache-2.0
//! manager-api 命令行入口：解析 --listen，启动管理台 HTTP 服务。

struct Args {
    listen: String,
}

fn parse_args() -> Result<Args, String> {
    let mut listen = None;
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--listen" => listen = Some(it.next().ok_or("--listen 缺值")?),
            _ => return Err(format!("未知参数 {arg}")),
        }
    }
    Ok(Args {
        listen: listen.ok_or("缺少 --listen")?,
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("用法: manager-api --listen <addr:port>");
            eprintln!("错误: {msg}");
            std::process::exit(2);
        }
    };
    let listener = tokio::net::TcpListener::bind(&args.listen)
        .await
        .map_err(|e| format!("监听 {} 失败: {e}", args.listen))?;
    println!("manager-api 就绪 listen={}", args.listen);
    axum::serve(listener, manager_api::router(manager_api::AppState::new()))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
