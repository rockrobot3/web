# mirror-release

制品镜像源：严格按分发协议对外提供制品的 HTTP 服务，用于制品客户端（设备端更新器）的真实端到端验证。

## 协议硬约束（fail-closed）

- 文件请求只返回 `200` 或 `404`，**禁止 3xx 重定向**（设备客户端拒绝一切重定向）。
- 路径越界（`..`、绝对路径、符号链接逃逸）一律 `404`，不做目录列举。
- `HEAD` 与 `GET` 同语义；显式携带 `Content-Length` 与按扩展名映射的 `Content-Type`。
- 探活端点 `GET /healthz` 返回 `200 ok`。

## 使用

```bash
cargo run -p mirror-serve -- --root ./release-root --listen 0.0.0.0:8080
```

## 测试

```bash
cargo test
```
