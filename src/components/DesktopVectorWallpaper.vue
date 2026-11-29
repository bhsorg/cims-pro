<script setup lang="ts">
import { computed } from "vue";

export type VectorPattern =
  | "bloom"
  | "peaks"
  | "prism"
  | "circuit"
  | "horizon"
  | "cyber"
  | "space"
  | "code"
  | "campus"
  | "botanic";

const props = defineProps<{
  pattern?: VectorPattern | null;
  isDark: boolean;
}>();

const palette = computed(() => {
  if (props.isDark) {
    return {
      bloom: { base: "#0a2540", c1: "#0f3d6e", c2: "#1659a3", c3: "#1d74d4", c4: "#38bdf8" },
      peaks: { base: "#0c1e2e", c1: "#122f47", c2: "#194366", c3: "#0284c7", sun: "#38bdf8" },
      prism: { base: "#171438", c1: "#231e57", c2: "#312e81", c3: "#4f46e5", c4: "#818cf8" },
      circuit: { base: "#091e1a", c1: "#0e2f28", c2: "#134e4a", c3: "#10b981", node: "#34d399" },
      horizon: { base: "#29120c", c1: "#451a10", c2: "#7c2d12", c3: "#ea580c", sun: "#fb923c" },
      cyber: { base: "#0d0b21", c1: "#1a1440", c2: "#4c1d95", c3: "#06b6d4", c4: "#ec4899" },
      space: { base: "#080d1a", c1: "#111c36", c2: "#1e3a8a", c3: "#38bdf8", c4: "#a855f7" },
      code: { base: "#0a1914", c1: "#112b22", c2: "#164e63", c3: "#10b981", c4: "#22d3ee" },
      campus: { base: "#1b1429", c1: "#2c1e45", c2: "#4c1d95", c3: "#f59e0b", c4: "#8b5cf6" },
      botanic: { base: "#0b221e", c1: "#11362f", c2: "#115e59", c3: "#14b8a6", c4: "#34d399" },
    };
  }
  return {
    bloom: { base: "#dbeafe", c1: "#bfdbfe", c2: "#93c5fd", c3: "#3b82f6", c4: "#1d4ed8" },
    peaks: { base: "#e0f2fe", c1: "#bae6fd", c2: "#7dd3fc", c3: "#0284c7", sun: "#0369a1" },
    prism: { base: "#e0e7ff", c1: "#c7d2fe", c2: "#a5b4fc", c3: "#4f46e5", c4: "#4338ca" },
    circuit: { base: "#d1fae5", c1: "#a7f3d0", c2: "#6ee7b7", c3: "#059669", node: "#047857" },
    horizon: { base: "#ffedd5", c1: "#fed7aa", c2: "#fdba74", c3: "#ea580c", sun: "#c2410c" },
    cyber: { base: "#eef2ff", c1: "#e0e7ff", c2: "#c7d2fe", c3: "#0891b2", c4: "#db2777" },
    space: { base: "#f0f9ff", c1: "#e0f2fe", c2: "#bae6fd", c3: "#0284c7", c4: "#7c3aed" },
    code: { base: "#ecfdf5", c1: "#d1fae5", c2: "#a7f3d0", c3: "#059669", c4: "#0891b2" },
    campus: { base: "#fef3c7", c1: "#fde68a", c2: "#ddd6fe", c3: "#d97706", c4: "#7c3aed" },
    botanic: { base: "#f0fdfa", c1: "#ccfbf1", c2: "#99f6e4", c3: "#0d9488", c4: "#059669" },
  };
});
</script>

