<script setup lang="ts">
defineProps<{ type: 'linux' | 'esp32' }>()
</script>

<template>
  <svg
    class="board-svg"
    :class="`is-${type}`"
    viewBox="0 0 360 250"
    role="img"
    :aria-label="type === 'linux' ? 'Linux 单板计算机设计图' : 'ESP32 微控制器设计图'"
  >
    <defs>
      <linearGradient id="bd-pcb" x1="0" y1="0" x2="0.8" y2="1">
        <stop offset="0%" stop-color="#1c232f" />
        <stop offset="48%" stop-color="#121821" />
        <stop offset="100%" stop-color="#0a0e14" />
      </linearGradient>
      <linearGradient id="bd-metal" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#39404d" />
        <stop offset="45%" stop-color="#222832" />
        <stop offset="100%" stop-color="#12161d" />
      </linearGradient>
      <linearGradient id="bd-chip" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#2c323e" />
        <stop offset="100%" stop-color="#13171e" />
      </linearGradient>
      <linearGradient id="bd-die" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#1a1f28" />
        <stop offset="100%" stop-color="#0a0d12" />
      </linearGradient>
      <linearGradient id="bd-gold" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#ffc393" />
        <stop offset="55%" stop-color="#ff8a3f" />
        <stop offset="100%" stop-color="#ff5a05" />
      </linearGradient>
      <linearGradient id="bd-sheen" x1="0" y1="0" x2="1" y2="0">
        <stop offset="0%" stop-color="#fff" stop-opacity="0" />
        <stop offset="50%" stop-color="#fff" stop-opacity="0.14" />
        <stop offset="100%" stop-color="#fff" stop-opacity="0" />
      </linearGradient>
      <filter id="bd-glow" x="-50%" y="-50%" width="200%" height="200%">
        <feGaussianBlur stdDeviation="4" result="b" />
        <feMerge>
          <feMergeNode in="b" />
          <feMergeNode in="SourceGraphic" />
        </feMerge>
      </filter>
      <radialGradient id="bd-board-glow" cx="50%" cy="50%" r="50%">
        <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.16" />
        <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
      </radialGradient>
    </defs>

    <ellipse class="shadow" cx="180" cy="234" rx="138" ry="9" />
    <ellipse class="aura" cx="180" cy="126" rx="150" ry="108" fill="url(#bd-board-glow)" />

    <!-- ============ Linux 单板计算机 ============ -->
    <g v-if="type === 'linux'">
      <rect class="pcb" x="24" y="22" width="312" height="204" rx="16" fill="url(#bd-pcb)" />
      <rect class="pcb-inner" x="32" y="30" width="296" height="188" rx="12" />

      <!-- 安装孔 -->
      <g class="hole">
        <circle cx="42" cy="40" r="6.5" />
        <circle cx="318" cy="40" r="6.5" />
        <circle cx="42" cy="208" r="6.5" />
        <circle cx="318" cy="208" r="6.5" />
      </g>

      <!-- 顶部 GPIO 排针 -->
      <rect class="connector" x="96" y="36" width="144" height="18" rx="4" />
      <g class="pins">
        <template v-for="i in 12" :key="`gpio${i}`">
          <rect :x="101 + (i - 1) * 11.4" y="41" width="5.4" height="8" rx="1.4" />
        </template>
      </g>
      <text class="silk" x="96" y="65">GPIO · 40P</text>

      <!-- 左侧电源与储能 -->
      <rect class="component" x="42" y="94" width="31" height="25" rx="4" />
      <path class="coil" d="M47 104 h4 M53 104 h4 M59 104 h4 M65 104 h4" />
      <text class="silk" x="42" y="130">PWR</text>
      <circle class="cap" cx="51" cy="150" r="6.5" />
      <circle class="cap" cx="70" cy="150" r="6.5" />
      <circle class="cap" cx="51" cy="172" r="5" />
      <circle class="led" cx="47" cy="74" r="3" filter="url(#bd-glow)" />
      <circle class="led dim" cx="60" cy="74" r="3" />

      <!-- 主 SoC -->
      <g class="soc">
        <rect class="chip" x="122" y="84" width="96" height="96" rx="12" fill="url(#bd-chip)" />
        <g class="chip-pins">
          <template v-for="i in 7" :key="`sl${i}`">
            <rect :x="130 + (i - 1) * 12" y="78" width="6" height="8" rx="1.4" />
            <rect :x="130 + (i - 1) * 12" y="178" width="6" height="8" rx="1.4" />
          </template>
          <template v-for="i in 7" :key="`sv${i}`">
            <rect x="116" :y="92 + (i - 1) * 12" width="8" height="6" rx="1.4" />
            <rect x="216" :y="92 + (i - 1) * 12" width="8" height="6" rx="1.4" />
          </template>
        </g>
        <rect class="die" x="142" y="104" width="56" height="56" rx="7" fill="url(#bd-die)" />
        <text class="chip-title" x="170" y="131">R3</text>
        <text class="chip-sub" x="170" y="148">SoC</text>
        <circle class="chip-dot" cx="132" cy="96" r="2.2" />
        <rect class="sheen" x="122" y="84" width="96" height="96" rx="12" />
      </g>

      <!-- 内存与存储 -->
      <g class="memory">
        <rect class="chip small" x="238" y="84" width="58" height="28" rx="4" fill="url(#bd-chip)" />
        <text class="chip-sub" x="267" y="102">LPDDR</text>
        <rect class="chip small" x="238" y="124" width="58" height="24" rx="4" fill="url(#bd-chip)" />
        <text class="chip-sub" x="267" y="140">eMMC</text>
        <g class="mem-pins">
          <template v-for="i in 5" :key="`mp${i}`">
            <rect :x="246 + (i - 1) * 10" y="78" width="4" height="6" rx="1" />
            <rect :x="246 + (i - 1) * 10" y="150" width="4" height="6" rx="1" />
          </template>
        </g>
      </g>

      <!-- 右侧接口 -->
      <g class="ports">
        <rect class="port" x="320" y="62" width="28" height="18" rx="5" fill="url(#bd-metal)" />
        <rect class="port-slot" x="326" y="68" width="16" height="6" rx="3" />
        <rect class="port" x="320" y="90" width="28" height="20" rx="3" fill="url(#bd-metal)" />
        <path class="port-slot" d="M327 96 h14 l-2 8 h-10 z" />
        <rect class="port" x="320" y="120" width="28" height="28" rx="4" fill="url(#bd-metal)" />
        <rect class="port-slot" x="326" y="127" width="16" height="14" rx="2" />
        <text class="silk" x="334" y="58" transform="rotate(90 334 58)">USB · HDMI · LAN</text>
      </g>

      <!-- 走线 -->
      <g class="traces">
        <path d="M218 132 H232" />
        <path d="M296 98 H320" />
        <path d="M296 134 H320" />
        <path d="M170 78 V60 H96" />
        <path d="M150 180 V196 H96" />
        <path d="M190 180 V196 H240" />
        <path d="M116 150 H80 V172" />
        <path d="M122 100 H96 V94" />
      </g>

      <text class="brand-mark" x="42" y="220">ROCKROBOT 3</text>
      <text class="brand-sub" x="318" y="220" text-anchor="end">LINUX SBC · REV 3</text>
    </g>

    <!-- ============ ESP32 微控制器 ============ -->
    <g v-else>
      <!-- 上下排针 -->
      <g class="pins esp-pins">
        <template v-for="i in 14" :key="`et${i}`">
          <rect :x="38 + (i - 1) * 20" y="42" width="9" height="24" rx="2.4" />
        </template>
        <template v-for="i in 14" :key="`eb${i}`">
          <rect :x="38 + (i - 1) * 20" y="184" width="9" height="24" rx="2.4" />
        </template>
      </g>

      <rect class="pcb" x="30" y="66" width="300" height="128" rx="14" fill="url(#bd-pcb)" />
      <rect class="pcb-inner" x="38" y="74" width="284" height="112" rx="10" />

      <!-- PCB 天线 -->
      <g class="antenna">
        <rect class="antenna-zone" x="44" y="80" width="72" height="100" rx="6" />
        <path
          class="copper"
          d="M52 92 H100 V106 H60 V120 H100 V134 H60 V148 H100 V162 H52"
        />
        <text class="silk" x="80" y="174" text-anchor="middle">2.4G ANT</text>
      </g>

      <!-- 金属屏蔽罩 -->
      <g class="shield">
        <rect class="shield-body" x="128" y="80" width="144" height="100" rx="10" fill="url(#bd-metal)" />
        <path class="shield-line" d="M136 92 H264 M136 168 H264" />
        <path class="shield-line" d="M136 84 V176" />
        <circle class="rivet" cx="140" cy="92" r="2.4" />
        <circle class="rivet" cx="260" cy="92" r="2.4" />
        <circle class="rivet" cx="140" cy="168" r="2.4" />
        <circle class="rivet" cx="260" cy="168" r="2.4" />
        <text class="shield-title" x="200" y="118">ESP32-S3</text>
        <text class="shield-sub" x="200" y="134">Wi-Fi · BLE · NPU</text>
        <path class="shield-notch" d="M248 80 L272 80 L272 104 Z" />
        <rect class="sheen" x="128" y="80" width="144" height="100" rx="10" />
        <g class="shield-pads">
          <template v-for="i in 9" :key="`sp${i}`">
            <circle :cx="136 + (i - 1) * 16" cy="180" r="2" />
          </template>
        </g>
      </g>

      <!-- 外围器件 -->
      <rect class="component" x="282" y="84" width="30" height="22" rx="4" />
      <text class="silk" x="297" y="99" text-anchor="middle">PMIC</text>
      <circle class="cap" cx="288" cy="122" r="5" />
      <circle class="cap" cx="302" cy="122" r="5" />
      <rect class="button" x="282" y="140" width="14" height="14" rx="3" />
      <circle class="button-dot" cx="289" cy="147" r="3.4" />
      <rect class="button" x="300" y="140" width="14" height="14" rx="3" />
      <circle class="button-dot" cx="307" cy="147" r="3.4" />
      <circle class="led" cx="286" cy="166" r="3" filter="url(#bd-glow)" />
      <circle class="led dim" cx="298" cy="166" r="3" />

      <!-- USB-C -->
      <g class="ports">
        <rect class="port" x="316" y="112" width="30" height="24" rx="6" fill="url(#bd-metal)" />
        <rect class="port-slot" x="323" y="120" width="16" height="8" rx="4" />
      </g>

      <!-- 走线 -->
      <g class="traces">
        <path d="M272 130 H282 M272 100 H282 M116 130 H128 M116 100 H128" />
        <path d="M200 180 V188 M160 180 V188 M240 180 V188" />
        <path d="M200 80 V70 M160 80 V70 M240 80 V70" />
        <path d="M110 152 H122 V164 H128" />
      </g>

      <text class="brand-mark" x="42" y="214">ROCKROBOT 3</text>
      <text class="brand-sub" x="320" y="214" text-anchor="end">ESP32 · MCU</text>
    </g>
  </svg>
