<script setup lang="ts">
import { vReveal } from '../directives/reveal'

defineProps<{
  index: string
  kicker: string
  title: string
  description: string
  tone?: 'light' | 'dark'
}>()
</script>

<template>
  <header class="section-heading" :class="tone === 'dark' ? 'on-dark' : ''">
    <div class="heading-main" v-reveal>
      <span class="kicker">
        <span class="kicker-index">{{ index }}</span>
        <span class="kicker-line" aria-hidden="true"></span>
        {{ kicker }}
      </span>
      <h2>{{ title }}</h2>
    </div>
    <p class="heading-desc" v-reveal="120">{{ description }}</p>
  </header>
</template>

<style scoped>
.section-heading {
  display: grid;
  grid-template-columns: minmax(0, 1.12fr) minmax(0, 0.88fr);
  align-items: end;
  gap: 24px 56px;
  padding-bottom: 34px;
  margin-bottom: 56px;
  border-bottom: 1px solid var(--line);
}

.on-dark {
  border-bottom-color: var(--line-dark);
}

.kicker {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 22px;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  color: var(--orange);
}

.kicker-index {
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.08em;
  color: var(--orange);
}

.kicker-line {
  width: 26px;
  height: 1px;
  background: currentColor;
  opacity: 0.6;
}

h2 {
  margin: 0;
  font-size: clamp(32px, 4.4vw, 52px);
  line-height: 1.14;
  letter-spacing: -0.025em;
}

.heading-desc {
  justify-self: end;
  max-width: 430px;
  padding-bottom: 6px;
  font-size: 16px;
  line-height: 1.85;
  color: var(--text-dim);
}

.on-dark .heading-desc {
  color: var(--text-on-dark-dim);
}

@media (max-width: 900px) {
  .section-heading {
    grid-template-columns: 1fr;
    align-items: start;
    gap: 18px;
    padding-bottom: 26px;
    margin-bottom: 40px;
  }

  .heading-desc {
    justify-self: start;
    max-width: 560px;
    padding-bottom: 0;
  }
}

@media (max-width: 520px) {
  .kicker {
    margin-bottom: 16px;
    font-size: 11px;
  }

  h2 {
    font-size: 30px;
  }

  .heading-desc {
    font-size: 15px;
  }
}
</style>
