<script setup lang="ts">
import SiteHeader from './components/SiteHeader.vue'
import SiteHero from './components/SiteHero.vue'
import SiteFooter from './components/SiteFooter.vue'
</script>

<template>
  <SiteHeader />
  <main>
    <SiteHero />
  </main>
  <SiteFooter />
</template>

<style scoped>
main {
  min-height: calc(100vh - 128px);
}
</style>
