<template>
  <section id="open-source" class="section alt">
    <div class="container open-inner">
      <div class="section-head open-head">
        <h2>开放与可靠</h2>
        <p>系统采用 Apache License 2.0 开源发布，源代码与发布制品公开可查。</p>
      </div>
      <div class="links">
        <a class="link-card" href="https://github.com/rockrobot3/rock3" target="_blank" rel="noopener">
          <h3>GitHub</h3>
          <p>源代码仓库与版本发布</p>
          <span class="go">github.com/rockrobot3 →</span>
        </a>
        <a class="link-card" href="https://atomgit.com/rockrobot3/rock3" target="_blank" rel="noopener">
          <h3>AtomGit</h3>
          <p>主代码平台</p>
          <span class="go">atomgit.com/rockrobot3 →</span>
        </a>
        <a class="link-card" href="https://github.com/rockrobot3/rock3/releases/latest" target="_blank" rel="noopener">
          <h3>下载</h3>
          <p>最新版本固件与系统制品</p>
          <span class="go">Releases →</span>
        </a>
      </div>
    </div>
  </section>
</template>

<style scoped>
.open-inner {
  display: flex;
  flex-direction: column;
}

.open-head {
  margin-bottom: 40px;
}

.links {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}

.link-card {
  padding: 28px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--bg);
  color: var(--text);
  transition: border-color 0.15s ease, transform 0.15s ease;
}

.link-card:hover {
  border-color: var(--accent);
  transform: translateY(-2px);
}

.link-card h3 {
  margin: 0 0 8px;
  font-size: 18px;
}

.link-card p {
  font-size: 14.5px;
  color: var(--text-dim);
  margin-bottom: 16px;
}

.go {
  font-size: 14px;
  color: var(--accent);
  font-weight: 500;
}

@media (max-width: 900px) {
  .links {
    grid-template-columns: 1fr;
  }
}
</style>
