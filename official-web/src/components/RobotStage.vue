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
  transform: `translate(${pointer.x * 5}px, ${pointer.y * 3.5}px)`,
}))

const headStyle = computed(() => {
  const tilt = current.value.id === 'curious' ? -4 : current.value.id === 'thinking' ? 3 : 0
  return {
    transform: `translate(${pointer.x * 2.4}px, ${pointer.y * 1.6}px) rotate(${pointer.x * 2.2 + tilt}deg)`,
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
          viewBox="40 20 320 336"
          role="img"
          aria-label="洛克三号机器人"
        >
          <defs>
            <radialGradient id="halo" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff8a3f" stop-opacity="0.3" />
              <stop offset="55%" stop-color="#ff6a1a" stop-opacity="0.07" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <linearGradient id="shell" x1="0.15" y1="0.05" x2="0.85" y2="1">
              <stop offset="0%" stop-color="#ffc99c" />
              <stop offset="34%" stop-color="#ff9a52" />
              <stop offset="72%" stop-color="#ff7a2e" />
              <stop offset="100%" stop-color="#f05705" />
            </linearGradient>
            <radialGradient id="visor" cx="50%" cy="28%" r="82%">
              <stop offset="0%" stop-color="#181820" />
              <stop offset="58%" stop-color="#0b0b10" />
              <stop offset="100%" stop-color="#040406" />
            </radialGradient>
            <linearGradient id="eye-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#fff7ea" />
              <stop offset="45%" stop-color="#ffd9b4" />
              <stop offset="100%" stop-color="#ff9a52" />
            </linearGradient>
            <radialGradient id="base-grad" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff8a3f" stop-opacity="0.32" />
              <stop offset="60%" stop-color="#ff6a1a" stop-opacity="0.09" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
          </defs>

          <circle class="halo" cx="200" cy="190" r="160" fill="url(#halo)" />

          <!-- 聆听声波 -->
          <g v-if="current.id === 'listening'" class="waves">
            <path d="M60 182 q-11 15 0 30" />
            <path d="M44 170 q-17 27 0 54" />
            <path d="M340 182 q11 15 0 30" />
            <path d="M356 170 q17 27 0 54" />
          </g>

          <!-- 思考气泡 -->
          <g v-if="current.id === 'thinking'" class="think-dots" aria-hidden="true">
            <circle cx="308" cy="86" r="3.4" />
            <circle cx="324" cy="68" r="5.2" />
            <circle cx="344" cy="46" r="8" />
          </g>

          <!-- 惊喜星芒 -->
          <g v-if="current.id === 'excited'" class="sparkles" aria-hidden="true">
            <path
              v-for="(pos, i) in [
                { x: 64, y: 118, s: 1 },
                { x: 340, y: 112, s: 0.8 },
                { x: 58, y: 268, s: 0.7 },
                { x: 344, y: 276, s: 0.9 },
              ]"
              :key="i"
              :transform="`translate(${pos.x} ${pos.y}) scale(${pos.s})`"
              d="M0 -8 L2.2 -2.2 L8 0 L2.2 2.2 L0 8 L-2.2 2.2 L-8 0 L-2.2 -2.2 Z"
              :style="{ animationDelay: `${i * 0.16}s` }"
            />
          </g>

          <g class="robot-body">
            <!-- 天线 -->
            <g class="antenna">
              <path class="antenna-stem" d="M200 98 Q200 76 207 64" />
              <circle class="antenna-tip" cx="208" cy="56" r="8" />
              <circle class="antenna-ring" cx="208" cy="56" r="15" />
            </g>

            <!-- 耳侧圆润装甲 -->
            <rect class="ear" x="66" y="150" width="22" height="66" rx="11" />
            <rect class="ear" x="312" y="150" width="22" height="66" rx="11" />
            <circle class="ear-dot" cx="77" cy="170" r="3.2" />
            <circle class="ear-dot" cx="323" cy="170" r="3.2" />

            <!-- 头部 -->
            <g class="head-group" :style="headStyle">
              <rect class="shell" x="84" y="94" width="232" height="188" rx="92" />
              <path class="shell-gloss" d="M128 124 Q200 102 272 124" />
              <rect class="visor" x="112" y="134" width="176" height="116" rx="56" />
              <path class="visor-glint" d="M138 158 Q172 142 216 144" />

              <!-- 眼组 -->
              <g class="eyes" :style="eyeStyle">
                <template v-if="current.id === 'happy'">
                  <path class="eye-arc" d="M148 200 Q164 178 180 200" />
                  <path class="eye-arc" d="M220 200 Q236 178 252 200" />
                </template>

                <template v-else-if="current.id === 'curious'">
                  <g class="eye-blink">
                    <rect class="eye-pill" x="148" y="172" width="28" height="38" rx="14" />
                    <circle class="eye-shine" cx="158" cy="183" r="4.6" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill small" x="228" y="180" width="18" height="24" rx="9" />
                    <circle class="eye-shine small" cx="235" cy="187" r="3" />
                  </g>
                </template>

                <template v-else-if="current.id === 'listening'">
                  <g class="eye-blink">
                    <rect class="eye-pill" x="150" y="172" width="26" height="36" rx="13" />
                    <circle class="eye-shine" cx="159" cy="183" r="4.4" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill" x="224" y="172" width="26" height="36" rx="13" />
                    <circle class="eye-shine" cx="233" cy="183" r="4.4" />
                  </g>
                </template>

                <template v-else-if="current.id === 'thinking'">
                  <g class="eye-blink">
                    <rect class="eye-pill small" x="152" y="178" width="22" height="28" rx="11" />
                    <circle class="eye-shine small" cx="164" cy="187" r="3.6" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill small" x="226" y="178" width="22" height="28" rx="11" />
                    <circle class="eye-shine small" cx="238" cy="187" r="3.6" />
                  </g>
                </template>

                <template v-else-if="current.id === 'excited'">
                  <g class="eye-blink">
                    <rect class="eye-pill big" x="146" y="168" width="32" height="44" rx="16" />
                    <path class="eye-star" d="M162 178 L164.6 185.4 L172 188 L164.6 190.6 L162 198 L159.4 190.6 L152 188 L159.4 185.4 Z" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-pill big" x="222" y="168" width="32" height="44" rx="16" />
                    <path class="eye-star" d="M238 178 L240.6 185.4 L248 188 L240.6 190.6 L238 198 L235.4 190.6 L228 188 L235.4 185.4 Z" />
                  </g>
                </template>

                <template v-else>
                  <path class="eye-arc" d="M148 200 Q164 178 180 200" />
                  <g class="eye-blink">
                    <rect class="eye-pill" x="222" y="172" width="26" height="36" rx="13" />
                    <circle class="eye-shine" cx="231" cy="183" r="4.4" />
                  </g>
                </template>
              </g>

              <!-- 柔和嘴巴 -->
              <template v-if="current.id === 'excited'">
                <path class="mouth-open" d="M188 216 Q200 236 212 216 Q200 221 188 216 Z" />
              </template>
              <template v-else-if="current.id === 'curious'">
                <circle class="mouth-o" cx="200" cy="222" r="4.6" />
              </template>
              <template v-else-if="current.id === 'thinking'">
                <path class="mouth" d="M189 223 q5 -5 11 0 q6 5 11 0" />
              </template>
              <template v-else>
                <path class="mouth" d="M189 221 Q200 230 211 221" />
              </template>
            </g>
          </g>

          <!-- 悬浮底座光 -->
          <g class="base" aria-hidden="true">
            <ellipse class="base-glow" cx="200" cy="334" rx="108" ry="22" fill="url(#base-grad)" />
            <ellipse class="base-ring" cx="200" cy="334" rx="62" ry="9" />
            <ellipse class="base-ring outer" cx="200" cy="334" rx="92" ry="14" />
            <circle class="base-node" cx="112" cy="334" r="2.4" />
            <circle class="base-node" cx="288" cy="334" r="2.4" />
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
  mask-image: linear-gradient(180deg, #000 90%, transparent 100%);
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
  transform-origin: 200px 190px;
}

.robot-body {
  animation: float 6.4s ease-in-out infinite;
}

.antenna-stem {
  fill: none;
  stroke: #ffb27a;
  stroke-width: 5;
  stroke-linecap: round;
}

.antenna-tip {
  fill: #ffe4cd;
  filter: drop-shadow(0 0 10px rgba(255, 138, 63, 0.95));
  transform-origin: 208px 56px;
  animation: tip-pulse 2.8s ease-in-out infinite;
}

.antenna-ring {
  fill: none;
  stroke: rgba(255, 138, 63, 0.55);
  stroke-width: 1.3;
  transform-origin: 208px 56px;
  animation: ring-ping 2.8s ease-out infinite;
}

.ear {
  fill: #1b1b23;
  stroke: rgba(255, 255, 255, 0.16);
  stroke-width: 1.4;
}

.ear-dot {
  fill: var(--orange);
  filter: drop-shadow(0 0 5px rgba(255, 106, 26, 0.9));
  animation: node-pulse 2.6s ease-in-out infinite;
}

.head-group {
  transition: transform 0.28s var(--ease);
  transform-origin: 200px 248px;
}

.shell {
  fill: url(#shell);
  stroke: rgba(255, 255, 255, 0.36);
  stroke-width: 1.6;
  filter: drop-shadow(0 20px 42px rgba(255, 106, 26, 0.22))
    drop-shadow(0 24px 44px rgba(0, 0, 0, 0.45));
}

.shell-gloss {
  fill: none;
  stroke: rgba(255, 255, 255, 0.36);
  stroke-width: 3;
  stroke-linecap: round;
}

.visor {
  fill: url(#visor);
  stroke: rgba(255, 255, 255, 0.12);
  stroke-width: 1.4;
}

.visor-glint {
  fill: none;
  stroke: rgba(255, 255, 255, 0.09);
  stroke-width: 4;
  stroke-linecap: round;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye-pill {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 12px rgba(255, 190, 140, 0.65));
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
  opacity: 0.86;
}

.eye-star {
  fill: #fff4e6;
}

.eye-arc {
  fill: none;
  stroke: url(#eye-grad);
  stroke-width: 8;
  stroke-linecap: round;
  filter: drop-shadow(0 0 10px rgba(255, 190, 140, 0.7));
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5.6s infinite;
}

.mouth {
  fill: none;
  stroke: #ffe0c7;
  stroke-width: 4;
  stroke-linecap: round;
}

.mouth-o {
  fill: none;
  stroke: #ffe0c7;
  stroke-width: 4;
}

.mouth-open {
  fill: #ffe0c7;
  filter: drop-shadow(0 0 8px rgba(255, 190, 140, 0.6));
  transform-origin: center;
  transform-box: fill-box;
  animation: mouth-bounce 0.9s ease-in-out infinite alternate;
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

.mood-excited .antenna-tip {
  animation-duration: 1s;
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
  opacity: 0.25;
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
  transform-origin: 200px 334px;
}

.base-ring {
  fill: none;
  stroke: rgba(255, 138, 63, 0.38);
  stroke-width: 1.4;
  transform-origin: 200px 334px;
  animation: base-ring 4s ease-in-out infinite;
}

.base-ring.outer {
  stroke: rgba(255, 255, 255, 0.12);
  stroke-dasharray: 4 9;
  animation-delay: -1.4s;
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
    opacity: 0.65;
    transform: scale(0.86);
  }
}

@keyframes ring-ping {
  0% {
    opacity: 0.6;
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

@keyframes mouth-bounce {
  to {
    transform: scaleY(1.15);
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
    opacity: 0.72;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.06);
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
