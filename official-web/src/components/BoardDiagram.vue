<script setup lang="ts">
defineProps<{ type: 'linux' | 'esp32' }>()

const holes = [
  [44, 40],
  [356, 40],
  [44, 240],
  [356, 240],
]

const linuxVias = [
  [90, 84],
  [98, 84],
  [112, 206],
  [122, 206],
  [236, 232],
  [246, 232],
  [256, 232],
  [332, 64],
  [340, 64],
  [340, 216],
  [110, 186],
  [120, 186],
  [250, 224],
  [258, 224],
]

const espVias = [
  [136, 86],
  [136, 190],
  [288, 84],
  [288, 190],
  [336, 194],
  [290, 176],
  [128, 84],
  [128, 196],
]
</script>

<template>
  <svg
    class="board-svg"
    :class="`is-${type}`"
    viewBox="0 0 400 280"
    role="img"
    :aria-label="type === 'linux' ? 'Linux 单板计算机设计图' : 'ESP32 微控制器设计图'"
  >
    <defs>
      <linearGradient id="bd-pcb" x1="0" y1="0" x2="0.8" y2="1">
        <stop offset="0%" stop-color="#1d2532" />
        <stop offset="48%" stop-color="#121923" />
        <stop offset="100%" stop-color="#0a0e15" />
      </linearGradient>
      <linearGradient id="bd-metal" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#3d4451" />
        <stop offset="45%" stop-color="#232933" />
        <stop offset="100%" stop-color="#12161d" />
      </linearGradient>
      <linearGradient id="bd-chip" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#2c323e" />
        <stop offset="100%" stop-color="#13171e" />
      </linearGradient>
      <linearGradient id="bd-die" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#1b2029" />
        <stop offset="100%" stop-color="#0a0d12" />
      </linearGradient>
      <linearGradient id="bd-gold" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#ffc898" />
        <stop offset="55%" stop-color="#ff8a3f" />
        <stop offset="100%" stop-color="#ff5a05" />
      </linearGradient>
      <linearGradient id="bd-sheen" x1="0" y1="0" x2="1" y2="0">
        <stop offset="0%" stop-color="#fff" stop-opacity="0" />
        <stop offset="50%" stop-color="#fff" stop-opacity="0.16" />
        <stop offset="100%" stop-color="#fff" stop-opacity="0" />
      </linearGradient>
      <radialGradient id="bd-board-glow" cx="50%" cy="50%" r="50%">
        <stop offset="0%" stop-color="#ff6a1a" stop-opacity="0.16" />
        <stop offset="100%" stop-color="#ff6a1a" stop-opacity="0" />
      </radialGradient>
      <pattern id="bd-mesh" width="9" height="9" patternUnits="userSpaceOnUse">
        <circle cx="1" cy="1" r="0.6" fill="rgba(255,255,255,0.08)" />
      </pattern>
      <pattern id="bd-hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
        <line x1="0" y1="0" x2="0" y2="6" stroke="rgba(255, 122, 46, 0.16)" stroke-width="1" />
      </pattern>
      <filter id="bd-glow" x="-80%" y="-80%" width="260%" height="260%">
        <feGaussianBlur stdDeviation="3.4" result="b" />
        <feMerge>
          <feMergeNode in="b" />
          <feMergeNode in="SourceGraphic" />
        </feMerge>
      </filter>
    </defs>

    <ellipse class="shadow" cx="200" cy="262" rx="150" ry="9" />
    <ellipse class="aura" cx="200" cy="140" rx="172" ry="118" fill="url(#bd-board-glow)" />

    <!-- ============ Linux 单板计算机 ============ -->
    <g v-if="type === 'linux'">
      <rect class="pcb" x="28" y="24" width="344" height="232" rx="18" fill="url(#bd-pcb)" />
      <rect class="pcb-mesh" x="28" y="24" width="344" height="232" rx="18" fill="url(#bd-mesh)" />
      <rect class="pcb-inner" x="36" y="32" width="328" height="216" rx="13" />

      <g class="hole">
        <g v-for="(p, i) in holes" :key="`hole${i}`">
          <circle :cx="p[0]" :cy="p[1]" r="7.2" />
          <circle class="hole-core" :cx="p[0]" :cy="p[1]" r="3.2" />
        </g>
      </g>

      <!-- 顶部 40P GPIO 排针 -->
      <rect class="connector" x="120" y="34" width="160" height="22" rx="4" />
      <rect class="connector-notch" x="193" y="34" width="14" height="4" rx="1" />
      <g class="pins">
        <template v-for="i in 20" :key="`gt${i}`">
          <rect :x="126.4 + (i - 1) * 7.85" y="40" width="3.6" height="3.6" rx="0.8" />
          <rect :x="126.4 + (i - 1) * 7.85" y="47.4" width="3.6" height="3.6" rx="0.8" />
        </template>
      </g>
      <text class="silk" x="120" y="71">GPIO · 40P</text>

      <!-- 电源输入与储能 -->
      <circle class="led" cx="54" cy="68" r="2.8" filter="url(#bd-glow)" />
      <circle class="led dim" cx="66" cy="68" r="2.8" />
      <text class="silk" x="46" y="82">PWR</text>

      <g class="inductor">
        <circle cx="68" cy="104" r="12.5" />
        <circle class="coil-ring" cx="68" cy="104" r="6.4" />
        <text class="tiny" x="68" y="106.6">100</text>
      </g>
      <g class="inductor">
        <circle cx="68" cy="134" r="12.5" />
        <circle class="coil-ring" cx="68" cy="134" r="6.4" />
        <text class="tiny" x="68" y="136.6">220</text>
      </g>

      <circle class="cap" cx="52" cy="164" r="6" />
      <circle class="cap" cx="70" cy="164" r="6" />
      <circle class="cap" cx="52" cy="181" r="6" />
      <circle class="cap" cx="70" cy="181" r="6" />
      <path class="cap-mark" d="M49 161 h6 M67 161 h6" />

      <g class="crystal">
        <rect x="46" y="198" width="34" height="18" rx="4" fill="url(#bd-metal)" />
        <rect class="crystal-inner" x="50" y="202" width="26" height="10" rx="2" />
        <text class="tiny" x="63" y="209.6">27M</text>
      </g>

      <!-- 主 SoC -->
      <g class="soc">
        <g class="chip-pins">
          <template v-for="i in 9" :key="`sl${i}`">
            <rect :x="150.6 + (i - 1) * 11.2" y="87" width="5.4" height="7" rx="1.2" />
            <rect :x="150.6 + (i - 1) * 11.2" y="202" width="5.4" height="7" rx="1.2" />
          </template>
          <template v-for="i in 9" :key="`sv${i}`">
            <rect x="137" :y="101.6 + (i - 1) * 11.2" width="7" height="5.4" rx="1.2" />
            <rect x="256" :y="101.6 + (i - 1) * 11.2" width="7" height="5.4" rx="1.2" />
          </template>
        </g>
        <rect class="chip" x="144" y="94" width="112" height="108" rx="10" fill="url(#bd-chip)" />
        <rect class="die" x="164" y="112" width="72" height="72" rx="6" fill="url(#bd-die)" />
        <text class="chip-title" x="200" y="154">R3</text>
        <text class="chip-sub" x="200" y="170">SoC</text>
        <circle class="chip-dot" cx="155" cy="104" r="2.2" />
        <path class="chip-mark" d="M158 130 h8 M198 130 h8 M158 166 h8 M198 166 h8" />
        <rect class="sheen" x="144" y="94" width="112" height="108" rx="10" />
      </g>

      <!-- 内存与存储 -->
      <g class="memory">
        <g class="mem-pins">
          <template v-for="i in 6" :key="`mp${i}`">
            <rect :x="278.6 + (i - 1) * 9.2" y="88.6" width="4" height="5.4" rx="1" />
            <rect :x="278.6 + (i - 1) * 9.2" y="125.4" width="4" height="5.4" rx="1" />
            <rect :x="278.6 + (i - 1) * 9.2" y="128.6" width="4" height="5.4" rx="1" />
            <rect :x="278.6 + (i - 1) * 9.2" y="174" width="4" height="5.4" rx="1" />
          </template>
        </g>
        <rect class="chip small" x="272" y="94" width="62" height="32" rx="4" fill="url(#bd-chip)" />
        <text class="chip-label" x="303" y="113">LPDDR</text>
        <rect class="chip small" x="272" y="134" width="62" height="40" rx="4" fill="url(#bd-chip)" />
        <text class="chip-label" x="303" y="157">eMMC</text>
        <text class="chip-tag" x="303" y="167">5.1</text>
      </g>

      <!-- 电源管理 -->
      <rect class="chip small" x="272" y="186" width="44" height="26" rx="4" fill="url(#bd-chip)" />
      <text class="chip-label" x="294" y="202">PMIC</text>
      <circle class="cap" cx="326" cy="192" r="4.4" />
      <circle class="cap" cx="326" cy="206" r="4.4" />

      <!-- FPC 连接器 -->
      <rect class="fpc-latch" x="123" y="210" width="92" height="4.6" rx="2.3" />
      <rect class="connector" x="126" y="214" width="86" height="16" rx="3" />
      <g class="fpc-pins">
        <template v-for="i in 12" :key="`fp${i}`">
          <rect :x="131.5 + (i - 1) * 6.6" y="218" width="3" height="8" rx="0.8" />
        </template>
      </g>

      <!-- 右侧接口 -->
      <g class="ports">
        <rect class="port" x="356" y="70" width="32" height="22" rx="4" fill="url(#bd-metal)" />
        <path class="port-slot" d="M363 77 h18 l-2.4 9 h-13.2 z" />
        <rect class="port" x="358" y="104" width="28" height="20" rx="6" fill="url(#bd-metal)" />
        <rect class="port-slot" x="364" y="111" width="16" height="6" rx="3" />
        <rect class="port" x="358" y="144" width="30" height="22" rx="3" fill="url(#bd-metal)" />
        <rect class="port-slot" x="364" y="150" width="18" height="10" rx="1.5" />
        <rect class="port" x="354" y="182" width="34" height="26" rx="4" fill="url(#bd-metal)" />
        <rect class="port-slot" x="360" y="188" width="22" height="14" rx="2" />
        <path class="port-ridge" d="M367 188 v14" />
      </g>

      <!-- 静态走线 -->
      <g class="traces static">
        <path d="M256 122 H268 V86 H256" />
        <path d="M256 140 H264 V182 H272" />
        <path d="M154 202 V224 H116" />
        <path d="M246 202 V224 H238" />
        <path d="M90 96 V84 H118" />
        <path d="M90 128 V166 H112 V188" />
        <path d="M316 129 V118" />
        <path d="M90 204 V230 H126" />
      </g>

      <!-- 流动走线 -->
      <g class="traces flow">
        <path d="M256 132 H272" />
        <path d="M256 112 H272" />
        <path d="M170 94 V72 H154 V58" />
        <path d="M230 94 V72 H246 V58" />
        <path d="M144 150 H116 V104 H80.5" />
        <path d="M144 170 H118 V134 H80.5" />
        <path d="M200 202 V210" />
        <path d="M316 186 V174" />
        <path d="M334 110 H348 V81 H356" />
        <path d="M334 154 H346 V155 H358" />
      </g>

      <!-- 过孔 -->
      <g class="vias">
        <circle v-for="(p, i) in linuxVias" :key="`lv${i}`" :cx="p[0]" :cy="p[1]" r="1.8" />
      </g>

      <text class="brand-mark" x="128" y="247">ROCKROBOT 3</text>
      <text class="brand-sub" x="328" y="247" text-anchor="end">LINUX SBC · REV 3</text>
    </g>

    <!-- ============ ESP32 微控制器 ============ -->
    <g v-else>
      <!-- 上下排针 -->
      <g class="pins esp-pins">
        <template v-for="i in 15" :key="`et${i}`">
          <rect :x="60 + (i - 1) * 19.8" y="40" width="8" height="24" rx="2.4" />
        </template>
        <template v-for="i in 15" :key="`eb${i}`">
          <rect :x="60 + (i - 1) * 19.8" y="218" width="8" height="24" rx="2.4" />
        </template>
      </g>

      <rect class="pcb" x="40" y="64" width="320" height="154" rx="16" fill="url(#bd-pcb)" />
      <rect class="pcb-mesh" x="40" y="64" width="320" height="154" rx="16" fill="url(#bd-mesh)" />
      <rect class="pcb-inner" x="48" y="72" width="304" height="138" rx="11" />

      <!-- PCB 天线 -->
      <g class="antenna">
        <rect class="antenna-fill" x="56" y="78" width="76" height="126" rx="6" fill="url(#bd-hatch)" />
        <rect class="antenna-zone" x="56" y="78" width="76" height="126" rx="6" />
        <path
          class="copper"
          d="M66 90 H118 V104 H74 V118 H118 V132 H74 V146 H118 V160 H74 V174 H118 V188"
        />
        <text class="silk antenna-label" x="94" y="199" text-anchor="middle">2.4G ANT</text>
      </g>

      <!-- 金属屏蔽罩 -->
      <g class="shield">
        <rect class="shield-body" x="146" y="82" width="136" height="118" rx="10" fill="url(#bd-metal)" />
        <rect class="shield-inner" x="152" y="88" width="124" height="106" rx="7" />
        <path class="shield-line" d="M160 100 H272 M160 178 H272" />
        <circle class="rivet" cx="154" cy="90" r="2.4" />
        <circle class="rivet" cx="274" cy="90" r="2.4" />
        <circle class="rivet" cx="154" cy="192" r="2.4" />
        <circle class="rivet" cx="274" cy="192" r="2.4" />
        <text class="shield-title" x="214" y="133">ESP32-S3</text>
        <text class="shield-sub" x="214" y="149">Wi-Fi · BLE · NPU</text>
        <path class="shield-notch" d="M258 82 H282 V106 Z" />
        <rect class="sheen" x="146" y="82" width="136" height="118" rx="10" />
        <g class="shield-pads">
          <template v-for="i in 9" :key="`sp${i}`">
            <circle :cx="160 + (i - 1) * 13.5" cy="194" r="1.8" />
          </template>
        </g>
      </g>

      <!-- 外围器件 -->
      <rect class="chip small" x="296" y="82" width="46" height="22" rx="4" fill="url(#bd-chip)" />
      <text class="chip-label" x="319" y="96">PMIC</text>
      <circle class="cap" cx="304" cy="116" r="4.4" />
      <circle class="cap" cx="304" cy="129" r="4.4" />

      <g class="buttons">
        <rect x="296" y="142" width="14" height="14" rx="3" />
        <circle cx="303" cy="149" r="3.2" />
        <rect x="316" y="142" width="14" height="14" rx="3" />
        <circle cx="323" cy="149" r="3.2" />
      </g>

      <circle class="led" cx="340" cy="146" r="2.6" filter="url(#bd-glow)" />
      <circle class="led dim" cx="340" cy="157" r="2.6" />

      <g class="crystal">
        <rect x="298" y="174" width="34" height="16" rx="3" fill="url(#bd-metal)" />
        <rect class="crystal-inner" x="302" y="177" width="26" height="10" rx="2" />
        <text class="tiny" x="315" y="185">40M</text>
      </g>
      <rect class="resistor" x="338" y="178" width="12" height="5" rx="1.4" />
      <rect class="resistor-tip" x="342" y="178" width="4" height="5" />

      <!-- USB-C -->
      <g class="ports">
        <rect class="port" x="360" y="116" width="30" height="24" rx="7" fill="url(#bd-metal)" />
        <rect class="port-slot" x="366" y="123" width="16" height="10" rx="5" />
        <rect class="port-tab" x="362" y="114" width="22" height="2" rx="1" />
        <rect class="port-tab" x="362" y="140" width="22" height="2" rx="1" />
      </g>

      <!-- 静态走线 -->
      <g class="traces static">
        <path d="M132 134 H140 V98 H146" />
        <path d="M282 114 H290 V112 H296" />
        <path d="M70 64 V78" />
        <path d="M118 64 V78" />
        <path d="M344 164 V170 H298" />
        <path d="M160 200 V206 H140" />
      </g>

      <!-- 流动走线 -->
      <g class="traces flow">
        <path d="M132 116 H146" />
        <path d="M132 152 H146" />
        <path d="M282 98 H296" />
        <path d="M282 130 H296" />
        <path d="M282 152 H290 V149 H296" />
        <path d="M342 100 H352 V128 H360" />
        <path d="M182 82 V64" />
        <path d="M214 82 V64" />
        <path d="M246 82 V64" />
        <path d="M182 200 V218" />
        <path d="M214 200 V218" />
        <path d="M246 200 V218" />
      </g>

      <!-- 过孔 -->
      <g class="vias">
        <circle v-for="(p, i) in espVias" :key="`ev${i}`" :cx="p[0]" :cy="p[1]" r="1.8" />
      </g>

      <text class="brand-mark" x="148" y="213">ROCKROBOT 3</text>
      <text class="brand-sub" x="346" y="213" text-anchor="end">ESP32-S3 · MCU</text>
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
  stroke: #465061;
  stroke-width: 1.6;
}

