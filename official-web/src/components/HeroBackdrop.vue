<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

interface Diode {
  x: number
  y: number
  warm: boolean
}

const canvasRef = ref<HTMLCanvasElement | null>(null)
let ctx: CanvasRenderingContext2D | null = null
let raf = 0
let w = 0
let h = 0
let time = 0
let last = 0
let diodes: Diode[] = []
const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches

/** 首屏可见区判定：离屏停动画（不空转 rAF，省 CPU/电）。 */
function inView(): boolean {
  return window.scrollY < window.innerHeight * 1.3
}

function startLoop() {
  if (raf || reduced || !inView()) return
  last = 0
  raf = requestAnimationFrame(loop)
}

function stopLoop() {
  if (raf) cancelAnimationFrame(raf)
  raf = 0
}

function onScroll() {
  if (inView()) startLoop()
  else stopLoop()
}

function buildDiodes() {
  const gap = w < 768 ? 22 : 28
  const cols = Math.ceil(w / gap) + 1
  const rows = Math.ceil(h / gap) + 1
  const list: Diode[] = []
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      list.push({
        x: c * gap + 8,
        y: r * gap + 8,
        warm: (c * 3 + r * 5) % 6 !== 0,
      })
    }
  }
  diodes = list
}

function resize() {
  const canvas = canvasRef.value
  if (!canvas) return
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  w = canvas.clientWidth
  h = canvas.clientHeight
  canvas.width = Math.floor(w * dpr)
  canvas.height = Math.floor(h * dpr)
  ctx = canvas.getContext('2d')
  ctx?.setTransform(dpr, 0, 0, dpr, 0, 0)

  buildDiodes()
  draw(0)
  stopLoop()
  startLoop()
}

function drawDiodes() {
  if (!ctx) return
  const cx = w / 2
  const cy = h * 0.54
  ctx.globalCompositeOperation = 'lighter'

  for (const d of diodes) {
    const edge = Math.min(1, Math.hypot((d.x - cx) / (w * 0.5), (d.y - cy) / (h * 0.5)))
    const mask = 0.42 + 0.58 * edge
    const phase = (d.x + d.y * 0.62) * 0.0115
    const wave = Math.sin(phase - time * 0.44)
    const wave2 = Math.sin(phase * 1.52 + time * 0.27 + 1.4)
    const band = Math.max(Math.pow(Math.max(0, wave), 6), Math.pow(Math.max(0, wave2), 7) * 0.7)
    const alpha = mask * (0.07 + band * 0.62)

    const rgb = d.warm ? '255, 138, 74' : '255, 178, 112'
    if (band > 0.1) {
      const halo = 2.4 + band * 1.6
      const g = ctx.createRadialGradient(d.x, d.y, 0, d.x, d.y, halo)
      g.addColorStop(0, `rgba(${rgb}, ${alpha * 0.62})`)
      g.addColorStop(1, `rgba(${rgb}, 0)`)
      ctx.fillStyle = g
      ctx.beginPath()
      ctx.arc(d.x, d.y, halo, 0, Math.PI * 2)
      ctx.fill()
    }

    ctx.fillStyle = `rgba(${rgb}, ${alpha})`
    ctx.beginPath()
    ctx.arc(d.x, d.y, 0.78 + band * 0.45, 0, Math.PI * 2)
    ctx.fill()
  }

  ctx.globalCompositeOperation = 'source-over'
}

function draw(dt: number) {
  if (!ctx) return
  time += dt

  const scrollY = window.scrollY
  const total = h || 1
  const fade = Math.max(0, 1 - (scrollY / total) * 0.85)

  ctx.clearRect(0, 0, w, h)
  ctx.globalAlpha = fade
  ctx.globalCompositeOperation = 'source-over'
  drawDiodes()
  ctx.globalAlpha = 1
}

function loop(now: number) {
  raf = 0
  if (!inView()) return
  if (!last) last = now
  const dt = Math.min(0.05, (now - last) / 1000 || 0.016)
  last = now
  draw(dt)
  raf = requestAnimationFrame(loop)
}

onMounted(() => {
  resize()
  window.addEventListener('resize', resize)
  window.addEventListener('scroll', onScroll, { passive: true })
})

onBeforeUnmount(() => {
  stopLoop()
  window.removeEventListener('resize', resize)
  window.removeEventListener('scroll', onScroll)
})
</script>

<template>
  <canvas ref="canvasRef" class="hero-canvas" aria-hidden="true"></canvas>
</template>

<style scoped>
.hero-canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
</style>