<template>
  <svg
    v-if="pattern"
    class="desktop-vector-svg"
    viewBox="0 0 1600 900"
    preserveAspectRatio="xMidYMid slice"
    aria-hidden="true"
  >
    <!-- 1. Windows Bloom: Layered flat geometric ribbons -->
    <g v-if="pattern === 'bloom'">
      <rect width="1600" height="900" :fill="palette.bloom.base" />
      <path d="M980,900 C820,620 960,260 1420,160 L1600,160 L1600,900 Z" :fill="palette.bloom.c1" />
      <path d="M540,900 C620,560 920,380 1320,420 C1480,435 1560,520 1600,620 L1600,900 Z" :fill="palette.bloom.c2" opacity="0.9" />
      <path d="M760,460 C760,290 910,180 1110,210 C1270,235 1360,360 1300,520 C1240,670 1040,730 890,650 C795,600 760,535 760,460 Z" :fill="palette.bloom.c3" opacity="0.85" />
      <path d="M890,465 C890,365 980,300 1095,320 C1185,335 1235,410 1200,500 C1165,585 1045,620 960,570 C910,540 890,505 890,465 Z" :fill="palette.bloom.c4" opacity="0.75" />
      <circle cx="320" cy="720" r="240" :fill="palette.bloom.c1" opacity="0.45" />
    </g>

    <!-- 2. Alpine Peaks: Crisp layered mountain ridges + geometric sun -->
    <g v-else-if="pattern === 'peaks'">
      <rect width="1600" height="900" :fill="palette.peaks.base" />
      <circle cx="1220" cy="230" r="88" :fill="palette.peaks.sun" opacity="0.85" />
      <polygon points="0,900 0,600 280,410 560,570 860,330 1180,530 1420,390 1600,510 1600,900" :fill="palette.peaks.c1" />
      <polygon points="0,900 0,680 220,540 480,670 780,460 1080,650 1360,480 1600,630 1600,900" :fill="palette.peaks.c2" />
      <polygon points="0,900 0,760 340,630 660,770 980,590 1280,740 1600,660 1600,900" :fill="palette.peaks.c3" opacity="0.55" />
    </g>

    <!-- 3. Geometric Prism: Low-poly diagonal facets -->
    <g v-else-if="pattern === 'prism'">
      <rect width="1600" height="900" :fill="palette.prism.base" />
      <polygon points="0,0 620,0 380,420 0,300" :fill="palette.prism.c1" />
      <polygon points="620,0 1180,0 920,380 380,420" :fill="palette.prism.c2" opacity="0.8" />
      <polygon points="1180,0 1600,0 1600,480 920,380" :fill="palette.prism.c3" opacity="0.65" />
      <polygon points="0,300 380,420 260,900 0,900" :fill="palette.prism.c2" opacity="0.6" />
      <polygon points="380,420 920,380 780,900 260,900" :fill="palette.prism.c1" />
      <polygon points="920,380 1600,480 1600,900 780,900" :fill="palette.prism.c4" opacity="0.35" />
      <polygon points="920,380 1260,640 780,900" :fill="palette.prism.c3" opacity="0.7" />
    </g>

    <!-- 4. Tech Circuit: Minimalist grid lines and nodes -->
    <g v-else-if="pattern === 'circuit'">
      <rect width="1600" height="900" :fill="palette.circuit.base" />
      <g :stroke="palette.circuit.c2" stroke-width="2" fill="none" opacity="0.65">
        <polyline points="120,900 120,640 280,480 540,480" />
        <polyline points="420,900 420,720 620,520 940,520 1100,360 1600,360" />
        <polyline points="1600,680 1260,680 1120,540 820,540" />
        <polyline points="960,0 960,180 1140,360" />
        <polyline points="1340,0 1340,220 1480,220" />
      </g>
      <g :fill="palette.circuit.c3" opacity="0.22">
        <polygon points="1040,900 1600,340 1600,900" />
      </g>
      <g :fill="palette.circuit.node">
        <circle cx="540" cy="480" r="7" />
        <circle cx="940" cy="520" r="7" />
        <circle cx="1100" cy="360" r="8" />
        <circle cx="820" cy="540" r="6" />
        <circle cx="1480" cy="220" r="6" />
        <circle cx="280" cy="480" r="5" />
      </g>
    </g>

    <!-- 5. Warm Horizon: Architectural concentric arcs -->
    <g v-else-if="pattern === 'horizon'">
      <rect width="1600" height="900" :fill="palette.horizon.base" />
      <circle cx="1140" cy="640" r="460" :fill="palette.horizon.c1" />
      <circle cx="1140" cy="640" r="320" :fill="palette.horizon.c2" opacity="0.8" />
      <circle cx="1140" cy="640" r="190" :fill="palette.horizon.c3" opacity="0.85" />
      <circle cx="1140" cy="640" r="95" :fill="palette.horizon.sun" />
      <path d="M0,700 Q480,620 960,710 T1600,670 L1600,900 L0,900 Z" :fill="palette.horizon.c1" opacity="0.92" />
      <path d="M0,770 Q520,720 1040,790 T1600,760 L1600,900 L0,900 Z" :fill="palette.horizon.c2" opacity="0.7" />
    </g>

    <!-- 6. Cyber Grid (Student Eye-Catcher): Isometric perspective grid + synth rings -->
    <g v-else-if="pattern === 'cyber'">
      <rect width="1600" height="900" :fill="palette.cyber.base" />
      <circle cx="1180" cy="340" r="190" :fill="palette.cyber.c4" opacity="0.22" />
      <circle cx="1180" cy="340" r="135" :fill="palette.cyber.c4" opacity="0.35" />
      <rect x="0" y="540" width="1600" height="360" :fill="palette.cyber.c1" />
      <g :stroke="palette.cyber.c3" stroke-width="1.5" opacity="0.4">
        <line x1="0" y1="540" x2="1600" y2="540" />
        <line x1="0" y1="600" x2="1600" y2="600" />
        <line x1="0" y1="680" x2="1600" y2="680" />
        <line x1="0" y1="780" x2="1600" y2="780" />
        <line x1="800" y1="540" x2="100" y2="900" />
        <line x1="800" y1="540" x2="450" y2="900" />
        <line x1="800" y1="540" x2="800" y2="900" />
        <line x1="800" y1="540" x2="1150" y2="900" />
        <line x1="800" y1="540" x2="1500" y2="900" />
      </g>
      <polygon points="1040,540 1200,410 1380,540" :fill="palette.cyber.c2" opacity="0.85" />
      <polygon points="880,540 1010,450 1120,540" :fill="palette.cyber.c3" opacity="0.45" />
    </g>

    <!-- 7. Cosmic Orbit (Student Eye-Catcher): Orbital rings, ringed planet & stars -->
    <g v-else-if="pattern === 'space'">
      <rect width="1600" height="900" :fill="palette.space.base" />
      <ellipse cx="1060" cy="440" rx="460" ry="170" transform="rotate(-14 1060 440)" fill="none" :stroke="palette.space.c2" stroke-width="2" opacity="0.65" />
      <ellipse cx="1060" cy="440" rx="310" ry="110" transform="rotate(-14 1060 440)" fill="none" :stroke="palette.space.c3" stroke-width="2" opacity="0.55" />
      <circle cx="1060" cy="440" r="118" :fill="palette.space.c2" />
      <circle cx="1030" cy="410" r="95" :fill="palette.space.c4" opacity="0.45" />
      <ellipse cx="1060" cy="440" rx="205" ry="42" transform="rotate(-14 1060 440)" fill="none" :stroke="palette.space.c3" stroke-width="8" opacity="0.85" />
      <circle cx="520" cy="240" r="24" :fill="palette.space.c3" opacity="0.7" />
      <circle cx="1390" cy="640" r="18" :fill="palette.space.c4" opacity="0.75" />
      <g :fill="palette.space.c3" opacity="0.7">
        <circle cx="260" cy="180" r="3" />
        <circle cx="420" cy="660" r="3" />
        <circle cx="740" cy="140" r="4" />
        <circle cx="1440" cy="210" r="4" />
        <circle cx="1290" cy="760" r="3" />
        <circle cx="660" cy="720" r="3" />
      </g>
    </g>

    <!-- 8. Dev Matrix (Student Eye-Catcher): Clean code brackets & terminal cards -->
    <g v-else-if="pattern === 'code'">
      <rect width="1600" height="900" :fill="palette.code.base" />
      <rect x="920" y="180" width="460" height="300" rx="14" :fill="palette.code.c1" />
      <rect x="955" y="220" width="140" height="14" rx="7" :fill="palette.code.c3" />
      <rect x="955" y="254" width="290" height="12" rx="6" :fill="palette.code.c2" />
      <rect x="985" y="286" width="230" height="12" rx="6" :fill="palette.code.c4" opacity="0.75" />
      <rect x="985" y="318" width="180" height="12" rx="6" :fill="palette.code.c2" />
      <rect x="955" y="350" width="260" height="12" rx="6" :fill="palette.code.c3" opacity="0.7" />
      <text x="640" y="610" font-family="monospace" font-size="220" font-weight="700" :fill="palette.code.c2" opacity="0.55">{ }</text>
      <circle cx="1360" cy="670" r="140" :fill="palette.code.c3" opacity="0.16" />
    </g>

    <!-- 9. Study Studio (Student Eye-Catcher): Geometric origami & creative shapes -->
    <g v-else-if="pattern === 'campus'">
      <rect width="1600" height="900" :fill="palette.campus.base" />
      <circle cx="1260" cy="260" r="150" :fill="palette.campus.c3" opacity="0.28" />
      <polygon points="820,900 1160,360 1600,900" :fill="palette.campus.c1" />
      <polygon points="1060,900 1340,470 1600,900" :fill="palette.campus.c2" opacity="0.85" />
      <rect x="860" y="320" width="160" height="160" rx="20" transform="rotate(22 940 400)" :fill="palette.campus.c4" opacity="0.32" />
      <circle cx="1260" cy="260" r="68" :fill="palette.campus.c3" opacity="0.8" />
    </g>

    <!-- 10. Mint Flora (Student Eye-Catcher): Calm layered botanical curves -->
    <g v-else-if="pattern === 'botanic'">
      <rect width="1600" height="900" :fill="palette.botanic.base" />
      <path d="M1020,900 C980,560 1210,280 1600,220 L1600,900 Z" :fill="palette.botanic.c1" />
      <path d="M1140,760 C1020,560 1140,340 1380,320 C1420,520 1320,700 1140,760 Z" :fill="palette.botanic.c2" opacity="0.85" />
      <path d="M840,840 C780,660 880,480 1070,460 C1100,640 1010,790 840,840 Z" :fill="palette.botanic.c3" opacity="0.45" />
      <circle cx="1360" cy="640" r="120" :fill="palette.botanic.c4" opacity="0.22" />
    </g>
  </svg>
</template>

<style scoped>
.desktop-vector-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
  z-index: 0;
}
</style>
