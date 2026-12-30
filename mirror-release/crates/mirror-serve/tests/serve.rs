// SPDX-License-Identifier: Apache-2.0
//! mirror-serve 端到端集成测试：以真实 HTTP 服务验证分发协议语义（200/404/405、HEAD、Content-Length）。

use std::net::SocketAddr;
use std::path::PathBuf;

async fn spawn(root: PathBuf) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = mirror_serve::router(root);
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    addr
}

/// 以 HTTP/1.0 短连接发起请求，返回 (状态码, 完整响应)。
async fn raw_request(addr: SocketAddr, request: &str) -> (u16, Vec<u8>) {
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    stream.write_all(request.as_bytes()).await.unwrap();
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
    (status, buf)
}

fn req(method: &str, path: &str) -> String {
    format!("{method} {path} HTTP/1.0\r\nHost: t\r\n\r\n")
}

async fn stage_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("mirror-e2e-{tag}-{}", std::process::id()));
    tokio::fs::create_dir_all(&root).await.unwrap();
    tokio::fs::write(root.join("index.toml"), b"[channel]\nname = \"stable\"\n")
        .await
        .unwrap();
    root
}

#[tokio::test]
async fn health_and_artifact_and_not_found() {
    let root = stage_root("ok").await;
    let addr = spawn(root.clone()).await;

    let (status, body) = raw_request(addr, &req("GET", "/healthz")).await;
    assert_eq!(status, 200);
    assert!(body.ends_with(b"ok"));

    let (status, body) = raw_request(addr, &req("GET", "/index.toml")).await;
    assert_eq!(status, 200);
    let text = String::from_utf8_lossy(&body).to_lowercase();
    assert!(text.contains("[channel]"));
    assert!(text.contains("content-type: text/plain"));

    let (status, _) = raw_request(addr, &req("GET", "/missing.bin")).await;
    assert_eq!(status, 404);

    let (status, _) = raw_request(addr, &req("GET", "/../escape.txt")).await;
    assert_eq!(status, 404);

    tokio::fs::remove_dir_all(&root).await.unwrap();
}

#[tokio::test]
async fn head_returns_headers_without_body() {
    let root = stage_root("head").await;
    let addr = spawn(root.clone()).await;
    let (status, body) = raw_request(addr, &req("HEAD", "/index.toml")).await;
    assert_eq!(status, 200);
    let text = String::from_utf8_lossy(&body).to_lowercase();
    assert!(
        text.contains("content-length: 26"),
        "响应缺少内容长度: {text}"
    );
    let head_end = body.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    assert_eq!(body.len(), head_end, "HEAD 响应不得携带实体");
    tokio::fs::remove_dir_all(&root).await.unwrap();
}

#[tokio::test]
async fn directory_and_method_mismatch_fail_closed() {
    let root = stage_root("dir").await;
    tokio::fs::create_dir_all(root.join("stable"))
        .await
        .unwrap();
    let addr = spawn(root.clone()).await;

    let (status, _) = raw_request(addr, &req("GET", "/stable")).await;
    assert_eq!(status, 404);

    let (status, _) = raw_request(addr, &req("POST", "/index.toml")).await;
    assert_eq!(status, 405);

    tokio::fs::remove_dir_all(&root).await.unwrap();
}
