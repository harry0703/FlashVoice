<script setup lang="ts">
const props = defineProps<{
  class?: string;
}>();
</script>

<template>
  <div class="flex items-center justify-center" :class="props.class">
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
      <defs>
        <linearGradient id="bgSunset" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" style="stop-color: #f97316" />
          <stop offset="40%" style="stop-color: #ea580c" />
          <stop offset="100%" style="stop-color: #dc2626" />
        </linearGradient>

        <linearGradient id="iconWhite" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" style="stop-color: #ffffff" />
          <stop offset="100%" style="stop-color: #fef3c7" />
        </linearGradient>

        <linearGradient id="highlightSunset" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" style="stop-color: rgba(255, 255, 255, 0.2)" />
          <stop offset="50%" style="stop-color: rgba(255, 255, 255, 0)" />
        </linearGradient>

        <filter id="shadowSunset" x="-20%" y="-20%" width="140%" height="140%">
          <feDropShadow dx="0" dy="10" stdDeviation="20" flood-color="#dc2626" flood-opacity="0.4" />
        </filter>
      </defs>

      <rect
        x="64"
        y="64"
        width="896"
        height="896"
        rx="200"
        ry="200"
        fill="url(#bgSunset)"
        filter="url(#shadowSunset)"
      />

      <rect x="64" y="64" width="896" height="500" rx="200" ry="200" fill="url(#highlightSunset)" />

      <g transform="translate(512, 512) skewX(-10) translate(-280, -360)">
        <path
          d="M460 40 
         Q540 40 540 120 
         L540 200 
         Q540 280 460 280 
         L240 280 
         L240 360 
         Q240 380 260 380 
         L380 380 
         Q440 380 440 440 
         L440 480 
         Q440 540 380 540 
         L260 540 
         Q240 540 240 560 
         L240 680 
         Q240 720 200 720 
         L120 720 
         Q60 720 60 660 
         L60 120 
         Q60 40 140 40 
         L460 40 
         Z"
          fill="url(#iconWhite)"
        />

        <rect x="260" y="90" rx="20" ry="20" width="220" height="45" fill="#f97316" opacity="0.7" />
        <rect x="260" y="160" rx="20" ry="20" width="220" height="45" fill="#f97316" opacity="0.7" />
        <rect x="260" y="230" rx="20" ry="20" width="200" height="35" fill="#f97316" opacity="0.6" />
      </g>
    </svg>
  </div>
</template>
