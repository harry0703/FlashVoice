<script setup lang="ts">
import type { RecordingSegment } from '@tauri-listener';
import type { TranscribeSegment } from '@/lib/models';

// ============= Props =============
defineProps<{
  segments: RecordingSegment[] | TranscribeSegment[];

  isPlaying: boolean;

  currentTime: number;
}>();
</script>

<template>
  <span v-for="(segment, index) in segments" :key="index">
    <span
      :data-start-ms="segment.start_ms"
      :data-end-ms="segment.end_ms"
      :class="{
        'transition-colors duration-200 text-orange-500':
          isPlaying &&
          segment.start_ms !== null &&
          segment.end_ms !== null &&
          currentTime * 1000 >= segment.start_ms &&
          currentTime * 1000 < segment.end_ms,
      }"
    >
      {{ segment.text }}
    </span>
  </span>
</template>
