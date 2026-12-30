<script setup lang="ts">
import { computed, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import SectionHeading from './SectionHeading.vue'

const platforms = [
  {
    id: 'linux',
    label: 'Linux 单板计算机',
    tagline: '完整承载 · 系统级能力',
    desc: '承担对话编排、本地面板与系统级能力，提供完整硬件抽象、进程隔离与远程升级。',
    examples: ['树莓派', 'RK3566'],
    roles: ['对话编排', '本地面板', '系统服务', '远程升级'],
  },
  {
    id: 'esp32',
    label: 'ESP32 微控制器',
    tagline: '轻量终端 · 感知与表达',
    desc: '以终端形态承担语音采集、表情显示、动作控制与配网连接，与主控协同构成完整机器人。',
    examples: ['ESP32-S3'],
    roles: ['语音采集', '表情显示', '运动控制', '配网连接'],
  },
]

const current = ref(0)
const active = computed(() => platforms[current.value])

const steps = [
  {
    no: '01',
    title: '换芯不改码',
    desc: '软件按是否依赖操作系统分两层：消息格式与控制逻辑保持不变，只按统一接口适配新平台。',
  },
  {
    no: '02',
    title: '配置即机型',
    desc: '芯片型号、引脚分配、启用哪些能力全部记录在机型配置里，换硬件等同于换一份配置。',
  },
  {
    no: '03',
    title: '启动即验证',
    desc: '启动前逐项校验契约、机型与接线事实，全部通过机器才开始工作。',
  },
]

const modules = ['语音', '表情', '运动', '电源', '连接', '认知']
</script>

<template>
  <section id="deploy" class="section is-soft">
    <div class="container">
      <SectionHeading
        index="03"
        kicker="Deploy"
        title="换一块板，3 天上机"
        description="部署到新平台不是重写项目，而是补充平台适配与一份机型配置。从 Linux 单板机到 ESP32 微控制器，同一套能力契约始终成立。"
      />

      <div class="deploy-top" v-reveal>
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

      <div class="stage" v-reveal="100">
        <div class="board-col">
          <div class="board-wrap">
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
            <span class="badge">0 行代码改动</span>
          </div>

          <div class="modules">
            <span v-for="m in modules" :key="`${active.id}-${m}`" class="module-chip">{{ m }}</span>
          </div>
        </div>

        <div class="detail-col">
          <transition name="detail" mode="out-in">
            <div :key="active.id" class="detail">
              <span class="detail-tag">{{ active.tagline }}</span>
              <h3>{{ active.label }}</h3>
              <p>{{ active.desc }}</p>

              <div class="facts">
                <div>
                  <span class="fact-label">典型硬件</span>
                  <div class="fact-chips">
                    <span v-for="e in active.examples" :key="e">{{ e }}</span>
                  </div>
                </div>
                <div>
                  <span class="fact-label">核心职责</span>
                  <div class="fact-chips">
                    <span v-for="r in active.roles" :key="r" class="role">{{ r }}</span>
                  </div>
                </div>
              </div>
            </div>
          </transition>
        </div>
      </div>

      <div class="steps">
        <article v-for="(s, i) in steps" :key="s.no" class="step" v-reveal="i * 100">
          <span class="step-no">{{ s.no }}</span>
          <h3>{{ s.title }}</h3>
          <p>{{ s.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.deploy-top {
  display: flex;
  justify-content: center;
  margin-bottom: 28px;
}

.switcher {
  position: relative;
  display: flex;
  width: min(100%, 460px);
  padding: 6px;
  border: 1px solid var(--line);
  border-radius: 15px;
  background: var(--paper);
  box-shadow: 0 12px 32px -26px rgba(10, 10, 12, 0.5);
}

.pill {
  position: absolute;
  top: 6px;
  left: 6px;
  width: calc(50% - 6px);
  height: calc(100% - 12px);
  border-radius: 10px;
  background: var(--ink);
  transform: translateX(calc(var(--i, 0) * 100%));
  transition: transform 0.35s var(--ease);
}

.switch-btn {
  position: relative;
  z-index: 1;
  flex: 1;
  padding: 11px 12px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: var(--text-dim);
  font-size: 14px;
  font-weight: 600;
  transition: color 0.25s var(--ease);
}

.switch-btn:hover {
  color: var(--ink);
}

.switch-btn.active {
  color: #fff;
}

.stage {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  gap: 34px;
  padding: 40px;
  border: 1px solid var(--line);
  border-radius: 24px;
  background: var(--paper);
  box-shadow: 0 34px 64px -54px rgba(10, 10, 12, 0.55);
  align-items: center;
}

.board-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 22px;
}

.board-wrap {
  position: relative;
  width: 100%;
  max-width: 340px;
}

.board {
  display: block;
  width: 100%;
  height: auto;
  filter: drop-shadow(0 24px 30px rgba(10, 10, 12, 0.18));
}

.pcb {
  fill: #17171d;
  stroke: rgba(255, 255, 255, 0.12);
  stroke-width: 1.5;
}

.hole {
  fill: #f5f5f6;
}

.chip {
  fill: #23232b;
  stroke: rgba(255, 106, 26, 0.6);
  stroke-width: 1.4;
}

.shield {
  fill: #26262e;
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
  fill: #2c2c35;
  stroke: rgba(255, 255, 255, 0.18);
  stroke-width: 1;
}

.pins rect {
  fill: #c9c5cf;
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
  stroke: rgba(255, 106, 26, 0.45);
  stroke-width: 1.6;
  stroke-dasharray: 5 5;
  animation: dash 3s linear infinite;
}

.badge {
  position: absolute;
  right: -8px;
  bottom: 12px;
  padding: 7px 14px;
  border-radius: 999px;
  background: var(--orange);
  color: #170b03;
  font-size: 12px;
  font-weight: 700;
  box-shadow: 0 12px 26px -14px rgba(255, 106, 26, 0.9);
  animation: badge-pulse 3.2s ease-in-out infinite;
}

.board-enter-active,
.board-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.board-enter-from {
  opacity: 0;
  transform: translateX(18px) rotate(2deg);
}

.board-leave-to {
  opacity: 0;
  transform: translateX(-18px) rotate(-2deg);
}

.modules {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
}

.module-chip {
  padding: 6px 15px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: var(--paper-soft);
  font-size: 12.5px;
  color: var(--text);
  animation: chip-pop 0.45s var(--ease) both;
}

.module-chip:nth-child(2) {
  animation-delay: 0.05s;
}

.module-chip:nth-child(3) {
  animation-delay: 0.1s;
}

.module-chip:nth-child(4) {
  animation-delay: 0.15s;
}

.module-chip:nth-child(5) {
  animation-delay: 0.2s;
}

.module-chip:nth-child(6) {
  animation-delay: 0.25s;
}

.detail-col {
  display: flex;
  align-items: center;
  min-height: 330px;
}

.detail {
  width: 100%;
}

.detail-tag {
  display: inline-block;
  margin-bottom: 14px;
  padding: 5px 13px;
  border-radius: 999px;
  background: rgba(255, 106, 26, 0.1);
  color: var(--orange-deep);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.06em;
}

.detail h3 {
  margin: 0 0 12px;
  font-size: 28px;
  color: var(--ink);
}

.detail > p {
  font-size: 15px;
  line-height: 1.85;
  color: var(--text-dim);
}

.facts {
  display: grid;
  gap: 18px;
  margin-top: 26px;
  padding-top: 24px;
  border-top: 1px solid var(--line);
}

.fact-label {
  display: block;
  margin-bottom: 10px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.12em;
  color: var(--text-dim);
}

.fact-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.fact-chips span {
  padding: 7px 14px;
  border: 1px solid var(--line);
  border-radius: 9px;
  font-size: 13.5px;
  color: var(--ink);
  background: var(--paper-soft);
}

.fact-chips .role {
  border-color: rgba(255, 106, 26, 0.32);
  background: rgba(255, 106, 26, 0.07);
  color: var(--orange-deep);
  font-weight: 500;
}

.detail-enter-active,
.detail-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.detail-enter-from {
  opacity: 0;
  transform: translateY(10px);
}

.detail-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}

.steps {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
  margin-top: 22px;
}

.step {
  position: relative;
  padding: 28px;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--paper);
  overflow: hidden;
  transition: transform 0.3s var(--ease), border-color 0.3s var(--ease);
}

