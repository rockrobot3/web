<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'

const moods = [
  { id: 'happy', label: '开心', bubble: '你好，我是洛克三号' },
  { id: 'curious', label: '好奇', bubble: '换芯片？不用改代码' },
  { id: 'listening', label: '聆听', bubble: '我在听' },
  { id: 'thinking', label: '思考', bubble: '3 天完成部署' },
  { id: 'excited', label: '惊喜', bubble: '跨平台，超轻松' },
  { id: 'wink', label: '眨眼', bubble: '安全兜底，从不缺席' },
] as const

const moodIndex = ref(0)
const robotRef = ref<HTMLElement | null>(null)
const pointer = reactive({ x: 0, y: 0 })

const current = computed(() => moods[moodIndex.value])

let autoTimer = 0
let rafId = 0

function restartAuto() {
  window.clearInterval(autoTimer)
  autoTimer = window.setInterval(() => {
    moodIndex.value = (moodIndex.value + 1) % moods.length
  }, 5400)
}

function selectMood(index: number) {
  moodIndex.value = index
  restartAuto()
}

function nextMood() {
  selectMood((moodIndex.value + 1) % moods.length)
}

function onPointerMove(event: PointerEvent) {
  cancelAnimationFrame(rafId)
  rafId = requestAnimationFrame(() => {
    const el = robotRef.value
    if (!el) return
    const rect = el.getBoundingClientRect()
    const cx = rect.left + rect.width / 2
    const cy = rect.top + rect.height / 2
    pointer.x = Math.max(-1, Math.min(1, (event.clientX - cx) / (rect.width * 0.62)))
    pointer.y = Math.max(-1, Math.min(1, (event.clientY - cy) / (rect.height * 0.62)))
  })
}

const eyeStyle = computed(() => ({
  transform: `translate(${pointer.x * 6}px, ${pointer.y * 4}px)`,
}))

const headStyle = computed(() => {
  const tilt = current.value.id === 'curious' ? -2.4 : current.value.id === 'thinking' ? 2.2 : 0
  return {
    transform: `translate(${pointer.x * 2.4}px, ${pointer.y * 1.6}px) rotate(${pointer.x * 2 + tilt}deg)`,
  }
})

onMounted(() => {
  window.addEventListener('pointermove', onPointerMove, { passive: true })
  restartAuto()
})

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onPointerMove)
  window.clearInterval(autoTimer)
  cancelAnimationFrame(rafId)
})
</script>

