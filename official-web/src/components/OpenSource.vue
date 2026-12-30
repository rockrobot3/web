<script setup lang="ts">
import { vReveal } from '../directives/reveal'

const links = [
  { title: 'GitHub', url: 'https://github.com/rockrobot3/rock3', label: 'github.com/rockrobot3' },
  { title: 'AtomGit', url: 'https://atomgit.com/rockrobot3/rock3', label: 'atomgit.com/rockrobot3' },
  {
    title: '下载',
    url: 'https://github.com/rockrobot3/rock3/releases/latest',
    label: 'Releases',
  },
]
</script>

<template>
  <section id="opensource" class="section is-soft">
    <div class="open-glow" aria-hidden="true"></div>
    <div class="container">
      <header class="sec-head" v-reveal>
        <span class="sec-label">开源</span>
        <h2 class="sec-title">开源，从第一天开始。</h2>
        <p class="sec-sub">Apache-2.0 许可，代码与制品公开可查。</p>
      </header>

      <div class="actions" v-reveal>
        <a class="btn btn-primary" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">
          前往 GitHub
          <span class="btn-arrow" aria-hidden="true">↗</span>
        </a>
        <a
          class="btn btn-ghost"
          href="https://github.com/rockrobot3/rock3/releases/latest"
          target="_blank"
          rel="noopener"
        >
          下载最新版本
        </a>
      </div>

      <div class="links">
        <a
          v-for="(link, i) in links"
          :key="link.title"
          class="link-card glass"
          :href="link.url"
          target="_blank"
          rel="noopener"
          v-reveal="i * 80"
        >
          <div class="link-top">
            <h3>{{ link.title }}</h3>
            <span class="go" aria-hidden="true">↗</span>
          </div>
          <span class="url">{{ link.label }}</span>
        </a>
      </div>
    </div>
  </section>
</template>

<style scoped>
.open-glow {
  position: absolute;
  left: 50%;
  top: -140px;
  width: 900px;
  height: 560px;
  margin-left: -450px;
  border-radius: 50%;
  background: radial-gradient(ellipse at center, rgba(255, 106, 26, 0.16), transparent 68%);
  filter: blur(70px);
  pointer-events: none;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
  margin-bottom: 48px;
}

.links {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 16px;
}

.link-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 18px;
  padding: 28px;
  transition:
    transform 0.35s var(--ease),
    border-color 0.35s var(--ease),
    background 0.35s var(--ease);
}

.link-card:hover {
  transform: translateY(-5px);
  border-color: rgba(255, 106, 26, 0.55);
  background: rgba(255, 106, 26, 0.07);
}

.link-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.link-top h3 {
  font-size: 20px;
  color: #fff;
}

.go {
  font-size: 18px;
  color: var(--text-muted);
  transition: transform 0.3s var(--ease), color 0.3s var(--ease);
}

.link-card:hover .go {
  color: var(--orange);
  transform: translate(3px, -3px);
}

.url {
  font-family: var(--mono);
  font-size: 12px;
  color: var(--orange-bright);
}

@media (max-width: 900px) {
  .links {
    grid-template-columns: 1fr;
    gap: 12px;
  }

  .link-card {
    flex-direction: row;
    align-items: center;
    padding: 22px 24px;
  }

  .link-top {
    flex: 1;
  }

  .url {
    display: none;
  }
}
</style>
