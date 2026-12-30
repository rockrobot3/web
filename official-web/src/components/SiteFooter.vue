<script setup lang="ts">
const year = new Date().getFullYear()
</script>

<template>
  <footer class="site-footer">
    <span>© {{ year }} rockrobot3</span>
    <span class="license">Apache-2.0</span>
  </footer>
</template>

<style scoped>
.site-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px;
  height: 64px;
  background: var(--footer-bg);
  border-top: 1px solid var(--border);
  font-size: 13px;
  color: #8a8791;
}
</style>
