<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { vReveal } from '../directives/reveal'

const stages = [
  { name: '聆听', no: '01' },
  { name: '理解', no: '02' },
  { name: '表达', no: '03' },
  { name: '行动', no: '04' },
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

const cards = [
  { title: '表情交互', desc: '屏幕表情与语音播报。', icon: 'face' },
  { title: '运动控制', desc: '云台动作，本地响应。', icon: 'motion' },
  { title: '电源管理', desc: '电量与充电，本机保护。', icon: 'power' },
  { title: '开机自校验', desc: '配置有误，拒绝启动。', icon: 'shield' },
  { title: '固件自更新', desc: '双分区升级，失败回滚。', icon: 'update' },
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
    <div class="cap-glow" aria-hidden="true"></div>
    <div class="container">
      <header class="sec-head" v-reveal>
        <span class="sec-label">能力</span>
        <h2 class="sec-title">一台完整的机器人。</h2>
        <p class="sec-sub">六大能力，彼此解耦，独立更新。</p>
      </header>

      <article class="voice glass" v-reveal @mousemove="onCardMove">
        <div class="voice-copy">
          <span class="voice-tag">01 · 语音对话</span>
          <h3>听见、理解、<br />表达、行动。</h3>
          <div class="wave" aria-hidden="true">
            <span
              v-for="n in 22"
              :key="n"
              :style="{ '--d': `${n * 0.055}s`, '--h': `${26 + ((n * 41) % 68)}%` }"
            ></span>
          </div>
        </div>

        <div class="voice-loop" role="tablist" aria-label="语音对话阶段">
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
            <span class="stage-no">{{ stage.no }}</span>
            <span class="stage-name">{{ stage.name }}</span>
          </button>
        </div>
      </article>

      <div class="cards">
        <article
          v-for="(card, i) in cards"
          :key="card.title"
          class="card glass"
          v-reveal="i * 70"
          @mousemove="onCardMove"
        >
          <span class="icon" aria-hidden="true">
            <svg v-if="card.icon === 'face'" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="9" />
              <circle class="fill" cx="9" cy="10" r="1.3" />
              <circle class="fill" cx="15" cy="10" r="1.3" />
              <path d="M8.5 14.5c1 1.4 2.2 2 3.5 2s2.5-.6 3.5-2" />
            </svg>
            <svg v-else-if="card.icon === 'motion'" viewBox="0 0 24 24">
              <path d="M20 12a8 8 0 0 0-14-5" />
              <path d="M4 12a8 8 0 0 0 14 5" />
              <path d="M6 3v4h4" />
              <path d="M18 21v-4h-4" />
              <circle class="fill" cx="12" cy="12" r="2.2" />
            </svg>
            <svg v-else-if="card.icon === 'power'" viewBox="0 0 24 24">
              <rect x="2.5" y="7" width="16" height="10" rx="2.5" />
              <path d="M21.5 10.5v3" />
              <path class="fill" d="M12.6 8.5 9.4 12.6h3l-1 3 3.2-4.1h-3z" />
            </svg>
            <svg v-else-if="card.icon === 'shield'" viewBox="0 0 24 24">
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
          <h3>{{ card.title }}</h3>
          <p>{{ card.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.cap-glow {
  position: absolute;
  top: -120px;
  right: -200px;
  width: 620px;
  height: 620px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.1), transparent 68%);
  filter: blur(80px);
  pointer-events: none;
}

.voice {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 0.95fr) minmax(0, 1.05fr);
  align-items: center;
  gap: 40px;
  padding: 40px 44px;
  margin-bottom: 16px;
  overflow: hidden;
  transition: border-color 0.35s var(--ease);
}

.voice::before,
.card::before {
  content: '';
  position: absolute;
  inset: 0;
  background: radial-gradient(
    420px circle at var(--mx, 30%) var(--my, 30%),
    rgba(255, 106, 26, 0.13),
    transparent 65%
  );
  opacity: 0;
  transition: opacity 0.35s var(--ease);
  pointer-events: none;
}

.voice:hover::before,
.card:hover::before {
  opacity: 1;
}

.voice:hover {
  border-color: rgba(255, 106, 26, 0.4);
}

.voice-copy,
.voice-loop {
  position: relative;
  z-index: 1;
}

.voice-tag {
  display: inline-block;
  margin-bottom: 14px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.16em;
  color: var(--orange);
}

.voice-copy h3 {
  margin: 0 0 20px;
  font-size: clamp(24px, 2.6vw, 34px);
  line-height: 1.25;
  color: #fff;
}

.wave {
  display: flex;
  align-items: center;
  gap: 4px;
  height: 52px;
}

.wave span {
  width: 3px;
  height: var(--h);
  border-radius: 2px;
  background: linear-gradient(180deg, var(--orange-bright), var(--orange));
  opacity: 0.8;
  animation: wave 1.1s ease-in-out infinite alternate;
  animation-delay: var(--d);
}

.voice-loop {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.stage {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
  padding: 20px 22px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.025);
  color: #c9c5d0;
  text-align: left;
  overflow: hidden;
  transition:
    background 0.3s var(--ease),
    border-color 0.3s var(--ease),
    color 0.3s var(--ease),
    transform 0.3s var(--ease);
}

.stage:hover {
  border-color: rgba(255, 106, 26, 0.5);
  color: var(--text);
  transform: translateY(-2px);
}

.stage.active {
  background: rgba(255, 106, 26, 0.1);
  border-color: rgba(255, 106, 26, 0.62);
  color: #fff;
  transform: translateY(-2px);
}

.stage.active::after {
  content: '';
  position: absolute;
  left: 0;
  bottom: 0;
  width: 100%;
  height: 2px;
  background: var(--orange);
  transform-origin: left;
  animation: progress 2.4s linear forwards;
}

.stage-no {
  font-family: var(--mono);
  font-size: 10.5px;
  letter-spacing: 0.12em;
  color: var(--orange);
}

.stage-name {
  font-size: 18px;
  font-weight: 600;
}

.cards {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 16px;
}

.card {
  position: relative;
  grid-column: span 2;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  padding: 30px 28px;
  overflow: hidden;
  transition:
    transform 0.35s var(--ease),
    border-color 0.35s var(--ease),
    box-shadow 0.35s var(--ease);
}

.card:nth-child(4),
.card:nth-child(5) {
  grid-column: span 3;
}

.card:hover {
  transform: translateY(-5px);
  border-color: rgba(255, 106, 26, 0.45);
  box-shadow: 0 30px 60px -40px rgba(255, 106, 26, 0.55);
}

.card > * {
  position: relative;
  z-index: 1;
}

.icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 46px;
  height: 46px;
  margin-bottom: 22px;
  border: 1px solid rgba(255, 106, 26, 0.28);
  border-radius: 14px;
  background: rgba(255, 106, 26, 0.1);
  color: var(--orange-bright);
  transition: background 0.3s var(--ease), color 0.3s var(--ease), transform 0.3s var(--ease);
}

.card:hover .icon {
  background: var(--orange);
  color: #170b03;
  transform: scale(1.06);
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

.card h3 {
  margin: 0 0 8px;
  font-size: 19px;
  color: #fff;
}

.card p {
  font-size: 14.5px;
  color: var(--text-muted);
}

@keyframes wave {
  from {
    transform: scaleY(0.4);
  }

  to {
    transform: scaleY(1);
  }
}

@keyframes progress {
  from {
    transform: scaleX(0);
  }

  to {
    transform: scaleX(1);
  }
}

@media (max-width: 900px) {
  .voice {
    grid-template-columns: 1fr;
    gap: 28px;
    padding: 30px 26px;
  }

  .cards {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .card,
  .card:nth-child(4),
  .card:nth-child(5) {
    grid-column: span 1;
  }

  .card:last-child {
    grid-column: span 2;
  }
}

@media (max-width: 560px) {
  .voice {
    padding: 26px 20px;
  }

  .cards {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .card,
  .card:last-child {
    grid-column: auto;
    padding: 24px 22px;
  }

  .wave {
    height: 42px;
  }
}
</style>
