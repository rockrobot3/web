<script setup lang="ts">
import { ref } from 'vue'
import { vReveal } from '../directives/reveal'
import SectionHeading from './SectionHeading.vue'

const pillars = [
  {
    id: 'mechanism',
    no: '01',
    title: '机制与策略分离',
    desc: '底层只回答“如何采样、如何驱动、如何保证安全”，产品差异与体验策略通过配置与编排注入。底层保持纯净，策略自由演进。',
  },
  {
    id: 'bus',
    no: '02',
    title: '模块零直连',
    desc: '语音、表情、运动、电源、连接与认知互不直接调用，一切交互经统一事件总线与请求应答完成，模块只依赖能力名。',
  },
  {
    id: 'cross',
    no: '03',
    title: '跨系统承载',
    desc: '与操作系统无关的机制核，叠加有系统时的承载层。同一份核心可运行在 Linux 单板机、轻量 RTOS 与更精简的承载形态上。',
  },
  {
    id: 'verify',
    no: '04',
    title: '启动前校验',
    desc: '每次启动逐项核对契约、机型配置与接线事实，任何一项缺失或冲突都拒绝启动，绝不在不确定的配置上运行。',
  },
]

const active = ref(0)
const modules = ['语音', '表情', '运动', '电源', '连接', '认知']
</script>

<template>
  <section id="architecture" class="section is-dark">
    <div class="container">
      <SectionHeading
        index="02"
        kicker="Architecture"
        title="为长期演进而生的机器人系统"
        description="洛克三号不把功能缝成一个整体，而是拆成清晰的层次与稳定的契约，让每一项能力都可以独立替换、自由组合，并且跨越芯片继续成立。"
        tone="dark"
      />

      <div class="arch">
        <div class="pillars" role="tablist" aria-label="架构设计思想" v-reveal>
          <button
            v-for="(p, i) in pillars"
            :key="p.id"
            type="button"
            role="tab"
            class="pillar"
            :class="{ active: active === i }"
            :aria-selected="active === i"
            @click="active = i"
          >
            <span class="pillar-no">{{ p.no }}</span>
            <span class="pillar-title">{{ p.title }}</span>
            <span class="pillar-arrow" aria-hidden="true">→</span>
          </button>
        </div>

        <div class="panel" v-reveal="110">
          <transition name="panel" mode="out-in">
            <div :key="active" class="panel-body" role="tabpanel">
              <div class="panel-copy">
                <h3>{{ pillars[active].title }}</h3>
                <p>{{ pillars[active].desc }}</p>
              </div>

              <div class="visual" aria-hidden="true">
                <template v-if="active === 0">
                  <div class="split">
                    <div class="zone stable">
                      <span class="zone-tag">机制核</span>
                      <ul>
                        <li>采样</li>
                        <li>驱动</li>
                        <li>传输</li>
                        <li>安全</li>
                      </ul>
                      <span class="zone-note">稳定 · 纯净 · 无产品偏好</span>
                    </div>
                    <div class="inject">
                      <span>配置注入</span>
                      <i></i>
                    </div>
                    <div class="zone fluid">
                      <span class="zone-tag">策略层</span>
                      <ul>
                        <li>对话剧本</li>
                        <li>表情策略</li>
                        <li>产品形态</li>
                        <li>体验编排</li>
                      </ul>
                      <span class="zone-note">可变 · 数据化 · 自由演进</span>
                    </div>
                  </div>
                </template>

                <template v-else-if="active === 1">
                  <svg class="bus-svg" viewBox="0 0 420 290">
                    <line
                      v-for="i in 6"
                      :key="i"
                      class="wire"
                      :x1="210"
                      :y1="145"
                      :x2="210 + Math.cos(((i - 1) * Math.PI) / 3 - Math.PI / 2) * 112"
                      :y2="145 + Math.sin(((i - 1) * Math.PI) / 3 - Math.PI / 2) * 104"
                    />
                    <circle class="hub" cx="210" cy="145" r="46" />
                    <text class="hub-text" x="210" y="150">事件总线</text>
                    <g v-for="(label, i) in modules" :key="label">
                      <circle
                        class="node"
                        :cx="210 + Math.cos((i * Math.PI) / 3 - Math.PI / 2) * 130"
                        :cy="145 + Math.sin((i * Math.PI) / 3 - Math.PI / 2) * 114"
                        r="24"
                      />
                      <text
                        class="node-text"
                        :x="210 + Math.cos((i * Math.PI) / 3 - Math.PI / 2) * 130"
                        :y="145 + Math.sin((i * Math.PI) / 3 - Math.PI / 2) * 114 + 4"
                      >
                        {{ label }}
                      </text>
                    </g>
                  </svg>
                </template>

                <template v-else-if="active === 2">
                  <div class="stack">
                    <div class="layer">
                      <span class="layer-name">模块层</span>
                      <span class="layer-desc">感知 · 执行 · 交互 · 电源 · 连接 · 认知</span>
                    </div>
                    <div class="layer strong">
                      <span class="layer-name">底座层</span>
                      <span class="layer-desc">事件总线 · 注册表 · 硬件抽象 · 看门狗 · 升级</span>
                    </div>
                    <div class="layer column">
                      <span class="layer-name">承载层</span>
                      <div class="carriers">
                        <span>Linux 单板计算机</span>
                        <span>轻量 RTOS</span>
                        <span>精简承载</span>
                      </div>
                    </div>
                  </div>
                </template>

                <template v-else>
                  <div class="checks">
                    <div
                      v-for="(c, i) in ['契约一致性', '机型配置', '接线事实', '能力在位']"
                      :key="c"
                      class="check"
                      :style="{ '--i': i }"
                    >
                      <span class="tick" aria-hidden="true">
                        <svg viewBox="0 0 24 24"><path d="m5 12 4 4 10-10" /></svg>
                      </span>
                      {{ c }}
                    </div>
                    <div class="verdict">
                      <strong>全部通过</strong>
                      <span>机器才允许开始工作</span>
                    </div>
                  </div>
                </template>
              </div>
            </div>
          </transition>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.arch {
  display: grid;
  grid-template-columns: minmax(0, 0.84fr) minmax(0, 1.16fr);
  gap: 20px;
  align-items: stretch;
}

