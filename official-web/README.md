# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉为深空暗色 + 橙色流光的极简风格（参考月之暗面官网），全站以动效与交互体验为核心。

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

- 色彩：深空黑 `#050506` / 玻璃白 / 主题橙 `#ff6a1a` + 渐变橙，变量集中在 `src/style.css`。
- 背景：极光光晕（鼠标视差）+ Canvas 粒子（`AuroraCanvas.vue`）+ 网格遮罩 + 胶片颗粒。
- 动效：`v-reveal` 滚动入场、逐段 stagger、卡片鼠标聚光、按钮悬浮、章节切换过渡、阅读进度条；遵循 `prefers-reduced-motion`。
- 布局：流式网格 + 弹性容器，无绝对定位叠压内容；`overflow-x: clip` 保证无横向滚动。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动毛玻璃、阅读进度条、导航高亮、移动端菜单。
- `HeroSection.vue`：居中英雄区，大标题渐层文字、极光与粒子背景、机器人舞台（悬浮能力标签）、统计玻璃条。
- `AuroraCanvas.vue`：Canvas 暖色粒子场，鼠标视差。
- `RobotStage.vue`：机器人舞台，6 种表情（开心/好奇/聆听/思考/惊喜/眨眼）、视线跟随、点击切换、气泡联动。
- `CapabilitySection.vue`：语音闭环交互面板 + 六项能力玻璃卡片（聚光悬停）。
- `ArchitectureSection.vue`：四项架构原则标签切换与对应动效图示。
- `DeploySection.vue`：跨芯片部署，胶囊切换 Linux / ESP32、板卡图示、三步流程。
- `OpenSource.vue`：开源 CTA 与三张入口卡片。
- `SiteFooter.vue`：极简页脚。
