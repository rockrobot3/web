<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import AuroraCanvas from './AuroraCanvas.vue'
import RobotStage from './RobotStage.vue'

const heroEl = ref<HTMLElement | null>(null)
const shown = reactive([0, 0, 0, 0])

const stats = [
  { value: 3, suffix: '天', label: '完成部署' },
  { value: 6, suffix: '大', label: '核心能力' },
  { value: 2, suffix: '类', label: '硬件平台' },
  { value: 1, suffix: '套', label: '共享代码' },
]

const chips = [
  { label: '语音对话', pos: 'a' },
  { label: '表情交互', pos: 'b' },
  { label: '运动控制', pos: 'c' },
  { label: '电源管理', pos: 'd' },
  { label: '开机自校验', pos: 'e' },
  { label: '固件自更新', pos: 'f' },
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
    el.style.setProperty('--px', `${nx * 30}px`)
    el.style.setProperty('--py', `${ny * 22}px`)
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
      <div class="aurora aurora-a"></div>
      <div class="aurora aurora-b"></div>
      <div class="aurora aurora-c"></div>
      <div class="grid"></div>
      <AuroraCanvas />
      <div class="vignette"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy">
        <span class="eyebrow" v-reveal>
          <span class="dot"></span>
          ROCKROBOT 3 · 洛克三号
        </span>

        <h1 v-reveal="80">
          同一台机器
          <br />
          <span class="grad-text">跨越芯片边界</span>
        </h1>

        <p class="lede" v-reveal="160">换芯片不改代码，<strong>3 天</strong>完成部署。</p>

        <div class="actions" v-reveal="230">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#deploy">查看部署</a>
        </div>
      </div>

      <div class="hero-stage" v-reveal="300">
        <div class="stage-aura" aria-hidden="true"></div>
        <span
          v-for="chip in chips"
          :key="chip.label"
          class="float-chip"
          :class="`chip-${chip.pos}`"
          aria-hidden="true"
        >
          <i></i>
          {{ chip.label }}
        </span>
        <div class="robot-slot">
          <RobotStage />
        </div>
      </div>

      <dl class="stats glass" v-reveal="360">
        <div v-for="(item, i) in stats" :key="item.label" class="stat">
          <dt class="stat-value">
            {{ shown[i] }}<span class="stat-suffix">{{ item.suffix }}</span>
          </dt>
          <dd class="stat-label">{{ item.label }}</dd>
        </div>
      </dl>
    </div>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  min-height: 100vh;
  padding: 148px 0 84px;
  overflow: hidden;
  background: var(--bg);
  color: var(--text);
}

.hero-bg {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.aurora {
  position: absolute;
  border-radius: 50%;
  filter: blur(110px);
  will-change: transform;
  transition: transform 0.8s var(--ease);
}

.aurora-a {
  top: -260px;
  left: 50%;
  width: 820px;
  height: 640px;
  margin-left: -410px;
  background: radial-gradient(ellipse at center, rgba(255, 106, 26, 0.42), rgba(255, 106, 26, 0) 68%);
  transform: translate(var(--px, 0px), var(--py, 0px));
  animation: breathe 9s ease-in-out infinite;
}

.aurora-b {
  top: 26%;
  right: -240px;
  width: 560px;
  height: 560px;
  background: radial-gradient(circle, rgba(255, 158, 82, 0.22), transparent 68%);
  transform: translate(calc(var(--px, 0px) * -0.7), calc(var(--py, 0px) * -0.7));
}

.aurora-c {
  bottom: -220px;
  left: -200px;
  width: 520px;
  height: 520px;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.18), transparent 70%);
}

