<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'

const moods = ['happy', 'curious', 'listening', 'thinking', 'excited', 'wink'] as const
type Mood = (typeof moods)[number]

const moodIndex = ref(0)
const robotRef = ref<HTMLElement | null>(null)
const pointer = reactive({ x: 0, y: 0 })

const current = computed<Mood>(() => moods[moodIndex.value])

let autoTimer = 0
let rafId = 0

function onPointerMove(event: PointerEvent) {
  cancelAnimationFrame(rafId)
  rafId = requestAnimationFrame(() => {
    const el = robotRef.value
    if (!el) return
    const rect = el.getBoundingClientRect()
    const cx = rect.left + rect.width / 2
    const cy = rect.top + rect.height / 2
    pointer.x = Math.max(-1, Math.min(1, (event.clientX - cx) / (rect.width * 0.9)))
    pointer.y = Math.max(-1, Math.min(1, (event.clientY - cy) / (rect.height * 0.9)))
  })
}

const eyeStyle = computed(() => ({
  transform: `translate(${pointer.x * 7}px, ${pointer.y * 5}px)`,
}))

onMounted(() => {
  window.addEventListener('pointermove', onPointerMove, { passive: true })
  autoTimer = window.setInterval(() => {
    moodIndex.value = (moodIndex.value + 1) % moods.length
  }, 4600)
})

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onPointerMove)
  window.clearInterval(autoTimer)
  cancelAnimationFrame(rafId)
})
</script>

<template>
  <div ref="robotRef" class="robot-stage">
    <div class="robot-halo" aria-hidden="true"></div>

    <svg
      class="robot-svg"
      :class="`mood-${current}`"
      viewBox="0 0 320 260"
      role="img"
      aria-label="洛克三号机器人"
    >
      <defs>
        <linearGradient id="rb-stroke" x1="0.08" y1="0" x2="0.92" y2="1">
          <stop offset="0%" stop-color="#fff3e6" stop-opacity="0.96" />
          <stop offset="46%" stop-color="#ffb27a" stop-opacity="0.92" />
          <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0.86" />
        </linearGradient>
        <radialGradient id="rb-fill" cx="50%" cy="34%" r="78%">
          <stop offset="0%" stop-color="#ffb27a" stop-opacity="0.1" />
          <stop offset="52%" stop-color="#ffffff" stop-opacity="0.028" />
          <stop offset="100%" stop-color="#ffffff" stop-opacity="0" />
        </radialGradient>
        <linearGradient id="rb-eye" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#fff9f0" />
          <stop offset="48%" stop-color="#ffd6ac" />
          <stop offset="100%" stop-color="#ff8a3f" />
        </linearGradient>
      </defs>

      <g class="robot-body">
        <rect class="frame-fill" x="58" y="56" width="204" height="148" rx="40" />
        <rect class="frame-line" x="58" y="56" width="204" height="148" rx="40" />

        <g class="eyes" :style="eyeStyle">
          <transition name="eyes" mode="out-in">
            <g :key="current" class="eye-set">
              <template v-if="current === 'happy'">
                <path class="eye-arc" d="M104 136 Q122 112 140 136" />
                <path class="eye-arc" d="M180 136 Q198 112 216 136" />
              </template>

              <template v-else-if="current === 'curious'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="104" y="106" width="36" height="52" rx="16" />
                  <circle class="eye-shine" cx="116" cy="121" r="4.4" />
                </g>
                <g class="eye-blink" style="animation-delay: 0.06s">
                  <rect class="eye-pill" x="186" y="118" width="24" height="34" rx="12" />
                  <circle class="eye-shine small" cx="194" cy="128" r="3" />
                </g>
              </template>

              <template v-else-if="current === 'listening'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="106" y="106" width="32" height="50" rx="15" />
                  <circle class="eye-shine" cx="117" cy="121" r="4" />
                </g>
                <g class="eye-blink" style="animation-delay: 0.08s">
                  <rect class="eye-pill" x="182" y="106" width="32" height="50" rx="15" />
                  <circle class="eye-shine" cx="193" cy="121" r="4" />
                </g>
              </template>

              <template v-else-if="current === 'thinking'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="110" y="102" width="28" height="30" rx="13" />
                  <circle class="eye-shine small" cx="123" cy="113" r="3" />
                </g>
                <g class="eye-blink" style="animation-delay: 0.06s">
                  <rect class="eye-pill" x="186" y="102" width="28" height="30" rx="13" />
                  <circle class="eye-shine small" cx="199" cy="113" r="3" />
                </g>
              </template>

              <template v-else-if="current === 'excited'">
                <g class="eye-blink">
                  <rect class="eye-pill big" x="100" y="100" width="44" height="60" rx="20" />
                  <circle class="eye-shine" cx="115" cy="119" r="5" />
                </g>
                <g class="eye-blink" style="animation-delay: 0.06s">
                  <rect class="eye-pill big" x="176" y="100" width="44" height="60" rx="20" />
                  <circle class="eye-shine" cx="191" cy="119" r="5" />
                </g>
              </template>

              <template v-else>
                <path class="eye-arc" d="M104 136 Q122 112 140 136" />
                <g class="eye-blink">
                  <rect class="eye-pill" x="184" y="106" width="28" height="46" rx="14" />
                  <circle class="eye-shine" cx="195" cy="120" r="3.8" />
                </g>
              </template>
            </g>
          </transition>
        </g>
      </g>
    </svg>
  </div>
