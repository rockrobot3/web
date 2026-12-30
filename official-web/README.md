# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉采用黑、白、橙三色体系，强调阅读体验与产品交互。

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
- 排版：编辑式双栏章节标题（`SectionHeading.vue`），左标题右说明底对齐、统一分隔线，正文控制行宽提升阅读感。
- 动效：`src/directives/reveal.ts` 提供 `v-reveal` 滚动入场指令；全站遵循 `prefers-reduced-motion`。
- 响应式：断点 1020 / 980 / 900 / 680 / 520px，移动端单列、汉堡菜单、仪表式间距收紧。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动变白底、阅读进度条、导航段落高亮、移动端汉堡菜单。
- `HeroSection.vue`：深色首屏，标题/行动按钮/真实数据计数，背景光晕随鼠标视差移动。
- `RobotStage.vue`：机器人舞台，6 种表情（开心/好奇/聆听/思考/惊喜/眨眼）、视线跟随、头部倾斜、点击切换、表情按钮与气泡联动。
- `TickerBand.vue`：橙色跑马灯信息带。
- `CapabilitySection.vue`：六大能力 Bento 网格，鼠标聚光、语音闭环四阶段自动轮播与进度条。
- `ArchitectureSection.vue`：深色架构区，四项设计思想标签切换图示（机制/总线/分层/校验）。
- `DeploySection.vue`：跨芯片部署，滑动胶囊切换 Linux 单板机与 ESP32、板卡图示过渡、机型三步骤。
- `OpenSource.vue`：开源与下载入口。
- `SiteFooter.vue`：页脚。
