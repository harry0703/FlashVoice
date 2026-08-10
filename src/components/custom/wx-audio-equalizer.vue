<script setup lang="ts">
import { ref, computed, watch, onUnmounted } from 'vue';
import { motion } from 'motion-v';
import { cn } from '@/lib/utils';
import { type RecordingAudioAmplitude } from '@/lib/models';

interface Props {
  audioAmplitude?: RecordingAudioAmplitude | null;
  state?: string;
  amplitudeSource?: 'mic' | 'speaker' | 'combined';
  colorClass?: string;
  size?: 'sm' | 'md' | 'lg';
  showBaseline?: boolean;
  barCount?: number;
}

const props = withDefaults(defineProps<Props>(), {
  audioAmplitude: null,
  state: 'idle',
  amplitudeSource: 'combined',
  colorClass: 'bg-blue-500',
  size: 'md',
  showBaseline: true,
  barCount: 8,
});

const validatedBarCount = computed(() => {
  return Math.max(6, Math.min(12, props.barCount));
});

const STICK_PATTERN = computed(() => {
  const count = validatedBarCount.value;
  const pattern: number[] = [];

  for (let i = 0; i < count; i++) {
    const position = i / (count - 1);
    const centerDistance = Math.abs(position - 0.5) * 2;
    const height = 100 - centerDistance * 35;
    pattern.push(Math.max(50, height));
  }

  return pattern;
});

const AUDIO_UPDATE_INTERVAL = 500;
const SILENCE_THRESHOLD = 1.5;

const amplitude = ref<number>(0);

let audioUpdateTimer: NodeJS.Timeout | null = null;

const sizeConfig = computed(() => {
  const count = validatedBarCount.value;
  const baseConfigs = {
    sm: { height: 'h-4', barWidth: 'w-1', maxHeight: 12 },
    md: { height: 'h-8', barWidth: 'w-0.5', maxHeight: 16 },
    lg: { height: 'h-10', barWidth: 'w-0.5', maxHeight: 20 },
  };

  const config = baseConfigs[props.size];

  const widthMap = {
    8: { sm: 'w-12', md: 'w-16', lg: 'w-20' },
    9: { sm: 'w-12', md: 'w-16', lg: 'w-20' },
    10: { sm: 'w-12', md: 'w-16', lg: 'w-20' },
    11: { sm: 'w-12', md: 'w-16', lg: 'w-20' },
    12: { sm: 'w-12', md: 'w-16', lg: 'w-20' },
  };

  const width = widthMap[count as keyof typeof widthMap]?.[props.size] || widthMap[8][props.size];

  return {
    ...config,
    width,
  };
});

const isFlat = computed(() => amplitude.value === 0);

const getRandomValues = (max: number, length: number, baseLength: number) => {
  const values: number[] = [];
  for (let i = 0; i < length - 1; i++) {
    values.push(Math.random() * max - max / 2 + (baseLength / 100) * max);
  }
  values.push(values[0] || 0);
  return values;
};

onUnmounted(() => {
  if (audioUpdateTimer) {
    clearTimeout(audioUpdateTimer);
  }
});

watch(
  () => props.audioAmplitude,
  () => {
    updateAmplitudeThrottled();
  },
  { immediate: true }
);

watch(
  () => props.state,
  newState => {
    if (newState === 'idle') {
      startDecayAnimation();
    } else if (newState === 'recording-paused') {
      amplitude.value = 0;
    }
  }
);

function updateAmplitudeThrottled() {
  if (audioUpdateTimer) return;

  audioUpdateTimer = setTimeout(() => {
    if (props.audioAmplitude && props.state === 'recording') {
      updateAmplitude();
    } else if (props.state === 'recording-paused') {
      amplitude.value = 0;
    }

    audioUpdateTimer = null;
  }, AUDIO_UPDATE_INTERVAL);
}

function updateAmplitude() {
  if (!props.audioAmplitude) return;

  const micLevel = Math.max(0, props.audioAmplitude.mic);
  const speakerLevel = Math.max(0, props.audioAmplitude.speaker);

  let sourceLevel = 0;
  switch (props.amplitudeSource) {
    case 'mic':
      sourceLevel = micLevel;
      break;
    case 'speaker':
      sourceLevel = speakerLevel;
      break;
    case 'combined':
    default:
      sourceLevel = Math.max(micLevel, speakerLevel);
      break;
  }

  const isSilent = sourceLevel < SILENCE_THRESHOLD;

  if (isSilent) {
    amplitude.value = 0;
  } else {
    const normalizedLevel = Math.min(sourceLevel / 25, 1.0);
    amplitude.value = normalizedLevel;
  }
}

function startDecayAnimation() {
  const decay = () => {
    amplitude.value = amplitude.value * 0.9;

    if (amplitude.value > 0.01) {
      setTimeout(decay, 100);
    } else {
      amplitude.value = 0;
    }
  };

  decay();
}
</script>

<template>
  <div
    v-if="isFlat && showBaseline"
    class="flex items-center justify-center rounded-lg"
    :class="[sizeConfig.width, sizeConfig.height]"
  >
    <div
      class="h-0.5 rounded-full"
      :class="[colorClass, sizeConfig.width === 'w-12' ? 'w-8' : sizeConfig.width === 'w-16' ? 'w-12' : 'w-16']"
    />
  </div>

  <div
    v-else-if="!isFlat"
    class="flex items-center justify-center gap-0.5 rounded-lg"
    :class="[sizeConfig.width, sizeConfig.height]"
  >
    <motion.div
      v-for="(baseLength, index) in STICK_PATTERN"
      :key="index"
      class="rounded-full"
      :class="cn(colorClass, sizeConfig.barWidth)"
      :animate="{
        height: getRandomValues(sizeConfig.maxHeight, 6, baseLength * Math.max(0.2, Math.max(amplitude, 0.1))),
      }"
      :transition="{
        duration: 1.1,
        ease: 'easeInOut',
        times: [0.2, 0.3, 0.5, 0.7, 1.1, 1.3, 1.7],
        repeat: Infinity,
      }"
    />
  </div>

  <div v-else class="flex items-center justify-center rounded-lg" :class="cn(sizeConfig.width, sizeConfig.height)" />
</template>
