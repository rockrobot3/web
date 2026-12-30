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
  transform: `translate(${pointer.x * 6}px, ${pointer.y * 4}px)`,
}))

const headStyle = computed(() => {
  const tilt = current.value.id === 'curious' ? -4 : current.value.id === 'thinking' ? 4 : 0
  return {
    transform: `translate(${pointer.x * 3}px, ${pointer.y * 2}px) rotate(${pointer.x * 2.4 + tilt}deg)`,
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
          viewBox="30 20 380 390"
          role="img"
          aria-label="洛克三号机器人"
        >
          <defs>
            <radialGradient id="halo" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.28" />
              <stop offset="55%" stop-color="#ff6a1a" stop-opacity="0.07" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <linearGradient id="head-grad" x1="0" y1="0" x2="0.6" y2="1">
              <stop offset="0%" stop-color="#1d1d26" />
              <stop offset="55%" stop-color="#121218" />
              <stop offset="100%" stop-color="#0a0a0e" />
            </linearGradient>
            <radialGradient id="visor-grad" cx="50%" cy="34%" r="78%">
              <stop offset="0%" stop-color="#19181f" />
              <stop offset="60%" stop-color="#0a0a0e" />
              <stop offset="100%" stop-color="#040406" />
            </radialGradient>
            <linearGradient id="eye-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#ffd4ad" />
              <stop offset="48%" stop-color="#ff9448" />
              <stop offset="100%" stop-color="#ff5a05" />
            </linearGradient>
            <linearGradient id="mouth-grad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#ffb27a" />
              <stop offset="100%" stop-color="#ff6a1a" />
            </linearGradient>
            <radialGradient id="base-grad" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff7a2e" stop-opacity="0.34" />
              <stop offset="60%" stop-color="#ff6a1a" stop-opacity="0.1" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
          </defs>

          <circle class="halo" cx="220" cy="200" r="178" fill="url(#halo)" />

          <!-- 聆听声波 -->
          <g v-if="current.id === 'listening'" class="waves">
            <path d="M72 196 q-14 36 0 72" />
            <path d="M52 178 q-24 54 0 108" />
            <path d="M368 196 q14 36 0 72" />
            <path d="M388 178 q24 54 0 108" />
          </g>

          <!-- 思考气泡 -->
          <g v-if="current.id === 'thinking'" class="think-dots">
            <circle cx="334" cy="96" r="5" />
            <circle cx="354" cy="78" r="7" />
            <circle cx="378" cy="54" r="10" />
          </g>

          <!-- 惊喜星光 -->
          <g v-if="current.id === 'excited'" class="sparkles">
            <path
              v-for="(pos, i) in [
                { x: 64, y: 112, s: 1 },
                { x: 380, y: 140, s: 0.8 },
                { x: 48, y: 306, s: 0.7 },
                { x: 392, y: 320, s: 0.95 },
              ]"
              :key="i"
              :transform="`translate(${pos.x} ${pos.y}) scale(${pos.s})`"
              d="M0 -9 L2.5 -2.5 L9 0 L2.5 2.5 L0 9 L-2.5 2.5 L-9 0 L-2.5 -2.5 Z"
              :style="{ animationDelay: `${i * 0.18}s` }"
            />
          </g>

          <g class="robot-body">
            <!-- 天线 -->
            <g class="antenna">
              <path class="antenna-stem" d="M220 94 Q220 66 228 48" />
              <circle class="antenna-tip" cx="230" cy="40" r="9" />
              <circle class="antenna-ring" cx="230" cy="40" r="16" />
            </g>

            <!-- 头部 -->
            <g class="head-group" :style="headStyle">
              <rect class="head" x="84" y="92" width="272" height="204" rx="92" />
              <path class="gloss" d="M142 112 Q220 94 298 112" />
              <rect class="visor" x="112" y="130" width="216" height="136" rx="60" />
              <path class="visor-glint" d="M140 150 Q176 138 210 140" />

              <!-- 眼睛 -->
              <g class="eyes" :style="eyeStyle">
                <template v-if="current.id === 'happy'">
                  <path class="eye-arc" d="M146 204 Q172 172 198 204" />
                  <path class="eye-arc" d="M242 204 Q268 172 294 204" />
                </template>

                <template v-else-if="current.id === 'listening'">
                  <g class="eye-blink">
                    <circle class="eye" cx="172" cy="196" r="19" />
                    <circle class="eye-shine" cx="165" cy="188" r="5.2" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye" cx="268" cy="196" r="19" />
                    <circle class="eye-shine" cx="261" cy="188" r="5.2" />
                  </g>
                </template>

                <template v-else-if="current.id === 'curious'">
                  <path class="brow" d="M250 162 q16 -10 32 -2" />
                  <g class="eye-blink">
                    <circle class="eye" cx="172" cy="198" r="20" />
                    <circle class="eye-shine" cx="165" cy="190" r="5.4" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye small" cx="268" cy="192" r="14" />
                    <circle class="eye-shine small" cx="263" cy="187" r="3.6" />
                  </g>
                </template>

                <template v-else-if="current.id === 'thinking'">
                  <g class="eye-blink">
                    <circle class="eye squint" cx="172" cy="198" r="16" />
                    <circle class="eye-shine" cx="177" cy="190" r="4.4" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.05s">
                    <circle class="eye squint" cx="268" cy="198" r="16" />
                    <circle class="eye-shine" cx="273" cy="190" r="4.4" />
                  </g>
                </template>

                <template v-else-if="current.id === 'excited'">
                  <path
                    class="star-eye"
                    d="M172 164 L179 186 L200 192 L179 199 L172 220 L165 199 L144 192 L165 186 Z"
                  />
                  <path
                    class="star-eye"
                    d="M268 164 L275 186 L296 192 L275 199 L268 220 L261 199 L240 192 L261 186 Z"
                  />
                </template>

                <template v-else>
                  <path class="eye-arc" d="M146 204 Q172 174 198 204" />
                  <g class="eye-blink">
                    <circle class="eye" cx="268" cy="196" r="19" />
                    <circle class="eye-shine" cx="261" cy="188" r="5.2" />
                  </g>
                </template>
              </g>

              <!-- 嘴巴 -->
              <path
                v-if="current.id === 'happy' || current.id === 'wink'"
                class="mouth"
                d="M199 228 Q220 245 241 228"
              />
              <circle v-else-if="current.id === 'curious'" class="mouth-o" cx="220" cy="232" r="7" />
              <path
                v-else-if="current.id === 'listening'"
                class="mouth"
                d="M204 233 Q220 241 236 233"
              />
              <path
                v-else-if="current.id === 'thinking'"
                class="mouth"
                d="M202 233 q9 -8 18 0 q9 8 18 0"
              />
              <path
                v-else
                class="mouth-open"
                d="M198 224 Q220 252 242 224 Q220 230 198 224 Z"
              />
            </g>
          </g>

          <!-- 悬浮底座光 -->
          <g class="base" aria-hidden="true">
            <ellipse class="base-glow" cx="220" cy="356" rx="104" ry="22" fill="url(#base-grad)" />
            <ellipse class="base-ring" cx="220" cy="356" rx="64" ry="9" />
            <ellipse class="base-ring outer" cx="220" cy="356" rx="92" ry="14" />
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
  min-height: 30px;
  margin-bottom: 2px;
}

.bubble {
  padding: 4px 14px;
  font-size: 13.5px;
  font-weight: 500;
  letter-spacing: 0.02em;
  color: #cfcbd6;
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
  max-width: clamp(250px, 42vh, 380px);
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
  animation: halo-pulse 5s ease-in-out infinite;
  transform-origin: 220px 200px;
}

.robot-body {
  animation: float 6s ease-in-out infinite;
}

.base-glow {
  animation: base-pulse 4s ease-in-out infinite;
  transform-origin: 220px 356px;
}

.base-ring {
  fill: none;
  stroke: rgba(255, 106, 26, 0.34);
  stroke-width: 1.4;
  transform-origin: 220px 356px;
  animation: base-ring 4s ease-in-out infinite;
}

.base-ring.outer {
  stroke: rgba(255, 255, 255, 0.1);
  animation-delay: -1.4s;
}

.antenna-stem {
  fill: none;
  stroke: rgba(255, 255, 255, 0.34);
  stroke-width: 2.6;
  stroke-linecap: round;
}

.antenna-tip {
  fill: var(--orange);
  filter: drop-shadow(0 0 8px rgba(255, 106, 26, 0.9));
  animation: tip-pulse 2.6s ease-in-out infinite;
  transform-origin: 230px 40px;
}

.antenna-ring {
  fill: none;
  stroke: rgba(255, 106, 26, 0.45);
  stroke-width: 1.3;
  transform-origin: 230px 40px;
  animation: ring-ping 2.6s ease-out infinite;
}

.head-group {
  transition: transform 0.28s var(--ease);
  transform-origin: 220px 284px;
}

.head {
  fill: url(#head-grad);
  stroke: rgba(255, 255, 255, 0.15);
  stroke-width: 1.8;
  filter: drop-shadow(0 20px 40px rgba(0, 0, 0, 0.55));
}

.gloss {
  fill: none;
  stroke: rgba(255, 255, 255, 0.12);
  stroke-width: 3;
  stroke-linecap: round;
}

.visor {
  fill: url(#visor-grad);
  stroke: rgba(255, 106, 26, 0.3);
  stroke-width: 1.4;
}

.visor-glint {
  fill: none;
  stroke: rgba(255, 255, 255, 0.07);
  stroke-width: 4;
  stroke-linecap: round;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5.5s infinite;
}

.eye {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 12px rgba(255, 106, 26, 0.85));
}

.eye.small {
  opacity: 0.95;
}

.eye.squint {
  opacity: 0.9;
}

.eye-shine {
  fill: rgba(255, 255, 255, 0.85);
  animation: shine 5.5s infinite;
}

.eye-shine.small {
  opacity: 0.78;
}

.eye-arc {
  fill: none;
  stroke: url(#eye-grad);
  stroke-width: 8;
  stroke-linecap: round;
  filter: drop-shadow(0 0 10px rgba(255, 106, 26, 0.75));
}

.brow {
  fill: none;
  stroke: rgba(255, 168, 112, 0.9);
  stroke-width: 4;
  stroke-linecap: round;
}

.star-eye {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 14px rgba(255, 106, 26, 0.95));
  transform-origin: center;
  transform-box: fill-box;
  animation: twinkle 1.5s ease-in-out infinite alternate;
}

.mouth {
  fill: none;
  stroke: #ffa66a;
  stroke-width: 4.6;
  stroke-linecap: round;
}

.mouth-o {
  fill: none;
  stroke: #ffa66a;
  stroke-width: 4.2;
}

.mouth-open {
  fill: url(#mouth-grad);
  animation: mouth-bounce 0.9s ease-in-out infinite alternate;
  transform-origin: center;
  transform-box: fill-box;
  filter: drop-shadow(0 0 8px rgba(255, 106, 26, 0.55));
}

/* 聆听声波 */
.waves path {
  fill: none;
  stroke: var(--orange);
  stroke-width: 2.6;
  stroke-linecap: round;
  opacity: 0;
  animation: wave-out 1.7s ease-out infinite;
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
  fill: #ffb27a;
  opacity: 0;
  animation: sparkle 1.4s ease-in-out infinite;
  transform-box: fill-box;
  transform-origin: center;
}

/* 表情联动 */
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
  animation: bounce 0.75s ease-in-out infinite;
}

.mood-excited .antenna-stem {
  animation: wiggle 0.5s ease-in-out infinite alternate;
  transform-origin: 220px 94px;
}

.mood-wink .antenna-tip {
  animation-duration: 1.4s;
}

.mood-bar {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 2px 20px;
  margin-top: 14px;
}

.mood-btn {
  position: relative;
  padding: 6px 2px;
  border: 0;
  background: transparent;
  color: #b4b0bd;
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0.06em;
  transition: color 0.25s var(--ease);
}

.mood-btn::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 1.5px;
  border-radius: 2px;
  background: var(--orange);
  transform: scaleX(0);
  transition: transform 0.3s var(--ease);
}

.mood-btn:hover {
  color: #fff;
}

.mood-btn.active {
  color: var(--orange-bright);
  font-weight: 600;
}

.mood-btn.active::after {
  transform: scaleX(1);
}

@keyframes float {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-7px);
  }
}

