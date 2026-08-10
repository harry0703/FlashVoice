<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue';
import type { TranscribeSegment } from '@/lib/models';
import type { RecordingSegment } from '@tauri-listener';

// ============= Props =============
const props = defineProps<{
  segments: RecordingSegment[] | TranscribeSegment[];

  isPlaying: boolean;

  currentTime: number;
}>();

const emit = defineEmits<{
  (e: 'seek', time: number): void;
}>();

// ============= Refs =============
const containerRef = ref<HTMLElement | null>(null);
const currentActiveIndex = ref(-1);

const msToSrtTime = (ms: number | null): string => {
  if (ms === null) return '00:00:00,000';
  const hours = Math.floor(ms / 3600000);
  const minutes = Math.floor((ms % 3600000) / 60000);
  const seconds = Math.floor((ms % 60000) / 1000);
  const milliseconds = ms % 1000;

  return (
    `${hours.toString().padStart(2, '0')}:` +
    `${minutes.toString().padStart(2, '0')}:` +
    `${seconds.toString().padStart(2, '0')},` +
    `${milliseconds.toString().padStart(3, '0')}`
  );
};

const isActiveSegment = (segment: RecordingSegment | TranscribeSegment): boolean => {
  if (!props.isPlaying) return false;
  const currentTimeMs = props.currentTime * 1000;
  return (
    segment.start_ms !== null &&
    segment.end_ms !== null &&
    currentTimeMs >= segment.start_ms &&
    currentTimeMs < segment.end_ms
  );
};

const activeIndex = computed(() => {
  if (!props.isPlaying) return -1;
  const currentTimeMs = props.currentTime * 1000;
  return props.segments.findIndex(
    segment =>
      segment.start_ms !== null &&
      segment.end_ms !== null &&
      currentTimeMs >= segment.start_ms &&
      currentTimeMs < segment.end_ms
  );
});

const handleSegmentClick = (segment: RecordingSegment | TranscribeSegment) => {
  if (segment.start_ms !== null) {
    emit('seek', segment.start_ms / 1000);
  }
};

watch(activeIndex, async newIndex => {
  if (newIndex !== -1 && newIndex !== currentActiveIndex.value) {
    currentActiveIndex.value = newIndex;
    await nextTick();
    const activeElement = containerRef.value?.querySelector(`[data-segment-index="${newIndex}"]`);
    if (activeElement) {
      activeElement.scrollIntoView({ behavior: 'smooth', block: 'center' });
    }
  }
});
</script>

<template>
  <div ref="containerRef" class="srt-highlight-container space-y-4">
    <div
      v-for="(segment, index) in segments"
      :key="index"
      :data-segment-index="index"
      class="srt-segment group cursor-pointer rounded-lg px-3 py-2 transition-all duration-200"
      :class="{
        'bg-muted ring-1 ring-muted-foreground': isActiveSegment(segment),
        'hover:bg-muted/50': !isActiveSegment(segment),
      }"
      @click="handleSegmentClick(segment)"
    >
      <div class="text-xs font-medium text-muted-foreground/60 mb-1">{{ index + 1 }}</div>
      <div class="text-xs font-mono text-muted-foreground/80 mb-1">
        {{ msToSrtTime(segment.start_ms) }} --> {{ msToSrtTime(segment.end_ms) }}
      </div>
      <div
        class="text-sm leading-relaxed transition-colors duration-200"
        :class="{
          'text-orange-500': isActiveSegment(segment),
          'text-muted-foreground': !isActiveSegment(segment),
        }"
      >
        {{ segment.text.replace(/[\p{P}\p{S}]+$/u, '').trimEnd() }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.srt-segment {
  border-left: 2px solid transparent;
}
</style>
