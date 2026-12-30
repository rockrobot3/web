<script setup lang="ts">
const navItems = [
  { label: '产品', href: '#features' },
  { label: '部署', href: '#deploy' },
  { label: '平台', href: '#platforms' },
  { label: '开源', href: '#open-source' },
]
</script>

<template>
  <header class="site-header">
    <div class="container header-inner">
      <a class="brand" href="#top">
        <svg class="brand-mark" viewBox="0 0 24 24" aria-hidden="true">
          <rect x="4" y="6" width="16" height="13" rx="4" />
          <rect class="eye" x="8" y="11" width="3" height="3" rx="1.5" />
          <rect class="eye" x="13" y="11" width="3" height="3" rx="1.5" />
          <line x1="12" y1="6" x2="12" y2="2" />
          <circle cx="12" cy="2" r="1.6" />
        </svg>
        洛克三号
      </a>
      <nav aria-label="主导航">
        <a v-for="item in navItems" :key="item.label" :href="item.href">{{ item.label }}</a>
        <a class="repo-link" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">GitHub</a>
      </nav>
    </div>
  </header>
</template>

<style scoped>
.site-header {
  position: sticky;
  top: 0;
  z-index: 10;
  background: rgba(255, 255, 255, 0.86);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid var(--border);
}

.header-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 64px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 19px;
  font-weight: 700;
  color: var(--text-h);
  letter-spacing: 1px;
}

.brand-mark {
  width: 26px;
  height: 26px;
  fill: none;
  stroke: var(--accent);
  stroke-width: 1.8;
}

.brand-mark .eye {
  fill: var(--accent);
  stroke: none;
}

nav {
  display: flex;
  align-items: center;
  gap: 28px;
}

nav a {
  color: var(--text);
  font-size: 15px;
}

nav a:hover {
  color: var(--accent);
}

.repo-link {
  padding: 6px 14px;
  border: 1px solid var(--border);
  border-radius: 8px;
  font-size: 14px;
  color: var(--text-h);
}

.repo-link:hover {
  border-color: var(--accent);
  color: var(--accent);
}

@media (max-width: 720px) {
  nav {
    gap: 16px;
  }

  nav a:not(.repo-link) {
    display: none;
  }
}
</style>