</template>

<style scoped>
.board-svg {
  display: block;
  width: 100%;
  height: auto;
  filter: drop-shadow(0 26px 44px rgba(0, 0, 0, 0.55));
}

.shadow {
  fill: rgba(0, 0, 0, 0.45);
}

.aura {
  opacity: 0.9;
}

.pcb {
  stroke: #404856;
  stroke-width: 1.6;
}

.pcb-inner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.07);
  stroke-width: 1;
  stroke-dasharray: 3 5;
}

.hole circle {
  fill: #05070a;
  stroke: #3e4552;
  stroke-width: 1.4;
}

.connector {
  fill: #0b0e13;
  stroke: #363d49;
  stroke-width: 1.2;
}

.pins rect,
.esp-pins rect {
  fill: url(#bd-gold);
}

.silk {
  fill: rgba(255, 255, 255, 0.32);
  font-family: var(--mono);
  font-size: 7.5px;
  letter-spacing: 0.08em;
}

.brand-mark {
  fill: rgba(255, 255, 255, 0.42);
  font-family: var(--mono);
  font-size: 7.5px;
  font-weight: 700;
  letter-spacing: 0.14em;
}

.brand-sub {
  fill: rgba(255, 106, 26, 0.65);
  font-family: var(--mono);
  font-size: 7px;
  letter-spacing: 0.1em;
}

.component {
  fill: #171c24;
  stroke: #3d4452;
  stroke-width: 1;
}

.coil {
  stroke: #ff9d5c;
  stroke-width: 1.6;
  stroke-linecap: round;
}

.cap {
  fill: #1c222c;
  stroke: #495161;
  stroke-width: 1.2;
}

.led {
  fill: var(--orange);
  animation: bd-led 2.6s ease-in-out infinite;
}

.led.dim {
  opacity: 0.4;
  animation-delay: 0.8s;
}

.chip {
  stroke: #4a5262;
  stroke-width: 1.4;
}

.chip-pins rect,
.mem-pins rect {
  fill: #8b93a2;
}

.die {
  fill: url(#bd-die);
  stroke: rgba(255, 255, 255, 0.12);
  stroke-width: 1;
}

.chip-title {
  fill: #ff9d5c;
  font-family: var(--mono);
  font-size: 19px;
  font-weight: 700;
  text-anchor: middle;
  letter-spacing: 0.08em;
}

.chip-sub {
  fill: rgba(255, 255, 255, 0.5);
  font-family: var(--mono);
  font-size: 7px;
  letter-spacing: 0.1em;
  text-anchor: middle;
}

.chip-dot {
  fill: var(--orange);
  filter: drop-shadow(0 0 4px rgba(255, 106, 26, 0.9));
}

.sheen {
  fill: url(#bd-sheen);
  opacity: 0;
  transition: opacity 0.4s var(--ease);
}

.soc:hover .sheen,
.shield:hover .sheen {
  opacity: 1;
}

.chip.small {
  stroke: #414958;
}

.memory .chip-sub {
  font-size: 6.5px;
}

.port {
  stroke: #596173;
  stroke-width: 1.2;
}

.port-slot {
  fill: #0b0e13;
  stroke: rgba(255, 255, 255, 0.12);
  stroke-width: 0.8;
}

.traces path {
  fill: none;
  stroke: rgba(255, 138, 63, 0.55);
  stroke-width: 1.4;
  stroke-linecap: square;
  stroke-dasharray: 5 6;
  animation: bd-flow 3s linear infinite;
}

.antenna-zone {
  fill: rgba(255, 106, 26, 0.04);
  stroke: rgba(255, 106, 26, 0.35);
  stroke-width: 1.1;
  stroke-dasharray: 4 4;
}

.copper {
  fill: none;
  stroke: url(#bd-gold);
  stroke-width: 2.4;
  stroke-linecap: square;
  stroke-linejoin: miter;
  opacity: 0.85;
}

.silk-antenna {
  fill: rgba(255, 255, 255, 0.3);
}

.shield-body {
  stroke: #596173;
  stroke-width: 1.6;
}

.shield-line {
  fill: none;
  stroke: rgba(255, 255, 255, 0.1);
  stroke-width: 1;
}

.rivet {
  fill: #0f1218;
  stroke: #5e6678;
  stroke-width: 1;
}

.shield-title {
  fill: #f3f1ec;
  font-family: var(--mono);
  font-size: 15px;
  font-weight: 700;
  text-anchor: middle;
  letter-spacing: 0.08em;
}

.shield-sub {
  fill: rgba(255, 255, 255, 0.48);
  font-family: var(--mono);
  font-size: 7px;
  text-anchor: middle;
  letter-spacing: 0.12em;
}

.shield-notch {
  fill: #0f1218;
  stroke: #4a5262;
  stroke-width: 1;
}

.shield-pads circle {
  fill: url(#bd-gold);
  opacity: 0.85;
}

.button {
  fill: #202631;
  stroke: #4c5464;
  stroke-width: 1.1;
}

.button-dot {
  fill: #3a4150;
}

@keyframes bd-led {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.35;
  }
}

@keyframes bd-flow {
  to {
    stroke-dashoffset: -22;
  }
}
</style>
