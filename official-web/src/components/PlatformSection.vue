<template>
  <section id="platforms" class="section">
    <div class="container platform-inner">
      <div class="platform-copy">
        <h2>两代硬件，一套系统</h2>
        <p>
          同一套代码在架构上支持两类目标平台：Linux 单板计算机与 ESP32 微控制器。
          底座能力与本体功能不因平台而改变，更换平台时无需重写软件。
        </p>
        <ul class="platform-list">
          <li>
            <strong>Linux 单板计算机</strong>
            <span>树莓派、RK3566 等，承担对话编排、面板与系统能力</span>
          </li>
          <li>
            <strong>ESP32 微控制器</strong>
            <span>作为感知与表达终端：语音采集、表情、动作与配网</span>
          </li>
        </ul>
      </div>
      <div class="chip-visual" aria-hidden="true">
        <div class="board">
          <div class="chip">Rockrobot 3</div>
          <span
            v-for="n in 24"
            :key="n"
            class="pin"
            :style="pinStyle(n)"
          ></span>
        </div>
        <div class="swap">⇄ 换芯片，不改代码</div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
function pinStyle(n: number): Record<string, string> {
  const top = n <= 12
  const offset = top ? 24 + (n - 1) * 16 : 24 + (n - 13) * 16
  return top
    ? { top: '-10px', left: `${offset}px` }
    : { bottom: '-10px', left: `${offset}px` }
}
</script>

<style scoped>
.platform-inner {
  display: grid;
  grid-template-columns: 1.05fr 0.95fr;
  gap: 56px;
  align-items: center;
}

h2 {
  margin: 0 0 16px;
  font-size: 32px;
}

.platform-copy > p {
  color: var(--text-dim);
}

.platform-list {
  list-style: none;
  margin: 28px 0 0;
  padding: 0;
  display: grid;
  gap: 16px;
}

.platform-list li {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 16px 20px;
  border: 1px solid var(--border);
  border-left: 3px solid var(--accent);
  border-radius: 10px;
}

.platform-list strong {
  color: var(--text-h);
  font-size: 16px;
}

.platform-list span {
  font-size: 14px;
  color: var(--text-dim);
}

.board {
  position: relative;
  margin: 0 auto;
  width: 240px;
  height: 240px;
  background: #1b1822;
  border-radius: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.chip {
  width: 96px;
  height: 96px;
  background: linear-gradient(135deg, #0a6e4f, #0e8f68);
  color: #fff;
  border-radius: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  font-weight: 600;
  text-align: center;
  padding: 8px;
  letter-spacing: 0.5px;
}

.pin {
  position: absolute;
  width: 5px;
  height: 14px;
  background: #b9b6c1;
  border-radius: 2px;
}

.swap {
  margin-top: 20px;
  text-align: center;
  font-size: 15px;
  color: var(--accent);
  font-weight: 500;
}

@media (max-width: 900px) {
  .platform-inner {
    grid-template-columns: 1fr;
  }
}
</style>
