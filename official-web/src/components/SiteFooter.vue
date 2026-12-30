<template>
  <footer class="site-footer">
    <div class="container footer-inner">
      <div class="brand-col">
        <strong>洛克三号 Rockrobot 3</strong>
        <p>同一台机器，跨芯片快速部署</p>
      </div>
      <div class="meta-col">
        <p>© {{ year }} rockrobot3</p>
        <p>Apache-2.0</p>
      </div>
    </div>
  </footer>
</template>

<script setup lang="ts">
const year = new Date().getFullYear()
</script>

<style scoped>
.site-footer {
  border-top: 1px solid var(--border);
  background: var(--bg);
}

.footer-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-top: 32px;
  padding-bottom: 32px;
}

.brand-col strong {
  color: var(--text-h);
  font-size: 15px;
}

.brand-col p {
  font-size: 13px;
  color: var(--text-dim);
  margin-top: 4px;
}

.meta-col {
  text-align: right;
  font-size: 13px;
  color: var(--text-dim);
}
</style>
