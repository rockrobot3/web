<script setup lang="ts">
const features = [
  {
    title: '语音对话',
    desc: '完整语音交互链路：唤醒、识别、对话与播报，由云端语音识别、大语言模型与语音合成服务驱动。',
  },
  {
    title: '表情交互',
    desc: '屏幕表情与音频播报让机器有了可感知的“情绪”，配合本地面板即可完成设置与控制。',
  },
  {
    title: '运动控制',
    desc: '舵机云台与灯效实时控制回路在机器本地运行，响应不经云端，动作干脆利落。',
  },
  {
    title: '电源管理',
    desc: '电池、充电与供电全链路管理；低电量时本地直接保护，不依赖网络。',
  },
  {
    title: '开机自校验',
    desc: '每次启动逐项核对配置与硬件事实，任何一项不满足即拒绝启动，绝不在错误状态下运行。',
  },
  {
    title: '固件自更新',
    desc: '双分区 A/B 升级，固件与功能模块可远程更新，升级失败自动回滚，机器始终可用。',
  },
]
</script>

<template>
  <section id="features" class="section">
    <div class="container">
      <div class="section-head">
        <h2>一台完整的机器人</h2>
        <p>语音、表情、运动、电源、连接与进化——每个能力都可独立更新、可长期演进。</p>
      </div>
      <div class="grid">
        <article v-for="f in features" :key="f.title" class="card">
          <h3>{{ f.title }}</h3>
          <p>{{ f.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}

.card {
  padding: 28px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--bg);
  transition: border-color 0.15s ease, transform 0.15s ease;
}

.card:hover {
  border-color: var(--accent);
  transform: translateY(-2px);
}

.card h3 {
  margin: 0 0 10px;
  font-size: 18px;
}

.card p {
  font-size: 14.5px;
  color: var(--text-dim);
}

@media (max-width: 900px) {
  .grid {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 640px) {
  .grid {
    grid-template-columns: 1fr;
  }
}
</style>