.pcb-mesh {
  opacity: 0.55;
  pointer-events: none;
}

.pcb-inner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.075);
  stroke-width: 1;
  stroke-dasharray: 3 5;
}

.hole circle {
  fill: #1a2029;
  stroke: #475060;
  stroke-width: 1.4;
}

.hole .hole-core {
  fill: #05070a;
  stroke: #3a4250;
  stroke-width: 1;
}

.connector {
  fill: #0b0e13;
  stroke: #3a4250;
  stroke-width: 1.1;
}

.connector-notch {
  fill: #2b323e;
}

.pins rect,
.esp-pins rect {
  fill: url(#bd-gold);
}

.fpc-latch {
  fill: #2a303c;
  stroke: #4a5262;
  stroke-width: 0.8;
}

.fpc-pins rect {
  fill: url(#bd-gold);
}

.silk {
  fill: rgba(255, 255, 255, 0.32);
  font-family: var(--mono);
  font-size: 6.4px;
  letter-spacing: 0.08em;
}

.tiny {
  fill: rgba(255, 255, 255, 0.4);
  font-family: var(--mono);
  font-size: 5px;
  letter-spacing: 0.04em;
  text-anchor: middle;
}

.brand-mark {
  fill: rgba(255, 255, 255, 0.44);
  font-family: var(--mono);
  font-size: 7.2px;
  font-weight: 700;
  letter-spacing: 0.14em;
}

.brand-sub {
  fill: rgba(255, 106, 26, 0.68);
  font-family: var(--mono);
  font-size: 6.4px;
  letter-spacing: 0.1em;
}

.inductor circle {
  fill: #171c24;
  stroke: #444c5b;
  stroke-width: 1.2;
}

.inductor .coil-ring {
  fill: none;
  stroke: rgba(255, 138, 63, 0.6);
  stroke-width: 1.4;
  stroke-dasharray: 3 2;
}

.cap {
  fill: #1c222c;
  stroke: #4c5464;
  stroke-width: 1.1;
}

.cap-mark {
  fill: none;
  stroke: rgba(255, 255, 255, 0.24);
  stroke-width: 0.8;
}

.crystal-inner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.18);
  stroke-width: 0.8;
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
  stroke: #4d5666;
  stroke-width: 1.4;
}

