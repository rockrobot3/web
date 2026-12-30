<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import HeroBackdrop from './HeroBackdrop.vue'
import RobotStage from './RobotStage.vue'

const heroEl = ref<HTMLElement | null>(null)
let raf = 0

function onScroll() {
  cancelAnimationFrame(raf)
  raf = requestAnimationFrame(() => {
    const el = heroEl.value
    if (!el) return
    const y = window.scrollY
    const h = el.offsetHeight || 1
    el.style.setProperty('--sy', `${Math.min(y, h) }px`)
  })
}

onMounted(() => {
  window.addEventListener('scroll', onScroll, { passive: true })
  onScroll()
})

onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
  cancelAnimationFrame(raf)
})
</script>

<template>
  <section id="top" ref="heroEl" class="hero">
    <div class="hero-bg" aria-hidden="true">
      <HeroBackdrop />
      <div class="vignette"></div>
    </div>

    <div class="container hero-inner">
      <h1 v-reveal>
        同一台机器
        <br />
        <span class="grad-text">跨越芯片边界</span>
      </h1>

      <p class="lede" v-reveal="100">换芯片不改代码，<strong>3 天</strong>完成部署。</p>

      <div class="hero-stage" v-reveal="180">
        <div class="stage-glow" aria-hidden="true"></div>
        <div class="robot-slot">
          <RobotStage />
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  display: flex;
  align-items: center;
  min-height: min(100vh, 920px);
  padding: 100px 0 42px;
  overflow: hidden;
  background: var(--bg);
}

.hero-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(ellipse 94% 88% at 50% 34%, transparent 46%, rgba(5, 5, 6, 0.9) 100%);
}

.hero-inner {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

h1 {
  margin: 0 0 18px;
  font-size: clamp(34px, 4.8vw, 60px);
  line-height: 1.1;
  letter-spacing: -0.045em;
  font-weight: 800;
  transform: translateY(calc(var(--sy, 0px) * -0.04));
  transition: transform 0.1s linear;
}

.grad-text {
  background: linear-gradient(100deg, #ff7a2e 0%, #ffb27a 58%, #ffe2ca 100%);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.lede {
  font-size: clamp(14px, 1.35vw, 17px);
  color: var(--text-muted);
}

.lede strong {
  color: var(--orange-bright);
  font-weight: 700;
}

.hero-stage {
  position: relative;
  display: flex;
  justify-content: center;
  width: 100%;
  margin-top: 20px;
  transform: translateY(calc(var(--sy, 0px) * -0.05));
  transition: transform 0.1s linear;
}

.stage-glow {
  position: absolute;
  left: 50%;
  top: 50%;
  width: min(760px, 96vw);
  height: 430px;
  transform: translate(-50%, -50%);
  background: radial-gradient(
    ellipse at center,
    rgba(255, 112, 36, 0.22) 0%,
    rgba(255, 100, 26, 0.08) 40%,
    transparent 68%
  );
  filter: blur(30px);
  animation: glow 8s ease-in-out infinite;
  pointer-events: none;
}

.robot-slot {
  position: relative;
  z-index: 2;
  display: flex;
  justify-content: center;
  width: 100%;
  mask-image: linear-gradient(180deg, #000 86%, transparent 100%);
}

@keyframes glow {
  0%,
  100% {
    opacity: 0.82;
    transform: translate(-50%, -50%) scale(1);
  }

  50% {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1.05);
  }
}

@media (max-width: 1020px) {
  .hero {
    min-height: 0;
    padding: 96px 0 44px;
  }
}

@media (max-width: 640px) {
  .hero {
    padding: 84px 0 32px;
  }

  h1 {
    font-size: 32px;
    margin-bottom: 14px;
  }

  .lede {
    font-size: 13.5px;
  }

  .hero-stage {
    margin-top: 14px;
  }
}

@media (max-width: 360px) {
  h1 {
    font-size: 29px;
  }
}
</style>
