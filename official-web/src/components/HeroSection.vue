<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { vReveal } from '../directives/reveal'

const messages = [
  '你好，我是洛克三号',
  '换芯片？不用改代码',
  '3 天完成整机部署',
  '安全兜底，从不缺席',
]

const bubbleIndex = ref(0)
const robotWrap = ref<HTMLElement | null>(null)
const eyeOffset = reactive({ x: 0, y: 0 })
const shown = reactive([0, 0, 0, 0])

const stats = [
  { value: 3, suffix: '天', label: '完成跨芯片部署' },
  { value: 6, suffix: '个', label: '核心能力模块' },
  { value: 2, suffix: '类', label: '硬件承载平台' },
  { value: 1, suffix: '套', label: '共享代码与契约' },
]

let bubbleTimer = 0
let frame = 0

function nextBubble() {
  bubbleIndex.value = (bubbleIndex.value + 1) % messages.length
}

function onPointerMove(event: PointerEvent) {
  const el = robotWrap.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  const cx = rect.left + rect.width / 2
  const cy = rect.top + rect.height / 2
  const nx = Math.max(-1, Math.min(1, (event.clientX - cx) / (rect.width * 0.6)))
  const ny = Math.max(-1, Math.min(1, (event.clientY - cy) / (rect.height * 0.6)))
  eyeOffset.x = nx * 7
  eyeOffset.y = ny * 5
}

function runCountUp() {
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (reduce) {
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

onMounted(() => {
  window.addEventListener('pointermove', onPointerMove, { passive: true })
  bubbleTimer = window.setInterval(nextBubble, 4200)
  runCountUp()
})

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onPointerMove)
  window.clearInterval(bubbleTimer)
  cancelAnimationFrame(frame)
})
</script>

<template>
  <section id="top" class="hero">
    <div class="hero-bg" aria-hidden="true">
      <div class="grid"></div>
      <div class="glow glow-a"></div>
      <div class="glow glow-b"></div>
    </div>

    <div class="container hero-inner">
      <div class="hero-copy" v-reveal>
        <span class="tag">
          <span class="tag-dot"></span>
          ROCKROBOT 3 · 洛克三号
        </span>
        <h1>
          同一台机器
          <br />
          跨越<span class="accent">芯片边界</span>
        </h1>
        <p class="lede">
          洛克三号是面向具身机器人的通用底座与机器人本体。同一套代码，
          换一块板卡、换一颗芯片，<strong>3 天</strong>完成整机部署，无需修改一行代码。
        </p>
        <div class="actions">
          <a class="btn btn-primary" href="#capabilities">
            探索能力
            <span class="btn-arrow" aria-hidden="true">→</span>
          </a>
          <a class="btn btn-ghost" href="#deploy">查看部署方式</a>
        </div>

        <dl class="stats">
          <div v-for="(item, i) in stats" :key="item.label" class="stat" v-reveal="120 + i * 90">
            <dt class="stat-value">
              {{ shown[i] }}<span class="stat-suffix">{{ item.suffix }}</span>
            </dt>
            <dd class="stat-label">{{ item.label }}</dd>
          </div>
        </dl>
      </div>

      <div class="hero-visual" v-reveal="160">
        <div ref="robotWrap" class="robot-wrap">
          <transition name="bubble" mode="out-in">
            <div :key="bubbleIndex" class="bubble">
              {{ messages[bubbleIndex] }}
            </div>
          </transition>

          <button
            class="robot-btn"
            type="button"
            aria-label="与洛克三号互动"
            @click="nextBubble"
          >
            <svg class="robot" viewBox="0 0 420 440" role="img" aria-label="洛克三号机器人形象">
              <defs>
                <radialGradient id="glow" cx="50%" cy="50%" r="50%">
                  <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.32" />
                  <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
                </radialGradient>
              </defs>

              <circle cx="210" cy="225" r="190" fill="url(#glow)" />
              <circle class="orbit" cx="210" cy="225" r="168" />
              <circle class="orbit orbit-2" cx="210" cy="225" r="198" />

              <line class="antenna-stem" x1="210" y1="96" x2="210" y2="58" />
              <circle class="antenna-tip" cx="210" cy="50" r="9" />

              <rect class="head" x="80" y="92" width="260" height="216" rx="76" />
              <rect class="face" x="108" y="130" width="204" height="140" rx="52" />

              <circle class="cheek" cx="128" cy="246" r="7" />
              <circle class="cheek" cx="292" cy="246" r="7" />

              <g
                class="eyes"
                :style="{ transform: `translate(${eyeOffset.x}px, ${eyeOffset.y}px)` }"
              >
                <rect class="eye" x="150" y="164" width="40" height="50" rx="20" />
                <rect class="eye" x="230" y="164" width="40" height="50" rx="20" />
              </g>

              <path class="mouth" d="M188 238 Q210 254 232 238" />

              <rect class="neck" x="186" y="308" width="48" height="28" rx="10" />
              <path class="body" d="M112 372 Q210 324 308 372 L308 404 Q308 420 292 420 L128 420 Q112 420 112 404 Z" />
              <rect class="chest" x="178" y="372" width="64" height="10" rx="5" />
            </svg>
          </button>

          <div class="hint" aria-hidden="true">移动视线 · 点击机器人</div>
        </div>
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
  padding: 156px 0 96px;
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
  animation: drift 14s ease-in-out infinite alternate;
}