<template>
  <div class="robot-stage">
    <div class="bubble-row">
      <transition name="bubble" mode="out-in">
        <div :key="current.id" class="bubble" role="status">{{ current.bubble }}</div>
      </transition>
    </div>

    <div ref="robotRef" class="robot-frame">
      <button
        class="robot-btn"
        type="button"
        aria-label="与洛克三号互动，点击切换表情"
        @click="nextMood"
      >
        <svg
          class="robot-svg"
          :class="`mood-${current.id}`"
          viewBox="20 26 360 334"
          role="img"
          aria-label="洛克三号机器人"
        >
          <defs>
            <radialGradient id="halo" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff8a3f" stop-opacity="0.24" />
              <stop offset="55%" stop-color="#ff6a1a" stop-opacity="0.06" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <linearGradient id="tv-shell" x1="0.12" y1="0" x2="0.88" y2="1">
              <stop offset="0%" stop-color="#343947" />
              <stop offset="38%" stop-color="#1e222b" />
              <stop offset="100%" stop-color="#0d0f14" />
            </linearGradient>
            <linearGradient id="tv-metal" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#333846" />
              <stop offset="100%" stop-color="#14171e" />
            </linearGradient>
            <radialGradient id="tv-screen" cx="50%" cy="30%" r="82%">
              <stop offset="0%" stop-color="#14151c" />
              <stop offset="58%" stop-color="#08090c" />
              <stop offset="100%" stop-color="#030304" />
            </radialGradient>
            <linearGradient id="eye-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#fff8ee" />
              <stop offset="46%" stop-color="#ffd6ae" />
              <stop offset="100%" stop-color="#ff9448" />
            </linearGradient>
            <linearGradient id="gloss" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#fff" stop-opacity="0.09" />
              <stop offset="100%" stop-color="#fff" stop-opacity="0" />
            </linearGradient>
            <linearGradient id="scan-grad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#ff9a52" stop-opacity="0" />
              <stop offset="50%" stop-color="#ff9a52" stop-opacity="0.16" />
              <stop offset="100%" stop-color="#ff9a52" stop-opacity="0" />
            </linearGradient>
            <radialGradient id="base-grad" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff8a3f" stop-opacity="0.28" />
              <stop offset="60%" stop-color="#ff6a1a" stop-opacity="0.08" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <pattern id="scanlines" width="4" height="4" patternUnits="userSpaceOnUse">
              <rect width="4" height="1" fill="rgba(255,255,255,0.035)" />
            </pattern>
            <clipPath id="tv-clip">
              <rect x="82" y="86" width="236" height="142" rx="16" />
            </clipPath>
          </defs>

          <circle class="halo" cx="200" cy="178" r="168" fill="url(#halo)" />

          <!-- 聆听声波 -->
          <g v-if="current.id === 'listening'" class="waves">
            <path d="M46 162 q-10 16 0 32" />
            <path d="M30 150 q-16 28 0 56" />
            <path d="M354 162 q10 16 0 32" />
            <path d="M370 150 q16 28 0 56" />
          </g>

          <!-- 思考指示点 -->
          <g v-if="current.id === 'thinking'" class="think-dots" aria-hidden="true">
            <circle cx="322" cy="78" r="3.2" />
            <circle cx="338" cy="60" r="5" />
            <circle cx="358" cy="38" r="7.6" />
          </g>

          <!-- 惊喜星芒 -->
          <g v-if="current.id === 'excited'" class="sparkles" aria-hidden="true">
            <path
              v-for="(pos, i) in [
                { x: 50, y: 92, s: 1 },
                { x: 350, y: 104, s: 0.8 },
                { x: 46, y: 250, s: 0.7 },
                { x: 354, y: 256, s: 0.9 },
              ]"
              :key="i"
              :transform="`translate(${pos.x} ${pos.y}) scale(${pos.s})`"
              d="M0 -8 L2.2 -2.2 L8 0 L2.2 2.2 L0 8 L-2.2 2.2 L-8 0 L-2.2 -2.2 Z"
              :style="{ animationDelay: `${i * 0.16}s` }"
            />
          </g>

          <g class="robot-body">
            <!-- 电视主体 -->
            <g class="head-group" :style="headStyle">
              <path
                class="shell"
                d="M86 62 H314 L340 88 V230 L316 254 H84 L60 230 V88 Z"
              />
              <path class="bevel" d="M88 70 H312 L334 92 V226 L312 248 H88 L66 226 V92 Z" />
              <path class="shell-gloss" d="M88 86 L106 66 H294 L312 86" />

              <rect class="screen" x="82" y="86" width="236" height="142" rx="16" />

              <g clip-path="url(#tv-clip)" aria-hidden="true">
                <rect x="82" y="86" width="236" height="142" fill="url(#scanlines)" />
                <path class="screen-gloss" d="M82 86 H196 L118 228 H82 Z" fill="url(#gloss)" />
                <rect class="scan" x="82" y="76" width="236" height="22" fill="url(#scan-grad)" />
              </g>

              <!-- 屏幕边缘装饰 -->
              <path class="hud-corner" d="M96 108 V98 H106" />
              <path class="hud-corner" d="M304 108 V98 H294" />
              <path class="hud-corner" d="M96 206 V216 H106" />
              <path class="hud-corner" d="M304 206 V216 H294" />

              <!-- 双眼神 -->
              <g class="eyes" :style="eyeStyle">
                <template v-if="current.id === 'happy'">
                  <path class="eye-arc" d="M140 164 Q159 138 178 164" />
                  <path class="eye-arc" d="M222 164 Q241 138 260 164" />
                </template>

                <template v-else-if="current.id === 'curious'">
                  <g class="eye-blink">
                    <rect class="eye-pill" x="140" y="132" width="36" height="48" rx="15" />
                    <circle class="eye-shine" cx="152" cy="146" r="5.4" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill small" x="230" y="144" width="22" height="30" rx="11" />
                    <circle class="eye-shine small" cx="238" cy="153" r="3.4" />
                  </g>
                </template>

                <template v-else-if="current.id === 'listening'">
                  <g class="eye-blink">
                    <rect class="eye-pill" x="144" y="136" width="30" height="42" rx="14" />
                    <circle class="eye-shine" cx="155" cy="149" r="4.8" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill" x="226" y="136" width="30" height="42" rx="14" />
                    <circle class="eye-shine" cx="237" cy="149" r="4.8" />
                  </g>
                  <g class="eq" aria-hidden="true">
                    <rect x="100" y="146" width="3.4" height="24" rx="1.7" />
                    <rect x="108" y="140" width="3.4" height="36" rx="1.7" />
                    <rect x="116" y="148" width="3.4" height="20" rx="1.7" />
                    <rect x="288" y="148" width="3.4" height="20" rx="1.7" />
                    <rect x="296" y="140" width="3.4" height="36" rx="1.7" />
                    <rect x="304" y="146" width="3.4" height="24" rx="1.7" />
                  </g>
                </template>

                <template v-else-if="current.id === 'thinking'">
                  <g class="eye-blink">
                    <rect class="eye-pill small" x="144" y="142" width="30" height="30" rx="13" />
                    <circle class="eye-shine small" cx="162" cy="152" r="3.8" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill small" x="226" y="142" width="30" height="30" rx="13" />
                    <circle class="eye-shine small" cx="244" cy="152" r="3.8" />
                  </g>
                </template>

                <template v-else-if="current.id === 'excited'">
                  <g class="eye-blink">
                    <rect class="eye-pill big" x="136" y="128" width="40" height="54" rx="17" />
                    <path class="eye-star" d="M156 142 L159.2 151.8 L169 155 L159.2 158.2 L156 168 L152.8 158.2 L143 155 L152.8 151.8 Z" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill big" x="224" y="128" width="40" height="54" rx="17" />
                    <path class="eye-star" d="M244 142 L247.2 151.8 L257 155 L247.2 158.2 L244 168 L240.8 158.2 L231 155 L240.8 151.8 Z" />
                  </g>
                </template>

                <template v-else>
                  <path class="eye-arc" d="M140 164 Q159 138 178 164" />
                  <g class="eye-blink">
                    <rect class="eye-pill" x="226" y="136" width="30" height="42" rx="14" />
                    <circle class="eye-shine" cx="237" cy="149" r="4.8" />
                  </g>
                </template>
              </g>

              <!-- 底边细节 -->
              <text class="tv-mark" x="92" y="243">ROCKROBOT 3</text>
              <rect class="tv-accent" x="152" y="239" width="96" height="2.4" rx="1.2" />
              <circle class="tv-led" cx="310" cy="240" r="2.8" />
            </g>

            <!-- 底座 -->
            <g class="stand" aria-hidden="true">
              <path class="stand-neck" d="M182 254 H218 L226 288 H174 Z" />
              <rect class="stand-base" x="142" y="288" width="116" height="12" rx="6" />
              <rect class="stand-accent" x="176" y="292.4" width="48" height="2.6" rx="1.3" />
            </g>
          </g>

          <!-- 悬浮底座光 -->
          <g class="base" aria-hidden="true">
            <ellipse class="base-glow" cx="200" cy="316" rx="106" ry="20" fill="url(#base-grad)" />
            <ellipse class="base-ring" cx="200" cy="316" rx="64" ry="8" />
            <circle class="base-node" cx="116" cy="316" r="2.2" />
            <circle class="base-node" cx="284" cy="316" r="2.2" />
          </g>
        </svg>
      </button>
    </div>

    <div class="mood-dots" role="tablist" aria-label="机器人表情">
      <button
        v-for="(m, i) in moods"
        :key="m.id"
        type="button"
        role="tab"
        class="mood-dot"
        :class="{ active: moodIndex === i }"
        :aria-selected="moodIndex === i"
        :aria-label="m.label"
        @click="selectMood(i)"
      ></button>
    </div>
  </div>
