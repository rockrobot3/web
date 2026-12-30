<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

interface Dust {
  x: number
  y: number
  vx: number
  vy: number
  r: number
  alpha: number
  warm: boolean
  phase: number
  speed: number
}

interface Bokeh {
  x: number
  y: number
  r: number
  alpha: number
  vy: number
  sway: number
  phase: number
  warm: boolean
}

interface Star {
  x: number
  y: number
  r: number
  phase: number
  speed: number
}

const canvasRef = ref<HTMLCanvasElement | null>(null)
let ctx: CanvasRenderingContext2D | null = null
let mesh: HTMLCanvasElement | null = null
let meshCtx: CanvasRenderingContext2D | null = null
let raf = 0
let w = 0
let h = 0
let mw = 0
let mh = 0
let reduced = false
let time = 0
let last = 0
let dust: Dust[] = []
let bokeh: Bokeh[] = []
let stars: Star[] = []

const pointer = { x: 0.5, y: 0.5, sx: 0.5, sy: 0.5 }

const blobs = [
  { rgb: '255, 116, 42', alpha: 0.16, r: 0.64, ox: 0.5, oy: 0.17, ax: 0.08, ay: 0.05, sx: 0.09, sy: 0.07, ph: 0.0 },
  { rgb: '255, 164, 96', alpha: 0.085, r: 0.5, ox: 0.72, oy: 0.34, ax: 0.07, ay: 0.06, sx: 0.07, sy: 0.1, ph: 1.7 },
  { rgb: '255, 84, 108', alpha: 0.04, r: 0.44, ox: 0.26, oy: 0.42, ax: 0.09, ay: 0.06, sx: 0.06, sy: 0.08, ph: 3.1 },
  { rgb: '118, 96, 255', alpha: 0.035, r: 0.46, ox: 0.78, oy: 0.72, ax: 0.07, ay: 0.07, sx: 0.08, sy: 0.06, ph: 4.4 },
]

function spawnDust(): Dust {
  return {
    x: Math.random() * w,
    y: Math.random() * h,
    vx: 0,
    vy: 0,
    r: 0.7 + Math.random() * 1.5,
    alpha: 0.28 + Math.random() * 0.55,
    warm: Math.random() > 0.3,
    phase: Math.random() * Math.PI * 2,
    speed: 0.16 + Math.random() * 0.36,
  }
}

function spawnBokeh(initial = false): Bokeh {
  return {
    x: Math.random() * w,
    y: initial ? Math.random() * h : h + 60,
    r: 16 + Math.random() * 54,
    alpha: 0.028 + Math.random() * 0.05,
    vy: 0.1 + Math.random() * 0.22,
    sway: 10 + Math.random() * 26,
    phase: Math.random() * Math.PI * 2,
    warm: Math.random() > 0.25,
  }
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

  mw = Math.max(64, Math.floor(w / 14))
  mh = Math.max(64, Math.floor(h / 14))
  if (!mesh) {
    mesh = document.createElement('canvas')
    meshCtx = mesh.getContext('2d')
  }
  mesh.width = mw
  mesh.height = mh
  if (meshCtx) meshCtx.imageSmoothingEnabled = true

  const mobile = w < 768
  dust = Array.from({ length: mobile ? 70 : 130 }, spawnDust)
  bokeh = Array.from({ length: mobile ? 7 : 12 }, () => spawnBokeh(true))
  stars = Array.from({ length: mobile ? 36 : 64 }, () => ({
    x: Math.random() * w,
    y: Math.random() * h,
    r: 0.4 + Math.random() * 0.9,
    phase: Math.random() * Math.PI * 2,
    speed: 0.25 + Math.random() * 0.7,
  }))

  draw(0)
  if (!reduced) {
    cancelAnimationFrame(raf)
    last = 0
    raf = requestAnimationFrame(loop)
  }
}

function drawMesh() {
  if (!meshCtx) return
  meshCtx.clearRect(0, 0, mw, mh)
  meshCtx.globalCompositeOperation = 'lighter'

  for (const b of blobs) {
    const cx = (b.ox + Math.sin(time * b.sx + b.ph) * b.ax + (pointer.sx - 0.5) * 0.035) * mw
    const cy = (b.oy + Math.cos(time * b.sy + b.ph) * b.ay + (pointer.sy - 0.5) * 0.025) * mh
    const radius = b.r * Math.max(mw, mh)
    const breath = 0.85 + Math.sin(time * 0.22 + b.ph) * 0.15
    const g = meshCtx.createRadialGradient(cx, cy, 0, cx, cy, radius)
    g.addColorStop(0, `rgba(${b.rgb}, ${b.alpha * breath})`)
    g.addColorStop(0.34, `rgba(${b.rgb}, ${b.alpha * breath * 0.3})`)
    g.addColorStop(1, `rgba(${b.rgb}, 0)`)
    meshCtx.fillStyle = g
    meshCtx.fillRect(0, 0, mw, mh)
  }
  meshCtx.globalCompositeOperation = 'source-over'
}

