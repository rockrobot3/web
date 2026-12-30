<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import RobotStage from './RobotStage.vue'

const heroEl = ref<HTMLElement | null>(null)
const shown = reactive([0, 0, 0, 0])

const stats = [
  { value: 3, suffix: '天', label: '完成跨芯片部署' },
  { value: 6, suffix: '个', label: '核心能力模块' },
  { value: 2, suffix: '类', label: '硬件承载平台' },
  { value: 1, suffix: '套', label: '共享代码与契约' },
]

let frame = 0
let raf = 0

function runCountUp() {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    stats.forEach((s, i) => (shown[i] = s.value))
    return
  }
  const start = performance.now()
  const duration = 1100
  const tick = (now: number) => {
    const t = Math.min(1, (now - start) / duration)
    const eased = 1 - Math.pow(1 - t, 3)
    stats.forEach((s, i) => (shown[i] = Math.round(s.value * eased)))
    if (t < 1) frame = requestAnimationFrame(tick)
  }
  frame = requestAnimationFrame(tick)
}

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
  runCountUp()
})

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onPointerMove)
  cancelAnimationFrame(frame)
  cancelAnimationFrame(raf)
})
</script>

<template>
  <section id="top" ref="heroEl" class="hero">
    <div class="hero-bg" aria-hidden="true">
      <div class="grid"></div>
      <div class="glow glow-a"></div>
      <div class="glow glow-b"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy">
        <span class="tag" v-reveal>
          <span class="tag-dot"></span>
          面向具身机器人的通用底座与本体
        </span>

        <h1 v-reveal="80">
          同一台机器
          <br />
          跨越<span class="accent">芯片边界</span>
        </h1>

        <p class="lede" v-reveal="150">
          洛克三号（Rockrobot 3）让同一套代码运行在不同芯片之上。换一块板卡、换一颗芯片，
          <strong>3 天</strong>完成整机部署，无需修改一行代码。
        </p>

        <div class="actions" v-reveal="220">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#deploy">查看部署方式</a>
        </div>

        <dl class="stats" v-reveal="300">
          <div v-for="(item, i) in stats" :key="item.label" class="stat">
            <dt class="stat-value">
              {{ shown[i] }}<span class="stat-suffix">{{ item.suffix }}</span>
            </dt>
            <dd class="stat-label">{{ item.label }}</dd>
          </div>
        </dl>
      </div>

      <div class="hero-visual" v-reveal="180">
        <RobotStage />
      </div>
    </div>

    <a class="scroll-hint" href="#capabilities" aria-label="向下浏览">
      <span></span>
    </a>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  padding: 150px 0 92px;
  background: var(--ink);
  color: var(--text-on-dark);
  overflow: hidden;
}

.hero-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.grid {
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(rgba(255, 255, 255, 0.045) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 255, 255, 0.045) 1px, transparent 1px);
  background-size: 64px 64px;
  mask-image: radial-gradient(ellipse 80% 70% at 50% 35%, #000 30%, transparent 100%);
}

.glow {
  position: absolute;
  border-radius: 50%;
  filter: blur(90px);
  opacity: 0.55;
  will-change: transform;
  transition: transform 0.4s var(--ease);
}

.glow-a {
  width: 560px;
  height: 560px;
  top: -200px;
  right: -140px;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.45), transparent 70%);
  transform: translate(var(--px, 0px), var(--py, 0px));
}

.glow-b {
  width: 440px;
  height: 440px;
  bottom: -230px;
  left: -150px;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.2), transparent 70%);
  transform: translate(calc(var(--px, 0px) * -0.6), calc(var(--py, 0px) * -0.6));
}

.hero-inner {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1.04fr) minmax(0, 0.96fr);
  align-items: center;
  gap: 40px 56px;
}

.tag {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 8px 16px;
  margin-bottom: 30px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.04);
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0.08em;
  color: var(--text-on-dark-dim);
}

.tag-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 0 0 rgba(255, 106, 26, 0.6);
  animation: ping 2.2s ease-out infinite;
}

h1 {
  margin: 0 0 26px;
  font-size: clamp(42px, 5.6vw, 70px);
  line-height: 1.12;
  letter-spacing: -0.025em;
}

.accent {
  color: var(--orange);
}

.lede {
  max-width: 510px;
  font-size: 17px;
  line-height: 1.9;
  color: var(--text-on-dark-dim);
}

.lede strong {
  color: var(--orange-bright);
  font-weight: 700;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  margin-top: 38px;
}

.stats {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 24px;
  margin: 54px 0 0;
  padding-top: 30px;
  border-top: 1px solid var(--line-dark);
}

.stat {
  position: relative;
  padding-left: 20px;
}

.stat::before {
  content: '';
  position: absolute;
  left: 0;
  top: 4px;
  bottom: 4px;
  width: 1px;
  background: var(--line-dark);
}

.stat:first-child {
  padding-left: 0;
}

.stat:first-child::before {
  display: none;
}

.stat-value {
  font-size: 34px;
  font-weight: 700;
  line-height: 1;
  color: #fff;
  letter-spacing: -0.02em;
}

.stat-suffix {
  margin-left: 3px;
  font-size: 14px;
  font-weight: 600;
  color: var(--orange);
}

.stat-label {
  margin: 10px 0 0;
  font-size: 12.5px;
  line-height: 1.5;
  color: var(--text-on-dark-dim);
}

.hero-visual {
  display: flex;
  justify-content: center;
}

.scroll-hint {
  position: absolute;
  left: 50%;
  bottom: 26px;
  width: 24px;
  height: 38px;
  margin-left: -12px;
  border: 1px solid rgba(255, 255, 255, 0.22);
  border-radius: 999px;
  display: flex;
  justify-content: center;
}

.scroll-hint span {
  width: 3px;
  height: 8px;
  margin-top: 7px;
  border-radius: 2px;
  background: var(--orange);
  animation: scroll-dot 1.8s ease-in-out infinite;
}

@keyframes ping {
  0% {
    box-shadow: 0 0 0 0 rgba(255, 106, 26, 0.55);
  }

  70%,
  100% {
    box-shadow: 0 0 0 8px rgba(255, 106, 26, 0);
  }
}

@keyframes scroll-dot {
  0% {
    transform: translateY(0);
    opacity: 1;
  }

  70% {
    transform: translateY(12px);
    opacity: 0;
  }

  100% {
    transform: translateY(0);
    opacity: 0;
  }
}

@media (max-width: 980px) {
  .hero {
    padding: 122px 0 84px;
  }

  .hero-inner {
    grid-template-columns: 1fr;
    text-align: center;
  }

  .lede {
    margin: 0 auto;
  }

  .actions {
    justify-content: center;
  }

  .hero-visual {
    order: 2;
  }

  .stats {
    text-align: center;
    max-width: 620px;
    margin-left: auto;
    margin-right: auto;
  }

  .stat {
    padding-left: 0;
  }

  .stat::before {
    display: none;
  }

  .scroll-hint {
    display: none;
  }
}

@media (max-width: 560px) {
  .hero {
    padding: 108px 0 68px;
  }

  .tag {
    margin-bottom: 22px;
    font-size: 11.5px;
  }

  h1 {
    font-size: 38px;
  }

  .lede {
    font-size: 15.5px;
  }

  .stats {
    grid-template-columns: repeat(2, 1fr);
    gap: 24px 12px;
    margin-top: 42px;
    padding-top: 26px;
  }

  .stat-value {
    font-size: 28px;
  }
}
</style>
