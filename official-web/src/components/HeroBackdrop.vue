<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

interface Dust {
  x: number
  y: number
  px: number
  py: number
  vx: number
  vy: number
  size: number
  alpha: number
  warm: boolean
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

const pointer = { x: 0.5, y: 0.5, sx: 0.5, sy: 0.5 }

const blobs = [
  { rgb: '255, 114, 40', alpha: 0.17, r: 0.62, ox: 0.5, oy: 0.18, ax: 0.08, ay: 0.05, sx: 0.09, sy: 0.07, ph: 0.0 },
  { rgb: '255, 164, 96', alpha: 0.09, r: 0.48, ox: 0.7, oy: 0.36, ax: 0.07, ay: 0.06, sx: 0.07, sy: 0.1, ph: 1.7 },
  { rgb: '255, 84, 108', alpha: 0.04, r: 0.42, ox: 0.26, oy: 0.44, ax: 0.09, ay: 0.06, sx: 0.06, sy: 0.08, ph: 3.1 },
  { rgb: '118, 96, 255', alpha: 0.04, r: 0.46, ox: 0.78, oy: 0.72, ax: 0.07, ay: 0.07, sx: 0.08, sy: 0.06, ph: 4.4 },
  { rgb: '255, 96, 24', alpha: 0.08, r: 0.52, ox: 0.46, oy: 0.86, ax: 0.07, ay: 0.05, sx: 0.05, sy: 0.09, ph: 2.3 },
]

function spawnDust(): Dust {
  return {
    x: Math.random() * w,
    y: Math.random() * h,
    px: 0,
    py: 0,
    vx: 0,
    vy: 0,
    size: 0.6 + Math.random() * 1.5,
    alpha: 0.22 + Math.random() * 0.55,
    warm: Math.random() > 0.28,
    phase: Math.random() * Math.PI * 2,
    speed: 0.35 + Math.random() * 0.7,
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

  mw = Math.max(64, Math.floor(w / 12))
  mh = Math.max(64, Math.floor(h / 12))
  if (!mesh) {
    mesh = document.createElement('canvas')
    meshCtx = mesh.getContext('2d')
  }
  mesh.width = mw
  mesh.height = mh
  if (meshCtx) meshCtx.imageSmoothingEnabled = true

  const count = w < 768 ? 110 : 210
  dust = Array.from({ length: count }, spawnDust)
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
    const breath = 0.85 + Math.sin(time * 0.24 + b.ph) * 0.15
    const g = meshCtx.createRadialGradient(cx, cy, 0, cx, cy, radius)
    g.addColorStop(0, `rgba(${b.rgb}, ${b.alpha * breath})`)
    g.addColorStop(0.32, `rgba(${b.rgb}, ${b.alpha * breath * 0.32})`)
    g.addColorStop(1, `rgba(${b.rgb}, 0)`)
    meshCtx.fillStyle = g
    meshCtx.fillRect(0, 0, mw, mh)
  }
  meshCtx.globalCompositeOperation = 'source-over'
}

function fieldAngle(x: number, y: number, t: number, mx: number, my: number) {
  const nx = x / w
  const ny = y / h
  let angle =
    Math.sin(nx * 3.2 + t * 0.22) * 1.25 +
    Math.cos(ny * 2.6 - t * 0.18) * 1.05 +
    Math.sin((nx + ny) * 4.4 + t * 0.12) * 0.55

  const dx = x - mx
  const dy = y - my
  const d = Math.sqrt(dx * dx + dy * dy) / Math.min(w, h)
  const influence = Math.exp(-(d * d) / 0.018)
  if (influence > 0.001) {
    angle += influence * 2.1
  }
  return angle
}

function drawDust(dt: number) {
  if (!ctx) return
  const t = time
  const mx = pointer.sx * w
  const my = pointer.sy * h
  const step = dt * 60

  ctx.globalCompositeOperation = 'lighter'

  for (const p of dust) {
    p.px = p.x
    p.py = p.y
    const angle = fieldAngle(p.x, p.y, t, mx, my)
    const targetVx = Math.cos(angle) * p.speed
    const targetVy = Math.sin(angle) * p.speed
    p.vx += (targetVx - p.vx) * 0.08 * step
    p.vy += (targetVy - p.vy) * 0.08 * step
    p.x += p.vx * step
    p.y += p.vy * step
    p.phase += 0.03 * step

    if (p.x < -12) p.x = w + 12
    if (p.x > w + 12) p.x = -12
    if (p.y < -12) p.y = h + 12
    if (p.y > h + 12) p.y = -12

    const dx = p.x - mx
    const dy = p.y - my
    const d = Math.sqrt(dx * dx + dy * dy) / Math.min(w, h)
    const influence = Math.exp(-(d * d) / 0.018)
    const twinkle = 0.62 + Math.sin(p.phase) * 0.38
    const alpha = Math.min(1, p.alpha * twinkle * (0.7 + influence * 0.9))
    const color = p.warm ? '255, 168, 108' : '255, 240, 226'

    // 拖尾
    ctx.strokeStyle = `rgba(${color}, ${alpha * 0.55})`
    ctx.lineWidth = p.size * (0.7 + influence * 0.5)
    ctx.lineCap = 'round'
    ctx.beginPath()
    ctx.moveTo(p.px, p.py)
    ctx.lineTo(p.x, p.y)
    ctx.stroke()

    // 光点
    ctx.fillStyle = `rgba(${color}, ${alpha})`
    ctx.beginPath()
    ctx.arc(p.x, p.y, p.size * (0.55 + influence * 0.35), 0, Math.PI * 2)
    ctx.fill()
  }

  ctx.globalCompositeOperation = 'source-over'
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

  drawMesh()
  if (mesh && ctx) {
    ctx.globalCompositeOperation = 'lighter'
    ctx.imageSmoothingEnabled = true
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(mesh, 0, 0, mw, mh, 0, 0, w, h)
    ctx.globalCompositeOperation = 'source-over'
  }

  drawDust(dt)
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
