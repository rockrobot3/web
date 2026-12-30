<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const cards = [
  { title: '语音对话', desc: '听见、理解、表达、行动', icon: 'mic', wave: true },
  { title: '表情交互', desc: '屏幕表情与语音播报', icon: 'face' },
  { title: '运动控制', desc: '云台动作，本地响应', icon: 'motion' },
  { title: '电源管理', desc: '电量与充电，本机保护', icon: 'power' },
  { title: '开机自校验', desc: '配置有误，拒绝启动', icon: 'shield' },
  { title: '固件自更新', desc: '双分区升级，失败回滚', icon: 'update' },
]

function onCellMove(event: MouseEvent) {
  const el = event.currentTarget as HTMLElement
  const rect = el.getBoundingClientRect()
  el.style.setProperty('--mx', `${event.clientX - rect.left}px`)
  el.style.setProperty('--my', `${event.clientY - rect.top}px`)
}
</script>

<template>
  <section id="capabilities" class="section">
    <div class="container">
      <header class="sec-head" v-reveal>
        <h2 class="sec-title">一台完整的机器人</h2>
      </header>

      <div class="grid" v-reveal="80">
        <article v-for="card in cards" :key="card.title" class="cell" @mousemove="onCellMove">
          <span class="icon" aria-hidden="true">
            <svg v-if="card.icon === 'mic'" viewBox="0 0 24 24">
              <rect x="8.6" y="2.8" width="6.8" height="11.6" rx="3.4" />
              <path d="M5.4 11.4v.9a6.6 6.6 0 0 0 13.2 0v-.9" />
              <path d="M12 18.9v2.3" />
              <path d="M8.4 21.2h7.2" />
              <path d="M10.4 6.2h3.2" />
            </svg>
            <svg v-else-if="card.icon === 'face'" viewBox="0 0 24 24">
              <rect x="3.2" y="4.6" width="17.6" height="14.8" rx="5.2" />
              <rect class="fill" x="7.9" y="8.8" width="2.5" height="6.4" rx="1.25" />
              <rect class="fill" x="13.6" y="8.8" width="2.5" height="6.4" rx="1.25" />
            </svg>
            <svg v-else-if="card.icon === 'motion'" viewBox="0 0 24 24">
              <path d="M19.6 9.4A8.2 8.2 0 0 0 6 6.6" />
              <path d="M4.4 14.6a8.2 8.2 0 0 0 13.6 2.8" />
              <path d="M6.2 3.2v3.8h3.8" />
              <path d="M17.8 20.8V17h-3.8" />
              <circle cx="12" cy="12" r="3.2" />
              <circle class="fill" cx="12" cy="12" r="1.25" />
            </svg>
            <svg v-else-if="card.icon === 'power'" viewBox="0 0 24 24">
              <rect x="2.6" y="7.1" width="15.8" height="9.8" rx="2.7" />
              <path d="M21.2 10.3v3.4" />
              <path class="fill" d="M12.9 8.6 9.3 12.6h2.7l-.9 2.8 3.6-4h-2.7z" />
            </svg>
            <svg v-else-if="card.icon === 'shield'" viewBox="0 0 24 24">
              <path d="M12 3.1 19 5.8v6c0 3.9-2.9 7-7 9.1-4.1-2.1-7-5.2-7-9.1v-6z" />
              <path d="M8.8 11.9 11 14.1l4.3-4.5" />
            </svg>
            <svg v-else viewBox="0 0 24 24">
              <path d="M19.7 10.8A8.1 8.1 0 0 0 5.6 7.4" />
              <path d="M4.3 13.2a8.1 8.1 0 0 0 14.1 3.4" />
              <path d="M5.6 3.4v4h4" />
              <path d="M18.4 20.6v-4h-4" />
            </svg>
          </span>

          <h3>{{ card.title }}</h3>
          <p>{{ card.desc }}</p>

          <span v-if="card.wave" class="wave" aria-hidden="true">
            <i
              v-for="n in 16"
              :key="n"
              :style="{ '--d': `${n * 0.08}s`, '--h': `${24 + ((n * 43) % 70)}%` }"
            ></i>
          </span>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 1px;
  border: 1px solid var(--line);
  border-radius: 28px;
  background: var(--line);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.05),
    0 30px 70px -46px rgba(0, 0, 0, 0.9);
  overflow: hidden;
}

.cell {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  min-height: 214px;
  padding: 32px 30px;
  background: linear-gradient(165deg, #07070a, #050506 65%);
  overflow: hidden;
  transition: background 0.4s var(--ease);
}

.cell::before {
  content: '';
  position: absolute;
  inset: 0;
  background: radial-gradient(
    300px circle at var(--mx, 30%) var(--my, 0%),
    rgba(255, 106, 26, 0.13),
    transparent 70%
  );
  opacity: 0;
  transition: opacity 0.35s var(--ease);
  pointer-events: none;
}

.cell:hover::before {
  opacity: 1;
}

.cell:hover {
  background: #08080a;
}

.cell > * {
  position: relative;
  z-index: 1;
}

.icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  margin-bottom: 22px;
  border: 1px solid rgba(255, 128, 54, 0.28);
  border-radius: 14px;
  background:
    radial-gradient(ellipse 90% 80% at 30% 0%, rgba(255, 176, 115, 0.16), transparent 70%),
    linear-gradient(155deg, rgba(255, 106, 26, 0.13), rgba(255, 106, 26, 0.03));
  color: var(--orange-bright);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.1),
    0 10px 22px -16px rgba(255, 106, 26, 0.8);
  transition:
    background 0.3s var(--ease),
    color 0.3s var(--ease),
    border-color 0.3s var(--ease),
    transform 0.3s var(--ease),
    box-shadow 0.3s var(--ease);
}

.cell:hover .icon {
  border-color: var(--orange);
  background: linear-gradient(155deg, #ff8a3f, #f25b08);
  color: #170b03;
  transform: translateY(-2px);
  box-shadow: 0 14px 26px -14px rgba(255, 106, 26, 0.9);
}

.icon svg {
  width: 23px;
  height: 23px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.55;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon svg .fill {
  fill: currentColor;
  stroke: none;
}

.cell h3 {
  margin: 0 0 6px;
  font-size: 17.5px;
  color: #fff;
}

.cell p {
  font-size: 13.5px;
  color: var(--text-muted);
}

.wave {
  display: flex;
  align-items: center;
  gap: 3px;
  height: 26px;
  margin-top: 18px;
}

.wave i {
  width: 2px;
  height: var(--h);
  border-radius: 1px;
  background: var(--orange);
  opacity: 0.7;
  animation: wave 1.1s ease-in-out infinite alternate;
  animation-delay: var(--d);
}

@keyframes wave {
  from {
    transform: scaleY(0.4);
  }

  to {
    transform: scaleY(1);
  }
}

@media (max-width: 900px) {
  .grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .cell {
    min-height: 210px;
    padding: 28px 26px;
  }
}

@media (max-width: 560px) {
  .grid {
    grid-template-columns: 1fr;
    border-radius: 20px;
  }

  .cell {
    min-height: 0;
    padding: 26px 22px;
  }

  .icon {
    margin-bottom: 18px;
  }
}
</style>
