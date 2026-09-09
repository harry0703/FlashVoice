<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted } from 'vue';
import { Loader2 } from '@lucide/vue';

const props = withDefaults(
  defineProps<{
    id?: string; // Recording ID to fetch URL
    src?: string; // Direct URL (optional)
    autoplay?: boolean;
    controls?: boolean;
  }>(),
  {
    id: '',
    src: '',
    autoplay: true,
    controls: true,
  }
);

const emit = defineEmits<{
  (e: 'timeupdate', currentTime: number): void;
  (e: 'ended'): void;
  (e: 'play'): void;
  (e: 'pause'): void;
  (e: 'error', error: any): void;
  (e: 'loadedmetadata', duration: number): void;
}>();

const audioUrl = ref('');
const isLoading = ref(false);
const audioRef = ref<HTMLAudioElement | null>(null);

// Fetch URL if id is provided
const loadAudio = async () => {
  if (props.src) {
    audioUrl.value = props.src;
    return;
  }
};

watch(() => props.id, loadAudio);
watch(
  () => props.src,
  (newVal, oldVal) => {
    if (oldVal && oldVal.startsWith('blob:') && oldVal !== newVal) {
      URL.revokeObjectURL(oldVal);
    }
    if (newVal) audioUrl.value = newVal;
  }
);

onMounted(loadAudio);

onUnmounted(() => {
  if (audioUrl.value && audioUrl.value.startsWith('blob:')) {
    URL.revokeObjectURL(audioUrl.value);
  }
});

function handleTimeUpdate(e: Event) {
  const audio = e.target as HTMLAudioElement;
  emit('timeupdate', audio.currentTime);
}

function handleEnded() {
  emit('ended');
}

function handleLoadedMetadata(e: Event) {
  const audio = e.target as HTMLAudioElement;
  emit('loadedmetadata', audio.duration);
}

function handleError(e: Event) {
  emit('error', e);
}

defineExpose({
  play: () => audioRef.value?.play(),
  pause: () => audioRef.value?.pause(),
  currentTime: () => audioRef.value?.currentTime || 0,
});
</script>

<template>
  <div class="wx-audio-player w-full">
    <div v-if="isLoading" class="flex items-center justify-center p-2 text-muted-foreground">
      <Loader2 class="w-4 h-4 animate-spin" />
    </div>
    <audio
      v-else-if="audioUrl"
      ref="audioRef"
      controlslist="nodownload"
      :src="audioUrl"
      :controls="controls"
      :autoplay="autoplay"
      class="w-full rounded-md focus:outline-none"
      @timeupdate="handleTimeUpdate"
      @ended="handleEnded"
      @play="$emit('play')"
      @pause="$emit('pause')"
      @loadedmetadata="handleLoadedMetadata"
      @error="handleError"
    ></audio>
  </div>
</template>
