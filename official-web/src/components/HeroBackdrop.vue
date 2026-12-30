<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const canvasRef = ref<HTMLCanvasElement | null>(null)
let ctx: CanvasRenderingContext2D | null = null
let raf = 0
let w = 0
let h = 0
let reduced = false
let time = 0

const pointer = { x: 0.5, y: 0.5, sx: 0.5, sy: 0.5 }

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
  draw(0)
  if (!reduced) raf = requestAnimationFrame(loop)
}

function ribbon(
  c: CanvasRenderingContext2D,
  baseY: number,
  amp: number,
  freq: number,
  speed: number,
  phase: number,
  rgb: string,
  strength: number,
  scrollFade: number,
  warpX: number,
) {
  const strands = 20
  const chunks = 18
  const step = w / chunks
  const spread = 34

  for (let s = 0; s < strands; s++) {
    const off = (s - (strands - 1) / 2) * 2.2
    const falloff = Math.exp(-(off * off) / (spread * spread))
    const alpha = strength * falloff * scrollFade
    if (alpha < 0.004) continue

    c.beginPath()
    for (let i = 0; i <= chunks; i++) {
      const x = i * step
      const t = x / w
      const env = Math.sin(Math.PI * Math.min(1, Math.max(0, t)))
      const prox = Math.exp(-Math.pow((x - warpX) / (w * 0.22), 2))
      const wave =
        Math.sin(t * Math.PI * 2 * freq + time * speed + phase) * amp +
        Math.sin(t * Math.PI * 2 * freq * 0.5 - time * speed * 0.6 + phase * 1.7) * amp * 0.45
      const y = baseY + wave * env + off + (pointer.sy - 0.5) * 26 * prox
      if (i === 0) c.moveTo(x, y)
      else c.lineTo(x, y)
    }
    c.strokeStyle = `rgba(${rgb}, ${alpha})`
    c.lineWidth = 2.2
    c.lineCap = 'round'
    c.stroke()
  }
}

function draw(dt: number) {
  if (!ctx) return
  time += dt

  const scrollY = window.scrollY
  const total = h || 1
  const leave = Math.min(1, scrollY / total)
  const scrollFade = Math.max(0, 1 - leave * 0.75)

  pointer.sx += (pointer.x - pointer.sx) * 0.05
  pointer.sy += (pointer.y - pointer.sy) * 0.05

  ctx.clearRect(0, 0, w, h)
  ctx.globalCompositeOperation = 'lighter'

  const mx = pointer.sx
  const my = pointer.sy

  // 顶部暖光
  const breathe = 0.86 + Math.sin(time * 0.35) * 0.14
  const glow = ctx.createRadialGradient(
    w * (0.5 + (mx - 0.5) * 0.12),
    h * 0.24 + (my - 0.5) * 30,
    0,
    w * 0.5,
    h * 0.3,
    Math.max(w, h) * 0.72,
  )
  glow.addColorStop(0, `rgba(255, 112, 36, ${0.2 * breathe * scrollFade})`)
  glow.addColorStop(0.4, `rgba(255, 106, 26, ${0.07 * breathe * scrollFade})`)
  glow.addColorStop(1, 'rgba(255, 106, 26, 0)')
  ctx.fillStyle = glow
  ctx.fillRect(0, 0, w, h)

  // 跟随指针的柔光（呼应感）
  const follow = ctx.createRadialGradient(mx * w, my * h, 0, mx * w, my * h, Math.min(w, h) * 0.42)
  follow.addColorStop(0, `rgba(255, 138, 70, ${0.1 * scrollFade})`)
  follow.addColorStop(1, 'rgba(255, 138, 70, 0)')
  ctx.fillStyle = follow
  ctx.fillRect(0, 0, w, h)

  const shift = leave * -70
  const warpX = mx * w

  ribbon(ctx, h * 0.62 + shift, 40, 1.15, 0.34, 0.3, '255, 122, 46', 0.085, scrollFade, warpX)
  ribbon(ctx, h * 0.74 + shift, 52, 0.85, 0.26, 2.1, '255, 168, 108', 0.06, scrollFade, warpX)
  ribbon(ctx, h * 0.54 + shift, 30, 1.5, 0.4, 4.2, '255, 92, 108', 0.04, scrollFade, warpX)

  ctx.globalCompositeOperation = 'source-over'
}

function loop(now: number) {
  const dt = Math.min(0.05, (now - last) / 1000 || 0.016)
  last = now
  const scrollY = window.scrollY
  if (scrollY < window.innerHeight * 1.25) draw(dt)
  if (!reduced) raf = requestAnimationFrame(loop)
}

let last = 0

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
