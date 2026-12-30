<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { vReveal } from '../directives/reveal'
import SectionHeading from './SectionHeading.vue'

const stages = [
  { name: '聆听', desc: '持续采集人声并检测语音活动，环境噪声中也能听清指令。' },
  { name: '理解', desc: '语音识别与模型推理接力，把一句话变成可执行的意图。' },
  { name: '表达', desc: '语音合成自然播报，同一时刻驱动屏幕表情反馈情绪。' },
  { name: '行动', desc: '意图分发到运动与交互能力，云台动作与灯效即时响应。' },
]

const active = ref(0)
let timer = 0

function schedule() {
  window.clearInterval(timer)
  timer = window.setInterval(() => {
    active.value = (active.value + 1) % stages.length
  }, 2400)
}

function setStage(index: number) {
  active.value = index
  schedule()
}

const features = [
  {
    title: '表情交互',
    desc: '屏幕表情与音频播报赋予机器可感知的情绪表达，本地面板可直接完成设置与控制。',
    icon: 'face',
  },
  {
    title: '运动控制',
    desc: '舵机云台与灯效的实时控制回路在机器本地运行，响应干脆，不依赖云端。',
    icon: 'motion',
  },
  {
    title: '电源管理',
    desc: '电池、充电与供电全链路管理，低电量时在本地直接保护，不依赖网络。',
    icon: 'power',
  },
  {
    title: '开机自校验',
    desc: '每次启动逐项核对配置与硬件事实，任何一项不满足即拒绝启动。',
    icon: 'shield',
  },
  {
    title: '固件自更新',
    desc: '双分区 A/B 升级，固件与功能模块可远程更新，失败自动回滚。',
    icon: 'update',
  },
]

function onCardMove(event: MouseEvent) {
  const el = event.currentTarget as HTMLElement
  const rect = el.getBoundingClientRect()
  el.style.setProperty('--mx', `${event.clientX - rect.left}px`)
  el.style.setProperty('--my', `${event.clientY - rect.top}px`)
}

onMounted(schedule)
onBeforeUnmount(() => window.clearInterval(timer))
</script>

<template>
  <section id="capabilities" class="section">
    <div class="container">
      <SectionHeading
        index="01"
        kicker="Capabilities"
        title="六大能力，构成一台完整的机器人"
        description="语音、表情、运动、电源、连接与认知各司其职，彼此解耦、独立演进，每一项都能单独更新。"
      />

      <div class="bento">
        <article class="card card-large" v-reveal @mousemove="onCardMove">
          <div class="voice-head">
            <div class="voice-title">
              <div class="card-top">
                <span class="icon" aria-hidden="true">
                  <svg viewBox="0 0 24 24">
                    <rect x="9" y="3" width="6" height="11" rx="3" />
                    <path d="M5.5 11a6.5 6.5 0 0 0 13 0" />
                    <path d="M12 17.5V21" />
                    <path d="M8.5 21h7" />
                  </svg>
                </span>
                <span class="card-index">01</span>
              </div>
              <h3>语音对话</h3>
              <p>完整语音交互闭环：听见、理解、表达、行动，由云端语音识别、大语言模型与语音合成服务驱动。</p>
            </div>

            <div class="wave" aria-hidden="true">
              <span
                v-for="n in 20"
                :key="n"
                :style="{ '--d': `${n * 0.06}s`, '--h': `${28 + ((n * 37) % 64)}%` }"
              ></span>
            </div>
          </div>

          <div class="loop" role="tablist" aria-label="语音对话阶段">
            <button
              v-for="(stage, i) in stages"
              :key="stage.name"
              type="button"
              role="tab"
              class="stage"
              :class="{ active: active === i }"
              :aria-selected="active === i"
              @click="setStage(i)"
            >
              <span class="stage-no">{{ String(i + 1).padStart(2, '0') }}</span>
              <span class="stage-name">{{ stage.name }}</span>
            </button>
          </div>

          <div class="stage-detail">
            <transition name="swap" mode="out-in">
              <p :key="active">{{ stages[active].desc }}</p>
            </transition>
          </div>
        </article>

        <article
          v-for="(f, i) in features"
          :key="f.title"
          class="card"
          v-reveal="70 + i * 55"
          @mousemove="onCardMove"
        >
          <div class="card-top">
            <span class="icon" aria-hidden="true">
              <svg v-if="f.icon === 'face'" viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="9" />
                <circle class="fill" cx="9" cy="10" r="1.3" />
                <circle class="fill" cx="15" cy="10" r="1.3" />
                <path d="M8.5 14.5c1 1.4 2.2 2 3.5 2s2.5-.6 3.5-2" />
              </svg>
              <svg v-else-if="f.icon === 'motion'" viewBox="0 0 24 24">
                <path d="M20 12a8 8 0 0 0-14-5" />
                <path d="M4 12a8 8 0 0 0 14 5" />
                <path d="M6 3v4h4" />
                <path d="M18 21v-4h-4" />
                <circle class="fill" cx="12" cy="12" r="2.2" />
              </svg>
              <svg v-else-if="f.icon === 'power'" viewBox="0 0 24 24">
                <rect x="2.5" y="7" width="16" height="10" rx="2.5" />
                <path d="M21.5 10.5v3" />
                <path class="fill" d="M12.6 8.5 9.4 12.6h3l-1 3 3.2-4.1h-3z" />
              </svg>
              <svg v-else-if="f.icon === 'shield'" viewBox="0 0 24 24">
                <path d="M12 3 19 6v6c0 4-3 7-7 9-4-2-7-5-7-9V6z" />
                <path d="m9 12 2 2 4-4" />
              </svg>
              <svg v-else viewBox="0 0 24 24">
                <path d="M20 11a8 8 0 0 0-14.5-4.5" />
                <path d="M4 13a8 8 0 0 0 14.5 4.5" />
                <path d="M5 3v4h4" />
                <path d="M19 21v-4h-4" />
              </svg>
            </span>
            <span class="card-index">{{ String(i + 2).padStart(2, '0') }}</span>
          </div>
          <h3>{{ f.title }}</h3>
          <p>{{ f.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.bento {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  padding: 28px;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--paper);
  overflow: hidden;
  transition:
    transform 0.3s var(--ease),
    border-color 0.3s var(--ease),
    box-shadow 0.3s var(--ease);
}

.card::before {
  content: '';
  position: absolute;
  inset: 0;
  background: radial-gradient(
    260px circle at var(--mx, 50%) var(--my, 50%),
    rgba(255, 106, 26, 0.1),
    transparent 65%
  );
  opacity: 0;
  transition: opacity 0.3s var(--ease);
  pointer-events: none;
}

.card:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 106, 26, 0.5);
  box-shadow: 0 26px 50px -34px rgba(10, 10, 12, 0.45);
}

