// SPDX-License-Identifier: Apache-2.0
//! manager-api 命令行入口：解析 --listen，启动管理台 HTTP 服务。

struct Args {
    listen: String,
}

const USAGE: &str = "用法: manager-api --listen <addr:port>";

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
    let mut listen = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(None),
            "--listen" => listen = Some(rr3_listen_val(it.next())?),
            other => return Err(format!("未知参数 {other}")),
        }
    }
    let Some(listen) = listen else {
        return Err("缺少 --listen".to_string());
    };
    Ok(Some(Args { listen }))
}

fn rr3_listen_val(v: Option<&String>) -> Result<String, String> {
    let raw = v.map(|s| s.trim()).unwrap_or("");
    if raw.is_empty() {
        return Err("--listen 缺值".to_string());
    }
    if raw.starts_with('-') {
        return Err(format!("--listen 缺值：收到疑似开关的 {raw}"));
    }
    Ok(raw.to_string())
}

fn rr3_args() -> Args {
    match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => std::process::exit(0),
        Err(msg) => {
            eprintln!("{USAGE}");
            eprintln!("错误: {msg}");
            std::process::exit(2);
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = rr3_args();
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

#[cfg(test)]
mod tests {
    use super::parse_args_of;

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn args_gate() {
        assert_eq!(
            parse_args_of(&v(&["--listen", "127.0.0.1:9"]))
                .unwrap()
                .unwrap()
                .listen,
            "127.0.0.1:9"
        );
        assert!(parse_args_of(&v(&["--help"])).unwrap().is_none());
        assert!(parse_args_of(&v(&[])).is_err());
        assert!(parse_args_of(&v(&["--listen"])).is_err());
        assert!(parse_args_of(&v(&["--listen", "--help"])).is_err());
        assert!(parse_args_of(&v(&["--listen", " "])).is_err());
        assert!(parse_args_of(&v(&["--bogus"])).is_err());
    }
}
