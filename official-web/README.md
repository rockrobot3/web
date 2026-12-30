# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。

## 开发

```bash
npm install
npm run dev
```

## 构建

```bash
npm run build
```

构建产物输出至 `dist/`。部署链：推送 `main` → GitHub Actions（`deploy-official-web`）构建并通过 rsync 同步至服务器 `/var/www/official-web`，由 nginx 直出（HTTPS，域名 `rockrobot3.spharx.cn`）。

## 内容纪律

- 官网只展示产品本身（能力、部署方式、平台支持、开源入口）。
- 不出现内部工程细节：仓库名、模块名、CI 门禁、开发计划、内部路径等一律不入站。

## 结构

- `SiteHeader.vue`：站头与导航（含 GitHub 入口）。
- `SiteHero.vue`：首屏（产品定位 + 机器人视觉形象）。
- `FeatureGrid.vue`：六大产品能力。
- `DeploySection.vue`：跨芯片部署叙事（3 天换芯）。
- `PlatformSection.vue`：双平台支持（Linux SBC / ESP32）。
- `OpenSource.vue`：开源与下载入口。
- `SiteFooter.vue`：页脚。
