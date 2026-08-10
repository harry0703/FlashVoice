<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { Copy, Download, X, FileText, Subtitles, Check, Play } from '@lucide/vue';
import { DialogContentRaw, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ScrollArea } from '@/components/ui/scroll-area';
import WxDialogAlert from '@/components/custom/wx-dialog-alert.vue';
import WxAudioPlayer from '@/components/custom/wx-audio-player.vue';
import WxSegmentHighlight from '@/components/custom/wx-segment-highlight.vue';
import WxSrtHighlight from '@/components/custom/wx-srt-highlight.vue';
import type { TranscribeTask } from '@/lib/models';
import { ToastUtils, FileUtils, Helper } from '@/lib/utils';
import { TranscriptionService } from '@/lib/services/transcription';
import { useI18n } from '@/lib/i18n';
import { createLogger } from '@/lib/utils/logger';

// ============= i18n =============
const { t } = useI18n();
const logger = createLogger('TranscriptionResultDialog');

// ============= Props & Emits =============
const props = defineProps<{
  isOpen: boolean;

  task: TranscribeTask | null;
}>();

const emit = defineEmits<{
  (e: 'update:isOpen', value: boolean): void;
}>();

const TabNames = {
  Text: 'text',
  Srt: 'srt',
} as const;

const activeTab = ref<string>(TabNames.Text);

const copySuccess = ref(false);

const isPlaying = ref(false);

const fileUrl = ref('');

const currentTime = ref(0);

const audioPlayerRef = ref<InstanceType<typeof WxAudioPlayer> | null>(null);

const srtContent = computed(() => {
  if (!props.task?.segments || props.task.segments.length === 0) {
    return '';
  }
  return TranscriptionService.toSrt(props.task);
});

const currentContent = computed(() => {
  if (activeTab.value === TabNames.Srt) {
    return srtContent.value;
  }
  return props.task?.result || '';
});

const hasSrtData = computed(() => {
  return props.task?.segments && props.task.segments.length > 0;
});

const handleCopy = async () => {
  if (!currentContent.value) return;

  try {
    await navigator.clipboard.writeText(currentContent.value);
    copySuccess.value = true;
    ToastUtils.success(t('common.copySuccess').value);

    setTimeout(() => {
      copySuccess.value = false;
    }, 2000);
  } catch (_error) {
    ToastUtils.error(t('common.copyFailed').value);
  }
};

const handleSave = async () => {
  if (!currentContent.value || !props.task) return;

  try {
    const extension = activeTab.value === TabNames.Srt ? 'srt' : 'txt';
    const defaultName = `${FileUtils.getFileName(props.task.filePath).replace(/\.[^/.]+$/, '')}.${extension}`;

    const savePath = await FileUtils.saveFile({
      defaultPath: defaultName,
      filters: [
        {
          name:
            activeTab.value === TabNames.Srt ? t('fileTranscribe.srtFile').value : t('fileTranscribe.textFile').value,
          extensions: [extension],
        },
      ],
    });

    if (savePath) {
      await FileUtils.writeTextFile(savePath, currentContent.value);
      ToastUtils.success(t('common.fileSaved').value);
    }
  } catch (error) {
    logger.error('Failed to save transcription result', { error, format: activeTab.value });
    ToastUtils.error(t('common.saveFailed').value);
  }
};

const handleClose = () => {
  emit('update:isOpen', false);
};

const handlePlayEnded = () => {
  isPlaying.value = false;
  currentTime.value = 0;
};

const handleTimeUpdate = (time: number) => {
  currentTime.value = time;
};

const handleSeek = (time: number) => {
  if (audioPlayerRef.value) {
    const audioElement = audioPlayerRef.value.$el?.querySelector('audio') as HTMLAudioElement | null;
    if (audioElement) {
      audioElement.currentTime = time;
      currentTime.value = time;
      if (!isPlaying.value) {
        isPlaying.value = true;
      }
    }
  }
};

watch(
  () => props.isOpen,
  async newVal => {
    if (newVal) {
      activeTab.value = TabNames.Text;
      copySuccess.value = false;
      isPlaying.value = false;
      currentTime.value = 0;
      if (props.task?.filePath) {
        fileUrl.value = await FileUtils.convertFilePathToUrl(props.task.filePath);
      } else {
        fileUrl.value = '';
      }
    }
  }
);
</script>

