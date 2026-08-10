<script setup lang="ts">
import { ref, nextTick, watch } from 'vue';
import { Loader2, Copy, Sparkles, Play, X } from '@lucide/vue';
import { DialogContentRaw, DialogHeader, DialogTitle, DialogFooter } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import WxDialogAlert from './wx-dialog-alert.vue';
import WxAudioPlayer from './wx-audio-player.vue';
import WxSegmentHighlight from './wx-segment-highlight.vue';
import { type AICorrectionConfig } from '@/lib/models';
import { ToastUtils, DomUtils, FileUtils } from '@/lib/utils';
import { useI18n } from '@/lib/i18n';
import type { RecordingSegment } from '@tauri-listener';
import type { TranscribeSegment } from '@/lib/models';

const { t } = useI18n();

// ============= Props & Emits =============
const props = defineProps<{
  isOpen: boolean;
  config: AICorrectionConfig;
  content: string;
  id: string;
  aiContent?: string;
  filePath?: string;

  segments?: RecordingSegment[] | TranscribeSegment[];
}>();

const emit = defineEmits<{
  (e: 'update:isOpen', value: boolean): void;
  (e: 'saved', content: string): void;
}>();

const internalAiContent = ref('');
const isProcessing = ref(false);
const progress = ref(0);
const resultContainerRef = ref<HTMLElement | null>(null);
const isPlaying = ref(false);
const fileUrl = ref('');

const currentTime = ref(0);

watch(
  () => props.isOpen,
  async newVal => {
    if (newVal) {
      isPlaying.value = false;
      internalAiContent.value = props.aiContent || '';
      if (props.filePath) {
        fileUrl.value = await FileUtils.convertFilePathToUrl(props.filePath);
      }
    }
  },
  { immediate: true }
);

const startCorrection = async () => {
  isProcessing.value = true;
  internalAiContent.value = '';
  progress.value = 0;

  try {
    const { LLMService } = await import('@/lib/services/llm');
    await LLMService.correctText(props.content, props.config, {
      onUpdate: (content, currentProgress) => {
        internalAiContent.value += content;
        progress.value = currentProgress;
        scrollToBottom();
      },
    });
    await saveCorrection();
  } catch (error: any) {
    ToastUtils.error(`${t('components.dialogCorrection.correctionFailed').value}: ${error.message}`);
  } finally {
    isProcessing.value = false;
  }
};

const saveCorrection = async () => {
  if (!internalAiContent.value) return;
  emit('saved', internalAiContent.value);
};

const scrollToBottom = async () => {
  await nextTick();
  if (resultContainerRef.value) {
    const contentDiv = resultContainerRef.value.querySelector('.ai-content-text');
    if (contentDiv) {
      DomUtils.scrollIntoView(contentDiv as HTMLElement);
    } else {
      const container = resultContainerRef.value.querySelector('[data-radix-scroll-area-viewport]');
      if (container) {
        container.scrollTop = container.scrollHeight;
      }
    }
  }
};

const copyContent = (text: string) => {
  if (!text) return;
  navigator.clipboard.writeText(text);
  ToastUtils.success(t('components.dialogCorrection.copiedToClipboard').value);
};

const handleClose = () => {
  if (isProcessing.value) return;
  emit('update:isOpen', false);
};

const handlePlayEnded = () => {
  isPlaying.value = false;
  currentTime.value = 0;
};

const handleTimeUpdate = (time: number) => {
  currentTime.value = time;
};
</script>