.glow-a {
  width: 520px;
  height: 520px;
  top: -180px;
  right: -120px;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.45), transparent 70%);
}

.glow-b {
  width: 420px;
  height: 420px;
  bottom: -220px;
  left: -140px;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.22), transparent 70%);
  animation-delay: -6s;
}

.hero-inner {
  position: relative;
  display: grid;
  grid-template-columns: 1.05fr 0.95fr;
  align-items: center;
  gap: 48px;
}

.tag {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 8px 16px;
  margin-bottom: 28px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.04);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.18em;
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
  font-size: clamp(42px, 6vw, 72px);
  line-height: 1.12;
  letter-spacing: -0.02em;
}

.accent {
  color: var(--orange);
  position: relative;
}

.lede {
  max-width: 520px;
  font-size: 17px;
  line-height: 1.85;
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
  grid-template-columns: repeat(4, auto);
  justify-content: start;
  gap: 38px;
  margin: 56px 0 0;
  padding-top: 30px;
  border-top: 1px solid var(--line-dark);
}

.stat-value {
  font-size: 34px;
  font-weight: 700;
  line-height: 1;
  color: var(--text-on-dark);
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
  color: var(--text-on-dark-dim);
}

.hero-visual {
  display: flex;
  justify-content: center;
}

.robot-wrap {
  position: relative;
  width: 100%;
  max-width: 440px;
}

.bubble {
  position: absolute;
  top: 6px;
  right: 0;
  z-index: 2;
  padding: 10px 16px;
  border: 1px solid rgba(255, 106, 26, 0.45);
  border-radius: 14px 14px 14px 4px;
  background: rgba(22, 22, 27, 0.9);
  backdrop-filter: blur(8px);
  font-size: 14px;
  color: var(--text-on-dark);
  box-shadow: 0 16px 36px -20px rgba(255, 106, 26, 0.8);
  white-space: nowrap;
}

.bubble-enter-active,
.bubble-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.bubble-enter-from {
  opacity: 0;
  transform: translateY(8px);
}

.bubble-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}

.robot-btn {
  display: block;
  width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: inherit;
}

.robot {
  display: block;
  width: 100%;
  height: auto;
  animation: float 6s ease-in-out infinite;
}

.orbit {
  fill: none;
  stroke: rgba(255, 106, 26, 0.35);
  stroke-width: 1.2;
  stroke-dasharray: 4 10;
  transform-origin: 210px 225px;
  animation: spin 26s linear infinite;
}

.orbit-2 {
  stroke: rgba(255, 255, 255, 0.09);
  stroke-dasharray: 2 14;
  animation-direction: reverse;
  animation-duration: 34s;
}

.antenna-stem {
  stroke: rgba(255, 255, 255, 0.4);
  stroke-width: 3;
  stroke-linecap: round;
}

.antenna-tip {
  fill: var(--orange);
  animation: pulse 2.4s ease-in-out infinite;
}

.head {
  fill: #17171d;
  stroke: rgba(255, 255, 255, 0.16);
  stroke-width: 2;
}

.face {
  fill: #0b0b0e;
  stroke: rgba(255, 106, 26, 0.22);
  stroke-width: 1.5;
}

.cheek {
  fill: var(--orange);
  opacity: 0.4;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye {
  fill: var(--orange);
  filter: drop-shadow(0 0 12px rgba(255, 106, 26, 0.75));
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 4.6s infinite;
}

.eye:nth-child(2) {
  animation-delay: 0.06s;
}

.mouth {
  fill: none;
  stroke: rgba(255, 138, 69, 0.85);
  stroke-width: 5;
  stroke-linecap: round;
}

.neck {
  fill: #17171d;
}

.body {
  fill: #17171d;
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 2;
}

.chest {
  fill: var(--orange);
  opacity: 0.85;
}

.hint {
  margin-top: -6px;
  text-align: center;
  font-size: 12px;
  letter-spacing: 0.12em;
  color: rgba(255, 255, 255, 0.32);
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

@keyframes float {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-10px);
  }
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@keyframes blink {
  0%,
  92%,
  100% {
    transform: scaleY(1);
  }

  95% {
    transform: scaleY(0.08);
  }
}

@keyframes pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.45;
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

@keyframes drift {
  to {
    transform: translate3d(-30px, 24px, 0) scale(1.08);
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
    padding-top: 128px;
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

  .stats {
    grid-template-columns: repeat(4, 1fr);
    gap: 16px;
    text-align: center;
  }

  .robot-wrap {
    max-width: 340px;
  }

  .bubble {
    right: -6px;
    font-size: 13px;
  }

  .scroll-hint {
    display: none;
  }
}

@media (max-width: 560px) {
  .stats {
    grid-template-columns: repeat(2, 1fr);
    gap: 24px 12px;
  }

  .stat-value {
    font-size: 28px;
  }
}
</style>