.step::before {
  content: '';
  position: absolute;
  inset: 0 0 auto;
  height: 3px;
  background: var(--orange);
  transform: scaleX(0);
  transform-origin: left;
  transition: transform 0.3s var(--ease);
}

.step:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 106, 26, 0.5);
}

.step:hover::before {
  transform: scaleX(1);
}

.step-no {
  display: inline-block;
  margin-bottom: 16px;
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.16em;
  color: var(--orange);
}

.step h3 {
  margin: 0 0 8px;
  font-size: 18px;
  color: var(--ink);
}

.step p {
  font-size: 14px;
  line-height: 1.8;
  color: var(--text-dim);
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

@keyframes badge-pulse {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(-4px);
  }
}

@keyframes chip-pop {
  from {
    opacity: 0;
    transform: translateY(6px) scale(0.96);
  }

  to {
    opacity: 1;
    transform: none;
  }
}

@media (max-width: 900px) {
  .stage {
    grid-template-columns: 1fr;
    gap: 28px;
    padding: 26px;
  }

  .detail-col {
    min-height: 0;
  }

  .steps {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 520px) {
  .stage {
    padding: 20px;
    border-radius: 18px;
  }

  .detail h3 {
    font-size: 23px;
  }

  .badge {
    right: 0;
  }

  .switcher {
    width: 100%;
  }

  .switch-btn {
    font-size: 12.5px;
    padding: 10px 6px;
  }
}
</style>
