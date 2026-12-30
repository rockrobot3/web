// SPDX-License-Identifier: Apache-2.0
//! 制品镜像源核心：路径守卫、内容类型映射与 HTTP 路由装配。
//! 分发协议硬约束：文件一律 200 或 404，禁止 3xx；越界路径一律 404。

use axum::body::Body;
use axum::extract::{Path as PathArg, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use std::path::{Path, PathBuf};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

/// 将请求路径解析为根目录内的真实文件路径；越界、缺省、目录一律 None。
pub fn resolve_within(root: &Path, raw: &str) -> Option<PathBuf> {
    if raw.is_empty()
        || raw.contains('\\')
        || raw.contains('\0')
        || (raw.contains('/') && raw.starts_with('/'))
    {
        return None;
    }
    if raw.split('/').any(|seg| seg == ".." || seg.is_empty()) {
        return None;
    }
    let joined = root.join(raw);
    let resolved = joined.canonicalize().ok()?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return None;
    }
    Some(resolved)
}

/// 按扩展名映射内容类型；未知扩展名按二进制流处理。
pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("toml") => "text/plain; charset=utf-8",
        Some("txt") | Some("sha256") | Some("sig") => "text/plain; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

async fn artifact(State(root): State<PathBuf>, PathArg(raw): PathArg<String>) -> impl IntoResponse {
    let Some(path) = resolve_within(&root, &raw) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(meta) = tokio::fs::metadata(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(file) = File::open(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut resp = (StatusCode::OK, Body::from_stream(ReaderStream::new(file))).into_response();
    if let Ok(v) = HeaderValue::from_str(content_type(&path)) {
        resp.headers_mut().insert(header::CONTENT_TYPE, v);
    }
    resp.headers_mut()
        .insert(header::CONTENT_LENGTH, HeaderValue::from(meta.len()));
    resp
}

async fn healthz() -> &'static str {
    "ok"
}

async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

pub fn router(root: PathBuf) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/{*path}", get(artifact))
        .fallback(not_found)
        .with_state(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn stage(tag: &str) -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!("mirror-test-{tag}-{}", std::process::id()));
        let root = base.join("root");
        fs::create_dir_all(&root).unwrap();
        (base, root)
    }

    #[test]
    fn resolves_existing_file() {
        let (base, root) = stage("ok");
        fs::create_dir_all(root.join("stable")).unwrap();
        fs::write(root.join("stable/index.toml"), b"[channel]").unwrap();
        let got = resolve_within(&root, "stable/index.toml").unwrap();
        assert_eq!(got.file_name().unwrap(), "index.toml");
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn rejects_traversal_and_missing() {
        let (base, root) = stage("traversal");
        fs::write(base.join("outside.txt"), b"x").unwrap();
        assert!(resolve_within(&root, "../outside.txt").is_none());
        assert!(resolve_within(&root, "a/../outside.txt").is_none());
        assert!(resolve_within(&root, "missing.bin").is_none());
        assert!(resolve_within(&root, "/abs").is_none());
        assert!(resolve_within(&root, "").is_none());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn rejects_directory_and_symlink_escape() {
        let (base, root) = stage("symlink");
        fs::create_dir_all(root.join("dir")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(base.join("dir"), root.join("escape")).unwrap();
        assert!(resolve_within(&root, "dir").is_none());
        assert!(resolve_within(&root, "escape").is_none());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn maps_content_types() {
        assert_eq!(
            content_type(Path::new("x/index.toml")),
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            content_type(Path::new("x/firmware.bin")),
            "application/octet-stream"
        );
        assert_eq!(content_type(Path::new("x/list.json")), "application/json");
    }
}
