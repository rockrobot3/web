<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const modules = ['语音', '表情', '运动', '电源', '连接', '认知']
const coreItems = ['注册表', '硬件抽象', '看门狗', '升级']
const carriers = ['Linux 单板计算机', '轻量 RTOS', '精简承载']
</script>

<template>
  <section id="architecture" class="section is-soft">
    <div class="arch-glow" aria-hidden="true"></div>
    <div class="container">
      <header class="sec-head" v-reveal>
        <h2 class="sec-title">为长期演进而生</h2>
      </header>

      <div class="blueprint" v-reveal="100">
        <span class="bp-tag" aria-hidden="true">SYSTEM ARCHITECTURE</span>
        <div class="bp-dots" aria-hidden="true"></div>

        <div class="bp-inner">
          <aside class="bp-rail">
            <span class="rail-no">04</span>
            <span class="rail-icon" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3 19 6v6c0 4-3 7-7 9-4-2-7-5-7-9V6z" />
                <path d="m9 12 2 2 4-4" />
              </svg>
            </span>
            <span class="rail-line" aria-hidden="true"></span>
            <span class="rail-text">启动前校验</span>
          </aside>

          <div class="bp-main">
            <div class="bp-layer">
              <div class="bp-head">
                <span class="bp-no">02</span>
                <span class="bp-name">模块层</span>
                <span class="bp-note">模块零直连</span>
              </div>
              <div class="bp-mods">
                <span v-for="m in modules" :key="m">{{ m }}</span>
              </div>
            </div>

            <div class="bp-flow" aria-hidden="true">
              <i></i>
              <i></i>
              <i></i>
              <i></i>
              <i></i>
              <i></i>
            </div>

            <div class="bp-core">
              <div class="bp-head">
                <span class="bp-no">01</span>
                <span class="bp-name">底座层</span>
                <span class="bp-note">机制与策略分离</span>
              </div>
              <div class="bus">
                <div class="bus-main">
                  <strong>事件总线</strong>
                  <small>EVENT BUS</small>
                </div>
                <span class="bus-side">配置注入</span>
              </div>
              <div class="core-items">
                <span v-for="c in coreItems" :key="c">{{ c }}</span>
              </div>
            </div>

            <div class="bp-flow" aria-hidden="true">
              <i></i>
              <i></i>
              <i></i>
              <i></i>
              <i></i>
              <i></i>
            </div>

            <div class="bp-layer">
              <div class="bp-head">
                <span class="bp-no">03</span>
                <span class="bp-name">承载层</span>
                <span class="bp-note">跨系统承载</span>
              </div>
              <div class="bp-carriers">
                <span v-for="c in carriers" :key="c">{{ c }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.arch-glow {
  position: absolute;
  top: 12%;
  left: 50%;
  width: 820px;
  height: 560px;
  margin-left: -410px;
  border-radius: 50%;
  background: radial-gradient(ellipse at center, rgba(255, 106, 26, 0.1), transparent 68%);
  filter: blur(90px);
  pointer-events: none;
}

.blueprint {
  position: relative;
  padding: 48px 48px 46px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 28px;
  background:
    radial-gradient(ellipse 55% 60% at 50% 45%, rgba(255, 106, 26, 0.06), transparent 70%),
    linear-gradient(170deg, rgba(255, 255, 255, 0.05), rgba(255, 255, 255, 0.012) 55%, rgba(255, 255, 255, 0.025));
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.08),
    0 36px 80px -48px rgba(0, 0, 0, 0.9);
  backdrop-filter: blur(14px);
  overflow: hidden;
}

.blueprint::before {
  content: '';
  position: absolute;
  inset: 0 0 auto;
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(255, 160, 100, 0.65), transparent);
}

.bp-tag {
  position: absolute;
  top: 18px;
  right: 28px;
  font-family: var(--mono);
  font-size: 10px;
  letter-spacing: 0.24em;
  color: rgba(255, 255, 255, 0.24);
}

