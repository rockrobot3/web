<template>
  <section id="top" class="hero">
    <div class="container hero-inner">
      <div class="hero-copy">
        <p class="eyebrow">Rockrobot 3 · 机器人系统</p>
        <h1>同一台机器<br />跨芯片快速部署</h1>
        <p class="lede">
          洛克三号是机器人系统与机器人本体。换一颗芯片、换一块板卡，
          <strong>3 天</strong>即可完成整机部署，无需修改一行代码。
        </p>
        <div class="actions">
          <a class="btn primary" href="#features">了解产品</a>
          <a class="btn" href="#deploy">部署方式</a>
        </div>
      </div>
      <div class="hero-visual" aria-hidden="true">
        <svg class="robot" viewBox="0 0 320 300">
          <line class="stem" x1="160" y1="34" x2="160" y2="12" />
          <circle class="antenna" cx="160" cy="10" r="7" />
          <rect class="head" x="60" y="34" width="200" height="170" rx="48" />
          <g class="eyes">
            <rect class="eye" x="102" y="92" width="30" height="30" rx="15" />
            <rect class="eye" x="188" y="92" width="30" height="30" rx="15" />
          </g>
          <rect class="mouth" x="128" y="150" width="64" height="10" rx="5" />
          <rect class="collar" x="96" y="216" width="128" height="14" rx="7" />
          <rect class="body" x="76" y="240" width="168" height="44" rx="16" />
        </svg>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero {
  padding: 96px 0 88px;
  background:
    radial-gradient(1000px 480px at 78% 12%, var(--accent-bg), transparent 65%),
    var(--bg);
}

.hero-inner {
  display: grid;
  grid-template-columns: 1.1fr 0.9fr;
  align-items: center;
  gap: 48px;
}

.eyebrow {
  font-size: 14px;
  font-weight: 600;
  letter-spacing: 2px;
  color: var(--accent);
  margin-bottom: 20px;
}

h1 {
  margin: 0 0 24px;
  font-size: clamp(40px, 6vw, 64px);
  letter-spacing: 1px;
}

.lede {
  max-width: 520px;
  font-size: 18px;
  color: var(--text-dim);
}

.lede strong {
  color: var(--accent);
  font-weight: 700;
}

.actions {
  display: flex;
  gap: 16px;
  margin-top: 40px;
}

.robot {
  width: 100%;
  max-width: 360px;
  display: block;
  margin: 0 auto;
}

.head {
  fill: #1b1822;
}

.eye {
  fill: #35e0a4;
  animation: blink 4.2s infinite;
  transform-origin: center;
  transform-box: fill-box;
}

.eyes rect:nth-child(2) {
  animation-delay: 0.06s;
}

.mouth {
  fill: #2a2633;
}

.stem,
.collar,
.body {
  fill: #1b1822;
}

.antenna {
  fill: #35e0a4;
}

.body {
  animation: breathe 5s ease-in-out infinite;
  transform-origin: center;
  transform-box: fill-box;
}

@keyframes blink {
  0%,
  92%,
  100% {
    transform: scaleY(1);
  }

  95% {
    transform: scaleY(0.08);
  }
}

@keyframes breathe {
  0%,
  100% {
    transform: translateY(0);
  }

  50% {
    transform: translateY(3px);
  }
}

@media (max-width: 900px) {
  .hero-inner {
    grid-template-columns: 1fr;
    text-align: center;
  }

  .lede {
    margin: 0 auto;
  }

  .actions {
    justify-content: center;
  }

  .robot {
    max-width: 260px;
  }
}
</style>