.grid {
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(rgba(255, 255, 255, 0.035) 1px, transparent 1px),
    linear-gradient(90deg, rgba(255, 255, 255, 0.035) 1px, transparent 1px);
  background-size: 76px 76px;
  mask-image: radial-gradient(ellipse 72% 58% at 50% 32%, #000 20%, transparent 100%);
}

.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(ellipse 90% 80% at 50% 30%, transparent 40%, rgba(5, 5, 6, 0.75) 100%);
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
  padding: 8px 18px;
  margin-bottom: 32px;
  border: 1px solid var(--line-strong);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.035);
  backdrop-filter: blur(8px);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.18em;
  color: var(--text-muted);
}

.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 0 0 rgba(255, 106, 26, 0.6);
  animation: ping 2.2s ease-out infinite;
}

h1 {
  margin: 0 0 26px;
  font-size: clamp(44px, 7.4vw, 96px);
  line-height: 1.08;
  letter-spacing: -0.045em;
  font-weight: 800;
}

.lede {
  font-size: clamp(17px, 1.8vw, 21px);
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
  margin-top: 36px;
}

.hero-stage {
  position: relative;
  width: 100%;
  max-width: 980px;
  margin-top: 28px;
  padding: 10px 0 0;
}

.stage-aura {
  position: absolute;
  left: 50%;
  top: 46%;
  width: 560px;
  height: 560px;
  margin: -280px 0 0 -280px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.16), transparent 66%);
  filter: blur(20px);
  animation: aura 7s ease-in-out infinite;
  pointer-events: none;
}

.robot-slot {
  position: relative;
  z-index: 2;
  display: flex;
  justify-content: center;
}

.float-chip {
  position: absolute;
  z-index: 3;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 9px 16px;
  border: 1px solid var(--line-strong);
  border-radius: 999px;
  background: rgba(16, 16, 20, 0.72);
  backdrop-filter: blur(12px);
  font-size: 13px;
  font-weight: 500;
  color: #e8e4de;
  white-space: nowrap;
  box-shadow: 0 18px 40px -26px rgba(0, 0, 0, 0.9);
  animation: bob 6s ease-in-out infinite;
  pointer-events: none;
}

.float-chip i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 10px rgba(255, 106, 26, 0.9);
}

.chip-a {
  left: 2%;
  top: 16%;
}

.chip-b {
  left: 5%;
  top: 46%;
  animation-delay: -2s;
}

.chip-c {
  left: 1%;
  top: 76%;
  animation-delay: -4s;
}

.chip-d {
  right: 2%;
  top: 16%;
  animation-delay: -1s;
}

.chip-e {
  right: 5%;
  top: 46%;
  animation-delay: -3s;
}

.chip-f {
  right: 1%;
  top: 76%;
  animation-delay: -5s;
}

.stats {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  width: 100%;
  max-width: 820px;
  margin: 36px 0 0;
  padding: 26px 12px;
}

.stat {
  padding: 0 16px;
  border-left: 1px solid var(--line);
}

.stat:first-child {
  border-left: 0;
}

.stat-value {
  font-size: 32px;
  font-weight: 700;
  line-height: 1;
  color: #fff;
  letter-spacing: -0.02em;
}

.stat-suffix {
  margin-left: 3px;
  font-size: 13px;
  font-weight: 600;
  color: var(--orange);
}

.stat-label {
  margin: 9px 0 0;
  font-size: 12.5px;
  color: var(--text-muted);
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
    transform: scale(1.08);
  }
}

@keyframes bob {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-9px);
  }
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

@media (max-width: 1020px) {
  .float-chip {
    display: none;
  }

  .hero {
    padding-top: 120px;
  }

  .robot-slot {
    margin-top: 8px;
  }
}

@media (max-width: 640px) {
  .hero {
    padding: 104px 0 64px;
  }

  .eyebrow {
    margin-bottom: 24px;
    font-size: 11px;
  }

  h1 {
    font-size: 42px;
  }

  .stats {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 22px 0;
    padding: 24px 8px;
    margin-top: 24px;
  }

  .stat {
    border-left: 0;
  }

  .stat:nth-child(even) {
    border-left: 1px solid var(--line);
  }

  .stat-value {
    font-size: 27px;
  }
}
</style>