.bp-dots {
  position: absolute;
  inset: 0;
  background-image: radial-gradient(rgba(255, 255, 255, 0.13) 1px, transparent 1px);
  background-size: 22px 22px;
  mask-image: radial-gradient(ellipse 78% 72% at 50% 42%, #000 20%, transparent 100%);
  opacity: 0.5;
  pointer-events: none;
}

.bp-inner {
  position: relative;
  display: grid;
  grid-template-columns: 58px minmax(0, 1fr);
  gap: 22px;
}

.bp-rail {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 4px 0 2px;
}

.rail-no {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.1em;
  color: var(--orange);
}

.rail-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
  border: 1px solid rgba(255, 106, 26, 0.45);
  border-radius: 50%;
  background: rgba(255, 106, 26, 0.1);
  color: var(--orange-bright);
}

.rail-icon svg {
  width: 17px;
  height: 17px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.7;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.rail-line {
  flex: 1;
  width: 1px;
  min-height: 120px;
  background-image: linear-gradient(
    180deg,
    rgba(255, 106, 26, 0.6),
    rgba(255, 106, 26, 0.08)
  );
  background-size: 1px 12px;
  animation: rail-dash 1.8s linear infinite;
}

.rail-text {
  writing-mode: vertical-rl;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.22em;
  color: var(--text-muted);
  white-space: nowrap;
}

.bp-main {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.bp-head {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-bottom: 14px;
}

.bp-no {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.1em;
  color: var(--orange);
}

.bp-name {
  font-size: 14px;
  font-weight: 700;
  color: #fff;
  letter-spacing: 0.04em;
}

.bp-note {
  margin-left: auto;
  font-size: 12px;
  letter-spacing: 0.08em;
  color: var(--text-muted);
}

.bp-mods {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 10px;
}

.bp-mods span {
  padding: 13px 8px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 12px;
  background: linear-gradient(165deg, rgba(255, 255, 255, 0.055), rgba(255, 255, 255, 0.02));
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.07);
  font-size: 13.5px;
  color: #ece8f1;
  text-align: center;
  transition:
    border-color 0.3s var(--ease),
    background 0.3s var(--ease),
    color 0.3s var(--ease),
    box-shadow 0.3s var(--ease),
    transform 0.3s var(--ease);
}

.bp-mods span:hover {
  transform: translateY(-3px);
  border-color: rgba(255, 128, 54, 0.65);
  background: linear-gradient(165deg, rgba(255, 106, 26, 0.2), rgba(255, 106, 26, 0.06));
  color: #fff;
  box-shadow: 0 10px 24px -14px rgba(255, 106, 26, 0.8);
}

.bp-flow {
  display: flex;
  justify-content: space-around;
  height: 42px;
  padding: 0 8%;
}

.bp-flow i {
  position: relative;
  width: 1px;
  height: 100%;
  background: linear-gradient(180deg, rgba(255, 106, 26, 0.42), rgba(255, 106, 26, 0.1));
}

.bp-flow i::after {
  content: '';
  position: absolute;
  left: -1.5px;
  top: -4px;
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--orange-bright);
  box-shadow: 0 0 10px rgba(255, 106, 26, 0.95);
  animation: packet 2.4s linear infinite;
}

.bp-flow i:nth-child(2)::after {
  animation-delay: -0.4s;
}

.bp-flow i:nth-child(3)::after {
  animation-delay: -0.8s;
}

.bp-flow i:nth-child(4)::after {
  animation-delay: -1.2s;
}

.bp-flow i:nth-child(5)::after {
  animation-delay: -1.6s;
}

.bp-flow i:nth-child(6)::after {
  animation-delay: -2s;
}

.bp-core {
  position: relative;
  padding: 24px 24px 20px;
  border: 1px solid rgba(255, 126, 52, 0.34);
  border-radius: 18px;
  background:
    radial-gradient(ellipse 70% 90% at 50% 0%, rgba(255, 120, 44, 0.12), transparent 70%),
    linear-gradient(180deg, rgba(255, 106, 26, 0.07), rgba(255, 255, 255, 0.015) 70%);
  box-shadow:
    inset 0 0 70px rgba(255, 106, 26, 0.06),
    0 24px 50px -34px rgba(255, 106, 26, 0.5);
  overflow: hidden;
}

