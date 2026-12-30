# official-web

rockrobot3 官方站点：Vue 3 + TypeScript + Vite。

## 开发

```bash
npm install
npm run dev
```

## 构建

```bash
npm run build
```

构建产物输出至 `dist/`，为纯静态文件，可直接部署至 nginx 或 Pages。

## 结构

- `src/components/SiteHeader.vue`：站头与主导航。
- `src/components/SiteHero.vue`：首屏。
- `src/components/SiteFooter.vue`：页脚。
- 内容区块（产品/文档/下载/关于）随后续批次逐格落地，不设演示占位。
