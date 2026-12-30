<script setup lang="ts">
import { vReveal } from '../directives/reveal'
import SectionHeading from './SectionHeading.vue'

const links = [
  {
    title: 'GitHub',
    desc: '源代码仓库与版本发布，查看完整提交与贡献记录。',
    url: 'https://github.com/rockrobot3/rock3',
    label: 'github.com/rockrobot3',
  },
  {
    title: 'AtomGit',
    desc: '主代码平台，与镜像仓库保持同步。',
    url: 'https://atomgit.com/rockrobot3/rock3',
    label: 'atomgit.com/rockrobot3',
  },
  {
    title: '下载',
    desc: '最新固件与系统制品，附带校验信息。',
    url: 'https://github.com/rockrobot3/rock3/releases/latest',
    label: 'Releases',
  },
]
</script>

<template>
  <section id="opensource" class="section is-dark open">
    <div class="open-glow" aria-hidden="true"></div>
    <div class="container">
      <SectionHeading
        index="04"
        kicker="Open Source"
        title="开源，从第一天开始"
        description="洛克三号采用 Apache License 2.0 开源发布。源代码、架构文档与发布制品公开可查，欢迎每一位同行者一起把机器人做得更好。"
        tone="dark"
      />

      <div class="open-actions" v-reveal>
        <a class="btn btn-primary" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">
          前往 GitHub
          <span class="btn-arrow" aria-hidden="true">↗</span>
        </a>
        <a class="btn btn-ghost" href="https://github.com/rockrobot3/rock3/releases/latest" target="_blank" rel="noopener">
          获取最新版本
        </a>
      </div>

      <div class="links">
        <a
          v-for="(link, i) in links"
          :key="link.title"
          class="link-card"
          :href="link.url"
          target="_blank"
          rel="noopener"
          v-reveal="i * 90"
        >
          <div class="link-top">
            <span class="link-no">{{ String(i + 1).padStart(2, '0') }}</span>
            <span class="link-go" aria-hidden="true">↗</span>
          </div>
          <h3>{{ link.title }}</h3>
          <p>{{ link.desc }}</p>
          <span class="link-url">{{ link.label }}</span>
        </a>
      </div>
    </div>
  </section>
</template>

<style scoped>
.open {
  overflow: hidden;
}

.open-glow {
  position: absolute;
  right: -220px;
  top: -220px;
  width: 640px;
  height: 640px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.3), transparent 68%);
  filter: blur(70px);
  pointer-events: none;
}

.open-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  margin-bottom: 44px;
}

.links {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 18px;
}

.link-card {
  display: flex;
  flex-direction: column;
  min-height: 232px;
  padding: 28px;
  border: 1px solid var(--line-dark);
  border-radius: var(--radius);
  background: rgba(255, 255, 255, 0.03);
  transition:
    transform 0.3s var(--ease),
    border-color 0.3s var(--ease),
    background 0.3s var(--ease);
}

.link-card:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 106, 26, 0.65);
  background: rgba(255, 106, 26, 0.08);
}

.link-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 22px;
}

.link-no {
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.14em;
  color: var(--orange);
}

.link-go {
  font-size: 18px;
  color: var(--text-on-dark-dim);
  transition: transform 0.3s var(--ease), color 0.3s var(--ease);
}

.link-card:hover .link-go {
  color: var(--orange);
  transform: translate(3px, -3px);
}

.link-card h3 {
  margin: 0 0 10px;
  font-size: 21px;
  color: #fff;
}

.link-card p {
  font-size: 14px;
  line-height: 1.8;
  color: var(--text-on-dark-dim);
  margin-bottom: 22px;
}

.link-url {
  margin-top: auto;
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.04em;
  color: var(--orange-bright);
}

@media (max-width: 900px) {
  .links {
    grid-template-columns: 1fr;
  }

  .link-card {
    min-height: 0;
  }
}

@media (max-width: 520px) {
  .open-actions {
    margin-bottom: 30px;
  }

  .open-actions .btn {
    flex: 1;
  }
}
</style>
