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
  const tilt = current.value.id === 'curious' ? -3 : current.value.id === 'thinking' ? 3 : 0
  return {
    transform: `translate(${pointer.x * 2.5}px, ${pointer.y * 1.5}px) rotate(${pointer.x * 2 + tilt}deg)`,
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
          viewBox="32 20 336 336"
          role="img"
          aria-label="洛克三号机器人"
        >
          <defs>
            <radialGradient id="halo" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.28" />
              <stop offset="55%" stop-color="#ff6a1a" stop-opacity="0.07" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <linearGradient id="head-grad" x1="0.1" y1="0" x2="0.85" y2="1">
              <stop offset="0%" stop-color="#2a2d36" />
              <stop offset="38%" stop-color="#191b22" />
              <stop offset="100%" stop-color="#0b0c10" />
            </linearGradient>
            <linearGradient id="block-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#22252e" />
              <stop offset="100%" stop-color="#111318" />
            </linearGradient>
            <radialGradient id="visor-grad" cx="50%" cy="30%" r="80%">
              <stop offset="0%" stop-color="#101218" />
              <stop offset="60%" stop-color="#07080b" />
              <stop offset="100%" stop-color="#030304" />
            </radialGradient>
            <linearGradient id="eye-grad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#ffd7b2" />
              <stop offset="46%" stop-color="#ff9448" />
              <stop offset="100%" stop-color="#ff5a05" />
            </linearGradient>
            <linearGradient id="scan-grad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#ff8a3f" stop-opacity="0" />
              <stop offset="50%" stop-color="#ff8a3f" stop-opacity="0.22" />
              <stop offset="100%" stop-color="#ff8a3f" stop-opacity="0" />
            </linearGradient>
            <radialGradient id="base-grad" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="#ff7a2e" stop-opacity="0.34" />
              <stop offset="60%" stop-color="#ff6a1a" stop-opacity="0.1" />
              <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
            </radialGradient>
            <clipPath id="visor-clip">
              <path d="M120 136 L144 114 H256 L280 136 V212 L258 234 H142 L120 212 Z" />
            </clipPath>
          </defs>

          <circle class="halo" cx="200" cy="178" r="170" fill="url(#halo)" />

          <!-- 聆听声波 -->
          <g v-if="current.id === 'listening'" class="waves">
            <path d="M76 178 q-12 18 0 36" />
            <path d="M56 164 q-18 32 0 64" />
            <path d="M324 178 q12 18 0 36" />
            <path d="M344 164 q18 32 0 64" />
          </g>

          <!-- 思考加载弧 -->
          <g v-if="current.id === 'thinking'" class="think" aria-hidden="true">
            <path class="loader" d="M244 124 a11 11 0 1 1 -10 6" />
          </g>

          <!-- 惊喜星芒 -->
          <g v-if="current.id === 'excited'" class="sparkles" aria-hidden="true">
            <path
              v-for="(pos, i) in [
                { x: 56, y: 116, s: 1 },
                { x: 344, y: 140, s: 0.8 },
                { x: 48, y: 282, s: 0.7 },
                { x: 350, y: 296, s: 0.9 },
              ]"
              :key="i"
              :transform="`translate(${pos.x} ${pos.y}) scale(${pos.s})`"
              d="M0 -9 L2.5 -2.5 L9 0 L2.5 2.5 L0 9 L-2.5 2.5 L-9 0 L-2.5 -2.5 Z"
              :style="{ animationDelay: `${i * 0.16}s` }"
            />
          </g>

          <g class="robot-body">
            <!-- 天线翼 -->
            <g class="antenna">
              <path class="antenna-stem" d="M200 84 L200 46" />
              <path class="antenna-tip" d="M200 26 L209 38 L200 50 L191 38 Z" />
              <circle class="antenna-ring" cx="200" cy="38" r="15" />
            </g>

            <!-- 耳侧装甲 -->
            <path class="pod" d="M72 150 L88 130 V208 L72 188 Z" />
            <path class="pod" d="M328 150 L312 130 V208 L328 188 Z" />
            <line class="pod-led" x1="80" y1="150" x2="80" y2="188" />
            <line class="pod-led" x1="320" y1="150" x2="320" y2="188" />

            <!-- 头部 -->
            <g class="head-group" :style="headStyle">
              <path
                class="shell"
                d="M104 122 L136 88 H264 L296 122 V216 L266 250 H134 L104 216 Z"
              />
              <path class="bevel" d="M114 124 L142 96 H258 L286 124" />
              <path class="seam" d="M134 236 H266" />
              <line class="vent" x1="116" y1="196" x2="128" y2="196" />
              <line class="vent" x1="116" y1="206" x2="128" y2="206" />
              <line class="vent" x1="272" y1="196" x2="284" y2="196" />
              <line class="vent" x1="272" y1="206" x2="284" y2="206" />
              <text class="mark" x="262" y="242">R3</text>

              <path class="visor" d="M120 136 L144 114 H256 L280 136 V212 L258 234 H142 L120 212 Z" />

              <g clip-path="url(#visor-clip)" aria-hidden="true">
                <line class="grid-line" x1="122" y1="158" x2="278" y2="158" />
                <line class="grid-line" x1="122" y1="204" x2="278" y2="204" />
                <rect class="scan" x="118" y="112" width="164" height="16" fill="url(#scan-grad)" />
              </g>

              <path class="hud-corner" d="M132 144 V138 H144" />
              <path class="hud-corner" d="M268 144 V138 H256" />
              <path class="hud-corner" d="M132 206 V212 H144" />
              <path class="hud-corner" d="M268 206 V212 H256" />

              <!-- 机甲眼组 -->
              <g class="eyes" :style="eyeStyle">
                <template v-if="current.id === 'happy'">
                  <path class="eye-chevron" d="M144 192 L166 170 L188 192" />
                  <path class="eye-chevron" d="M212 192 L234 170 L256 192" />
                </template>

                <template v-else-if="current.id === 'curious'">
                  <path
                    class="eye-hex"
                    d="M146 172 L154 160 H180 L188 172 V190 L180 202 H154 L146 190 Z"
                  />
                  <path
                    class="eye-hex small"
                    d="M222 170 L229 162 H243 L250 170 V186 L243 194 H229 L222 186 Z"
                  />
                  <path class="reticle" d="M212 158 H208 V164 M262 158 H266 V164 M208 198 V204 H214 M266 198 V204 H260" />
                </template>

                <template v-else-if="current.id === 'listening'">
                  <g class="eye-blink">
                    <rect class="eye-capsule" x="146" y="171" width="44" height="18" rx="6" />
                    <rect class="eye-shine" x="152" y="175" width="12" height="4" rx="2" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-capsule" x="210" y="171" width="44" height="18" rx="6" />
                    <rect class="eye-shine" x="216" y="175" width="12" height="4" rx="2" />
                  </g>
                </template>

                <template v-else-if="current.id === 'thinking'">
                  <g class="eye-blink">
                    <rect class="eye-bar" x="146" y="176" width="42" height="10" rx="3" />
                    <circle class="eye-shine" cx="158" cy="181" r="2.2" />
                  </g>
                  <g class="eye-blink" style="animation-delay: 0.06s">
                    <rect class="eye-bar" x="212" y="176" width="42" height="10" rx="3" />
                    <circle class="eye-shine" cx="224" cy="181" r="2.2" />
                  </g>
                </template>

                <template v-else-if="current.id === 'excited'">
                  <path class="eye-diamond" d="M166 158 L185 182 L166 206 L147 182 Z" />
                  <path class="eye-diamond" d="M234 158 L253 182 L234 206 L215 182 Z" />
                </template>

                <template v-else>
                  <path
                    class="eye-hex"
                    d="M146 172 L154 160 H180 L188 172 V190 L180 202 H154 L146 190 Z"
                  />
                  <rect class="eye-bar off" x="214" y="177" width="40" height="9" rx="4" />
                </template>
              </g>

              <!-- LED 嘴线 -->
              <rect class="mouth-bar" x="184" y="212" width="32" height="5" rx="2" />
            </g>
          </g>

          <!-- 悬浮投影底座 -->
          <g class="base" aria-hidden="true">
            <ellipse class="base-glow" cx="200" cy="332" rx="104" ry="22" fill="url(#base-grad)" />
            <ellipse class="base-ring" cx="200" cy="332" rx="62" ry="9" />
            <ellipse class="base-ring outer" cx="200" cy="332" rx="92" ry="14" />
            <circle class="base-node" cx="116" cy="332" r="2.4" />
            <circle class="base-node" cx="284" cy="332" r="2.4" />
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
  min-height: 28px;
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
  transform-origin: 200px 178px;
}