.card:hover::before {
  opacity: 1;
}

.card > * {
  position: relative;
  z-index: 1;
}

.card-large {
  grid-column: span 2;
  grid-row: span 2;
  justify-content: space-between;
  gap: 24px;
  padding: 32px;
  background: linear-gradient(150deg, #ffffff 0%, #fff8f2 100%);
}

.card-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 20px;
}

.card-index {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.14em;
  color: var(--orange);
  padding-top: 2px;
}

.card h3 {
  margin: 0 0 10px;
  font-size: 19px;
  color: var(--ink);
}

.card p {
  font-size: 14.5px;
  line-height: 1.8;
  color: var(--text-dim);
}

.voice-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 28px;
}

.voice-title p {
  max-width: 400px;
}

.wave {
  display: flex;
  align-items: center;
  gap: 4px;
  height: 76px;
  padding-top: 8px;
  flex-shrink: 0;
}

.wave span {
  width: 3px;
  height: var(--h);
  border-radius: 2px;
  background: var(--orange);
  opacity: 0.75;
  animation: wave 1.1s ease-in-out infinite alternate;
  animation-delay: var(--d);
}

.loop {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.stage {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  padding: 14px 14px 15px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.72);
  color: var(--ink);
  text-align: left;
  overflow: hidden;
  transition:
    background 0.3s var(--ease),
    border-color 0.3s var(--ease),
    transform 0.3s var(--ease);
}

.stage:hover {
  border-color: rgba(255, 106, 26, 0.5);
  transform: translateY(-2px);
}

.stage.active {
  background: var(--ink);
  border-color: var(--ink);
  color: #fff;
  transform: translateY(-2px);
}

.stage.active::after {
  content: '';
  position: absolute;
  left: 0;
  bottom: 0;
  height: 2px;
  width: 100%;
  background: var(--orange);
  transform-origin: left;
  animation: stage-progress 2.4s linear forwards;
}

.stage-no {
  font-family: var(--mono);
  font-size: 10.5px;
  letter-spacing: 0.1em;
  color: var(--orange);
}

.stage-name {
  font-size: 15px;
  font-weight: 600;
}

.stage-detail {
  display: flex;
  align-items: center;
  min-height: 78px;
  padding: 14px 18px;
  border-left: 3px solid var(--orange);
  border-radius: 0 12px 12px 0;
  background: rgba(255, 106, 26, 0.06);
}

.stage-detail p {
  color: var(--text);
  font-size: 14px;
}

.swap-enter-active,
.swap-leave-active {
  transition: opacity 0.22s var(--ease), transform 0.22s var(--ease);
}

.swap-enter-from {
  opacity: 0;
  transform: translateY(6px);
}

.swap-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}

.icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 46px;
  height: 46px;
  border-radius: 13px;
  background: rgba(255, 106, 26, 0.1);
  color: var(--orange-deep);
  transition: background 0.3s var(--ease), color 0.3s var(--ease);
}

.card:hover .icon {
  background: var(--orange);
  color: #170b03;
}

.icon svg {
  width: 23px;
  height: 23px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.7;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon svg .fill {
  fill: currentColor;
  stroke: none;
}

@keyframes wave {
  from {
    transform: scaleY(0.45);
  }

  to {
    transform: scaleY(1);
  }
}

@keyframes stage-progress {
  from {
    transform: scaleX(0);
  }

  to {
    transform: scaleX(1);
  }
}

@media (max-width: 1020px) {
  .bento {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .card-large {
    grid-column: span 2;
    grid-row: auto;
  }
}

@media (max-width: 680px) {
  .bento {
    grid-template-columns: 1fr;
    gap: 14px;
  }

  .card-large {
    grid-column: auto;
    padding: 24px;
  }

  .card {
    padding: 24px;
  }

  .wave {
    display: none;
  }

  .loop {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .stage-detail {
    min-height: 84px;
  }
}

@media (max-width: 340px) {
  .loop {
    grid-template-columns: 1fr;
  }
}
</style>
