<script setup lang="ts">
import { computed, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import BoardDiagram from './BoardDiagram.vue'

const platforms = [
  {
    id: 'linux',
    label: 'Linux 单板计算机',
    tagline: '系统级承载',
    desc: '承担对话编排与系统能力',
    hardware: '树莓派 · RK3566',
  },
  {
    id: 'esp32',
    label: 'ESP32 微控制器',
    tagline: '轻量终端',
    desc: '承担语音、表情、动作与配网',
    hardware: 'ESP32-S3',
  },
] as const

const current = ref(0)
const active = computed(() => platforms[current.value])

const steps = [
  { no: '01', title: '换芯不改码' },
  { no: '02', title: '配置即机型' },
  { no: '03', title: '启动即验证' },
]
</script>

<template>
  <section id="deploy" class="section">
    <div class="deploy-glow" aria-hidden="true"></div>
    <div class="container">
      <header class="sec-head" v-reveal>
        <h2 class="sec-title">换一块板，3 天上机</h2>
      </header>

      <div class="switcher-wrap" v-reveal>
        <div class="switcher" role="tablist" aria-label="选择硬件平台" :style="{ '--i': current }">
          <span class="pill" aria-hidden="true"></span>
          <button
            v-for="(p, i) in platforms"
            :key="p.id"
            type="button"
            role="tab"
            class="switch-btn"
            :class="{ active: current === i }"
            :aria-selected="current === i"
            @click="current = i"
          >
            {{ p.label }}
          </button>
        </div>
      </div>

      <div class="stage glass" v-reveal="100">
        <div class="board-col">
          <transition name="board" mode="out-in">
            <BoardDiagram :key="active.id" :type="active.id" />
          </transition>

          <div class="zero-badge">
            <span class="zero-num">0</span>
            <span class="zero-label">行代码改动</span>
            <span class="zero-pulse" aria-hidden="true"></span>
          </div>
        </div>

        <transition name="detail" mode="out-in">
          <div :key="active.id" class="detail">
            <span class="tagline">{{ active.tagline }}</span>
            <h3>{{ active.label }}</h3>
            <p>{{ active.desc }}</p>
            <span class="hardware">典型硬件 · {{ active.hardware }}</span>
          </div>
        </transition>
      </div>

      <div class="steps">
        <div v-for="(s, i) in steps" :key="s.no" class="step" v-reveal="i * 80">
          <span class="step-no">{{ s.no }}</span>
          <span class="step-title">{{ s.title }}</span>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.deploy-glow {
  position: absolute;
  top: 20%;
  right: -220px;
  width: 620px;
  height: 620px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.13), transparent 68%);
  filter: blur(90px);
  pointer-events: none;
}

.switcher-wrap {
  display: flex;
  justify-content: center;
  margin-bottom: 32px;
}

.switcher {
  position: relative;
  display: flex;
  width: min(100%, 440px);
  padding: 6px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 999px;
  background: linear-gradient(165deg, rgba(255, 255, 255, 0.06), rgba(255, 255, 255, 0.02));
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.07);
  backdrop-filter: blur(12px);
}

.pill {
  position: absolute;
  top: 6px;
  left: 6px;
  width: calc(50% - 6px);
  height: calc(100% - 12px);
  border-radius: 999px;
  background: linear-gradient(135deg, #ff7a2e, #ff5a05);
  box-shadow: 0 10px 28px -12px rgba(255, 106, 26, 0.85);
  transform: translateX(calc(var(--i, 0) * 100%));
  transition: transform 0.38s var(--ease);
}

.switch-btn {
  position: relative;
  z-index: 1;
  flex: 1;
  padding: 10px 12px;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: var(--text-muted);
  font-size: 14px;
  font-weight: 600;
  transition: color 0.25s var(--ease);
}

.switch-btn:hover {
  color: var(--text);
}

.switch-btn.active {
  color: #170b03;
}

.stage {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  align-items: center;
  gap: 40px;
  padding: 40px 44px;
  background:
    radial-gradient(ellipse 46% 62% at 27% 48%, rgba(255, 112, 38, 0.1), transparent 72%),
    linear-gradient(165deg, rgba(255, 255, 255, 0.055), rgba(255, 255, 255, 0.012) 55%, rgba(255, 255, 255, 0.03));
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.08),
    0 34px 80px -48px rgba(0, 0, 0, 0.9);
  overflow: hidden;
}

