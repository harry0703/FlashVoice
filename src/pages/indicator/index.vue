<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted, watch } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
import WxAudioEqualizer from '@/components/custom/wx-audio-equalizer.vue';
import { Check, X, Loader2, CheckCircle2, AlertCircle } from '@lucide/vue';

const subtitleRef = ref<HTMLElement | null>(null);
let scrollAnimationId: number | null = null;
let lastScrollTime = 0;
const SCROLL_THROTTLE_MS = 50;
import {
  RecordingIndicatorType,
  RecordingEventIndicatorTypeChanged,
  RecordingState,
  RecordingEventStopRecording,
  RecordingEventCancelRecording,
  type RecordingAudioAmplitude,
  type AICorrectionProgress,
  type RecordingStateChangePayload,
  RecordingEventAudioAmplitudeChanged,
  RecordingEventRecordingDurationChanged,
  RecordingEventAICorrectionProgressChanged,
  RecordingEventStateChanged,
  RecordingEventRequestSync,
  RecordingEventCurrentSegmentChanged,
  RecordingEventShowLiveTextChanged,
} from '@/lib/models';
import { Helper } from '@/lib/utils';
import { emit } from '@tauri-apps/api/event';
import { useI18n } from '@/lib/i18n/composable';
import { I18nEventLocaleChanged, type SupportedLocale } from '@/lib/i18n';
import WxLoading from '@/components/custom/wx-loading.vue';
import { createLogger } from '@/lib/utils/logger';

const { t, setLocale } = useI18n();
const logger = createLogger('RecordingIndicator');

// Keep the window's native hit area aligned with the visible pill. A larger
// transparent window would intercept clicks in the applications underneath it.
const WINDOW_CONFIG = {
  COMPACT_WIDTH: 120,
  EXPANDED_WIDTH: 270,
  HEIGHT: 34,
};

const recordingState = ref<RecordingState>(RecordingState.Recording);
const indicatorType = ref<RecordingIndicatorType>(RecordingIndicatorType.PushToTalk);
const audioAmplitude = ref<RecordingAudioAmplitude | null>(null);
const recordingDuration = ref<number>(0);
const aiCorrectionProgress = ref<AICorrectionProgress | null>(null);
const currentSubtitleText = ref<string>('');
const showLiveText = ref<boolean>(true);

const isAICorrecting = computed(() => aiCorrectionProgress.value?.status === 'correcting');

const isAICorrectionCompleted = computed(() => aiCorrectionProgress.value?.status === 'completed');

const isAICorrectionError = computed(() => aiCorrectionProgress.value?.status === 'error');

const showAICorrectionStatus = computed(() => aiCorrectionProgress.value !== null);

const shouldShowLiveText = computed(() => showLiveText.value);

async function updateWindowSize(expanded: boolean): Promise<void> {
  try {
    const window = getCurrentWindow();
    const targetWidth = expanded ? WINDOW_CONFIG.EXPANDED_WIDTH : WINDOW_CONFIG.COMPACT_WIDTH;
    const currentSize = await window.innerSize();

    if (currentSize.width === targetWidth && currentSize.height === WINDOW_CONFIG.HEIGHT) {
      return;
    }

    await window.setSize(new LogicalSize(targetWidth, WINDOW_CONFIG.HEIGHT));
  } catch (error) {
    logger.error('Failed to update indicator window size', { error, expanded });
  }
}

watch(shouldShowLiveText, newValue => {
  updateWindowSize(newValue as boolean);
});

// Live transcription can update many times per second. Throttling DOM writes
// and scheduling them on the animation frame keeps the indicator responsive.
function scrollSubtitleToEnd(): void {
  const now = performance.now();

  if (now - lastScrollTime < SCROLL_THROTTLE_MS) {
    return;
  }

  if (scrollAnimationId !== null) {
    cancelAnimationFrame(scrollAnimationId);
  }

  scrollAnimationId = requestAnimationFrame(() => {
    if (subtitleRef.value) {
      const element = subtitleRef.value;
      const targetScroll = element.scrollWidth - element.clientWidth;

      if (Math.abs(element.scrollLeft - targetScroll) < 2) {
        return;
      }

      element.scrollLeft = targetScroll;
    }
    lastScrollTime = performance.now();
    scrollAnimationId = null;
  });
}

watch(currentSubtitleText, () => {
  scrollSubtitleToEnd();
});