@keyframes bounce {
  0%,
  100% {
    transform: translateY(0) scale(1, 1);
  }

  45% {
    transform: translateY(-11px) scale(1.012, 0.988);
  }

  65% {
    transform: translateY(-2px) scale(0.992, 1.008);
  }
}

@keyframes ground {
  0%,
  100% {
    opacity: 0.85;
    transform: scaleX(1);
  }

  50% {
    opacity: 0.5;
    transform: scaleX(0.85);
  }
}

@keyframes base-pulse {
  0%,
  100% {
    opacity: 0.75;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.07);
  }
}

@keyframes base-ring {
  0%,
  100% {
    opacity: 0.45;
    transform: scale(0.94);
  }

  50% {
    opacity: 0.9;
    transform: scale(1.04);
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
    transform: scale(1.05);
  }
}

@keyframes tip-pulse {
  0%,
  100% {
    opacity: 1;
    transform: scale(1);
  }

  50% {
    opacity: 0.6;
    transform: scale(0.88);
  }
}

@keyframes ring-ping {
  0% {
    opacity: 0.65;
    transform: scale(0.6);
  }

  80%,
  100% {
    opacity: 0;
    transform: scale(1.45);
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
    transform: scaleY(1.15);
  }
}

@keyframes wiggle {
  from {
    transform: rotate(-7deg);
  }

  to {
    transform: rotate(7deg);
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
    transform: scale(1.1);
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
    transform: translateY(-4px);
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
    max-width: min(270px, 68vw);
  }

  .bubble {
    font-size: 12.5px;
  }

  .mood-bar {
    gap: 0 14px;
    margin-top: 10px;
  }

  .mood-btn {
    padding: 5px 0;
    font-size: 12px;
  }
}
</style>
