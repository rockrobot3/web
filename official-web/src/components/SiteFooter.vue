<script setup lang="ts">
const year = new Date().getFullYear()

const nav = [
  { label: '能力', href: '#capabilities' },
  { label: '架构', href: '#architecture' },
  { label: '部署', href: '#deploy' },
  { label: '开源', href: '#opensource' },
]
</script>

<template>
  <footer class="site-footer">
    <div class="container footer-inner">
      <div class="brand-col">
        <a class="brand" href="#top">
          <svg class="brand-mark" viewBox="0 0 32 32" aria-hidden="true">
            <rect x="5" y="7" width="22" height="19" rx="7" />
            <rect class="mark-eye" x="10" y="14" width="4.4" height="4.4" rx="2.2" />
            <rect class="mark-eye" x="17.6" y="14" width="4.4" height="4.4" rx="2.2" />
            <line x1="16" y1="7" x2="16" y2="3" />
            <circle class="mark-tip" cx="16" cy="2.6" r="2" />
          </svg>
          洛克三号
        </a>
        <p>同一台机器，跨越芯片边界。</p>
      </div>

      <nav class="footer-nav" aria-label="页脚导航">
        <a v-for="item in nav" :key="item.href" :href="item.href">{{ item.label }}</a>
        <a href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">GitHub</a>
      </nav>

      <div class="meta">
        <span>© {{ year }} rockrobot3</span>
        <span class="sep" aria-hidden="true">·</span>
        <span>Apache-2.0</span>
      </div>
    </div>
  </footer>
</template>

<style scoped>
.site-footer {
  background: #060608;
  color: var(--text-on-dark-dim);
  border-top: 1px solid var(--line-dark);
}

.footer-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 28px;
  padding-top: 38px;
  padding-bottom: 38px;
}

.brand-col {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  color: #fff;
  font-size: 16px;
  font-weight: 700;
}

.brand-mark {
  width: 26px;
  height: 26px;
  fill: none;
  stroke: var(--orange);
  stroke-width: 1.9;
}

.mark-eye,
.mark-tip {
  fill: var(--orange);
  stroke: none;
}

.brand-col p {
  font-size: 13px;
}

.footer-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 26px;
  font-size: 14px;
}

.footer-nav a {
  transition: color 0.2s var(--ease);
}

.footer-nav a:hover {
  color: var(--orange-bright);
}

.meta {
  display: flex;
  gap: 10px;
  font-size: 13px;
  white-space: nowrap;
}

.sep {
  opacity: 0.5;
}

@media (max-width: 900px) {
  .footer-inner {
    flex-direction: column;
    align-items: flex-start;
    gap: 22px;
    padding-top: 32px;
    padding-bottom: 32px;
  }
}
</style>