.board-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
}

.board-col :deep(.board-svg) {
  width: 100%;
  max-width: 368px;
  height: auto;
}

.zero-badge {
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 7px 16px 7px 8px;
  border: 1px solid rgba(255, 106, 26, 0.34);
  border-radius: 999px;
  background: linear-gradient(135deg, rgba(255, 106, 26, 0.14), rgba(255, 255, 255, 0.03));
  overflow: hidden;
  backdrop-filter: blur(8px);
}

.zero-num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: linear-gradient(135deg, #ff7a2e, #ff5a05);
  color: #180b03;
  font-family: var(--mono);
  font-size: 14px;
  font-weight: 700;
  box-shadow: 0 6px 16px -8px rgba(255, 106, 26, 1);
}

.zero-label {
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: 0.08em;
  color: #f0d9c9;
}

.zero-pulse {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--orange);
  box-shadow: 0 0 8px rgba(255, 106, 26, 0.9);
  animation: zero-pulse 2.4s ease-in-out infinite;
}

.zero-badge::after {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(100deg, transparent 30%, rgba(255, 190, 140, 0.18) 50%, transparent 70%);
  transform: translateX(-100%);
  animation: badge-sweep 4.5s ease-in-out infinite;
  pointer-events: none;
}

.board-enter-active,
.board-leave-active {
  transition: opacity 0.28s var(--ease), transform 0.28s var(--ease);
}

.board-enter-from {
  opacity: 0;
  transform: translateX(16px);
}

.board-leave-to {
  opacity: 0;
  transform: translateX(-16px);
}

.detail {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  min-height: 210px;
}

.tagline {
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: 0.14em;
  color: var(--orange);
}

.detail h3 {
  margin: 10px 0 8px;
  font-size: 24px;
  color: #fff;
}

.detail p {
  font-size: 15px;
  color: var(--text-muted);
}

.hardware {
  margin-top: 22px;
  font-size: 13.5px;
  color: var(--text-muted);
}

.detail-enter-active,
.detail-leave-active {
  transition: opacity 0.28s var(--ease), transform 0.28s var(--ease);
}

.detail-enter-from {
  opacity: 0;
  transform: translateY(8px);
}

.detail-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}

.steps {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 16px;
  margin-top: 28px;
}

.step {
  display: flex;
  align-items: baseline;
  gap: 14px;
  padding: 18px 6px;
  border-top: 1px solid var(--line);
  transition: border-color 0.3s var(--ease);
}

.step:hover {
  border-top-color: var(--orange);
}

.step-no {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.14em;
  color: var(--orange);
}

.step-title {
  font-size: 16px;
  font-weight: 600;
  color: #fff;
}

@keyframes zero-pulse {
  0%,
  100% {
    opacity: 0.4;
  }

  50% {
    opacity: 1;
  }
}

@keyframes badge-sweep {
  0%,
  55% {
    transform: translateX(-100%);
  }

  100% {
    transform: translateX(100%);
  }
}

@media (max-width: 900px) {
  .stage {
    grid-template-columns: 1fr;
    gap: 24px;
    padding: 28px;
  }

  .detail {
    align-items: center;
    min-height: 0;
    text-align: center;
  }

  .steps {
    grid-template-columns: 1fr;
    gap: 0;
    margin-top: 20px;
  }

  .step {
    padding: 16px 4px;
  }
}

@media (max-width: 520px) {
  .stage {
    padding: 20px;
    border-radius: 20px;
  }

  .detail h3 {
    font-size: 23px;
  }

  .switch-btn {
    font-size: 12.5px;
    padding: 10px 6px;
  }
}
</style>
