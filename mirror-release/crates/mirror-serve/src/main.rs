// SPDX-License-Identifier: Apache-2.0
//! mirror-serve 命令行入口：解析 --root/--listen，挂载镜像路由并启动 HTTP 服务。

use std::path::PathBuf;

struct Args {
    root: PathBuf,
    listen: String,
}

fn parse_args() -> Result<Args, String> {
    let mut root = None;
    let mut listen = None;
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let slot = if arg == "--root" {
            &mut root
        } else if arg == "--listen" {
            &mut listen
        } else {
            return Err(format!("未知参数 {arg}"));
        };
        *slot = Some(it.next().ok_or_else(|| format!("{arg} 缺值"))?);
    }
    Ok(Args {
        root: PathBuf::from(root.ok_or("缺少 --root")?),
        listen: listen.ok_or("缺少 --listen")?,
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("用法: mirror-serve --root <镜像根目录> --listen <addr:port>");
            eprintln!("错误: {msg}");
            std::process::exit(2);
        }
    };
    let root = args
        .root
        .canonicalize()
        .map_err(|e| format!("镜像根目录不可达 {}: {e}", args.root.display()))?;
    let listener = tokio::net::TcpListener::bind(&args.listen)
        .await
        .map_err(|e| format!("监听 {} 失败: {e}", args.listen))?;
    println!(
        "mirror-serve 就绪 root={} listen={}",
        root.display(),
        args.listen
    );
    axum::serve(listener, mirror_serve::router(root))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