.pillars {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.pillar {
  display: flex;
  align-items: center;
  gap: 14px;
  flex: 1;
  padding: 20px 22px;
  border: 1px solid var(--line-dark);
  border-radius: 15px;
  background: rgba(255, 255, 255, 0.02);
  color: var(--text-on-dark-dim);
  text-align: left;
  transition:
    background 0.3s var(--ease),
    border-color 0.3s var(--ease),
    color 0.3s var(--ease),
    transform 0.3s var(--ease);
}

.pillar:hover {
  border-color: rgba(255, 106, 26, 0.5);
  color: var(--text-on-dark);
}

.pillar.active {
  background: linear-gradient(120deg, rgba(255, 106, 26, 0.18), rgba(255, 106, 26, 0.04));
  border-color: rgba(255, 106, 26, 0.65);
  color: #fff;
  transform: translateX(5px);
}

.pillar-no {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.12em;
  color: var(--orange);
}

.pillar-title {
  flex: 1;
  font-size: 16.5px;
  font-weight: 600;
}

.pillar-arrow {
  opacity: 0;
  transform: translateX(-6px);
  color: var(--orange);
  transition: opacity 0.3s var(--ease), transform 0.3s var(--ease);
}

.pillar.active .pillar-arrow {
  opacity: 1;
  transform: none;
}

.panel {
  border: 1px solid var(--line-dark);
  border-radius: var(--radius);
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.05), rgba(255, 255, 255, 0.015));
  overflow: hidden;
}

.panel-body {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 26px;
  height: 100%;
  min-height: 472px;
  padding: 34px 34px 30px;
}

.panel-copy h3 {
  margin: 0 0 10px;
  font-size: 23px;
  color: #fff;
}

.panel-copy p {
  font-size: 14.5px;
  line-height: 1.85;
  color: var(--text-on-dark-dim);
  max-width: 540px;
}

.visual {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 250px;
}

.panel-enter-active,
.panel-leave-active {
  transition: opacity 0.25s var(--ease), transform 0.25s var(--ease);
}

.panel-enter-from {
  opacity: 0;
  transform: translateY(10px);
}

.panel-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}

.split {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  align-items: center;
  gap: 12px;
  width: 100%;
}

.zone {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 18px;
  border-radius: 14px;
  border: 1px solid var(--line-dark);
}

.zone.stable {
  background: rgba(255, 255, 255, 0.04);
}

.zone.fluid {
  background: rgba(255, 106, 26, 0.1);
  border-color: rgba(255, 106, 26, 0.4);
}

