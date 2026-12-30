<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'

const moods = [
  { id: 'happy', label: '开心', bubble: '你好，我是洛克三号' },
  { id: 'curious', label: '好奇', bubble: '换芯片？不用改代码' },
  { id: 'listening', label: '聆听', bubble: '我在听，请说～' },
  { id: 'thinking', label: '思考', bubble: '3 天完成整机部署' },
  { id: 'excited', label: '惊喜', bubble: '跨平台，超轻松！' },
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
  }, 5200)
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
  transform: `translate(${pointer.x * 7}px, ${pointer.y * 5}px)`,
}))

const headStyle = computed(() => {
  const moodTilt =
    current.value.id === 'curious' ? -5 : current.value.id === 'thinking' ? 5 : 0
  return {
    transform: `translate(${pointer.x * 4}px, ${pointer.y * 3}px) rotate(${pointer.x * 3 + moodTilt}deg)`,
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
    <transition name="bubble" mode="out-in">
      <div :key="current.id" class="bubble" role="status">{{ current.bubble }}</div>
    </transition>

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
          viewBox="0 0 440 470"
          role="img"
          aria-label="洛克三号机器人"
        >
          <defs>
            <radialGradient id="halo" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.34" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
          </defs>

          <circle class="halo" cx="220" cy="242" r="200" fill="url(#halo)" />
          <circle class="orbit" cx="220" cy="242" r="178" />
          <circle class="orbit orbit-2" cx="220" cy="242" r="206" />
          <ellipse class="ground" cx="220" cy="446" rx="120" ry="11" />

          <!-- 聆听声波 -->
          <g v-if="current.id === 'listening'" class="waves">
            <path d="M78 202 q-16 42 0 84" />
            <path d="M58 184 q-26 60 0 120" />
            <path d="M362 202 q16 42 0 84" />
            <path d="M382 184 q26 60 0 120" />
          </g>

          <!-- 思考气泡点 -->
          <g v-if="current.id === 'thinking'" class="think-dots">
            <circle cx="336" cy="108" r="6" />
            <circle cx="356" cy="90" r="8" />
            <circle cx="382" cy="66" r="11" />
          </g>

          <!-- 惊喜星光 -->
          <g v-if="current.id === 'excited'" class="sparkles">
            <path
              v-for="(pos, i) in [
                { x: 62, y: 120, s: 1 },
                { x: 384, y: 152, s: 0.8 },
                { x: 46, y: 330, s: 0.7 },
                { x: 396, y: 344, s: 1 },
              ]"
              :key="i"
              :transform="`translate(${pos.x} ${pos.y}) scale(${pos.s})`"
              d="M0 -10 L2.8 -2.8 L10 0 L2.8 2.8 L0 10 L-2.8 2.8 L-10 0 L-2.8 -2.8 Z"
              :style="{ animationDelay: `${i * 0.18}s` }"
            />
          </g>

          <g class="robot-body">
            <!-- 天线 -->
            <g class="antenna">
              <path class="antenna-stem" d="M220 112 Q220 82 228 64" />
              <circle class="antenna-tip" cx="230" cy="56" r="10" />
              <circle class="antenna-ring" cx="230" cy="56" r="17" />
            </g>

            <!-- 头部 -->
            <g class="head-group" :style="headStyle">
              <rect class="ear" x="68" y="180" width="22" height="58" rx="11" />
              <rect class="ear" x="350" y="180" width="22" height="58" rx="11" />
              <circle class="ear-light" cx="79" cy="209" r="4" />
              <circle class="ear-light" cx="361" cy="209" r="4" />

              <rect class="head" x="92" y="108" width="256" height="198" rx="84" />
              <path class="gloss" d="M154 124 Q220 108 286 124" />
              <rect class="visor" x="116" y="142" width="208" height="128" rx="54" />

              <ellipse
                v-if="['happy', 'excited', 'wink'].includes(current.id)"
                class="blush"
                cx="142"
                cy="238"
                rx="15"
                ry="8"
              />
              <ellipse
                v-if="['happy', 'excited', 'wink'].includes(current.id)"
                class="blush"
                cx="298"
                cy="238"
                rx="15"
                ry="8"
              />

              <!-- 眼睛：随表情变化 -->
              <g class="eyes" :style="eyeStyle">
                <template v-if="current.id === 'happy' || current.id === 'listening'">
                  <g class="eye-blink">
                    <circle class="eye" cx="176" cy="198" r="18" />
                    <circle class="eye-shine" cx="169" cy="191" r="5" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye" cx="264" cy="198" r="18" />
                    <circle class="eye-shine" cx="257" cy="191" r="5" />
                  </g>
                </template>

                <template v-else-if="current.id === 'curious'">
                  <path class="brow" d="M248 168 q14 -9 28 -2" />
                  <g class="eye-blink">
                    <circle class="eye" cx="176" cy="200" r="19" />
                    <circle class="eye-shine" cx="169" cy="193" r="5" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye small" cx="264" cy="196" r="14" />
                    <circle class="eye-shine small" cx="259" cy="191" r="3.6" />
                  </g>
                </template>

                <template v-else-if="current.id === 'thinking'">
                  <g class="eye-blink">
                    <circle class="eye squint" cx="176" cy="200" r="15" />
                    <circle class="eye-shine" cx="171" cy="194" r="4.4" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye squint" cx="264" cy="200" r="15" />
                    <circle class="eye-shine" cx="259" cy="194" r="4.4" />
                  </g>
                </template>

                <template v-else-if="current.id === 'excited'">
                  <path
                    class="star-eye"
                    d="M176 168 L183 189 L204 196 L183 203 L176 224 L169 203 L148 196 L169 189 Z"
                  />
                  <path
                    class="star-eye"
                    d="M264 168 L271 189 L292 196 L271 203 L264 224 L257 203 L236 196 L257 189 Z"
                  />
                </template>

                <template v-else>
                  <path class="eye-arc" d="M152 202 Q176 176 200 202" />
                  <g class="eye-blink">
                    <circle class="eye" cx="264" cy="198" r="18" />
                    <circle class="eye-shine" cx="257" cy="191" r="5" />
                  </g>
                </template>
              </g>

              <!-- 嘴巴 -->
              <path
                v-if="current.id === 'happy' || current.id === 'wink'"
                class="mouth"
                d="M198 232 Q220 250 242 232"
              />
              <circle v-else-if="current.id === 'curious'" class="mouth-o" cx="220" cy="236" r="7" />
              <path
                v-else-if="current.id === 'listening'"
                class="mouth"
                d="M204 236 Q220 244 236 236"
              />
              <path
                v-else-if="current.id === 'thinking'"
                class="mouth"
                d="M202 236 q9 -9 18 0 q9 9 18 0"
              />
              <ellipse v-else class="mouth-open" cx="220" cy="234" rx="16" ry="12" />
            </g>

            <!-- 身体 -->
            <g class="torso">
              <rect class="neck" x="196" y="306" width="48" height="26" rx="11" />
              <g class="arm arm-left">
                <rect x="82" y="346" width="26" height="66" rx="13" />
              </g>
              <g class="arm arm-right">
                <rect x="332" y="346" width="26" height="66" rx="13" />
              </g>
              <path
                class="body"
                d="M116 374 Q220 322 324 374 L324 406 Q324 426 304 426 L136 426 Q116 426 116 406 Z"
              />
              <rect class="chest" x="186" y="374" width="68" height="10" rx="5" />
              <circle class="chest-dot" cx="220" cy="401" r="4" />
            </g>
          </g>
        </svg>
      </button>
    </div>

    <div class="mood-bar" role="tablist" aria-label="机器人表情">
      <button
        v-for="(m, i) in moods"
        :key="m.id"
        type="button"
        role="tab"
        class="mood-btn"
        :class="{ active: moodIndex === i }"
        :aria-selected="moodIndex === i"
        @click="selectMood(i)"
      >
        {{ m.label }}
      </button>
    </div>
    <p class="hint">点击机器人或表情切换 · 它会看着你</p>
  </div>
</template>

<style scoped>
.robot-stage {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  max-width: 460px;
  margin: 0 auto;
}

.bubble {
  position: relative;
  z-index: 3;
  margin-bottom: 6px;
  padding: 10px 18px;
  border: 1px solid rgba(255, 106, 26, 0.45);
  border-radius: 14px 14px 14px 4px;
  background: rgba(22, 22, 27, 0.92);
  backdrop-filter: blur(8px);
  font-size: 14px;
  font-weight: 500;
  color: var(--text-on-dark);
  white-space: nowrap;
  box-shadow: 0 16px 38px -20px rgba(255, 106, 26, 0.85);
}

.bubble::after {
  content: '';
  position: absolute;
  left: 50%;
  bottom: -6px;
  width: 10px;
  height: 10px;
  background: rgba(22, 22, 27, 0.92);
  border-right: 1px solid rgba(255, 106, 26, 0.45);
  border-bottom: 1px solid rgba(255, 106, 26, 0.45);
  transform: translateX(-50%) rotate(45deg);
}

.bubble-enter-active,
.bubble-leave-active {
  transition: opacity 0.22s var(--ease), transform 0.22s var(--ease);
}

.bubble-enter-from {
  opacity: 0;
  transform: translateY(8px) scale(0.98);
}

.bubble-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}

.robot-frame {
  width: 100%;
  max-width: 420px;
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
  animation: halo-pulse 4.5s ease-in-out infinite;
  transform-origin: 220px 242px;
}

.orbit {
  fill: none;
  stroke: rgba(255, 106, 26, 0.35);
  stroke-width: 1.2;
  stroke-dasharray: 4 10;
  transform-origin: 220px 242px;
  animation: spin 30s linear infinite;
}

.orbit-2 {
  stroke: rgba(255, 255, 255, 0.09);
  stroke-dasharray: 2 14;
  animation-direction: reverse;
  animation-duration: 40s;
}

.ground {
  fill: rgba(0, 0, 0, 0.45);
  animation: ground 6s ease-in-out infinite;
  transform-origin: 220px 446px;
}

.robot-body {
  animation: float 6s ease-in-out infinite;
}

.antenna-stem {
  fill: none;
  stroke: rgba(255, 255, 255, 0.38);
  stroke-width: 3;
  stroke-linecap: round;
}

.antenna-tip {
  fill: var(--orange);
  animation: tip-pulse 2.6s ease-in-out infinite;
  transform-origin: 230px 56px;
}

.antenna-ring {
  fill: none;
  stroke: rgba(255, 106, 26, 0.5);
  stroke-width: 1.4;
  transform-origin: 230px 56px;
  animation: ring-ping 2.6s ease-out infinite;
}

.head-group {
  transition: transform 0.28s var(--ease);
  transform-origin: 220px 300px;
}

.ear {
  fill: #1d1d24;
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 1.5;
}

.ear-light {
  fill: var(--orange);
  opacity: 0.85;
}

.head {
  fill: #17171e;
  stroke: rgba(255, 255, 255, 0.17);
  stroke-width: 2;
}

.gloss {
  fill: none;
  stroke: rgba(255, 255, 255, 0.09);
  stroke-width: 3;
  stroke-linecap: round;
}

.visor {
  fill: #08080b;
  stroke: rgba(255, 106, 26, 0.28);
  stroke-width: 1.6;
}

.blush {
  fill: var(--orange);
  opacity: 0.42;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5s infinite;
}

.eye {
  fill: var(--orange);
  filter: drop-shadow(0 0 12px rgba(255, 106, 26, 0.8));
}

.eye.small {
  opacity: 0.92;
}

.eye.squint {
  opacity: 0.9;
}

.eye-shine {
  fill: rgba(255, 255, 255, 0.82);
  animation: shine 5s infinite;
}

.eye-shine.small {
  opacity: 0.75;
}

.eye-arc {
  fill: none;
  stroke: var(--orange);
  stroke-width: 8;
  stroke-linecap: round;
  filter: drop-shadow(0 0 10px rgba(255, 106, 26, 0.7));
}

.brow {
  fill: none;
  stroke: rgba(255, 138, 69, 0.9);
  stroke-width: 4;
  stroke-linecap: round;
}

.star-eye {
  fill: var(--orange);
  filter: drop-shadow(0 0 14px rgba(255, 106, 26, 0.95));
  transform-origin: center;
  transform-box: fill-box;
  animation: twinkle 1.4s ease-in-out infinite alternate;
}

.mouth {
  fill: none;
  stroke: var(--orange-bright);
  stroke-width: 5;
  stroke-linecap: round;
}

.mouth-o {
  fill: none;
  stroke: var(--orange-bright);
  stroke-width: 4.5;
}

.mouth-open {
  fill: var(--orange-bright);
  animation: mouth-bounce 0.9s ease-in-out infinite alternate;
  transform-origin: center;
  transform-box: fill-box;
}

.neck {
  fill: #17171e;
}

.arm rect {
  fill: #1b1b22;
  stroke: rgba(255, 255, 255, 0.13);
  stroke-width: 1.5;
}

.arm-left {
  transform-origin: 95px 360px;
  transition: transform 0.3s var(--ease);
}

.arm-right {
  transform-origin: 345px 360px;
  transition: transform 0.3s var(--ease);
}

.body {
  fill: #17171e;
  stroke: rgba(255, 255, 255, 0.15);
  stroke-width: 2;
}

.chest {
  fill: var(--orange);
  opacity: 0.85;
}

.chest-dot {
  fill: rgba(255, 255, 255, 0.35);
  animation: dot-pulse 2.4s ease-in-out infinite;
}

/* 聆听声波 */
.waves path {
  fill: none;
  stroke: var(--orange);
  stroke-width: 3;
  stroke-linecap: round;
  opacity: 0;
  animation: wave-out 1.6s ease-out infinite;
}

.waves path:nth-child(2),
.waves path:nth-child(4) {
  animation-delay: 0.35s;
}

/* 思考气泡 */
.think-dots circle {
  fill: var(--orange);
  opacity: 0.25;
  animation: dot-think 1.4s ease-in-out infinite;
}

.think-dots circle:nth-child(2) {
  animation-delay: 0.18s;
}

.think-dots circle:nth-child(3) {
  animation-delay: 0.36s;
}

/* 星光 */
.sparkles path {
  fill: var(--orange-bright);
  opacity: 0;
  animation: sparkle 1.3s ease-in-out infinite;
  transform-box: fill-box;
  transform-origin: center;
}

/* 表情状态联动 */
.mood-curious .head-group {
  filter: drop-shadow(0 0 18px rgba(255, 106, 26, 0.12));
}

.mood-listening .robot-body {
  animation-duration: 4.2s;
}

.mood-thinking .robot-body {
  animation-duration: 7s;
}

.mood-excited .robot-body {
  animation: bounce 0.7s ease-in-out infinite;
}

.mood-excited .arm-left {
  transform: rotate(-26deg);
  transition: transform 0.25s var(--ease);
}

.mood-excited .arm-right {
  transform: rotate(26deg);
  transition: transform 0.25s var(--ease);
}

.mood-excited .antenna-stem {
  animation: wiggle 0.5s ease-in-out infinite alternate;
  transform-origin: 220px 112px;
}

.mood-wink .ear-light {
  animation: blink-light 2.4s ease-in-out infinite;
}

.mood-bar {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 10px;
}

.mood-btn {
  padding: 8px 15px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.03);
  color: var(--text-on-dark-dim);
  font-size: 13px;
  font-weight: 500;
  transition:
    background 0.25s var(--ease),
    border-color 0.25s var(--ease),
    color 0.25s var(--ease),
    transform 0.25s var(--ease);
}

