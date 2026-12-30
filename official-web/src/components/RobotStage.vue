<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'

const moods = ['active', 'focused', 'listening', 'thinking', 'alert', 'wink'] as const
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
  }, 4200)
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
        <linearGradient id="rb-eye" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#ffffff" />
          <stop offset="70%" stop-color="#f2f3f6" />
          <stop offset="100%" stop-color="#cdd1d9" />
        </linearGradient>
        <filter id="rb-glow" x="-60%" y="-60%" width="220%" height="220%">
          <feGaussianBlur stdDeviation="5" result="b" />
          <feMerge>
            <feMergeNode in="b" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
        <radialGradient id="rb-fill" cx="50%" cy="30%" r="80%">
          <stop offset="0%" stop-color="#ffffff" stop-opacity="0.05" />
          <stop offset="100%" stop-color="#ffffff" stop-opacity="0" />
        </radialGradient>
      </defs>

      <g class="robot-body">
        <rect class="frame-fill" x="58" y="56" width="204" height="148" rx="24" />
        <rect class="frame-line" x="58" y="56" width="204" height="148" rx="24" />

        <g class="eyes" :style="eyeStyle">
          <transition name="eyes" mode="out-in">
            <g :key="current" class="eye-set">
              <template v-if="current === 'active'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="107" y="108" width="30" height="44" rx="3" />
                  <rect class="eye-pill" x="183" y="108" width="30" height="44" rx="3" />
                </g>
              </template>

              <template v-else-if="current === 'focused'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="102" y="123" width="40" height="13" rx="2" />
                  <rect class="eye-pill" x="178" y="123" width="40" height="13" rx="2" />
                </g>
              </template>

              <template v-else-if="current === 'listening'">
                <g class="eye-blink">
                  <rect class="eye-pill scan-y" x="110" y="102" width="24" height="56" rx="2" />
                  <rect class="eye-pill scan-y" x="186" y="102" width="24" height="56" rx="2" />
                </g>
              </template>

              <template v-else-if="current === 'thinking'">
                <g class="eye-drift">
                  <g class="eye-blink">
                    <rect class="eye-pill" x="108" y="106" width="32" height="32" rx="2" />
                    <rect class="eye-pill" x="188" y="122" width="18" height="18" rx="2" />
                  </g>
                </g>
              </template>

              <template v-else-if="current === 'alert'">
                <g class="eye-blink">
                  <rect class="eye-pill" x="105" y="108" width="30" height="46" rx="2" transform="rotate(16 120 131)" />
                  <rect class="eye-pill" x="185" y="108" width="30" height="46" rx="2" transform="rotate(-16 200 131)" />
                </g>
              </template>

              <template v-else>
                <g class="eye-blink">
                  <rect class="eye-pill" x="108" y="108" width="30" height="44" rx="3" />
                  <rect class="eye-pill" x="178" y="123" width="40" height="13" rx="2" />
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
    rgba(255, 132, 58, 0.14),
    rgba(255, 106, 26, 0.035) 52%,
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
  stroke: rgba(255, 255, 255, 0.92);
  stroke-width: 2.4;
  filter: drop-shadow(0 0 14px rgba(255, 255, 255, 0.16))
    drop-shadow(0 16px 30px rgba(0, 0, 0, 0.6));
}

.eyes {
  transition: transform 0.2s ease-out;
}

.eyes-enter-active,
.eyes-leave-active {
  transition: opacity 0.14s linear;
}

.eyes-enter-from,
.eyes-leave-to {
  opacity: 0;
}

.eye-pill {
  fill: url(#rb-eye);
  filter: drop-shadow(0 0 10px rgba(255, 255, 255, 0.5));
}

.eye-blink {
  transform-origin: center;
  transform-box: fill-box;
  animation: blink 3.6s linear infinite;
}

.scan-y {
  transform-origin: center;
  transform-box: fill-box;
  animation: scan-y 1.05s ease-in-out infinite alternate;
}

.mood-alert .robot-body {
  animation: bounce 0.68s steps(2, end) infinite;
}

.mood-thinking .eye-drift {
  animation: drift 2.6s steps(2, end) infinite;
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
    transform: translateY(0);
  }

  50% {
    transform: translateY(-7px);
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
  90%,
  100% {
    transform: scaleY(1);
    opacity: 1;
  }

  93% {
    transform: scaleY(0.06);
    opacity: 0.7;
  }

  96% {
    transform: scaleY(1);
    opacity: 1;
  }
}

@keyframes scan-y {
  from {
    transform: scaleY(0.82);
  }

  to {
    transform: scaleY(1);
  }
}

@keyframes drift {
  0%,
  100% {
    transform: translate(0, 0);
  }

  50% {
    transform: translate(6px, -2px);
  }
}

@media (max-width: 520px) {
  .robot-svg {
    max-width: min(268px, 72vw);
  }
}
</style>
