<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const principles = [
  { no: '01', title: '机制与策略分离', desc: '底层稳定，策略可变。' },
  { no: '02', title: '模块零直连', desc: '一切交互经事件总线。' },
  { no: '03', title: '跨系统承载', desc: '同一内核，多系统运行。' },
  { no: '04', title: '启动前校验', desc: '不确定，不启动。' },
]
</script>

<template>
  <section id="architecture" class="section is-dark">
    <div class="container">
      <header class="sec-head" v-reveal>
        <span class="sec-label">架构</span>
        <h2 class="sec-title">为长期演进而生。</h2>
        <p class="sec-sub">稳定、解耦、可跨平台。</p>
      </header>

      <div class="grid">
        <article
          v-for="(item, i) in principles"
          :key="item.no"
          class="cell"
          v-reveal="i * 70"
        >
          <span class="no">{{ item.no }}</span>
          <h3>{{ item.title }}</h3>
          <p>{{ item.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

.cell {
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  min-height: 240px;
  padding: 36px;
  border: 1px solid var(--line-dark);
  border-radius: var(--radius);
  background: rgba(255, 255, 255, 0.02);
  transition:
    border-color 0.3s var(--ease),
    background 0.3s var(--ease),
    transform 0.3s var(--ease);
}

.cell:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 106, 26, 0.6);
  background: rgba(255, 106, 26, 0.07);
}

.no {
  margin-bottom: auto;
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.14em;
  color: var(--orange);
}

.cell h3 {
  margin: 24px 0 8px;
  font-size: 24px;
  color: #fff;
}

.cell p {
  font-size: 15px;
  color: var(--text-on-dark-dim);
}

@media (max-width: 720px) {
  .grid {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .cell {
    min-height: 0;
    padding: 26px 24px;
  }

  .no {
    margin-bottom: 20px;
  }

  .cell h3 {
    margin-top: 0;
    font-size: 21px;
  }
}
</style>