.bp-core::before {
  content: '';
  position: absolute;
  inset: 0 0 auto;
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(255, 138, 69, 0.9), transparent);
  animation: scan 4.5s ease-in-out infinite;
}

.bus {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 16px 20px;
  margin: 4px 0 16px;
  border: 1px solid rgba(255, 106, 26, 0.38);
  border-radius: 14px;
  background: linear-gradient(90deg, rgba(255, 106, 26, 0.2), rgba(255, 106, 26, 0.05) 62%, transparent);
}

.bus-main {
  display: flex;
  align-items: baseline;
  gap: 12px;
}

.bus-main strong {
  font-size: 17px;
  font-weight: 700;
  color: #fff;
  letter-spacing: 0.02em;
}

.bus-main small {
  font-family: var(--mono);
  font-size: 10px;
  letter-spacing: 0.22em;
  color: var(--orange-bright);
}

.bus-side {
  margin-left: auto;
  padding: 4px 12px;
  border: 1px solid rgba(255, 106, 26, 0.35);
  border-radius: 999px;
  background: rgba(0, 0, 0, 0.28);
  font-size: 11.5px;
  color: #f4dcc9;
  white-space: nowrap;
}

.core-items {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 24px;
}

.core-items span {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: #bab5c4;
}

.core-items span::before {
  content: '';
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--orange);
  opacity: 0.75;
}

.bp-carriers {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.bp-carriers span {
  padding: 11px 18px;
  border: 1px solid var(--line-strong);
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.03);
  font-size: 13.5px;
  color: #ded9e6;
  transition:
    border-color 0.3s var(--ease),
    background 0.3s var(--ease),
    color 0.3s var(--ease);
}

.bp-carriers span:hover {
  border-color: rgba(255, 106, 26, 0.55);
  background: rgba(255, 106, 26, 0.1);
  color: #fff;
}

@keyframes packet {
  0% {
    top: -4px;
    opacity: 0;
  }

  15% {
    opacity: 1;
  }

  85% {
    opacity: 1;
  }

  100% {
    top: calc(100% - 1px);
    opacity: 0;
  }
}

@keyframes rail-dash {
  to {
    background-position: 0 12px;
  }
}

@keyframes scan {
  0%,
  100% {
    opacity: 0.25;
    transform: translateX(-30%);
  }

  50% {
    opacity: 1;
    transform: translateX(30%);
  }
}

@media (max-width: 900px) {
  .blueprint {
    padding: 34px 26px 30px;
  }

  .bp-inner {
    grid-template-columns: 1fr;
    gap: 0;
  }

  .bp-rail {
    flex-direction: row;
    align-items: center;
    gap: 10px;
    padding-bottom: 14px;
    margin-bottom: 22px;
    border-bottom: 1px dashed rgba(255, 255, 255, 0.12);
  }

  .rail-line {
    flex: 1;
    min-height: 0;
    width: auto;
    height: 1px;
    background-image: linear-gradient(90deg, rgba(255, 106, 26, 0.55), rgba(255, 106, 26, 0.05));
    background-size: 12px 1px;
    animation: rail-dash-h 1.8s linear infinite;
  }

  .rail-text {
    writing-mode: horizontal-tb;
    letter-spacing: 0.14em;
    order: 5;
  }

  .bp-mods {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .bp-core {
    padding: 20px 18px 18px;
  }

  .bus {
    padding: 14px 16px;
  }

  .bp-flow {
    height: 32px;
    padding: 0 12%;
  }
}

@media (max-width: 520px) {
  .blueprint {
    padding: 30px 18px 24px;
    border-radius: 22px;
  }

  .bp-tag {
    display: none;
  }

  .bp-note {
    font-size: 11px;
  }

  .bus {
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
  }

  .bus-side {
    margin-left: 0;
  }

  .bp-carriers span {
    padding: 10px 14px;
    font-size: 13px;
  }
}

@keyframes rail-dash-h {
  to {
    background-position: 12px 0;
  }
}
</style>
