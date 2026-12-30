<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const cards = [
  { title: '语音对话', desc: '听见、理解、表达、行动。', icon: 'mic' },
  { title: '表情交互', desc: '屏幕表情与语音播报。', icon: 'face' },
  { title: '运动控制', desc: '云台动作，本地响应。', icon: 'motion' },
  { title: '电源管理', desc: '电量与充电，本机保护。', icon: 'power' },
  { title: '开机自校验', desc: '配置有误，拒绝启动。', icon: 'shield' },
  { title: '固件自更新', desc: '双分区升级，失败回滚。', icon: 'update' },
]
</script>

<template>
  <section id="capabilities" class="section">
    <div class="container">
      <header class="sec-head" v-reveal>
        <span class="sec-label">能力</span>
        <h2 class="sec-title">一台完整的机器人。</h2>
        <p class="sec-sub">六大能力，彼此解耦，独立更新。</p>
      </header>

      <div class="grid">
        <article v-for="(card, i) in cards" :key="card.title" class="card" v-reveal="i * 60">
          <span class="icon" aria-hidden="true">
            <svg v-if="card.icon === 'mic'" viewBox="0 0 24 24">
              <rect x="9" y="3" width="6" height="11" rx="3" />
              <path d="M5.5 11a6.5 6.5 0 0 0 13 0" />
              <path d="M12 17.5V21" />
              <path d="M8.5 21h7" />
            </svg>
            <svg v-else-if="card.icon === 'face'" viewBox="0 0 24 24">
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
.grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-auto-rows: 1fr;
  gap: 16px;
}

.card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  padding: 32px 30px;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--paper);
  transition:
    transform 0.3s var(--ease),
    border-color 0.3s var(--ease),
    box-shadow 0.3s var(--ease);
}

.card:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 106, 26, 0.5);
  box-shadow: 0 26px 50px -38px rgba(10, 10, 12, 0.45);
}

.icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 48px;
  height: 48px;
  margin-bottom: 24px;
  border-radius: 14px;
  background: rgba(255, 106, 26, 0.1);
  color: var(--orange-deep);
  transition: background 0.3s var(--ease), color 0.3s var(--ease);
}

.card:hover .icon {
  background: var(--orange);
  color: #170b03;
}

.icon svg {
  width: 24px;
  height: 24px;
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
  color: var(--ink);
}

.card p {
  font-size: 14.5px;
  line-height: 1.7;
  color: var(--text-dim);
}

@media (max-width: 900px) {
  .grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 560px) {
  .grid {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .card {
    padding: 26px 24px;
  }
}
</style>
