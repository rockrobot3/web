<script setup lang="ts">
import { computed, ref } from 'vue'
import { vReveal } from '../directives/reveal'

const platforms = [
  {
    id: 'linux',
    label: 'Linux 单板计算机',
    tagline: '系统级承载',
    desc: '承担对话编排与系统能力。',
    hardware: '树莓派 · RK3566',
    roles: ['对话编排', '本地面板', '系统服务', '远程升级'],
  },
  {
    id: 'esp32',
    label: 'ESP32 微控制器',
    tagline: '轻量终端',
    desc: '承担语音、表情、动作与配网。',
    hardware: 'ESP32-S3',
    roles: ['语音采集', '表情显示', '运动控制', '配网连接'],
  },
]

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
        <span class="sec-label">部署</span>
        <h2 class="sec-title">换一块板，3 天上机。</h2>
        <p class="sec-sub">改配置，不改代码。</p>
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
            <svg
              v-if="active.id === 'linux'"
              key="linux"
              class="board"
              viewBox="0 0 300 210"
              role="img"
              aria-label="Linux 单板计算机示意"
            >
              <rect class="pcb" x="14" y="16" width="272" height="178" rx="18" />
              <circle class="hole" cx="36" cy="38" r="6" />
              <circle class="hole" cx="264" cy="38" r="6" />
              <circle class="hole" cx="36" cy="172" r="6" />
              <circle class="hole" cx="264" cy="172" r="6" />
              <rect class="chip" x="92" y="62" width="92" height="86" rx="10" />
              <text class="chip-text" x="138" y="102">SoC</text>
              <text class="chip-sub" x="138" y="122">LINUX</text>
              <rect class="port" x="242" y="58" width="30" height="22" rx="4" />
              <rect class="port" x="242" y="90" width="30" height="22" rx="4" />
              <rect class="port" x="242" y="122" width="30" height="34" rx="4" />
              <circle class="led" cx="60" cy="72" r="5" />
              <circle class="led dim" cx="60" cy="92" r="5" />
              <path class="trace" d="M92 105 H58 M184 78 H242 M184 131 H242" />
            </svg>
            <svg
              v-else
              key="esp32"
              class="board"
              viewBox="0 0 300 210"
              role="img"
              aria-label="ESP32 微控制器示意"
            >
              <g class="pins">
                <template v-for="i in 10" :key="`t${i}`">
                  <rect :x="34 + (i - 1) * 24" y="34" width="8" height="26" rx="3" />
                  <rect :x="34 + (i - 1) * 24" y="150" width="8" height="26" rx="3" />
                </template>
              </g>
              <rect class="pcb" x="22" y="52" width="256" height="106" rx="14" />
              <rect class="shield" x="118" y="64" width="128" height="82" rx="8" />
              <text class="chip-text" x="182" y="102">ESP32</text>
              <text class="chip-sub" x="182" y="122">MCU</text>
              <path class="antenna" d="M40 82 q14 -16 28 0 q14 16 28 0 q14 -16 28 0" />
              <circle class="led" cx="58" cy="132" r="5" />
              <path class="trace" d="M118 105 H100" />
            </svg>
          </transition>
          <span class="caption">0 行代码改动</span>
        </div>

        <transition name="detail" mode="out-in">
          <div :key="active.id" class="detail">
            <span class="tagline">{{ active.tagline }}</span>
            <h3>{{ active.label }}</h3>
            <p>{{ active.desc }}</p>
            <span class="hardware">{{ active.hardware }}</span>
            <div class="roles">
              <span v-for="r in active.roles" :key="r">{{ r }}</span>
            </div>
          </div>
        </transition>
      </div>

      <div class="steps">
        <div v-for="(s, i) in steps" :key="s.no" class="step glass" v-reveal="i * 90">
          <span class="step-no">{{ s.no }}</span>
          <h3>{{ s.title }}</h3>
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
  border: 1px solid var(--line);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.04);
  backdrop-filter: blur(10px);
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
  padding: 44px;
  overflow: hidden;
}

.board-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 18px;
}

.board {
  display: block;
  width: 100%;
  max-width: 320px;
  height: auto;
  filter: drop-shadow(0 24px 40px rgba(0, 0, 0, 0.55));
}

.pcb {
  fill: #16161c;
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 1.5;
}

.hole {
  fill: #0a0a0d;
}

.chip {
  fill: #22222a;
  stroke: rgba(255, 106, 26, 0.62);
  stroke-width: 1.4;
}

.shield {
  fill: #24242c;
  stroke: rgba(255, 255, 255, 0.2);
  stroke-width: 1.2;
}

.chip-text {
  fill: #fff;
  font-size: 17px;
  font-weight: 700;
  text-anchor: middle;
  letter-spacing: 1px;
}

.chip-sub {
  fill: var(--orange);
  font-size: 9.5px;
  font-weight: 600;
  text-anchor: middle;
  letter-spacing: 2px;
}

.port {
  fill: #2b2b34;
  stroke: rgba(255, 255, 255, 0.18);
  stroke-width: 1;
}

.pins rect {
  fill: #b9b5c0;
}

.antenna {
  fill: none;
  stroke: rgba(255, 255, 255, 0.35);
  stroke-width: 1.6;
}

.led {
  fill: var(--orange);
  animation: led 2.4s ease-in-out infinite;
}

.led.dim {
  opacity: 0.35;
  animation-delay: 0.6s;
}

.trace {
  fill: none;
  stroke: rgba(255, 106, 26, 0.5);
  stroke-width: 1.6;
  stroke-dasharray: 5 5;
  animation: dash 3s linear infinite;
}

.caption {
  font-size: 13px;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--orange-bright);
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
  min-height: 250px;
}

.tagline {
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: 0.14em;
  color: var(--orange);
}

.detail h3 {
  margin: 12px 0 10px;
  font-size: 28px;
  color: #fff;
}

.detail p {
  font-size: 16px;
  color: var(--text-muted);
}

.hardware {
  margin-top: 22px;
  font-size: 13.5px;
  color: var(--text-muted);
}

.roles {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 16px;
}

.roles span {
  padding: 7px 14px;
  border: 1px solid rgba(255, 106, 26, 0.28);
  border-radius: 999px;
  background: rgba(255, 106, 26, 0.07);
  font-size: 13px;
  color: #f1d9c8;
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
  margin-top: 16px;
}

.step {
  padding: 26px 28px;
  transition: border-color 0.3s var(--ease), transform 0.3s var(--ease), background 0.3s var(--ease);
}

.step:hover {
  transform: translateY(-3px);
  border-color: rgba(255, 106, 26, 0.45);
  background: rgba(255, 106, 26, 0.06);
}

.step-no {
  display: block;
  margin-bottom: 18px;
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.16em;
  color: var(--orange);
}

.step h3 {
  font-size: 18px;
  color: #fff;
}

@keyframes led {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.4;
  }
}

@keyframes dash {
  to {
    stroke-dashoffset: -20;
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

  .roles {
    justify-content: center;
  }

  .steps {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .step {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 22px 24px;
  }

  .step-no {
    margin-bottom: 0;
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
