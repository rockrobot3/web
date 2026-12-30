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
              <rect x="9" y="3" width="6" height="11" rx="3" />
              <path d="M5.5 11a6.5 6.5 0 0 0 13 0" />
              <path d="M12 17.5V21" />
              <path d="M8.5 21h7" />
            </svg>
            <svg v-else-if="card.icon === 'face'" viewBox="0 0 24 24">
              <rect x="3" y="4" width="18" height="16" rx="7" />
              <rect x="6.2" y="7.2" width="11.6" height="9.6" rx="4.8" />
              <rect class="fill" x="8.8" y="10" width="2.2" height="4" rx="1.1" />
              <rect class="fill" x="13" y="10" width="2.2" height="4" rx="1.1" />
            </svg>
            <svg v-else-if="card.icon === 'motion'" viewBox="0 0 24 24">
              <path d="M19.5 12a7.5 7.5 0 0 0-12.8-5.3" />
              <path d="M4.5 12a7.5 7.5 0 0 0 12.8 5.3" />
              <path d="M6.7 3.2v3.8h3.8" />
              <path d="M17.3 20.8V17h-3.8" />
              <circle cx="12" cy="12" r="2.6" />
              <circle class="fill" cx="12" cy="12" r="1.1" />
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
  width: 42px;
  height: 42px;
  margin-bottom: 22px;
  border: 1px solid rgba(255, 106, 26, 0.18);
  border-radius: 13px;
  background: linear-gradient(150deg, rgba(255, 106, 26, 0.14), rgba(255, 106, 26, 0.04));
  color: var(--orange-bright);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08);
  transition: background 0.3s var(--ease), color 0.3s var(--ease), border-color 0.3s var(--ease);
}

.cell:hover .icon {
  background: var(--orange);
  color: #170b03;
}

.icon svg {
  width: 22px;
  height: 22px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.6;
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
