<script setup lang="ts">
const items = ['跨芯片部署', '3 天完成上机', '六大能力模块', '模块零直连', '启动前校验', '开源 Apache-2.0']
</script>

<template>
  <div class="ticker" aria-hidden="true">
    <div class="track">
      <template v-for="pass in 2" :key="pass">
        <span v-for="item in items" :key="`${pass}-${item}`" class="item">
          {{ item }}
          <i class="dot"></i>
        </span>
      </template>
    </div>
  </div>
</template>

<style scoped>
.ticker {
  overflow: hidden;
  background: var(--orange);
  color: #170b03;
  border-top: 1px solid rgba(0, 0, 0, 0.08);
  border-bottom: 1px solid rgba(0, 0, 0, 0.08);
}

.track {
  display: flex;
  width: max-content;
  animation: marquee 26s linear infinite;
}

.ticker:hover .track {
  animation-play-state: paused;
}

.item {
  display: inline-flex;
  align-items: center;
  gap: 26px;
  padding: 15px 26px;
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.14em;
  white-space: nowrap;
}

.dot {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: #170b03;
  opacity: 0.55;
}

@keyframes marquee {
  to {
    transform: translateX(-50%);
  }
}

@media (max-width: 520px) {
  .item {
    padding: 12px 20px;
    font-size: 12px;
  }
}
</style>
