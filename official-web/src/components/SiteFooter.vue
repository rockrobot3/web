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
            <linearGradient id="footer-shell" x1="0.15" y1="0" x2="0.85" y2="1">
              <stop offset="0%" stop-color="#ffc99c" />
              <stop offset="55%" stop-color="#ff8a3f" />
              <stop offset="100%" stop-color="#f05705" />
            </linearGradient>
          </defs>
          <rect x="4" y="6.4" width="24" height="21.6" rx="9.4" fill="url(#footer-shell)" />
          <rect x="9" y="11.4" width="14" height="11.4" rx="5.7" fill="#0b0b10" />
          <rect x="12" y="14.2" width="3.6" height="5.4" rx="1.8" fill="#ffe0c7" />
          <rect x="16.4" y="14.2" width="3.6" height="5.4" rx="1.8" fill="#ffe0c7" />
          <path d="M16 6.4 V3.4" stroke="#ffb27a" stroke-width="1.8" stroke-linecap="round" fill="none" />
          <circle cx="16" cy="2.6" r="1.7" fill="#ffe0c7" />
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