.mood-btn:hover {
  border-color: rgba(255, 106, 26, 0.55);
  color: #fff;
  transform: translateY(-1px);
}

.mood-btn.active {
  background: var(--orange);
  border-color: var(--orange);
  color: #170b03;
  font-weight: 700;
}

.hint {
  margin-top: 14px;
  font-size: 12px;
  letter-spacing: 0.1em;
  color: rgba(255, 255, 255, 0.32);
  text-align: center;
}

@keyframes float {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-9px);
  }
}

@keyframes bounce {
  0%,
  100% {
    transform: translateY(0) scale(1, 1);
  }

  45% {
    transform: translateY(-14px) scale(1.01, 0.99);
  }

  65% {
    transform: translateY(-2px) scale(0.99, 1.01);
  }
}

@keyframes ground {
  0%,
  100% {
    opacity: 0.9;
    transform: scaleX(1);
  }

  50% {
    opacity: 0.55;
    transform: scaleX(0.86);
  }
}

@keyframes spin {
  to {
    transform: rotate(360deg);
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
    transform: scale(1.06);
  }
}

@keyframes tip-pulse {
  0%,
  100% {
    opacity: 1;
    transform: scale(1);
  }

  50% {
    opacity: 0.55;
    transform: scale(0.86);
  }
}