.zone-tag {
  font-size: 13px;
  font-weight: 700;
  color: var(--orange);
}

.zone ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px;
}

.zone li {
  padding: 7px 8px;
  border-radius: 7px;
  background: rgba(255, 255, 255, 0.06);
  font-size: 12.5px;
  text-align: center;
  color: var(--text-on-dark);
}

.zone-note {
  font-size: 11px;
  color: var(--text-on-dark-dim);
}

.inject {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  color: var(--orange);
  white-space: nowrap;
}

.inject i {
  position: relative;
  width: 44px;
  height: 2px;
  background: rgba(255, 106, 26, 0.3);
  overflow: hidden;
}

.inject i::after {
  content: '';
  position: absolute;
  inset: 0;
  background: var(--orange);
  transform: translateX(-100%);
  animation: flow 1.8s linear infinite;
}

.bus-svg {
  width: 100%;
  max-width: 430px;
  height: auto;
}

.wire {
  stroke: rgba(255, 106, 26, 0.4);
  stroke-width: 1.3;
  stroke-dasharray: 5 6;
  animation: dash 2.4s linear infinite;
}

.hub {
  fill: rgba(255, 106, 26, 0.16);
  stroke: var(--orange);
  stroke-width: 1.6;
}

.hub-text {
  fill: #fff;
  font-size: 13px;
  font-weight: 600;
  text-anchor: middle;
}

.node {
  fill: #1d1d24;
  stroke: rgba(255, 255, 255, 0.22);
  stroke-width: 1.2;
}

.node-text {
  fill: #e9e6e2;
  font-size: 12px;
  text-anchor: middle;
}

.stack {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
  max-width: 470px;
}

.layer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 15px 18px;
  border-radius: 12px;
  border: 1px solid var(--line-dark);
  background: rgba(255, 255, 255, 0.04);
}

.layer.column {
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.layer.strong {
  border-color: rgba(255, 106, 26, 0.55);
  background: rgba(255, 106, 26, 0.12);
}

.layer-name {
  font-size: 14px;
  font-weight: 700;
  color: #fff;
  white-space: nowrap;
}

.layer-desc {
  font-size: 12px;
  color: var(--text-on-dark-dim);
  text-align: right;
}

.carriers {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}

.carriers span {
  padding: 5px 11px;
  border-radius: 999px;
  border: 1px solid var(--line-dark);
  font-size: 11.5px;
  color: var(--text-on-dark);
}

.checks {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
  width: 100%;
  max-width: 470px;
}

.check {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 13px 15px;
  border-radius: 12px;
  border: 1px solid var(--line-dark);
  background: rgba(255, 255, 255, 0.04);
  font-size: 13.5px;
  color: var(--text-on-dark);
  opacity: 0;
  animation: check-in 0.45s var(--ease) forwards;
  animation-delay: calc(var(--i) * 0.12s);
}

.tick {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: rgba(255, 106, 26, 0.18);
  color: var(--orange);
  flex-shrink: 0;
}

.tick svg {
  width: 13px;
  height: 13px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2.6;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.verdict {
  grid-column: span 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 18px;
  margin-top: 4px;
  border-radius: 12px;
  background: var(--orange);
  color: #170b03;
}

.verdict strong {
  font-size: 14px;
}

.verdict span {
  font-size: 12.5px;
  font-weight: 500;
}

@keyframes flow {
  to {
    transform: translateX(100%);
  }
}

@keyframes dash {
  to {
    stroke-dashoffset: -22;
  }
}

@keyframes check-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }

  to {
    opacity: 1;
    transform: none;
  }
}

@media (max-width: 960px) {
  .arch {
    grid-template-columns: 1fr;
  }

  .pillars {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .pillar {
    padding: 16px 18px;
  }

  .pillar.active {
    transform: none;
  }

  .panel-body {
    min-height: 0;
    padding: 28px 24px;
  }

  .visual {
    min-height: 220px;
  }
}

@media (max-width: 560px) {
  .pillars {
    grid-template-columns: 1fr;
  }

  .pillar-title {
    font-size: 15px;
  }

  .split {
    grid-template-columns: 1fr;
  }

  .inject {
    flex-direction: row;
    justify-content: center;
  }

  .inject i {
    width: 60px;
  }

  .layer {
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  .layer-desc {
    text-align: left;
  }

  .checks {
    grid-template-columns: 1fr;
  }

  .verdict {
    grid-column: auto;
  }

  .verdict {
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }
}
</style>