</template>

<style scoped>
.robot-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  max-width: 420px;
  margin: 0 auto;
}

.bubble-row {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 26px;
  margin-bottom: 2px;
}

.bubble {
  padding: 4px 14px;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0.02em;
  color: #c9c5d2;
  white-space: nowrap;
}

.bubble-enter-active,
.bubble-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.bubble-enter-from {
  opacity: 0;
  transform: translateY(6px);
}

.bubble-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

.robot-frame {
  width: 100%;
  max-width: clamp(250px, 44vh, 400px);
  mask-image: linear-gradient(180deg, #000 92%, transparent 100%);
}

.robot-btn {
  display: block;
  width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: inherit;
  -webkit-tap-highlight-color: transparent;
}

.robot-svg {
  display: block;
  width: 100%;
  height: auto;
  overflow: visible;
}

.halo {
  animation: halo-pulse 5.5s ease-in-out infinite;
  transform-origin: 200px 178px;
}

.robot-body {
  animation: float 6.4s ease-in-out infinite;
}

.head-group {
  transition: transform 0.28s var(--ease);
  transform-origin: 200px 248px;
}

.shell {
  fill: url(#tv-shell);
  stroke: rgba(255, 255, 255, 0.22);
  stroke-width: 1.8;
  stroke-linejoin: round;
  filter: drop-shadow(0 22px 44px rgba(0, 0, 0, 0.6))
    drop-shadow(0 0 26px rgba(255, 106, 26, 0.12));
}

.bevel {
  fill: none;
  stroke: rgba(255, 255, 255, 0.075);
  stroke-width: 1.2;
}

.shell-gloss {
  fill: none;
  stroke: rgba(255, 255, 255, 0.24);
  stroke-width: 1.6;
  stroke-linecap: round;
}

.screen {
  fill: url(#tv-screen);
  stroke: rgba(255, 255, 255, 0.1);
  stroke-width: 1.2;
}

.screen-gloss {
  opacity: 0.9;
}

.scan {
  animation: scan 5s linear infinite;
}

.hud-corner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.22);
  stroke-width: 1.4;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye-pill {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 12px rgba(255, 190, 140, 0.6));
}

.eye-pill.small {
  opacity: 0.96;
}

.eye-pill.big {
  filter: drop-shadow(0 0 16px rgba(255, 200, 150, 0.85));
}

.eye-shine {
  fill: rgba(255, 255, 255, 0.92);
}

.eye-shine.small {
  opacity: 0.85;
}

.eye-star {
  fill: #fff6ea;
}

.eye-arc {
  fill: none;
  stroke: url(#eye-grad);
  stroke-width: 9;
  stroke-linecap: round;
  filter: drop-shadow(0 0 10px rgba(255, 190, 140, 0.7));
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5.6s infinite;
}

.eq rect {
  fill: rgba(255, 176, 115, 0.8);
  transform-origin: center;
  transform-box: fill-box;
  animation: eq 0.9s ease-in-out infinite alternate;
}

.eq rect:nth-child(2n) {
  animation-delay: 0.2s;
}

.eq rect:nth-child(3n) {
  animation-delay: 0.4s;
}

.tv-mark {
  fill: rgba(255, 255, 255, 0.34);
  font-family: var(--mono);
  font-size: 7.6px;
  letter-spacing: 0.16em;
}

.tv-accent {
  fill: rgba(255, 122, 46, 0.62);
}

.tv-led {
  fill: var(--orange);
  filter: drop-shadow(0 0 7px rgba(255, 106, 26, 0.9));
  animation: led-pulse 2.4s ease-in-out infinite;
}

.mood-excited .tv-led {
  animation-duration: 0.8s;
}

.stand-neck {
  fill: url(#tv-metal);
  stroke: rgba(255, 255, 255, 0.13);
  stroke-width: 1.2;
}

.stand-base {
  fill: url(#tv-metal);
  stroke: rgba(255, 255, 255, 0.18);
  stroke-width: 1.2;
}

.stand-accent {
  fill: rgba(255, 122, 46, 0.68);
}

.mood-listening .robot-body {
  animation-duration: 4.4s;
}

.mood-thinking .robot-body {
  animation-duration: 7.4s;
}

.mood-excited .robot-body {
  animation: bounce 0.72s ease-in-out infinite;
}

.mood-wink .tv-mark {
  opacity: 0.7;
}

.waves path {
  fill: none;
  stroke: #ffb27a;
  stroke-width: 2.4;
  stroke-linecap: round;
  opacity: 0;
  animation: wave-out 1.7s ease-out infinite;
}

.waves path:nth-child(2),
.waves path:nth-child(4) {
  animation-delay: 0.34s;
}

.think-dots circle {
  fill: #ffb27a;
  opacity: 0.22;
  animation: dot-think 1.4s ease-in-out infinite;
}

.think-dots circle:nth-child(2) {
  animation-delay: 0.18s;
}

.think-dots circle:nth-child(3) {
  animation-delay: 0.36s;
}

.sparkles path {
  fill: #ffd0a8;
  opacity: 0;
  animation: sparkle 1.5s ease-in-out infinite;
  transform-box: fill-box;
  transform-origin: center;
}

.base-glow {
  animation: base-pulse 4s ease-in-out infinite;
  transform-origin: 200px 316px;
}

.base-ring {
  fill: none;
  stroke: rgba(255, 138, 63, 0.32);
  stroke-width: 1.3;
  transform-origin: 200px 316px;
  animation: base-ring 4s ease-in-out infinite;
}

.base-ring.outer {
  stroke: rgba(255, 255, 255, 0.1);
}

.base-node {
  fill: var(--orange);
  filter: drop-shadow(0 0 6px rgba(255, 106, 26, 0.9));
  animation: node-pulse 2.8s ease-in-out infinite;
}

.base-node:last-child {
  animation-delay: -1.4s;
}

.mood-dots {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}

.mood-dot {
  width: 5px;
  height: 5px;
  padding: 0;
  border: 0;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.24);
  transition: width 0.3s var(--ease), background 0.3s var(--ease);
}

.mood-dot:hover {
  background: rgba(255, 255, 255, 0.55);
}

.mood-dot.active {
  width: 18px;
  background: var(--orange);
  box-shadow: 0 0 10px rgba(255, 106, 26, 0.7);
}

@keyframes float {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-6px);
  }
}

@keyframes bounce {
  0%,
  100% {
    transform: translateY(0) scale(1, 1);
  }

  45% {
    transform: translateY(-10px) scale(1.012, 0.988);
  }

  65% {
    transform: translateY(-2px) scale(0.992, 1.008);
  }
}

@keyframes halo-pulse {
  0%,
  100% {
    opacity: 0.85;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.04);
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

@keyframes scan {
  0% {
    transform: translateY(0);
  }

  100% {
    transform: translateY(150px);
  }
}

@keyframes eq {
  from {
    transform: scaleY(0.45);
  }

  to {
    transform: scaleY(1);
  }
}

@keyframes led-pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.4;
  }
}