.robot-body {
  animation: float 6.5s ease-in-out infinite;
}

.antenna-stem {
  fill: none;
  stroke: #3d414f;
  stroke-width: 3;
}

.antenna-tip {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 9px rgba(255, 106, 26, 0.9));
  transform-origin: 200px 38px;
  animation: tip-pulse 2.6s ease-in-out infinite;
}

.antenna-ring {
  fill: none;
  stroke: rgba(255, 106, 26, 0.5);
  stroke-width: 1.3;
  transform-origin: 200px 38px;
  animation: ring-ping 2.6s ease-out infinite;
}

.pod {
  fill: url(#block-grad);
  stroke: #363a47;
  stroke-width: 1.5;
  stroke-linejoin: round;
}

.pod-led {
  stroke: rgba(255, 106, 26, 0.65);
  stroke-width: 2;
  stroke-linecap: round;
}

.head-group {
  transition: transform 0.28s var(--ease);
  transform-origin: 200px 250px;
}

.shell {
  fill: url(#head-grad);
  stroke: #3b3f4d;
  stroke-width: 2;
  stroke-linejoin: round;
  filter: drop-shadow(0 22px 42px rgba(0, 0, 0, 0.6));
}

.bevel {
  fill: none;
  stroke: rgba(255, 255, 255, 0.16);
  stroke-width: 1.5;
  stroke-linecap: round;
}

.seam {
  fill: none;
  stroke: rgba(255, 255, 255, 0.09);
  stroke-width: 1.4;
}

.vent {
  stroke: rgba(255, 255, 255, 0.18);
  stroke-width: 1.5;
  stroke-linecap: round;
}

.mark {
  fill: rgba(255, 255, 255, 0.28);
  font-family: var(--mono);
  font-size: 9px;
  letter-spacing: 0.18em;
}

.visor {
  fill: url(#visor-grad);
  stroke: rgba(255, 106, 26, 0.42);
  stroke-width: 1.6;
  stroke-linejoin: round;
}

.grid-line {
  stroke: rgba(255, 255, 255, 0.06);
  stroke-width: 1;
}

.scan {
  animation: scan 5s linear infinite;
}

.hud-corner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.24);
  stroke-width: 1.4;
}

.eyes {
  transition: transform 0.18s ease-out;
}

.eye-hex,
.eye-capsule,
.eye-bar,
.eye-diamond {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 12px rgba(255, 106, 26, 0.85));
}

