// SPDX-License-Identifier: Apache-2.0
//! mirror-serve 命令行入口：解析 --root/--listen，挂载镜像路由并启动 HTTP 服务。

use std::path::PathBuf;

struct Args {
    root: PathBuf,
    listen: String,
}

const USAGE: &str = "用法: mirror-serve --root <镜像根目录> --listen <addr:port>";

/// 显式求助走 stdout 退 0；误用走 stderr 退 2（与全仓工具同口径）。
fn parse_args() -> Result<Option<Args>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = parse_args_of(&args)?;
    if out.is_none() {
        println!("{USAGE}");
    }
    Ok(out)
}

fn parse_args_of(args: &[String]) -> Result<Option<Args>, String> {
    let mut root = None;
    let mut listen = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let slot = if arg == "--root" {
            &mut root
        } else if arg == "--listen" {
            &mut listen
        } else if (arg == "--help") | (arg == "-h") {
            return Ok(None);
        } else {
            return Err(format!("未知参数 {arg}"));
        };
        let Some(v) = args.get(i + 1) else {
            return Err(format!("{arg} 缺值"));
        };
        let v = v.trim();
        if v.is_empty() {
            return Err(format!("{arg} 缺值"));
        }
        if v.starts_with('-') {
            return Err(format!("{arg} 缺值：收到疑似开关的 {v}"));
        }
        *slot = Some(v.to_string());
        i += 2;
    }
    Ok(Some(Args {
        root: PathBuf::from(root.ok_or("缺少 --root")?),
        listen: listen.ok_or("缺少 --listen")?,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return Ok(()),
        Err(msg) => {
            eprintln!("{USAGE}");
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

#[cfg(test)]
mod tests {
    use super::parse_args_of;

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn args_gate() {
        let a = parse_args_of(&v(&["--root", "/srv/m", "--listen", "127.0.0.1:9"]))
            .unwrap()
            .unwrap();
        assert_eq!(a.root.to_string_lossy(), "/srv/m");
        assert_eq!(a.listen, "127.0.0.1:9");
        assert!(parse_args_of(&v(&["--help"])).unwrap().is_none());
        assert!(parse_args_of(&v(&["--root", "/srv/m"])).is_err());
        assert!(parse_args_of(&v(&["--root"])).is_err());
        assert!(parse_args_of(&v(&["--root", "--listen"])).is_err());
        assert!(parse_args_of(&v(&["--root", "/srv/m", "--listen", " "])).is_err());
        assert!(parse_args_of(&v(&["--bogus"])).is_err());
    }
}
