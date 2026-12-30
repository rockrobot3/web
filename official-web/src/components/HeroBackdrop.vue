<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const canvasRef = ref<HTMLCanvasElement | null>(null)
let ctx: CanvasRenderingContext2D | null = null
let raf = 0
let w = 0
let h = 0
let reduced = false
let time = 0
let last = 0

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
  opts: {
    baseY: number
    amp: number
    freq: number
    speed: number
    phase: number
    rgb: string
    strength: number
    fade: number
    warpX: number
    tilt: number
    strands: number
    spread: number
  },
) {
  const chunks = 26
  const step = w / chunks
  const { baseY, amp, freq, speed, phase, rgb, strength, fade, warpX, tilt, strands, spread } = opts

  for (let s = 0; s < strands; s++) {
    const off = (s - (strands - 1) / 2) * 2.1
    const falloff = Math.exp(-(off * off) / (spread * spread))
    const alpha = strength * falloff * fade
    if (alpha < 0.003) continue

    const path = new Path2D()
    for (let i = 0; i <= chunks; i++) {
      const x = i * step
      const t = x / w
      const env = Math.sin(Math.PI * Math.min(1, Math.max(0, t)))
      const prox = Math.exp(-Math.pow((x - warpX) / (w * 0.22), 2))
      const wave =
        Math.sin(t * Math.PI * 2 * freq + time * speed + phase) * amp +
        Math.sin(t * Math.PI * 2 * freq * 0.5 - time * speed * 0.6 + phase * 1.7) * amp * 0.45
      const y =
        baseY +
        wave * env +
        off +
        (t - 0.5) * tilt +
        (pointer.sy - 0.5) * 24 * prox
      if (i === 0) path.moveTo(x, y)
      else path.lineTo(x, y)
    }

    c.strokeStyle = `rgba(${rgb}, ${alpha * 0.32})`
    c.lineWidth = 7
    c.lineCap = 'round'
    c.stroke(path)

    c.strokeStyle = `rgba(${rgb}, ${alpha})`
    c.lineWidth = 1.35
    c.stroke(path)
  }
}

function draw(dt: number) {
  if (!ctx) return
  time += dt

  const scrollY = window.scrollY
  const total = h || 1
  const leave = Math.min(1, scrollY / total)
  const fade = Math.max(0, 1 - leave * 0.78)

  pointer.sx += (pointer.x - pointer.sx) * 0.05
  pointer.sy += (pointer.y - pointer.sy) * 0.05

  ctx.clearRect(0, 0, w, h)
  ctx.globalCompositeOperation = 'lighter'

  const mx = pointer.sx
  const my = pointer.sy
  const mobile = w < 768 || h > w * 1.2
  const k = mobile ? 1.75 : 1

  // 顶部暖光
  const breathe = 0.86 + Math.sin(time * 0.35) * 0.14
  const glow = ctx.createRadialGradient(
    w * (0.5 + (mx - 0.5) * 0.12),
    h * 0.24 + (my - 0.5) * 26,
    0,
    w * 0.5,
    h * 0.3,
    Math.max(w, h) * 0.72,
  )
  glow.addColorStop(0, `rgba(255, 112, 36, ${0.19 * breathe * fade})`)
  glow.addColorStop(0.4, `rgba(255, 106, 26, ${0.06 * breathe * fade})`)
  glow.addColorStop(1, 'rgba(255, 106, 26, 0)')
  ctx.fillStyle = glow
  ctx.fillRect(0, 0, w, h)

  // 跟随指针的柔光
  const follow = ctx.createRadialGradient(mx * w, my * h, 0, mx * w, my * h, Math.min(w, h) * 0.42)
  follow.addColorStop(0, `rgba(255, 138, 70, ${0.09 * fade})`)
  follow.addColorStop(1, 'rgba(255, 138, 70, 0)')
  ctx.fillStyle = follow
  ctx.fillRect(0, 0, w, h)

  const shift = leave * -70
  const warpX = mx * w
  const tiltBase = mobile ? -h * 0.15 : -h * 0.02

  ribbon(ctx, {
    baseY: h * 0.58 + shift,
    amp: mobile ? w * 0.14 : 44,
    freq: 1.05,
    speed: 0.3,
    phase: 0.3,
    rgb: '255, 122, 46',
    strength: 0.09 * k,
    fade,
    warpX,
    tilt: tiltBase,
    strands: mobile ? 18 : 22,
    spread: mobile ? 38 : 42,
  })
  ribbon(ctx, {
    baseY: h * 0.7 + shift,
    amp: mobile ? w * 0.1 : 56,
    freq: 0.8,
    speed: 0.24,
    phase: 2.1,
    rgb: '255, 168, 108',
    strength: 0.065 * k,
    fade,
    warpX,
    tilt: tiltBase * 0.7,
    strands: mobile ? 16 : 20,
    spread: mobile ? 36 : 40,
  })
  ribbon(ctx, {
    baseY: h * 0.48 + shift,
    amp: mobile ? w * 0.085 : 30,
    freq: 1.45,
    speed: 0.38,
    phase: 4.2,
    rgb: '255, 92, 108',
    strength: 0.045 * k,
    fade,
    warpX,
    tilt: tiltBase * 0.45,
    strands: mobile ? 14 : 18,
    spread: mobile ? 32 : 36,
  })

  // 细微光尘
  const dust = mobile ? 18 : 34
  for (let i = 0; i < dust; i++) {
    const seed = i * 137.5
    const x = ((seed * 7.3 + time * (6 + (i % 5) * 2)) % (w + 40)) - 20
    const y = ((seed * 3.1 - time * (4 + (i % 3) * 2) + h * 10) % (h + 40)) - 20
    const twinkle = 0.5 + Math.sin(time * 1.4 + seed) * 0.5
    ctx.beginPath()
    ctx.fillStyle = `rgba(255, 214, 178, ${(mobile ? 0.26 : 0.16) * twinkle * fade})`
    ctx.arc(x, y, (i % 3) * 0.35 + 0.7, 0, Math.PI * 2)
    ctx.fill()
  }

  ctx.globalCompositeOperation = 'source-over'
}

function loop(now: number) {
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