<template>
  <WxDialogAlert :open="isOpen" @update:open="emit('update:isOpen', $event)">
    <DialogContentRaw
      class="min-w-4xl h-[85vh] flex flex-col gap-0 p-0 overflow-hidden bg-background"
      @interact-outside.prevent
    >
      <DialogHeader class="p-6 pb-4 border-b border-border shrink-0">
        <div class="flex items-center justify-between">
          <div class="flex-1 min-w-0 pr-8">
            <DialogTitle class="text-lg font-semibold truncate text-primary">
              {{ task ? FileUtils.getFileName(task.filePath) : t('fileTranscribe.transcriptionResult').value }}
            </DialogTitle>
            <DialogDescription v-if="task" class="mt-1 flex items-center gap-3 text-xs text-muted-foreground">
              <span>{{ Helper.formatDateTime(task.createdAt) }}</span>
              <span v-if="task.duration">
                {{ t('common.duration').value }}: {{ Helper.formatDuration(task.duration) }}
              </span>
              <span v-if="task.language">
                {{ t('common.language').value }}: {{ TranscriptionService.languageCodeToName(task.language) }}
              </span>
            </DialogDescription>
          </div>
          <Button
            variant="ghost"
            size="icon"
            class="absolute right-4 top-4 h-8 w-8 rounded-full text-muted-foreground hover:text-foreground"
            @click="handleClose"
          >
            <X class="h-4 w-4" />
          </Button>
        </div>
      </DialogHeader>

      <div class="flex-1 flex flex-col min-h-0 overflow-hidden">
        <Tabs v-model="activeTab" class="flex-1 flex flex-col min-h-0">
          <div class="px-6 pt-4">
            <TabsList class="grid w-full max-w-xs grid-cols-2">
              <TabsTrigger :value="TabNames.Text" class="flex items-center gap-2">
                <FileText class="h-4 w-4" />
                <span>{{ t('fileTranscribe.plainText').value }}</span>
              </TabsTrigger>
              <TabsTrigger :value="TabNames.Srt" :disabled="!hasSrtData" class="flex items-center gap-2">
                <Subtitles class="h-4 w-4" />
                <span>{{ t('fileTranscribe.srtSubtitle').value }}</span>
              </TabsTrigger>
            </TabsList>
          </div>

          <div class="flex-1 min-h-0 p-6 pt-4 relative">
            <div v-show="activeTab === TabNames.Text" class="absolute inset-0 flex">
              <ScrollArea class="flex-1">
                <div class="p-4 text-sm leading-relaxed text-muted-foreground">
                  <WxSegmentHighlight
                    v-if="hasSrtData && task?.segments"
                    :segments="task.segments"
                    :is-playing="isPlaying"
                    :current-time="currentTime"
                  />
                  <span v-else class="whitespace-pre-wrap text-muted-foreground">
                    {{ task?.result || t('common.noContent').value }}
                  </span>
                </div>
              </ScrollArea>
            </div>

            <div v-show="activeTab === TabNames.Srt" class="absolute inset-0 flex">
              <ScrollArea class="flex-1">
                <div v-if="hasSrtData && task?.segments" class="p-4">
                  <WxSrtHighlight
                    :segments="task.segments"
                    :is-playing="isPlaying"
                    :current-time="currentTime"
                    @seek="handleSeek"
                  />
                </div>
                <div v-else class="h-full flex items-center justify-center text-muted-foreground p-8">
                  <p>{{ t('fileTranscribe.noSrtData').value }}</p>
                </div>
              </ScrollArea>
            </div>
          </div>
        </Tabs>
      </div>

      <div class="p-4 flex flex-row gap-4 shrink-0">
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
              :id="task?.id"
              ref="audioPlayerRef"
              :src="fileUrl"
              class="w-full"
              @ended="handlePlayEnded"
              @timeupdate="handleTimeUpdate"
            />
          </div>
        </div>
        <div v-else class="w-full h-full flex items-center"></div>

        <div class="flex items-center justify-end gap-3">
          <Button variant="outline" class="gap-2 text-primary" :disabled="!currentContent" @click="handleCopy">
            <Check v-if="copySuccess" class="h-4 w-4" />
            <Copy v-else class="h-4 w-4" />
            <span>{{ copySuccess ? t('common.copied').value : t('common.copy').value }}</span>
          </Button>
          <Button class="gap-2" :disabled="!currentContent" @click="handleSave">
            <Download class="h-4 w-4" />
            <span>{{ t('fileTranscribe.saveToFile').value }}</span>
          </Button>
        </div>
      </div>
    </DialogContentRaw>
  </WxDialogAlert>
</template>

<style scoped>
:deep([data-radix-scroll-area-viewport]) {
  max-height: 100%;
}
</style>
