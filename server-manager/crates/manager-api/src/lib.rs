// SPDX-License-Identifier: Apache-2.0
//! 服务器管理台 API 核心：路由装配、服务状态与版本信息。
//! 骨架批次仅承载探活与版本事实；制品入库/渠道发布/索引签名随后续批次落地。

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use std::time::Instant;

#[derive(Clone)]
pub struct AppState {
    started: Instant,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Serialize)]
pub struct VersionInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub uptime_secs: u64,
}

pub async fn healthz() -> &'static str {
    "ok"
}

pub async fn version(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Json<VersionInfo> {
    Json(VersionInfo {
        name: "server-manager",
        version: env!("CARGO_PKG_VERSION"),
        uptime_secs: state.started.elapsed().as_secs(),
    })
}

async fn not_found() -> (axum::http::StatusCode, &'static str) {
    (axum::http::StatusCode::NOT_FOUND, "not found")
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/api/v1/version", get(version))
        .fallback(not_found)
        .with_state(state)
}
