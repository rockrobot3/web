<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

interface Particle {
  x: number
  y: number
  r: number
  vy: number
  vx: number
  alpha: number
  phase: number
  depth: number
  warm: boolean
}

const canvasRef = ref<HTMLCanvasElement | null>(null)
let ctx: CanvasRenderingContext2D | null = null
let particles: Particle[] = []
let raf = 0
let width = 0
let height = 0
let pointerX = 0
let pointerY = 0
let reduced = false

function spawn(): Particle {
  const warm = Math.random() > 0.45
  return {
    x: Math.random() * width,
    y: Math.random() * height,
    r: 0.7 + Math.random() * 2.2,
    vy: 0.12 + Math.random() * 0.5,
    vx: (Math.random() - 0.5) * 0.18,
    alpha: 0.15 + Math.random() * 0.55,
    phase: Math.random() * Math.PI * 2,
    depth: 0.3 + Math.random() * 0.9,
    warm,
  }
}

function resize() {
  const canvas = canvasRef.value
  if (!canvas) return
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  width = canvas.clientWidth
  height = canvas.clientHeight
  canvas.width = Math.floor(width * dpr)
  canvas.height = Math.floor(height * dpr)
  ctx = canvas.getContext('2d')
  ctx?.setTransform(dpr, 0, 0, dpr, 0, 0)
  const count = Math.min(80, Math.max(26, Math.floor(width / 18)))
  particles = Array.from({ length: count }, spawn)
}

function draw() {
  if (!ctx) return
  ctx.clearRect(0, 0, width, height)
  ctx.globalCompositeOperation = 'lighter'

  for (const p of particles) {
    p.phase += 0.008
    p.y -= p.vy
    p.x += p.vx + Math.sin(p.phase) * 0.25
    if (p.y < -20) {
      p.y = height + 20
      p.x = Math.random() * width
    }
    if (p.x < -20) p.x = width + 20
    if (p.x > width + 20) p.x = -20

    const px = p.x - pointerX * 18 * p.depth
    const py = p.y - pointerY * 12 * p.depth
    const flicker = 0.75 + Math.sin(p.phase * 2) * 0.25
    const color = p.warm ? '255, 122, 46' : '255, 240, 226'
    ctx.beginPath()
    ctx.fillStyle = `rgba(${color}, ${p.alpha * flicker})`
    ctx.shadowColor = `rgba(${color}, 0.8)`
    ctx.shadowBlur = p.warm ? 12 : 6
    ctx.arc(px, py, p.r, 0, Math.PI * 2)
    ctx.fill()
  }

  ctx.shadowBlur = 0
  ctx.globalCompositeOperation = 'source-over'
  if (!reduced) raf = requestAnimationFrame(draw)
}

function onPointer(event: PointerEvent) {
  pointerX = event.clientX / window.innerWidth - 0.5
  pointerY = event.clientY / window.innerHeight - 0.5
}

onMounted(() => {
  reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  resize()
  draw()
  window.addEventListener('resize', resize)
  window.addEventListener('pointermove', onPointer, { passive: true })
})

onBeforeUnmount(() => {
  cancelAnimationFrame(raf)
  window.removeEventListener('resize', resize)
  window.removeEventListener('pointermove', onPointer)
})
</script>

<template>
  <canvas ref="canvasRef" class="aurora-canvas" aria-hidden="true"></canvas>
</template>

<style scoped>
.aurora-canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
</style>