function fieldAngle(x: number, y: number, mx: number, my: number) {
  const nx = x / w
  const ny = y / h
  let angle =
    Math.sin(nx * 2.4 + time * 0.16) * 1.05 +
    Math.cos(ny * 2.1 - time * 0.13) * 0.9 +
    Math.sin((nx + ny) * 3 + time * 0.08) * 0.4

  const dx = x - mx
  const dy = y - my
  const d = Math.sqrt(dx * dx + dy * dy) / Math.min(w, h)
  const swirl = Math.exp(-(d * d) / 0.03)
  angle += swirl * 1.25
  return { angle, swirl }
}

function drawStars() {
  if (!ctx) return
  for (const s of stars) {
    const tw = 0.45 + Math.sin(time * s.speed + s.phase) * 0.55
    ctx.fillStyle = `rgba(255, 228, 200, ${0.12 + tw * 0.26})`
    ctx.beginPath()
    ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2)
    ctx.fill()
  }
}

function drawBokeh(dt: number) {
  if (!ctx) return
  const step = dt * 60
  for (const b of bokeh) {
    b.y -= b.vy * step
    b.phase += 0.004 * step
    if (b.y < -b.r * 2) {
      Object.assign(b, spawnBokeh(false))
    }
    const x = b.x + Math.sin(b.phase) * b.sway
    const rgb = b.warm ? '255, 150, 88' : '255, 228, 200'
    const g = ctx.createRadialGradient(x, b.y, 0, x, b.y, b.r)
    g.addColorStop(0, `rgba(${rgb}, ${b.alpha})`)
    g.addColorStop(0.55, `rgba(${rgb}, ${b.alpha * 0.35})`)
    g.addColorStop(1, `rgba(${rgb}, 0)`)
    ctx.fillStyle = g
    ctx.beginPath()
    ctx.arc(x, b.y, b.r, 0, Math.PI * 2)
    ctx.fill()
  }
}

function drawDust(dt: number) {
  if (!ctx) return
  const mx = pointer.sx * w
  const my = pointer.sy * h
  const step = dt * 60

  for (const p of dust) {
    const { angle, swirl } = fieldAngle(p.x, p.y, mx, my)
    const targetVx = Math.cos(angle) * p.speed
    const targetVy = Math.sin(angle) * p.speed
    p.vx += (targetVx - p.vx) * 0.045 * step
    p.vy += (targetVy - p.vy) * 0.045 * step
    p.x += p.vx * step
    p.y += p.vy * step
    p.phase += 0.025 * step

    if (p.x < -16) p.x = w + 16
    if (p.x > w + 16) p.x = -16
    if (p.y < -16) p.y = h + 16
    if (p.y > h + 16) p.y = -16

    const twinkle = 0.6 + Math.sin(p.phase) * 0.4
    const alpha = Math.min(1, p.alpha * twinkle * (0.7 + swirl * 0.85))
    const radius = p.r * (0.8 + swirl * 0.45)
    const rgb = p.warm ? '255, 176, 118' : '255, 240, 224'

    const halo = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, radius * 3.6)
    halo.addColorStop(0, `rgba(${rgb}, ${alpha * 0.34})`)
    halo.addColorStop(1, `rgba(${rgb}, 0)`)
    ctx.fillStyle = halo
    ctx.beginPath()
    ctx.arc(p.x, p.y, radius * 3.6, 0, Math.PI * 2)
    ctx.fill()

    ctx.fillStyle = `rgba(${rgb}, ${alpha})`
    ctx.beginPath()
    ctx.arc(p.x, p.y, radius, 0, Math.PI * 2)
    ctx.fill()
  }
}

function draw(dt: number) {
  if (!ctx) return
  time += dt

  const scrollY = window.scrollY
  const total = h || 1
  const fade = Math.max(0, 1 - (scrollY / total) * 0.82)

  pointer.sx += (pointer.x - pointer.sx) * 0.045
  pointer.sy += (pointer.y - pointer.sy) * 0.045

  ctx.clearRect(0, 0, w, h)
  ctx.globalAlpha = fade
  ctx.globalCompositeOperation = 'lighter'

  drawMesh()
  if (mesh) {
    ctx.imageSmoothingEnabled = true
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(mesh, 0, 0, mw, mh, 0, 0, w, h)
  }

  drawBokeh(dt)
  drawStars()
  drawDust(dt)

  ctx.globalCompositeOperation = 'source-over'
  ctx.globalAlpha = 1
}

function loop(now: number) {
  if (!last) last = now
  const dt = Math.min(0.05, (now - last) / 1000 || 0.016)
  last = now
  if (window.scrollY < window.innerHeight * 1.3) draw(dt)
  if (!reduced) raf = requestAnimationFrame(loop)
}

function onPointer(event: PointerEvent) {
  pointer.x = event.clientX / window.innerWidth
  pointer.y = event.clientY / window.innerHeight
}

onMounted(() => {
  reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  resize()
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
