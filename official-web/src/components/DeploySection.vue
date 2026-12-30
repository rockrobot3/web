<script setup lang="ts">
const steps = [
  {
    no: '01',
    title: '换芯不改码',
    desc: '软件按“与操作系统无关/相关”分为两层：消息格式与控制逻辑保持不变，只按统一接口适配新平台。',
  },
  {
    no: '02',
    title: '改配置即改机型',
    desc: '芯片型号、引脚分配、启用哪些能力，全部记录在机型配置里。换硬件 = 换一份配置。',
  },
  {
    no: '03',
    title: '启动即验证',
    desc: '启动前逐项校验契约、机型与接线，校验通过机器才开始工作。',
  },
]
</script>

<template>
  <section id="deploy" class="section alt">
    <div class="container">
      <div class="section-head">
        <h2>3 天完成跨芯片部署</h2>
        <p>这是洛克三号最重要的产品能力：同一台机器本体，无需修改代码，快速迁移到新的芯片平台。</p>
      </div>
      <div class="steps">
        <article v-for="s in steps" :key="s.no" class="step">
          <span class="no">{{ s.no }}</span>
          <h3>{{ s.title }}</h3>
          <p>{{ s.desc }}</p>
        </article>
      </div>
    </div>
  </section>
</template>

<style scoped>
.steps {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}

.step {
  position: relative;
  padding: 32px 28px 28px;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 14px;
}

.no {
  position: absolute;
  top: 20px;
  right: 24px;
  font-size: 40px;
  font-weight: 700;
  line-height: 1;
  color: var(--accent-bg);
  -webkit-text-stroke: 1px var(--accent);
}

.step h3 {
  margin: 0 0 10px;
  font-size: 18px;
}

.step p {
  font-size: 14.5px;
  color: var(--text-dim);
}

@media (max-width: 900px) {
  .steps {
    grid-template-columns: 1fr;
  }
}
</style>
