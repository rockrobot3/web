<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import RobotStage from './RobotStage.vue'

const heroEl = ref<HTMLElement | null>(null)
const shown = reactive([0, 0, 0, 0])

const stats = [
  { value: 3, suffix: '天', label: '完成部署' },
  { value: 6, suffix: '大', label: '核心能力' },
  { value: 2, suffix: '类', label: '硬件平台' },
  { value: 1, suffix: '套', label: '共享代码' },
]

let frame = 0
let raf = 0

function runCountUp() {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    stats.forEach((s, i) => (shown[i] = s.value))
    return
  }
  const start = performance.now()
  const duration = 1000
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
    el.style.setProperty('--px', `${nx * 24}px`)
    el.style.setProperty('--py', `${ny * 18}px`)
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
      <div class="glow"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy">
        <span class="tag" v-reveal>洛克三号 · Rockrobot 3</span>

        <h1 v-reveal="80">
          同一台机器
          <br />
          跨越<span class="accent">芯片边界</span>
        </h1>

        <p class="lede" v-reveal="150">换芯片不改代码，<strong>3 天</strong>完成部署。</p>

        <div class="actions" v-reveal="220">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#deploy">查看部署</a>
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
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  display: flex;
  align-items: center;
  min-height: 100vh;
  padding: 130px 0 88px;
  background: var(--ink);
  color: var(--text-on-dark);
  overflow: hidden;
}

.hero-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background-image:
    linear-gradient(rgba(255, 255, 255, 0.04) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 255, 255, 0.04) 1px, transparent 1px);
  background-size: 72px 72px;
  mask-image: radial-gradient(ellipse 75% 65% at 50% 40%, #000 25%, transparent 100%);
}

.glow {
  position: absolute;
  top: -160px;
  right: -120px;
  width: 620px;
  height: 620px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.4), transparent 68%);
  filter: blur(80px);
  transform: translate(var(--px, 0px), var(--py, 0px));
  transition: transform 0.5s var(--ease);
  will-change: transform;
}

.hero-inner {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1.05fr) minmax(0, 0.95fr);
  align-items: center;
  gap: 48px 56px;
}

.tag {
  display: inline-block;
  margin-bottom: 30px;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  color: var(--orange);
}

h1 {
  margin: 0 0 24px;
  font-size: clamp(44px, 5.8vw, 76px);
  line-height: 1.1;
  letter-spacing: -0.035em;
}

.accent {
  color: var(--orange);
}

.lede {
  font-size: clamp(17px, 1.6vw, 20px);
  color: var(--text-on-dark-dim);
}

.lede strong {
  color: var(--orange-bright);
  font-weight: 700;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 36px;
}

.stats {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 20px;
  max-width: 480px;
  margin: 56px 0 0;
  padding-top: 30px;
  border-top: 1px solid var(--line-dark);
}

.stat-value {
  font-size: 30px;
  font-weight: 700;
  line-height: 1;
  color: #fff;
}

.stat-suffix {
  margin-left: 2px;
  font-size: 13px;
  font-weight: 600;
  color: var(--orange);
}

.stat-label {
  margin: 8px 0 0;
  font-size: 12.5px;
  color: var(--text-on-dark-dim);
}

.hero-visual {
  display: flex;
  justify-content: center;
}

@media (max-width: 980px) {
  .hero {
    min-height: 0;
    padding: 116px 0 80px;
  }

  .hero-inner {
    grid-template-columns: 1fr;
    gap: 48px;
    text-align: center;
  }

  .lede {
    margin: 0 auto;
  }

  .actions {
    justify-content: center;
  }

  .stats {
    margin-left: auto;
    margin-right: auto;
    text-align: center;
  }
}

@media (max-width: 560px) {
  .hero {
    padding: 104px 0 64px;
  }

  .tag {
    margin-bottom: 22px;
  }

  h1 {
    font-size: 40px;
  }

  .stats {
    gap: 20px 10px;
    margin-top: 44px;
    padding-top: 26px;
  }

  .stat-value {
    font-size: 26px;
  }
}
</style>
