# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉采用黑、白、橙三色体系，极简、居中、少字。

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

- 官网只展示产品本身，文案保持极简：一句标题 + 一句说明。
- 不出现内部工程细节：仓库名、模块名、CI 门禁、开发计划、内部路径等一律不入站。

## 设计系统

- 色彩：黑 `#0a0a0c` / 白 `#ffffff` / 橙 `#ff6a1a`，变量集中在 `src/style.css`。
- 排版：所有章节使用统一居中标题（`.sec-head`：橙色小标签 + 大标题 + 一句副标题），全站采用流式网格布局，杜绝绝对定位叠压内容。
- 动效：`v-reveal` 滚动入场；遵循 `prefers-reduced-motion`。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动变白底、阅读进度条、导航高亮、移动端汉堡菜单。
- `HeroSection.vue`：深色首屏，大标题、双按钮、四项数据、背景光晕视差。
- `RobotStage.vue`：机器人舞台，6 种表情（开心/好奇/聆听/思考/惊喜/眨眼）、视线跟随、点击切换、气泡与表情按钮联动。
- `CapabilitySection.vue`：六项能力，3×2 等高等宽卡片。
- `ArchitectureSection.vue`：四项架构原则，深色 2×2 大字网格。
- `DeploySection.vue`：跨芯片部署，滑动胶囊切换 Linux 与 ESP32、板卡图示、三步流程。
- `OpenSource.vue`：开源与下载入口。
- `SiteFooter.vue`：极简页脚。
