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
      <a class="brand" href="#top">
        <svg class="brand-mark" viewBox="0 0 32 32" aria-hidden="true">
          <defs>
            <linearGradient id="footer-line" x1="0.08" y1="0" x2="0.92" y2="1">
              <stop offset="0%" stop-color="#ffe0c7" />
              <stop offset="50%" stop-color="#ff9a52" />
              <stop offset="100%" stop-color="#ff6a1a" />
            </linearGradient>
          </defs>
          <rect
            x="4.6"
            y="6.4"
            width="22.8"
            height="19.2"
            rx="6.2"
            fill="none"
            stroke="url(#footer-line)"
            stroke-width="2.2"
          />
          <rect x="10.6" y="12.2" width="3.6" height="7.4" rx="1.8" fill="#ffd0a8" />
          <rect x="17.8" y="12.2" width="3.6" height="7.4" rx="1.8" fill="#ffd0a8" />
        </svg>
        洛克三号
      </a>

      <nav class="footer-nav" aria-label="页脚导航">
        <a v-for="item in nav" :key="item.href" :href="item.href">{{ item.label }}</a>
        <a href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">GitHub</a>
      </nav>

      <span class="meta">© {{ year }} rockrobot3 · Apache-2.0</span>
    </div>
  </footer>
</template>

<style scoped>
.site-footer {
  background: #030304;
  color: var(--text-muted);
  border-top: 1px solid var(--line);
}

.footer-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding-top: 32px;
  padding-bottom: 32px;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  color: #fff;
  font-size: 15px;
  font-weight: 700;
  white-space: nowrap;
}

.brand-mark {
  width: 24px;
  height: 24px;
  filter: drop-shadow(0 0 6px rgba(255, 106, 26, 0.4));
}

.footer-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 24px;
  font-size: 13.5px;
}

.footer-nav a {
  transition: color 0.2s var(--ease);
}

.footer-nav a:hover {
  color: var(--orange-bright);
}

.meta {
  font-size: 12.5px;
  white-space: nowrap;
}

@media (max-width: 820px) {
  .footer-inner {
    flex-direction: column;
    align-items: flex-start;
    gap: 18px;
    padding-top: 28px;
    padding-bottom: 28px;
  }
}
</style>