@keyframes ring-ping {
  0% {
    opacity: 0.7;
    transform: scale(0.6);
  }

  80%,
  100% {
    opacity: 0;
    transform: scale(1.5);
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

@keyframes shine {
  0%,
  92%,
  100% {
    opacity: 1;
  }

  95% {
    opacity: 0;
  }
}

@keyframes twinkle {
  from {
    transform: scale(0.9) rotate(-4deg);
  }

  to {
    transform: scale(1.06) rotate(4deg);
  }
}

@keyframes mouth-bounce {
  to {
    transform: scaleY(1.18);
  }
}

@keyframes wiggle {
  from {
    transform: rotate(-8deg);
  }

  to {
    transform: rotate(8deg);
  }
}

@keyframes blink-light {
  0%,
  100% {
    opacity: 0.85;
  }

  50% {
    opacity: 0.25;
  }
}

@keyframes dot-pulse {
  0%,
  100% {
    opacity: 0.35;
  }

  50% {
    opacity: 1;
  }
}

@keyframes wave-out {
  0% {
    opacity: 0;
    transform: scale(0.85);
  }

  30% {
    opacity: 0.9;
  }

  100% {
    opacity: 0;
    transform: scale(1.12);
  }
}

@keyframes dot-think {
  0%,
  100% {
    opacity: 0.25;
    transform: translateY(0);
  }

  50% {
    opacity: 1;
    transform: translateY(-5px);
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

@media (max-width: 520px) {
  .robot-frame {
    max-width: 320px;
  }

  .bubble {
    font-size: 13px;
    padding: 8px 14px;
  }

  .mood-bar {
    gap: 6px;
  }

  .mood-btn {
    padding: 7px 12px;
    font-size: 12.5px;
  }
}
</style>
