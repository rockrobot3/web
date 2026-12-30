// SPDX-License-Identifier: Apache-2.0
//! manager-api 集成测试：以真实 HTTP 服务验证探活、版本与 404 语义。

use std::net::SocketAddr;

async fn spawn() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = manager_api::router(manager_api::AppState::new());
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    addr
}

async fn get(addr: SocketAddr, path: &str) -> (u16, String) {
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    stream
        .write_all(format!("GET {path} HTTP/1.0\r\nHost: t\r\n\r\n").as_bytes())
        .await
        .unwrap();
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await.unwrap();
    let head_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .unwrap_or(buf.len());
    let status: u16 = std::str::from_utf8(&buf[..head_end])
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    (
        status,
        String::from_utf8_lossy(&buf[head_end..]).into_owned(),
    )
}

#[tokio::test]
async fn healthz_ok() {
    let addr = spawn().await;
    let (status, body) = get(addr, "/healthz").await;
    assert_eq!(status, 200);
    assert_eq!(body, "ok");
}

#[tokio::test]
async fn version_json_has_name_and_version() {
    let addr = spawn().await;
    let (status, body) = get(addr, "/api/v1/version").await;
    assert_eq!(status, 200);
    let info: serde_json::Value = serde_json::from_str(&body).expect("版本信息必须是合法 JSON");
    assert_eq!(info["name"], "server-manager");
    assert_eq!(info["version"], env!("CARGO_PKG_VERSION"));
    assert!(info["uptime_secs"].is_u64());
}

#[tokio::test]
async fn unknown_path_is_404() {
    let addr = spawn().await;
    let (status, _) = get(addr, "/api/v1/nope").await;
    assert_eq!(status, 404);
}