.chip-pins rect,
.mem-pins rect {
  fill: #8f98a8;
}

.die {
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 1;
}

.chip-title {
  fill: #ff9d5c;
  font-family: var(--mono);
  font-size: 22px;
  font-weight: 700;
  text-anchor: middle;
  letter-spacing: 0.08em;
}

.chip-sub {
  fill: rgba(255, 255, 255, 0.52);
  font-family: var(--mono);
  font-size: 7px;
  letter-spacing: 0.16em;
  text-anchor: middle;
}

.chip-dot {
  fill: var(--orange);
  filter: drop-shadow(0 0 4px rgba(255, 106, 26, 0.9));
}

.chip-mark {
  fill: none;
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 0.8;
}

.chip-label {
  fill: rgba(255, 255, 255, 0.58);
  font-family: var(--mono);
  font-size: 6.6px;
  letter-spacing: 0.12em;
  text-anchor: middle;
}

.chip-tag {
  fill: rgba(255, 138, 63, 0.7);
  font-family: var(--mono);
  font-size: 5px;
  letter-spacing: 0.12em;
  text-anchor: middle;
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

.port {
  stroke: #5a6375;
  stroke-width: 1.2;
}

.port-slot {
  fill: #0b0e13;
  stroke: rgba(255, 255, 255, 0.13);
  stroke-width: 0.8;
}

.port-ridge {
  fill: none;
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 0.8;
}

.port-tab {
  fill: #525b6c;
}

.traces path {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.traces.static path {
  stroke: rgba(255, 184, 132, 0.16);
  stroke-width: 1;
}

.traces.flow path {
  stroke: rgba(255, 138, 63, 0.55);
  stroke-width: 1.3;
  stroke-dasharray: 5 6;
  animation: bd-flow 3s linear infinite;
}

.vias circle {
  fill: #1b212b;
  stroke: rgba(255, 196, 150, 0.35);
  stroke-width: 0.8;
}

.antenna-fill {
  pointer-events: none;
}

.antenna-zone {
  fill: none;
  stroke: rgba(255, 122, 46, 0.4);
  stroke-width: 1.1;
  stroke-dasharray: 4 4;
}

.copper {
  fill: none;
  stroke: url(#bd-gold);
  stroke-width: 2.4;
  stroke-linecap: square;
  stroke-linejoin: miter;
  opacity: 0.88;
}

.antenna-label {
  font-size: 5.2px;
}

.shield-body {
  stroke: #5e6779;
  stroke-width: 1.6;
}

.shield-inner {
  fill: none;
  stroke: rgba(255, 255, 255, 0.1);
  stroke-width: 1;
}

.shield-line {
  fill: none;
  stroke: rgba(255, 255, 255, 0.08);
  stroke-width: 1;
}

.rivet {
  fill: #0f1218;
  stroke: #646d80;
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
  fill: rgba(255, 255, 255, 0.5);
  font-family: var(--mono);
  font-size: 6.6px;
  text-anchor: middle;
  letter-spacing: 0.12em;
}

.shield-notch {
  fill: #0f1218;
  stroke: #525b6c;
  stroke-width: 1;
}

.shield-pads circle {
  fill: url(#bd-gold);
  opacity: 0.86;
}

.buttons rect {
  fill: #202631;
  stroke: #515a6b;
  stroke-width: 1.1;
}

.buttons circle {
  fill: #3a4150;
}

.resistor {
  fill: #2a303c;
  stroke: #4d5565;
  stroke-width: 0.9;
}

.resistor-tip {
  fill: #9aa2b2;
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
