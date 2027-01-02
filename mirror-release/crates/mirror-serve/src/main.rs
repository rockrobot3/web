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
    let (mut root, mut listen) = (None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let flag = arg.as_str();
        if (flag == "--help") | (flag == "-h") {
            return Ok(None);
        }
        let value = rr3_arg_val(flag, it.next())?;
        match flag {
            "--root" => root = Some(value),
            "--listen" => listen = Some(value),
            _ => return Err(format!("未知参数 {flag}")),
        }
    }
    rr3_args_build(root, listen)
}

fn rr3_args_build(root: Option<String>, listen: Option<String>) -> Result<Option<Args>, String> {
    let root = root.ok_or("缺少 --root")?;
    let listen = listen.ok_or("缺少 --listen")?;
    Ok(Some(Args {
        root: PathBuf::from(root),
        listen,
    }))
}

fn rr3_arg_val(arg: &str, v: Option<&String>) -> Result<String, String> {
    let Some(raw) = v.map(|s| s.trim()) else {
        return Err(format!("{arg} 缺值"));
    };
    if raw.is_empty() {
        return Err(format!("{arg} 缺值"));
    }
    if raw.starts_with('-') {
        return Err(format!("{arg} 缺值：收到疑似开关的 {raw}"));
    }
    Ok(raw.to_string())
}

fn rr3_cli() -> Option<Args> {
    match parse_args() {
        Ok(out) => out,
        Err(msg) => {
            eprintln!("{USAGE}");
            eprintln!("错误: {msg}");
            std::process::exit(2);
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(args) = rr3_cli() else {
        return Ok(());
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
