<script setup lang="ts">
const navItems = [
  { label: '产品', href: '#product' },
  { label: '文档', href: '#docs' },
  { label: '下载', href: '#download' },
  { label: '关于', href: '#about' },
]
</script>

<template>
  <header class="site-header">
    <a class="brand" href="/">rockrobot3</a>
    <nav aria-label="主导航">
      <a v-for="item in navItems" :key="item.label" :href="item.href">{{ item.label }}</a>
    </nav>
  </header>
</template>

<style scoped>
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px;
  height: 64px;
  border-bottom: 1px solid var(--border);
}

.brand {
  font-size: 20px;
  font-weight: 700;
  color: var(--text-h);
}

nav {
  display: flex;
  gap: 24px;
}

nav a {
  color: var(--text);
  font-size: 15px;
}

nav a:hover {
  color: var(--accent);
}
</style>