</template>

<style scoped>
.robot-stage {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  max-width: 460px;
  margin: 0 auto;
}

.robot-halo {
  position: absolute;
  inset: -18% -22%;
  background: radial-gradient(
    ellipse 46% 42% at 50% 50%,
    rgba(255, 132, 58, 0.16),
    rgba(255, 106, 26, 0.04) 52%,
    transparent 74%
  );
  filter: blur(18px);
  animation: halo-pulse 6.5s ease-in-out infinite;
  pointer-events: none;
}

.robot-svg {
  position: relative;
  display: block;
  width: 100%;
  max-width: clamp(240px, 46vh, 390px);
  height: auto;
  overflow: visible;
}

.robot-body {
  animation: float 6.4s ease-in-out infinite;
}

.frame-fill {
  fill: url(#rb-fill);
}

.frame-line {
  fill: none;
  stroke: url(#rb-stroke);
  stroke-width: 2.6;
  filter: drop-shadow(0 0 12px rgba(255, 134, 64, 0.34))
    drop-shadow(0 18px 34px rgba(0, 0, 0, 0.55));
}

.eyes {
  transition: transform 0.2s ease-out;
}

.eyes-enter-active,
.eyes-leave-active {
  transition: opacity 0.18s ease;
}

.eyes-enter-from,
.eyes-leave-to {
  opacity: 0;
}

.eye-pill {
  fill: url(#rb-eye);
  filter: drop-shadow(0 0 10px rgba(255, 186, 132, 0.55));
}

.eye-pill.big {
  filter: drop-shadow(0 0 15px rgba(255, 198, 148, 0.8));
}

.eye-shine {
  fill: rgba(255, 255, 255, 0.92);
}

.eye-shine.small {
  opacity: 0.82;
}

.eye-arc {
  fill: none;
  stroke: url(#rb-eye);
  stroke-width: 10;
  stroke-linecap: round;
  filter: drop-shadow(0 0 10px rgba(255, 186, 132, 0.65));
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 5.4s infinite;
}

.mood-excited .robot-body {
  animation: bounce 0.72s ease-in-out infinite;
}

.mood-listening .eye-set {
  transform-origin: 160px 130px;
  transform-box: view-box;
  animation: breathe 1.3s ease-in-out infinite alternate;
}

.mood-thinking .eye-set {
  animation: drift 2.8s ease-in-out infinite;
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
    transform: translateY(-9px) scale(1.012, 0.988);
  }

  65% {
    transform: translateY(-2px) scale(0.992, 1.008);
  }
}

@keyframes halo-pulse {
  0%,
  100% {
    opacity: 0.78;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.05);
  }
}

@keyframes blink {
  0%,
  92%,
  100% {
    transform: scaleY(1);
  }

  95% {
    transform: scaleY(0.1);
  }
}

@keyframes breathe {
  from {
    transform: scaleY(0.92);
  }

  to {
    transform: scaleY(1.06);
  }
}

@keyframes drift {
  0%,
  100% {
    transform: translateX(-2px);
  }

  50% {
    transform: translateX(4px);
  }
}

@media (max-width: 520px) {
  .robot-svg {
    max-width: min(268px, 72vw);
  }
}
</style>