.eye-hex.small {
  opacity: 0.94;
}

.eye-bar.off {
  opacity: 0.7;
}

.eye-shine {
  fill: rgba(255, 255, 255, 0.88);
}

.eye-chevron {
  fill: none;
  stroke: url(#eye-grad);
  stroke-width: 8;
  stroke-linecap: square;
  stroke-linejoin: miter;
  filter: drop-shadow(0 0 10px rgba(255, 106, 26, 0.8));
}

.reticle {
  fill: none;
  stroke: rgba(255, 200, 160, 0.55);
  stroke-width: 1.5;
  stroke-linecap: square;
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5.5s infinite;
}

.mouth-bar {
  fill: url(#eye-grad);
  filter: drop-shadow(0 0 8px rgba(255, 106, 26, 0.7));
  transition: opacity 0.3s var(--ease);
}

.mood-thinking .mouth-bar {
  opacity: 0.5;
}

.mood-listening .mouth-bar {
  animation: mouth-pulse 1.1s ease-in-out infinite alternate;
}

.mood-excited .mouth-bar {
  animation: mouth-glow 0.7s ease-in-out infinite alternate;
  transform-origin: center;
  transform-box: fill-box;
}

.mood-curious .head-group {
  filter: drop-shadow(0 0 18px rgba(255, 106, 26, 0.12));
}

.mood-listening .robot-body {
  animation-duration: 4.4s;
}

.mood-thinking .robot-body {
  animation-duration: 7.5s;
}

.mood-excited .robot-body {
  animation: bounce 0.72s ease-in-out infinite;
}

.mood-excited .antenna-tip {
  animation-duration: 1s;
}

/* 换芯片？手风琴 */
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
  animation-delay: 0.34s;
}

.loader {
  fill: none;
  stroke: var(--orange-bright);
  stroke-width: 2.6;
  stroke-linecap: round;
  transform-origin: 236px 134px;
  animation: spin 1.4s linear infinite;
  filter: drop-shadow(0 0 8px rgba(255, 106, 26, 0.7));
}

.sparkles path {
  fill: #ffb27a;
  opacity: 0;
  animation: sparkle 1.4s ease-in-out infinite;
  transform-box: fill-box;
  transform-origin: center;
}

.base-glow {
  animation: base-pulse 4s ease-in-out infinite;
  transform-origin: 200px 332px;
}

.base-ring {
  fill: none;
  stroke: rgba(255, 106, 26, 0.36);
  stroke-width: 1.4;
  transform-origin: 200px 332px;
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

/* 表情指示点 */
.mood-dots {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
}

.mood-dot {
  width: 5px;
  height: 5px;
  padding: 0;
  border: 0;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.22);
  transition: width 0.3s var(--ease), background 0.3s var(--ease);
}

.mood-dot:hover {
  background: rgba(255, 255, 255, 0.5);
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
    opacity: 0.6;
    transform: scale(0.86);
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

@keyframes scan {
  0% {
    transform: translateY(0);
  }

  100% {
    transform: translateY(112px);
  }
}

@keyframes mouth-pulse {
  from {
    opacity: 0.55;
  }

  to {
    opacity: 1;
  }
}

@keyframes mouth-glow {
  from {
    transform: scaleX(1);
  }

  to {
    transform: scaleX(1.15);
  }
}

@keyframes spin {
  to {
    transform: rotate(360deg);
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
    opacity: 0.4;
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
    margin-top: 10px;
    gap: 7px;
  }
}
</style>