<template>
  <WxDialogAlert :open="isOpen" @update:open="emit('update:isOpen', $event)">
    <DialogContentRaw class="min-w-4xl h-[85vh] flex flex-col gap-0 p-0 overflow-hidden" @interact-outside.prevent>
      <DialogHeader class="p-6 pb-4 shrink-0">
        <DialogTitle class="flex items-center justify-between gap-2 text-primary">
          <div class="flex items-center gap-2">
            <Sparkles class="w-5 h-5" />
            <span class="text-lg font-semibold">{{ t('components.dialogCorrection.title').value }}</span>
          </div>
          <Button
            variant="ghost"
            size="icon"
            :aria-label="t('common.close').value"
            class="absolute right-4 top-4 h-8 w-8 rounded-full text-muted-foreground hover:text-foreground"
            @click="handleClose"
          >
            <X class="h-4 w-4" />
          </Button>
        </DialogTitle>
      </DialogHeader>

      <div
        class="flex-1 min-h-0 grid grid-cols-2 divide-x divide-border overflow-hidden mx-6 rounded-lg border border-border"
      >
        <div class="flex flex-col h-full min-h-0">
          <div class="flex items-center justify-between px-4 py-2 shrink-0">
            <span class="text-sm font-medium text-muted-foreground">{{
              t('components.dialogCorrection.originalContent').value
            }}</span>
            <Button
              variant="ghost"
              size="icon"
              class="h-8 w-8 text-muted-foreground"
              :aria-label="t('common.copy').value"
              @click="copyContent(content)"
            >
              <Copy class="w-4 h-4" />
            </Button>
          </div>
          <ScrollArea class="flex-1 min-h-0 px-4 py-2 text-muted-foreground">
            <div v-if="segments && segments.length > 0" class="text-sm leading-relaxed">
              <WxSegmentHighlight :segments="segments" :is-playing="isPlaying" :current-time="currentTime" />
            </div>
            <div v-else class="text-sm leading-relaxed whitespace-pre-wrap">{{ content }}</div>
          </ScrollArea>
        </div>

        <div class="flex flex-col h-full min-h-0 text-foreground">
          <div class="flex items-center justify-between px-4 py-2 shrink-0">
            <span class="text-sm font-medium">{{ t('components.dialogCorrection.correctionResult').value }}</span>
            <Button
              variant="ghost"
              size="icon"
              :aria-label="t('common.copy').value"
              class="h-8 w-8"
              :disabled="!internalAiContent"
              @click="copyContent(internalAiContent)"
            >
              <Copy class="w-4 h-4" />
            </Button>
          </div>

          <div ref="resultContainerRef" class="flex-1 min-h-0 relative">
            <ScrollArea class="h-full px-4 py-2">
              <div
                v-if="!internalAiContent && !isProcessing"
                class="flex flex-col items-center justify-center h-[300px] text-muted-foreground gap-4"
              >
                <Sparkles class="w-12 h-12 opacity-20" />
                <p>{{ t('components.dialogCorrection.clickToStart').value }}</p>
              </div>

              <div v-else class="ai-content-text text-sm leading-relaxed whitespace-pre-wrap text-foreground pb-4">
                {{ internalAiContent }}
                <span
                  v-if="isProcessing"
                  class="inline-block w-2 h-4 ml-1 bg-primary animate-pulse align-middle"
                ></span>
              </div>
            </ScrollArea>
          </div>
        </div>
      </div>

      <DialogFooter class="p-6 pt-4 flex flex-col gap-4 shrink-0">
        <div v-if="fileUrl" class="flex flex-1 items-center w-full">
          <Button
            v-if="!isPlaying"
            variant="ghost"
            size="sm"
            class="text-muted-foreground hover:text-primary gap-2"
            @click="isPlaying = true"
          >
            <Play class="w-4 h-4" />
            <span class="text-xs">{{ t('common.playFile').value }}</span>
          </Button>
          <div v-else class="w-full">
            <WxAudioPlayer
              :id="id"
              :src="fileUrl"
              class="w-full"
              @ended="handlePlayEnded"
              @timeupdate="handleTimeUpdate"
            />
          </div>
        </div>

        <div class="flex items-center justify-end gap-2">
          <Button variant="outline" :disabled="isProcessing" class="text-primary" @click="handleClose">
            {{ t('components.dialogCorrection.close').value }}
          </Button>
          <Button :disabled="isProcessing" @click="startCorrection">
            <Loader2 v-if="isProcessing" class="w-4 h-4 mr-2 animate-spin" />
            {{
              isProcessing
                ? `${t('components.dialogCorrection.correcting').value}... ${progress}%`
                : internalAiContent
                  ? t('components.dialogCorrection.reCorrect').value
                  : t('components.dialogCorrection.startCorrection').value
            }}
          </Button>
        </div>
      </DialogFooter>
    </DialogContentRaw>
  </WxDialogAlert>
</template>

<style scoped>
:deep([data-radix-scroll-area-viewport]) {
  scroll-behavior: smooth;
}
</style>
