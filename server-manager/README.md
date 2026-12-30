# server-manager

服务器管理台：管理更新服务器的制品入库、渠道发布、索引签名与状态巡检。形态为 Rust Web 管理台（API 后端 + 浏览器前端）。

## 当前批次（工程骨架）

- `crates/manager-api`：管理台 API 后端（axum）。
  - `GET /healthz`：探活。
  - `GET /api/v1/version`：服务名、版本与运行时长（JSON）。
- 前端管理页面随下一批次落地；不设桩实现、不放演示功能。

## 规划中的能力（后续批次，按依赖顺序）

1. 制品入库：接收制品与 sha256 对账，原子落位。
2. 渠道发布：stable/edge 渠道管理，发布须双面（AtomGit/GitHub Release）回执齐全才可放行索引更新。
3. 索引签名：Ed25519 签名索引生成与串号单调递增。
4. 状态巡检：三面（github.io/双 Release）URL 200 校验与配额预检。

## 使用

```bash
cargo run -p manager-api -- --listen 0.0.0.0:8090
```

## 测试

```bash
cargo test
```
