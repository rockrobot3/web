# rockrobot3 web

rockrobot3 的 Web 侧独立仓库：官网、制品镜像源与服务器管理台。

## 仓库构成

| 目录 | 工程 | 形态 | 职责 |
|---|---|---|---|
| `official-web/` | 官网 | Vue 3 + Vite + TypeScript | rockrobot3 官方站点 |
| `mirror-release/` | 制品镜像源 | Rust HTTP 服务 | 严格按分发协议（200-only、签名索引、sha256）对外提供制品，用于制品客户端的真实端到端验证 |
| `server-manager/` | 服务器管理台 | Rust Web（API + 前端） | 更新服务器的制品入库、渠道发布、索引签名与状态巡检 |

## 工程纪律

- Rust 为绝对核心，边开发边测试；严禁桩函数、桩实现与演示性功能。
- 门禁 fail-closed：本地与 CI 共用 `ci/check.sh`，任何一步失败即整门失败。
- 文件头注释遵循 Linux 社区规范（SPDX 标识 + 中文职责说明）；代码区内非必要不注释。
- 问题修复必须找到根本原因系统性解决，禁止打补丁式修复。

## 门禁

```bash
bash ci/check.sh
```

## 许可

Apache-2.0