let unlistenIndicatorType: UnlistenFn | null = null;
let unlistenAudioAmplitude: UnlistenFn | null = null;
let unlistenRecordingDuration: UnlistenFn | null = null;
let unlistenAICorrectionProgress: UnlistenFn | null = null;
let unlistenStateChange: UnlistenFn | null = null;
let unlistenCurrentSegment: UnlistenFn | null = null;
let unlistenShowSubtitle: UnlistenFn | null = null;
let unlistenLocaleChange: UnlistenFn | null = null;

const requestSync = () => {
  emit(RecordingEventRequestSync);
};

let syncRetryTimer: number | null = null;
let hasReceivedState = false;

onMounted(async () => {
  const urlParams = new URLSearchParams(window.location.search);
  indicatorType.value = urlParams.get('type') as RecordingIndicatorType;

  unlistenLocaleChange = await listen<SupportedLocale>(I18nEventLocaleChanged, event => {
    setLocale(event.payload, false);
  });

  unlistenIndicatorType = await listen<RecordingIndicatorType>(RecordingEventIndicatorTypeChanged, event => {
    indicatorType.value = event.payload as RecordingIndicatorType;
  });

  unlistenAudioAmplitude = await listen<RecordingAudioAmplitude>(RecordingEventAudioAmplitudeChanged, event => {
    audioAmplitude.value = event.payload as RecordingAudioAmplitude;
  });

  unlistenRecordingDuration = await listen<number>(RecordingEventRecordingDurationChanged, event => {
    recordingDuration.value = event.payload as number;
    hasReceivedState = true;
  });

  unlistenAICorrectionProgress = await listen<AICorrectionProgress | null>(
    RecordingEventAICorrectionProgressChanged,
    event => {
      aiCorrectionProgress.value = event.payload;
    }
  );

  unlistenStateChange = await listen<RecordingStateChangePayload>(RecordingEventStateChanged, event => {
    recordingState.value = event.payload.state;
    recordingDuration.value = event.payload.duration;
    hasReceivedState = true;
    if (syncRetryTimer) {
      window.clearInterval(syncRetryTimer);
      syncRetryTimer = null;
    }
  });

  unlistenCurrentSegment = await listen<string>(RecordingEventCurrentSegmentChanged, event => {
    currentSubtitleText.value = event.payload ?? '';
  });

  unlistenShowSubtitle = await listen<boolean>(RecordingEventShowLiveTextChanged, event => {
    showLiveText.value = event.payload ?? true;
  });

  const subtitleParam = urlParams.get('subtitle');
  if (subtitleParam !== null) {
    showLiveText.value = subtitleParam === 'true';
  }

  await updateWindowSize(shouldShowLiveText.value as boolean);

  await new Promise(resolve => setTimeout(resolve, 50));

  requestSync();

  // The indicator window may finish mounting before the main window registers
  // its listener. Retry for a short bounded period to avoid showing stale state.
  let retryCount = 0;
  const maxRetries = 10;
  syncRetryTimer = window.setInterval(() => {
    if (hasReceivedState || retryCount >= maxRetries) {
      if (syncRetryTimer) {
        window.clearInterval(syncRetryTimer);
        syncRetryTimer = null;
      }
      return;
    }
    retryCount++;
    requestSync();
  }, 200);
});

onUnmounted(() => {
  unlistenIndicatorType?.();
  unlistenAudioAmplitude?.();
  unlistenRecordingDuration?.();
  unlistenAICorrectionProgress?.();
  unlistenStateChange?.();
  unlistenCurrentSegment?.();
  unlistenShowSubtitle?.();
  unlistenLocaleChange?.();
  if (syncRetryTimer) {
    window.clearInterval(syncRetryTimer);
    syncRetryTimer = null;
  }
  if (scrollAnimationId !== null) {
    cancelAnimationFrame(scrollAnimationId);
    scrollAnimationId = null;
  }
});

const stopRecording = (event: Event) => {
  (event.currentTarget as HTMLElement)?.blur();
  emit(RecordingEventStopRecording);
};
const cancelRecording = (event: Event) => {
  (event.currentTarget as HTMLElement)?.blur();
  emit(RecordingEventCancelRecording);
};
</script>

