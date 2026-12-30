#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# web 仓库统一门禁入口：本地与 CI 共用，fail-closed，任何一步失败即整门失败。
# 步骤清单：①工作区卫生 ②Rust fmt ③Rust clippy ④Rust 测试 ⑤前端构建。
set -euo pipefail
set -o errtrace
cd "$(dirname "$0")/.."

repo_root="$(pwd)"
fail() { printf '[gate] FAIL %s\n' "$1" >&2; exit 1; }
log() { printf '[gate] %s\n' "$1"; }

# ① 工作区卫生：构建产物与依赖目录不得入库（依赖 .gitignore 兜底，此处只做入库扫描）
log "① 工作区卫生"
tracked_dirty="$(git -C "$repo_root" status --porcelain)"
if [ -n "$tracked_dirty" ]; then
  log "① 工作区存在未提交变更（门禁只读不修改，允许带脏工作区自检）"
fi
if git -C "$repo_root" ls-files | grep -Eq '(^|/)target/|(^|/)node_modules/|(^|/)dist/'; then
  fail "① 工作区卫生：构建产物或依赖目录被提交入库"
fi

# ②③④ 逐 Rust 工作区执行 fmt / clippy / test（无 Rust 工程则跳过对应步骤并记录）
rust_workspaces=""
for ws in mirror-release server-manager; do
  [ -f "$repo_root/$ws/Cargo.toml" ] && rust_workspaces="$rust_workspaces $ws"
done

if [ -n "$rust_workspaces" ]; then
  log "② Rust fmt:$rust_workspaces"
  for ws in $rust_workspaces; do
    (cd "$repo_root/$ws" && cargo fmt --all --check) || fail "② Rust fmt ($ws)"
  done

  log "③ Rust clippy:$rust_workspaces"
  for ws in $rust_workspaces; do
    (cd "$repo_root/$ws" && cargo clippy --all-targets --all-features -- -D warnings) \
      || fail "③ Rust clippy ($ws)"
  done

  log "④ Rust 测试:$rust_workspaces"
  for ws in $rust_workspaces; do
    (cd "$repo_root/$ws" && cargo test --all-features) || fail "④ Rust 测试 ($ws)"
  done
else
  log "②③④ 未发现 Rust 工程步骤，跳过"
fi

# ⑤ 前端构建：official-web 存在时执行全量构建（构建失败即红）
if [ -f "$repo_root/official-web/package.json" ]; then
  log "⑤ 前端构建 official-web"
  (cd "$repo_root/official-web" && npm ci --no-fund --no-audit && npm run build) \
    || fail "⑤ 前端构建 official-web"
else
  log "⑤ official-web 未就绪，跳过前端构建"
fi

log "门禁 PASS"
