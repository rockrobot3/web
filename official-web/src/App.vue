<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import SiteHeader from './components/SiteHeader.vue'
import HeroSection from './components/HeroSection.vue'
import CapabilitySection from './components/CapabilitySection.vue'
import ArchitectureSection from './components/ArchitectureSection.vue'
import DeploySection from './components/DeploySection.vue'
import OpenSource from './components/OpenSource.vue'
import SiteFooter from './components/SiteFooter.vue'

const showTop = ref(false)

function onScroll() {
  showTop.value = window.scrollY > 680
}

onMounted(() => {
  window.addEventListener('scroll', onScroll, { passive: true })
  onScroll()
})

onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
})
</script>

<template>
  <SiteHeader />
  <main>
    <HeroSection />
    <CapabilitySection />
    <ArchitectureSection />
    <DeploySection />
    <OpenSource />
  </main>
  <SiteFooter />

  <div class="grain" aria-hidden="true"></div>

  <transition name="top">
    <a v-if="showTop" class="back-top" href="#top" aria-label="回到顶部">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 19V5M5 12l7-7 7 7" />
      </svg>
    </a>
  </transition>
</template>

<style scoped>
.grain {
  position: fixed;
  inset: 0;
  z-index: 45;
  pointer-events: none;
  opacity: 0.045;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='2'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
}

.back-top {
  position: fixed;
  right: 24px;
  bottom: 24px;
  z-index: 40;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 46px;
  height: 46px;
  border: 1px solid rgba(255, 106, 26, 0.5);
  border-radius: 50%;
  background: rgba(20, 16, 14, 0.7);
  backdrop-filter: blur(10px);
  color: var(--orange-bright);
  box-shadow: 0 14px 30px -14px rgba(255, 106, 26, 0.7);
  transition: transform 0.25s var(--ease), background 0.25s var(--ease);
}

.back-top:hover {
  transform: translateY(-3px);
  background: var(--orange);
  color: #170b03;
}

.back-top svg {
  width: 20px;
  height: 20px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2.2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.top-enter-active,
.top-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.top-enter-from,
.top-leave-to {
  opacity: 0;
  transform: translateY(10px);
}

@media (max-width: 520px) {
  .back-top {
    right: 16px;
    bottom: 16px;
    width: 42px;
    height: 42px;
  }
}
</style>
