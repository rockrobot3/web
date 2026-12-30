# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉为深空暗色 + 橙色流光的极简风格（参考月之暗面官网），以极少量元素、大字号与克制动效呈现产品。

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

- 色彩：深空黑 `#050506` / 玻璃白 / 主题橙 `#ff6a1a`，变量集中在 `src/style.css`。
- 氛围：橙色极光光晕（鼠标视差）+ 中央光柱 + Canvas 暖色粒子（`AuroraCanvas.vue`）+ 胶片颗粒。
- 动效：`v-reveal` 滚动入场、卡片悬停聚光、架构蓝图数据流脉冲、章节切换过渡、阅读进度条；遵循 `prefers-reduced-motion`。
- 布局：流式网格与弹性容器，无绝对定位叠压内容；`overflow-x: clip` 保证无横向滚动。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动毛玻璃、阅读进度条、导航高亮、移动端菜单。
- `HeroSection.vue`：居中英雄区，超大渐层标题、光柱与粒子背景、机器人舞台、极简数据行。
- `AuroraCanvas.vue`：Canvas 暖色粒子场，鼠标视差。
- `RobotStage.vue`：机器人舞台，6 种表情（开心/好奇/聆听/思考/惊喜/眨眼）、视线跟随、点击切换、气泡联动、极简文字表情栏。
- `CapabilitySection.vue`：六项能力，发丝线分隔的 3×2 极简网格 + 语音波形。
- `ArchitectureSection.vue`：分层架构蓝图设计图（模块层 / 底座层事件总线 / 承载层 + 启动前校验纵轨），含流动光点与悬浮高亮。
- `DeploySection.vue`：跨芯片部署，胶囊切换 Linux / ESP32、板卡图示、极简三步骤。
- `OpenSource.vue`：开源 CTA 与单条三段式入口条。
- `SiteFooter.vue`：极简页脚。