@keyframes wave-out {
  0% {
    opacity: 0;
    transform: scale(0.86);
  }

  30% {
    opacity: 0.9;
  }

  100% {
    opacity: 0;
    transform: scale(1.1);
  }
}

@keyframes dot-think {
  0%,
  100% {
    opacity: 0.22;
    transform: translateY(0);
  }

  50% {
    opacity: 1;
    transform: translateY(-3px);
  }
}

@keyframes sparkle {
  0%,
  100% {
    opacity: 0;
    transform: scale(0.4) rotate(0deg);
  }

  50% {
    opacity: 1;
    transform: scale(1.1) rotate(25deg);
  }
}

@keyframes base-pulse {
  0%,
  100% {
    opacity: 0.7;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.05);
  }
}

@keyframes base-ring {
  0%,
  100% {
    opacity: 0.45;
    transform: scale(0.95);
  }

  50% {
    opacity: 0.85;
    transform: scale(1.03);
  }
}

@keyframes node-pulse {
  0%,
  100% {
    opacity: 0.45;
  }

  50% {
    opacity: 1;
  }
}

@media (max-width: 520px) {
  .robot-frame {
    max-width: min(286px, 70vw);
  }

  .bubble {
    font-size: 12.5px;
  }

  .mood-dots {
    margin-top: 8px;
    gap: 7px;
  }
}
</style>
