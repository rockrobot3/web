# official-web

洛克三号（Rockrobot 3）官方站点：Vue 3 + TypeScript + Vite，纯静态产物。视觉为深空暗色 + 橙色流动光带的极简风格，以极少量元素与克制动效呈现产品。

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

- 官网只展示产品本身，文案保持极简。
- 不出现内部工程细节：仓库名、模块名、CI 门禁、开发计划、内部路径等一律不入站。

## 设计系统

- 色彩：深空黑 `#050506` / 玻璃白 / 主题橙 `#ff6a1a`，变量集中在 `src/style.css`。
- 首屏背景：`HeroBackdrop.vue` 以低分辨率光场绘制多组大尺度柔光（暖橙主光、琥珀、余烬与微紫冷光）再平滑放大，叠加二极管点阵的斜向扫描与随机指示闪烁；缓慢呼吸漂移并随鼠标轻微位移，随滚动淡出，不使用漂移粒子或线条。
- 动效：`v-reveal` 预触发滚动入场（提前 120px 触发，避免信息缺失），支持 `prefers-reduced-motion`。
- 布局：流式网格与弹性容器，无绝对定位叠压内容；`overflow-x: clip` 保证无横向滚动；字号按视口 clamp 适配多端。

## 结构

- `SiteHeader.vue`：固定顶栏，滚动毛玻璃、阅读进度条、导航高亮、移动端菜单。
- `HeroSection.vue`：极简英雄区，大标题、一句说明、滚动视差与悬浮机器人舞台。
- `HeroBackdrop.vue`：平滑流动的柔光场背景，随鼠标与滚动变化。
- `RobotStage.vue`：白色线条方框 + 白色硬核 LED 双眼的意象化机器人（无天线、无耳朵、无底座细节），6 种几何眼神自动轮播、视线跟随鼠标。
- `CapabilitySection.vue`：六项能力，发丝线分隔的 3×2 极简网格 + 语音波形 + 鼠标聚光。
- `ArchitectureSection.vue`：分层架构蓝图设计图（模块层 / 底座层事件总线 / 承载层 + 启动前校验纵轨），含流动光点与悬浮高亮。
- `BoardDiagram.vue`：高精度 Linux 单板机与 ESP32 板卡 SVG 设计图（SoC 引脚/内存/电感电容/FPC/接口/过孔/走线/屏蔽罩/PCB 蛇形天线）。
- `DeploySection.vue`：跨芯片部署，胶囊切换 Linux / ESP32、板卡图示、极简三步骤与「0 行代码改动」徽标。
- `OpenSource.vue`：单条三段式开源入口条。
- `SiteFooter.vue`：极简页脚。
