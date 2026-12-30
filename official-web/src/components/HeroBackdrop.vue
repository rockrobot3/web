<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

interface Blob {
  rgb: string
  alpha: number
  r: number
  ox: number
  oy: number
  ax: number
  ay: number
  sx: number
  sy: number
  ph: number
}

interface Diode {
  x: number
  y: number
  warm: boolean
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
let diodes: Diode[] = []

const pointer = { x: 0.5, y: 0.5, sx: 0.5, sy: 0.5 }

const blobs: Blob[] = [
  { rgb: '255, 108, 38', alpha: 0.16, r: 0.76, ox: 0.5, oy: 0.64, ax: 0.055, ay: 0.045, sx: 0.07, sy: 0.11, ph: 0.2 },
  { rgb: '255, 178, 120', alpha: 0.07, r: 0.36, ox: 0.5, oy: 0.6, ax: 0.045, ay: 0.04, sx: 0.05, sy: 0.08, ph: 0.9 },
  { rgb: '255, 172, 112', alpha: 0.08, r: 0.56, ox: 0.2, oy: 0.26, ax: 0.065, ay: 0.05, sx: 0.06, sy: 0.08, ph: 1.9 },
  { rgb: '255, 88, 36', alpha: 0.06, r: 0.5, ox: 0.82, oy: 0.8, ax: 0.05, ay: 0.05, sx: 0.05, sy: 0.07, ph: 3.4 },
  { rgb: '124, 128, 255', alpha: 0.045, r: 0.54, ox: 0.8, oy: 0.22, ax: 0.06, ay: 0.06, sx: 0.045, sy: 0.06, ph: 4.7 },
  { rgb: '255, 204, 164', alpha: 0.032, r: 0.42, ox: 0.48, oy: 0.22, ax: 0.05, ay: 0.04, sx: 0.04, sy: 0.05, ph: 5.6 },
]

function buildDiodes() {
  const gap = w < 768 ? 36 : 44
  const cols = Math.ceil(w / gap) + 1
  const rows = Math.ceil(h / gap) + 1
  const list: Diode[] = []
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      list.push({
        x: c * gap + 16,
        y: r * gap + 16,
        warm: (c * 3 + r * 5) % 5 !== 0,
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

  mw = Math.max(48, Math.floor(w / 10))
  mh = Math.max(48, Math.floor(h / 10))
  if (!mesh) {
    mesh = document.createElement('canvas')
    meshCtx = mesh.getContext('2d')
  }
  mesh.width = mw
  mesh.height = mh
  if (meshCtx) meshCtx.imageSmoothingEnabled = true

  buildDiodes()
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
    const cx = (b.ox + Math.sin(time * b.sx + b.ph) * b.ax + (pointer.sx - 0.5) * 0.04) * mw
    const cy = (b.oy + Math.cos(time * b.sy + b.ph) * b.ay + (pointer.sy - 0.5) * 0.03) * mh
    const radius = b.r * Math.max(mw, mh)
    const breath = 0.86 + Math.sin(time * 0.18 + b.ph) * 0.14
    const g = meshCtx.createRadialGradient(cx, cy, 0, cx, cy, radius)
    g.addColorStop(0, `rgba(${b.rgb}, ${b.alpha * breath})`)
    g.addColorStop(0.24, `rgba(${b.rgb}, ${b.alpha * breath * 0.58})`)
    g.addColorStop(0.52, `rgba(${b.rgb}, ${b.alpha * breath * 0.18})`)
    g.addColorStop(1, `rgba(${b.rgb}, 0)`)
    meshCtx.fillStyle = g
    meshCtx.fillRect(0, 0, mw, mh)
  }

  meshCtx.globalCompositeOperation = 'source-over'
}

function drawDiodes() {
  if (!ctx) return
  const cx = w / 2
  const cy = h * 0.54
  ctx.globalCompositeOperation = 'lighter'

  for (const d of diodes) {
    const edge = Math.min(1, Math.hypot((d.x - cx) / (w * 0.5), (d.y - cy) / (h * 0.5)))
    const mask = 0.34 + 0.66 * edge
    const phase = (d.x + d.y * 0.62) * 0.0068
    const wave = Math.sin(phase - time * 0.4)
    const wave2 = Math.sin(phase * 1.55 + time * 0.26 + 1.4)
    const band = Math.max(Math.pow(Math.max(0, wave), 5), Math.pow(Math.max(0, wave2), 6) * 0.7)
    const alpha = mask * (0.06 + band * 0.6)

    const rgb = d.warm ? '255, 132, 66' : '255, 170, 100'
    if (band > 0.05) {
      const halo = 5 + band * 3
      const g = ctx.createRadialGradient(d.x, d.y, 0, d.x, d.y, halo)
      g.addColorStop(0, `rgba(${rgb}, ${alpha * 0.5})`)
      g.addColorStop(0.45, `rgba(${rgb}, ${alpha * 0.15})`)
      g.addColorStop(1, `rgba(${rgb}, 0)`)
      ctx.fillStyle = g
      ctx.beginPath()
      ctx.arc(d.x, d.y, halo, 0, Math.PI * 2)
      ctx.fill()
    }

    ctx.fillStyle = `rgba(${rgb}, ${alpha})`
    ctx.beginPath()
    ctx.arc(d.x, d.y, 1.25 + band * 0.6, 0, Math.PI * 2)
    ctx.fill()
  }

  ctx.globalCompositeOperation = 'source-over'
}

function draw(dt: number) {
  if (!ctx) return
  time += dt

  pointer.sx += (pointer.x - pointer.sx) * 0.04
  pointer.sy += (pointer.y - pointer.sy) * 0.04

  const scrollY = window.scrollY
  const total = h || 1
  const fade = Math.max(0, 1 - (scrollY / total) * 0.85)

  ctx.clearRect(0, 0, w, h)
  ctx.globalAlpha = fade
  ctx.globalCompositeOperation = 'source-over'

  drawMesh()
  if (mesh) {
    ctx.imageSmoothingEnabled = true
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(mesh, 0, 0, mw, mh, 0, 0, w, h)
  }

  drawDiodes()
  ctx.globalAlpha = 1
}

function loop(now: number) {
  if (!last) last = now
  const dt = Math.min(0.05, (now - last) / 1000 || 0.016)
  last = now
  if (window.scrollY < window.innerHeight * 1.25) draw(dt)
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
