<script setup lang="ts">
import SiteHeader from './components/SiteHeader.vue'
import SiteHero from './components/SiteHero.vue'
import FeatureGrid from './components/FeatureGrid.vue'
import DeploySection from './components/DeploySection.vue'
import PlatformSection from './components/PlatformSection.vue'
import OpenSource from './components/OpenSource.vue'
import SiteFooter from './components/SiteFooter.vue'
</script>

<template>
  <SiteHeader />
  <main>
    <SiteHero />
    <FeatureGrid />
    <DeploySection />
    <PlatformSection />
    <OpenSource />
  </main>
  <SiteFooter />
</template>
