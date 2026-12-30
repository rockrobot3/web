<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import AuroraCanvas from './AuroraCanvas.vue'
import RobotStage from './RobotStage.vue'

const heroEl = ref<HTMLElement | null>(null)
let raf = 0

function onPointerMove(event: PointerEvent) {
  cancelAnimationFrame(raf)
  raf = requestAnimationFrame(() => {
    const el = heroEl.value
    if (!el) return
    const nx = event.clientX / window.innerWidth - 0.5
    const ny = event.clientY / window.innerHeight - 0.5
    el.style.setProperty('--px', `${nx * 22}px`)
    el.style.setProperty('--py', `${ny * 16}px`)
  })
}

onMounted(() => {
  window.addEventListener('pointermove', onPointerMove, { passive: true })
})

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onPointerMove)
  cancelAnimationFrame(raf)
})
</script>

<template>
  <section id="top" ref="heroEl" class="hero">
    <div class="hero-bg" aria-hidden="true">
      <div class="aurora aurora-a"></div>
      <div class="aurora aurora-b"></div>
      <AuroraCanvas />
      <div class="vignette"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy">
        <h1 v-reveal="40">
          同一台机器
          <br />
          <span class="grad-text">跨越芯片边界</span>
        </h1>

        <p class="lede" v-reveal="120">换芯片不改代码，<strong>3 天</strong>完成部署。</p>

        <div class="actions" v-reveal="180">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#architecture">查看架构</a>
        </div>
      </div>

      <div class="hero-stage" v-reveal="240">
        <div class="stage-glow" aria-hidden="true"></div>
        <div class="robot-slot">
          <RobotStage />
        </div>
        <div class="stage-floor" aria-hidden="true"></div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  display: flex;
  align-items: center;
  min-height: min(100vh, 960px);
  padding: 96px 0 36px;
  overflow: hidden;
  background: var(--bg);
}

.hero-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.aurora {
  position: absolute;
  border-radius: 50%;
  will-change: transform;
  transition: transform 0.9s var(--ease);
}

.aurora-a {
  top: -340px;
  left: 50%;
  width: 1180px;
  height: 820px;
  margin-left: -590px;
  background: radial-gradient(
    ellipse at center,
    rgba(255, 122, 46, 0.3) 0%,
    rgba(255, 106, 26, 0.13) 36%,
    rgba(255, 106, 26, 0.04) 58%,
    rgba(255, 106, 26, 0) 72%
  );
  filter: blur(50px);
  transform: translate(var(--px, 0px), var(--py, 0px));
  animation: drift 18s ease-in-out infinite alternate;
}

.aurora-b {
  bottom: -300px;
  right: -200px;
  width: 720px;
  height: 720px;
  background: radial-gradient(
    circle,
    rgba(255, 148, 70, 0.14) 0%,
    rgba(255, 106, 26, 0.05) 45%,
    transparent 70%
  );
  filter: blur(70px);
  transform: translate(calc(var(--px, 0px) * -0.6), calc(var(--py, 0px) * -0.6));
}

.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(ellipse 92% 85% at 50% 34%, transparent 45%, rgba(5, 5, 6, 0.88) 100%);
}

.hero-inner {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.hero-copy {
  display: flex;
  flex-direction: column;
  align-items: center;
}

h1 {
  margin: 0 0 20px;
  font-size: clamp(40px, 6.2vw, 86px);
  line-height: 1.06;
  letter-spacing: -0.05em;
  font-weight: 800;
}

.grad-text {
  background: linear-gradient(100deg, #ff7a2e 0%, #ffb27a 58%, #ffe2ca 100%);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.lede {
  font-size: clamp(15px, 1.5vw, 19px);
  color: var(--text-muted);
}

.lede strong {
  color: var(--orange-bright);
  font-weight: 700;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
  margin-top: 28px;
}

.hero-stage {
  position: relative;
  display: flex;
  justify-content: center;
  width: 100%;
  margin-top: 18px;
  padding-bottom: 10px;
}

.stage-glow {
  position: absolute;
  left: 50%;
  top: 50%;
  width: min(780px, 96vw);
  height: 440px;
  transform: translate(-50%, -50%);
  background: radial-gradient(
    ellipse at center,
    rgba(255, 116, 38, 0.24) 0%,
    rgba(255, 106, 26, 0.09) 38%,
    transparent 68%
  );
  filter: blur(28px);
  animation: glow 8s ease-in-out infinite;
  pointer-events: none;
}

.robot-slot {
  position: relative;
  z-index: 2;
  display: flex;
  justify-content: center;
  width: 100%;
}

.stage-floor {
  position: absolute;
  left: 50%;
  bottom: 26px;
  width: 280px;
  height: 30px;
  margin-left: -140px;
  border-radius: 50%;
  background: radial-gradient(ellipse at center, rgba(255, 106, 26, 0.32), transparent 70%);
  filter: blur(12px);
  opacity: 0.75;
  pointer-events: none;
}

@keyframes drift {
  from {
    opacity: 0.85;
    transform: translate(var(--px, 0px), var(--py, 0px)) scale(1);
  }

  to {
    opacity: 1;
    transform: translate(calc(var(--px, 0px) + 12px), calc(var(--py, 0px) - 10px)) scale(1.05);
  }
}

@keyframes glow {
  0%,
  100% {
    opacity: 0.8;
    transform: translate(-50%, -50%) scale(1);
  }

  50% {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1.06);
  }
}

@media (max-height: 800px) and (min-width: 1021px) {
  .hero {
    padding-top: 84px;
    padding-bottom: 24px;
  }

  h1 {
    font-size: clamp(36px, 5vw, 64px);
    margin-bottom: 14px;
  }

  .actions {
    margin-top: 22px;
  }

  .hero-stage {
    margin-top: 8px;
  }
}

@media (max-width: 1020px) {
  .hero {
    min-height: 0;
    padding: 104px 0 48px;
  }
}

@media (max-width: 640px) {
  .hero {
    padding: 92px 0 40px;
  }

  h1 {
    font-size: 38px;
    margin-bottom: 16px;
  }

  .actions {
    margin-top: 24px;
  }

  .hero-stage {
    margin-top: 12px;
  }
}
</style>
