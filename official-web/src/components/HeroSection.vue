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
    el.style.setProperty('--px', `${nx * 26}px`)
    el.style.setProperty('--py', `${ny * 20}px`)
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
      <div class="beam"></div>
      <AuroraCanvas />
      <div class="vignette"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy">
        <span class="eyebrow" v-reveal>
          <i></i>
          ROCKROBOT 3 · 洛克三号
        </span>

        <h1 v-reveal="70">
          同一台机器
          <br />
          <span class="grad-text">跨越芯片边界</span>
        </h1>

        <p class="lede" v-reveal="140">换芯片不改代码，<strong>3 天</strong>完成部署。</p>

        <div class="actions" v-reveal="200">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#architecture">查看架构</a>
        </div>
      </div>

      <div class="hero-stage" v-reveal="260">
        <div class="stage-ring ring-a" aria-hidden="true"></div>
        <div class="stage-ring ring-b" aria-hidden="true"></div>
        <div class="stage-aura" aria-hidden="true"></div>
        <RobotStage />
      </div>

      <p class="facts" v-reveal="320">
        <span><b>3</b> 天完成部署</span>
        <em></em>
        <span><b>6</b> 大核心能力</span>
        <em></em>
        <span><b>2</b> 类硬件平台</span>
        <em></em>
        <span><b>1</b> 套共享代码</span>
      </p>
    </div>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  display: flex;
  align-items: center;
  min-height: 100vh;
  padding: 132px 0 64px;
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
  filter: blur(120px);
  will-change: transform;
  transition: transform 0.8s var(--ease);
}

.aurora-a {
  top: -280px;
  left: 50%;
  width: 860px;
  height: 640px;
  margin-left: -430px;
  background: radial-gradient(ellipse at center, rgba(255, 106, 26, 0.36), rgba(255, 106, 26, 0) 68%);
  transform: translate(var(--px, 0px), var(--py, 0px));
  animation: breathe 9s ease-in-out infinite;
}

.aurora-b {
  bottom: -300px;
  right: -160px;
  width: 560px;
  height: 560px;
  background: radial-gradient(circle, rgba(255, 150, 80, 0.16), transparent 70%);
  transform: translate(calc(var(--px, 0px) * -0.6), calc(var(--py, 0px) * -0.6));
}

.beam {
  position: absolute;
  top: 0;
  left: 50%;
  width: 1px;
  height: 62%;
  margin-left: -0.5px;
  background: linear-gradient(180deg, rgba(255, 138, 69, 0.55), transparent 100%);
  box-shadow: 0 0 30px 6px rgba(255, 106, 26, 0.14);
}

.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(ellipse 85% 75% at 50% 35%, transparent 42%, rgba(5, 5, 6, 0.82) 100%);
}

.hero-inner {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 34px;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.24em;
  color: var(--text-muted);
}

.eyebrow i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 12px rgba(255, 106, 26, 0.95);
}

h1 {
  margin: 0 0 26px;
  font-size: clamp(48px, 8vw, 104px);
  line-height: 1.05;
  letter-spacing: -0.05em;
  font-weight: 800;
}

.lede {
  font-size: clamp(17px, 1.7vw, 21px);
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
  margin-top: 38px;
}

.hero-stage {
  position: relative;
  display: flex;
  justify-content: center;
  width: 100%;
  max-width: 720px;
  margin-top: 24px;
  padding: 26px 0 8px;
}

.stage-aura {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 620px;
  height: 620px;
  margin: -310px 0 0 -310px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.15), transparent 64%);
  filter: blur(24px);
  animation: aura 7s ease-in-out infinite;
  pointer-events: none;
}

.stage-ring {
  position: absolute;
  left: 50%;
  top: 50%;
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: 50%;
  pointer-events: none;
}

.ring-a {
  width: 520px;
  height: 520px;
  margin: -252px 0 0 -260px;
  border-style: dashed;
  animation: spin 60s linear infinite;
}

.ring-b {
  width: 680px;
  height: 680px;
  margin: -332px 0 0 -340px;
  border-color: rgba(255, 106, 26, 0.12);
}

.facts {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 14px 22px;
  margin: 26px 0 0;
  font-size: 13px;
  color: var(--text-muted);
}

.facts b {
  margin-right: 3px;
  font-size: 17px;
  font-weight: 700;
  color: #fff;
}

.facts em {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.26);
}

@keyframes breathe {
  0%,
  100% {
    opacity: 0.85;
  }

  50% {
    opacity: 1;
  }
}

@keyframes aura {
  0%,
  100% {
    opacity: 0.75;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.06);
  }
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 1020px) {
  .hero {
    padding-top: 116px;
    min-height: 0;
  }

  .hero-stage {
    margin-top: 12px;
  }

  .stage-ring {
    display: none;
  }
}

@media (max-width: 640px) {
  .hero {
    padding: 104px 0 56px;
  }

  .eyebrow {
    margin-bottom: 24px;
    font-size: 11px;
  }

  h1 {
    font-size: 42px;
  }

  .facts {
    gap: 10px 14px;
    margin-top: 18px;
    font-size: 12.5px;
  }

  .facts em {
    display: none;
  }

  .facts span {
    min-width: 42%;
  }
}
</style>
