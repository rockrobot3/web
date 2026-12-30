<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const links = [
  {
    title: 'GitHub',
    desc: '源代码仓库与版本发布',
    url: 'https://github.com/rockrobot3/rock3',
    label: 'github.com/rockrobot3',
  },
  {
    title: 'AtomGit',
    desc: '主代码平台与镜像同步',
    url: 'https://atomgit.com/rockrobot3/rock3',
    label: 'atomgit.com/rockrobot3',
  },
  {
    title: '下载',
    desc: '最新固件与系统制品',
    url: 'https://github.com/rockrobot3/rock3/releases/latest',
    label: 'Releases',
  },
]
</script>

<template>
  <section id="opensource" class="section is-dark open">
    <div class="open-glow" aria-hidden="true"></div>
    <div class="container">
      <div class="open-head" v-reveal>
        <span class="kicker">OPEN SOURCE · 开源</span>
        <h2>开源，从第一天开始</h2>
        <p>
          洛克三号采用 Apache License 2.0 开源发布。源代码、架构文档与发布制品公开可查，
          欢迎每一位同行者一起把机器人做得更好。
        </p>
        <div class="open-actions">
          <a class="btn btn-primary" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">
            前往 GitHub
            <span class="btn-arrow" aria-hidden="true">↗</span>
          </a>
          <a class="btn btn-ghost" href="https://github.com/rockrobot3/rock3/releases/latest" target="_blank" rel="noopener">
            获取最新版本
          </a>
        </div>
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
            <h3>{{ link.title }}</h3>
            <span class="link-go" aria-hidden="true">↗</span>
          </div>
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
  top: -200px;
  width: 620px;
  height: 620px;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(255, 106, 26, 0.3), transparent 68%);
  filter: blur(70px);
  pointer-events: none;
}

.open-head {
  position: relative;
  max-width: 660px;
  margin-bottom: 56px;
}

.open-head h2 {
  margin: 0 0 18px;
  font-size: clamp(30px, 4vw, 46px);
}

.open-head p {
  color: var(--text-on-dark-dim);
  font-size: 16.5px;
}

.open-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  margin-top: 32px;
}

.links {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 18px;
}

.link-card {
  display: flex;
  flex-direction: column;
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
  margin-bottom: 8px;
}

.link-top h3 {
  margin: 0;
  font-size: 19px;
  color: #fff;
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

.link-card p {
  font-size: 14px;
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
}
</style>