<template>
  <div data-tauri-drag-region class="flex items-center justify-center w-screen h-screen select-none bg-transparent">
    <div
      data-tauri-drag-region
      class="flex items-center justify-center bg-black rounded-full border border-white/20 text-white transition-all duration-200 ease-in-out px-2 h-[34px]"
      :style="{ width: shouldShowLiveText ? `${WINDOW_CONFIG.EXPANDED_WIDTH}px` : `${WINDOW_CONFIG.COMPACT_WIDTH}px` }"
    >
      <div v-if="showAICorrectionStatus" class="flex items-center" :class="[shouldShowLiveText ? 'gap-2' : 'gap-1']">
        <template v-if="isAICorrecting">
          <Loader2 class="w-4 h-4 animate-spin text-white" />
          <span class="text-xs text-white/90">{{ t('indicator.correcting').value }}</span>
          <span class="text-xs font-mono text-white/70">{{ aiCorrectionProgress?.progress ?? 0 }}%</span>
        </template>
        <template v-else-if="isAICorrectionCompleted">
          <CheckCircle2 class="w-4 h-4 text-green-400" />
          <span class="text-xs text-green-400">{{ t('indicator.completed').value }}</span>
        </template>
        <template v-else-if="isAICorrectionError">
          <AlertCircle class="w-4 h-4 text-red-400" />
          <span class="text-xs text-red-400">{{ t('indicator.failed').value }}</span>
        </template>
      </div>

      <div v-else class="flex items-center justify-between w-full h-full">
        <button
          class="rounded-full bg-red-600 text-white hover:bg-red-800 transition-all duration-100 ease-in-out overflow-hidden flex items-center justify-center shrink-0"
          :class="[
            indicatorType === RecordingIndicatorType.ToggleToTalk
              ? 'w-4 h-4 opacity-100 mr-2 p-0.5'
              : 'w-0 h-0 opacity-0 mr-0 p-0 border-0',
          ]"
          @click="cancelRecording"
        >
          <X class="w-4 h-4" />
        </button>

        <div data-tauri-drag-region class="flex items-center justify-center transition-all duration-200 w-full h-full">
          <div v-if="recordingState == RecordingState.EngineLoading" class="text-sm flex items-center justify-center">
            <WxLoading class="w-4 h-4" />
          </div>
          <template v-else>
            <template v-if="shouldShowLiveText">
              <div ref="subtitleRef" data-tauri-drag-region class="subtitle-text text-white/80 text-xs text-center">
                {{ currentSubtitleText }}
              </div>
            </template>
            <template v-else>
              <div
                data-tauri-drag-region
                class="flex justify-center items-center"
                :class="[indicatorType === RecordingIndicatorType.ToggleToTalk ? 'flex-col' : 'flex-row']"
              >
                <WxAudioEqualizer
                  data-tauri-drag-region
                  class="transition-all duration-300 ease-in-out"
                  :audio-amplitude="audioAmplitude"
                  :state="recordingState"
                  amplitude-source="combined"
                  color-class="bg-white"
                  size="sm"
                  :show-baseline="true"
                  :bar-count="indicatorType === RecordingIndicatorType.ToggleToTalk ? 8 : 5"
                />
                <div
                  class="text-white/70 text-center font-mono"
                  :class="[
                    indicatorType === RecordingIndicatorType.ToggleToTalk ? 'text-[7px] leading-none' : 'text-xs',
                  ]"
                >
                  {{ Helper.formatDuration(recordingDuration ?? 0) }}
                </div>
              </div>
            </template>

            <div
              v-if="shouldShowLiveText"
              data-tauri-drag-region
              class="text-white/50 text-[10px] font-mono shrink-0 ml-1"
            >
              {{ Helper.formatDuration(recordingDuration ?? 0) }}
            </div>
          </template>
        </div>

        <button
          class="rounded-full bg-green-600 text-white hover:bg-green-800 transition-all duration-100 ease-in-out overflow-hidden flex items-center justify-center shrink-0"
          :class="[
            indicatorType === RecordingIndicatorType.ToggleToTalk
              ? 'w-4 h-4 opacity-100 ml-2 p-0.5'
              : 'w-0 h-0 opacity-0 ml-0 p-0 border-0',
          ]"
          @click="stopRecording"
        >
          <Check class="w-4 h-4" />
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
:global(body),
:global(#app) {
  background: transparent !important;
  overflow: hidden;
}

.subtitle-text {
  width: 170px;

  white-space: nowrap;

  overflow-x: auto;
  overflow-y: hidden;

  scroll-behavior: auto;

  scrollbar-width: none; /* Firefox */
  -ms-overflow-style: none; /* IE/Edge */

  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);

  will-change: scroll-position;

  contain: content;
}

.subtitle-text::-webkit-scrollbar {
  display: none;
  width: 0;
  height: 0;
}
</style>
