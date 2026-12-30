# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉采用黑、白、橙三色体系，强调产品体验与交互。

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

- 官网只展示产品本身（能力、架构思想、部署方式、平台支持、开源入口）。
- 不出现内部工程细节：仓库名、模块名、CI 门禁、开发计划、内部路径等一律不入站。

## 设计系统

- 色彩：黑 `#0a0a0c` / 白 `#ffffff` / 橙 `#ff6a1a`，变量集中在 `src/style.css`。
- 动效：`src/directives/reveal.ts` 提供 `v-reveal` 滚动入场指令，遵循 `prefers-reduced-motion`。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动变白底、滚动进度条、导航段落高亮、移动端汉堡菜单。
- `HeroSection.vue`：深色首屏，视线跟随/可点击的机器人形象、气泡轮播、真实数据计数动画。
- `CapabilitySection.vue`：六大能力 Bento 网格，语音闭环四阶段交互轮播卡。
- `ArchitectureSection.vue`：深色架构区，四项设计思想标签切换对应图示（机制/总线/分层/校验）。
- `DeploySection.vue`：跨芯片部署，Linux 单板机与 ESP32 平台切换器、机型三步骤。
- `OpenSource.vue`：开源与下载入口。
- `SiteFooter.vue`：页脚。
