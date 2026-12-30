<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const navItems = [
  { label: '能力', href: '#capabilities', id: 'capabilities' },
  { label: '架构', href: '#architecture', id: 'architecture' },
  { label: '部署', href: '#deploy', id: 'deploy' },
  { label: '开源', href: '#opensource', id: 'opensource' },
]

const scrolled = ref(false)
const progress = ref(0)
const activeId = ref('')
const menuOpen = ref(false)

function onScroll() {
  const y = window.scrollY
  scrolled.value = y > 24
  const max = document.documentElement.scrollHeight - window.innerHeight
  progress.value = max > 0 ? Math.min(1, y / max) : 0

  let current = ''
  for (const item of navItems) {
    const el = document.getElementById(item.id)
    if (el && el.getBoundingClientRect().top <= 160) {
      current = item.id
    }
  }
  activeId.value = current
}

function closeMenu() {
  menuOpen.value = false
}

onMounted(() => {
  onScroll()
  window.addEventListener('scroll', onScroll, { passive: true })
  window.addEventListener('resize', onScroll)
})

onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
  window.removeEventListener('resize', onScroll)
})
</script>

<template>
  <header class="site-header" :class="{ 'is-scrolled': scrolled, 'is-open': menuOpen }">
    <div class="container header-inner">
      <a class="brand" href="#top" aria-label="洛克三号首页" @click="closeMenu">
        <svg class="brand-mark" viewBox="0 0 32 32" aria-hidden="true">
          <rect x="5" y="7" width="22" height="19" rx="7" />
          <rect class="mark-eye" x="10" y="14" width="4.4" height="4.4" rx="2.2" />
          <rect class="mark-eye" x="17.6" y="14" width="4.4" height="4.4" rx="2.2" />
          <line x1="16" y1="7" x2="16" y2="3" />
          <circle class="mark-tip" cx="16" cy="2.6" r="2" />
        </svg>
        <span class="brand-name">洛克三号</span>
        <span class="brand-en">ROCKROBOT 3</span>
      </a>

      <nav class="desktop-nav" aria-label="主导航">
        <a
          v-for="item in navItems"
          :key="item.id"
          :href="item.href"
          :class="{ active: activeId === item.id }"
        >
          {{ item.label }}
        </a>
        <a class="nav-cta" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">
          GitHub
          <span aria-hidden="true">↗</span>
        </a>
      </nav>

      <button
        class="menu-toggle"
        type="button"
        :aria-expanded="menuOpen"
        aria-label="打开导航菜单"
        @click="menuOpen = !menuOpen"
      >
        <span></span>
        <span></span>
      </button>
    </div>

    <transition name="drop">
      <nav v-if="menuOpen" class="mobile-nav" aria-label="移动导航">
        <a
          v-for="item in navItems"
          :key="item.id"
          :href="item.href"
          @click="closeMenu"
        >
          {{ item.label }}
        </a>
        <a href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener" @click="closeMenu">
          GitHub ↗
        </a>
      </nav>
    </transition>

    <div class="progress" :style="{ transform: `scaleX(${progress})` }" aria-hidden="true"></div>
  </header>
</template>

<style scoped>
.site-header {
  position: fixed;
  inset: 0 0 auto;
  z-index: 50;
  color: var(--text-on-dark);
  transition:
    background 0.3s var(--ease),
    color 0.3s var(--ease),
    border-color 0.3s var(--ease);
  border-bottom: 1px solid transparent;
}

.site-header.is-scrolled {
  background: rgba(255, 255, 255, 0.88);
  backdrop-filter: blur(14px);
  color: var(--ink);
  border-bottom-color: var(--line);
}

.header-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 72px;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-weight: 700;
}

.brand-mark {
  width: 30px;
  height: 30px;
  fill: none;
  stroke: var(--orange);
  stroke-width: 1.9;
}

.mark-eye {
  fill: var(--orange);
  stroke: none;
}

.mark-tip {
  fill: var(--orange);
  stroke: none;
}

.brand-name {
  font-size: 18px;
  letter-spacing: 0.03em;
}

.brand-en {
  font-size: 10px;
  letter-spacing: 0.22em;
  opacity: 0.6;
  margin-top: 2px;
}

.desktop-nav {
  display: flex;
  align-items: center;
  gap: 32px;
}

.desktop-nav a {
  position: relative;
  font-size: 14.5px;
  font-weight: 500;
  opacity: 0.78;
  transition: opacity 0.2s var(--ease), color 0.2s var(--ease);
}

.desktop-nav a::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: -8px;
  height: 2px;
  background: var(--orange);
  transform: scaleX(0);
  transform-origin: left;
  transition: transform 0.25s var(--ease);
}

.desktop-nav a:hover,
.desktop-nav a.active {
  opacity: 1;
}

.desktop-nav a.active {
  color: var(--orange);
}

.desktop-nav a.active::after {
  transform: scaleX(1);
}

.desktop-nav .nav-cta {
  opacity: 1;
  padding: 7px 15px;
  border: 1px solid currentColor;
  border-radius: 9px;
  transition: background 0.2s var(--ease), color 0.2s var(--ease), border-color 0.2s var(--ease);
}

.desktop-nav .nav-cta::after {
  display: none;
}

.desktop-nav .nav-cta:hover {
  background: var(--orange);
  border-color: var(--orange);
  color: #170b03;
}

.menu-toggle {
  display: none;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  width: 42px;
  height: 42px;
  border: 1px solid currentColor;
  border-radius: 10px;
  background: transparent;
  color: inherit;
}

.menu-toggle span {
  width: 18px;
  height: 2px;
  background: currentColor;
  transition: transform 0.25s var(--ease);
}

.is-open .menu-toggle span:first-child {
  transform: translateY(4px) rotate(45deg);
}

.is-open .menu-toggle span:last-child {
  transform: translateY(-4px) rotate(-45deg);
}

.mobile-nav {
  display: flex;
  flex-direction: column;
  padding: 12px 20px 20px;
  background: var(--ink);
  color: var(--text-on-dark);
  border-top: 1px solid var(--line-dark);
}

.mobile-nav a {
  padding: 14px 4px;
  font-size: 16px;
  border-bottom: 1px solid var(--line-dark);
}

.mobile-nav a:last-child {
  border-bottom: 0;
  color: var(--orange-bright);
}

.drop-enter-active,
.drop-leave-active {
  transition: opacity 0.2s var(--ease), transform 0.2s var(--ease);
}

.drop-enter-from,
.drop-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}

.progress {
  position: absolute;
  left: 0;
  bottom: -1px;
  width: 100%;
  height: 2px;
  background: var(--orange);
  transform-origin: left;
  transform: scaleX(0);
}

@media (max-width: 900px) {
  .desktop-nav {
    display: none;
  }

  .menu-toggle {
    display: flex;
  }
}

@media (max-width: 520px) {
  .header-inner {
    height: 64px;
  }

  .brand-en {
    display: none;
  }

  .brand-mark {
    width: 26px;
    height: 26px;
  }

  .brand-name {
    font-size: 17px;
  }

  .menu-toggle {
    width: 40px;
    height: 40px;
  }
}
</style>
