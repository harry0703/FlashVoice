<script setup lang="ts">
import { ref } from 'vue';
import { RecordingService } from '@/lib/services/recording';
import { Button } from '@/components/ui/button';
import { Mic, Square, Trash2, Hand, Check, Loader2 } from '@lucide/vue';
import { useConfigStore } from '@/stores/config';
import { useRecordingStore } from '@/stores/recording';
import { usePermissionStore } from '@/stores/permission';
import { RecordingIndicatorType, RecordingState, type RecordingItem } from '@/lib/models';
import { FileUtils, Helper, ToastUtils } from '@/lib/utils';
import WxDialogConfirmAlert from '@/components/custom/wx-dialog-confirm-alert.vue';
import WxAudioPlayer from '@/components/custom/wx-audio-player.vue';
import WxCard from '@/components/custom/wx-card.vue';
import WxActionToolbar from '@/components/custom/wx-action-toolbar.vue';
import WxDialogCorrection from '@/components/custom/wx-dialog-correction.vue';
import WxPermissionPrompt from '@/components/custom/wx-permission-prompt.vue';
import WxSegmentHighlight from '@/components/custom/wx-segment-highlight.vue';
import WxShortcutTips from './components/wx-shortcut-tips.vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { relaunch } from '@tauri-apps/plugin-process';
import { useI18n } from '@/lib/i18n/composable';
import { createLogger } from '@/lib/utils/logger';

const configStore = useConfigStore();
const recordingStore = useRecordingStore();
const permissionStore = usePermissionStore();
const { t } = useI18n();
const logger = createLogger('HomePage');

async function restartApp() {
  try {
    await relaunch();
  } catch (error) {
    logger.error('Failed to restart application', { error });
    ToastUtils.error(t('common.restartFailed').value);
  }
}

const playingId = ref<string | null>(null);
const currentAudioUrl = ref<string>('');
const currentTime = ref(0);
const showDeleteDialog = ref(false);
const showClearAllRecordsDialog = ref(false);
const recordToDelete = ref<RecordingItem | null>(null);

const showAICorrectionDialog = ref(false);
const currentCorrectionRecord = ref<RecordingItem | null>(null);
const currentCorrectionFilePath = ref<string>('');
async function handleStartRecording() {
  await RecordingService.startRecording({
    indicatorType: RecordingIndicatorType.ToggleToTalk,
  });
}

async function handleStopRecording() {
  await RecordingService.stopRecording();
}

function handleCopyRecord(record: RecordingItem) {
  Helper.copyToClipboard(record.aiContent ? record.aiContent : record.result, {
    copiedCallback: () => {
      ToastUtils.success(t('common.copySuccess').value, {
        duration: 1000,
      });
    },
  });
}

async function handlePlayRecord(record: RecordingItem) {
  if (playingId.value === record.id) {
    playingId.value = null;
    currentAudioUrl.value = '';
    currentTime.value = 0;
    return;
  }

  if (record.saveAudio) {
    currentAudioUrl.value = await FileUtils.getRecordingFileUrl(record.id);
  } else {
    currentAudioUrl.value = '';
  }
  playingId.value = record.id;
  currentTime.value = 0;
}

function handleTimeUpdate(time: number) {
  currentTime.value = time;
}

function handleAudioEnded() {
  playingId.value = null;
  currentAudioUrl.value = '';
  currentTime.value = 0;
}

function handleDeleteRecord(record: RecordingItem) {
  recordToDelete.value = record;
  showDeleteDialog.value = true;
}

async function confirmDelete() {
  if (recordToDelete.value) {
    await recordingStore.deleteRecordingItem(recordToDelete.value.id);
    if (playingId.value === recordToDelete.value.id) {
      playingId.value = null;
      currentTime.value = 0;
    }
  }
  showDeleteDialog.value = false;
  recordToDelete.value = null;
}

async function confirmClearAllRecords() {
  await recordingStore.clearAllRecordings();
  showClearAllRecordsDialog.value = false;
}

function handleClearAllRecords() {
  showClearAllRecordsDialog.value = true;
}

async function handleAICorrection(record: RecordingItem) {
  currentCorrectionRecord.value = record;
  showAICorrectionDialog.value = true;
  currentCorrectionFilePath.value = record.saveAudio ? FileUtils.getRecordingFilePath(record.id) : '';
}

async function onCorrectionSaved(aiContent: string) {
  if (currentCorrectionRecord.value) {
    await recordingStore.updateRecordingAiContent(currentCorrectionRecord.value.id, aiContent);
    currentCorrectionRecord.value.aiContent = aiContent;
  }
}

function handleRecordClick(record: RecordingItem, event: MouseEvent) {
  // Prevent copy when clicking on buttons or their children
  const target = event.target as HTMLElement;
  if (target.closest('button') || target.closest('.prevent-copy')) {
    return;
  }
  handleCopyRecord(record);
}
</script>

<template>
  <div class="flex flex-col h-full">
    <div class="px-6 py-4 border-b border-border space-y-3">
      <WxPermissionPrompt
        v-if="permissionStore.shouldShowAccessibilityPrompt"
        variant="warning"
        size="sm"
        :icon="Hand"
        :title="t('home.accessibilityPermissionNeeded').value"
        :description="t('home.accessibilityPermissionDesc').value"
        @request="permissionStore.requestAccessibilityPermission"
        @settings="permissionStore.openAccessibilitySettings"
      />

      <WxPermissionPrompt
        v-if="permissionStore.accessibilityJustGranted"
        variant="success"
        size="sm"
        :icon="Check"
        :title="t('home.accessibilityGranted').value"
        :description="t('home.accessibilityGrantedDesc').value"
        @restart="restartApp"
      />

      <div class="flex items-center justify-between">
        <WxShortcutTips />
        <div class="flex items-center justify-center">
          <Button
            v-if="recordingStore.recordingState === RecordingState.EngineLoading"
            size="icon"
            disabled
            :aria-label="t('common.loading').value"
            class="rounded-full hover:scale-110 transition-all duration-200"
            @click="handleStartRecording"
          >
            <Loader2 class="w-4 h-4 animate-spin" />
          </Button>

          <Button
            v-if="
              recordingStore.recordingState === RecordingState.Idle ||
              recordingStore.recordingState === RecordingState.EngineReady
            "
            size="icon"
            :aria-label="t('common.startRecording').value"
            class="rounded-full hover:scale-110 transition-all duration-200"
            @click="handleStartRecording"
          >
            <Mic class="w-4 h-4" />
          </Button>
          <Button
            v-if="recordingStore.recordingState === RecordingState.Recording"
            variant="destructive"
            size="icon"
            :aria-label="t('common.stopRecording').value"
            class="rounded-full hover:scale-110 transition-all duration-200"
            @click="handleStopRecording"
          >
            <Square class="w-4 h-4" />
          </Button>
        </div>
      </div>
    </div>

    <ScrollArea class="flex-1 py-2 px-4 my-6">
      <div class="max-w-4xl mx-auto space-y-6 pr-1">
        <div class="flex items-center justify-between">
          <div class="flex text-muted-foreground text-sm">
            {{ t('home.historyRecords').value }} ({{ recordingStore.recordingItems.length }})
          </div>
          <Button
            variant="ghost"
            size="sm"
            class="text-muted-foreground font-normal hover:text-destructive"
            :disabled="recordingStore.recordingItems.length === 0"
            @click="handleClearAllRecords"
          >
            <Trash2 class="w-4 h-4" />
            {{ t('home.clearHistory').value }}
          </Button>
        </div>
        <template v-if="recordingStore.recordingItems.length > 0">
          <div
            v-for="record in recordingStore.recordingItems"
            :key="record.id"
            class="group"
            @click="handleRecordClick(record, $event)"
          >
            <WxCard>
              <div class="text-xs text-muted-foreground flex items-center justify-between">
                <div class="">{{ Helper.formatDateTime(record.createdAt) }}</div>
                <div>
                  <WxActionToolbar
                    v-if="record.id !== recordingStore.currentRecordingItem?.id"
                    :id="record.id"
                    :text="record.aiContent ? record.aiContent : record.result"
                    :playing-id="playingId"
                    :file-path="record.saveAudio ? FileUtils.getRecordingFilePath(record.id) : ''"
                    :show-reveal-in-dir="record.saveAudio"
                    :show-play="record.saveAudio"
                    @play="handlePlayRecord(record)"
                    @correction="handleAICorrection(record)"
                    @delete="handleDeleteRecord(record)"
                  />
                  <div
                    v-if="
                      recordingStore.recordingState === RecordingState.Recording &&
                      record.id === recordingStore.currentRecordingItem?.id
                    "
                  >
                    <div class="text-xs text-primary flex items-center justify-end gap-3 animate-pulse">
                      <span class="font-medium">{{ t('home.recording').value }}</span>
                      <span class="font-mono">{{ Helper.formatDuration(recordingStore.recordingDuration) }}</span>
                    </div>
                  </div>

                  <div
                    v-if="
                      recordingStore.recordingState === RecordingState.AICorrection &&
                      record.id === recordingStore.currentRecordingItem?.id
                    "
                  >
                    <div class="text-xs text-primary flex items-center justify-end gap-3">
                      <span class="font-medium">{{ t('home.aiCorrecting').value }}</span>
                      <span class="font-mono">{{ recordingStore.aiCorrectionProgress?.progress }}%</span>
                    </div>
                  </div>
                </div>
              </div>
              <div v-if="playingId === record.id" class="mt-2 prevent-copy" @click.stop>
                <WxAudioPlayer :src="currentAudioUrl" @ended="handleAudioEnded" @timeupdate="handleTimeUpdate" />
              </div>
              <div class="font-light min-h-[1.5em] text-foreground">
                <div v-if="record.aiContent" class="whitespace-pre-wrap">
                  {{ record.aiContent }}
                </div>
                <template v-else-if="record.segments.length > 0">
                  <WxSegmentHighlight
                    :segments="record.segments"
                    :is-playing="playingId === record.id"
                    :current-time="currentTime"
                  />
                </template>
                <span v-else>&#8203;</span>
              </div>
            </WxCard>
          </div>
        </template>
        <div v-else class="flex flex-col items-center justify-center min-h-64 gap-4">
          <div class="text-lg text-muted-foreground">
            <span>{{ t('home.noHistory').value }}</span>
          </div>
          <div class="text-sm text-muted-foreground font-light">
            <span>{{ t('home.noHistoryTip').value }}</span>
          </div>
        </div>
      </div>
    </ScrollArea>
    <WxDialogConfirmAlert
      v-model:open="showDeleteDialog"
      :title="t('home.deleteRecord').value"
      :description="t('home.deleteRecordDesc').value"
      :confirm-text="t('common.delete').value"
      danger
      @confirm="confirmDelete"
    />
    <WxDialogConfirmAlert
      v-model:open="showClearAllRecordsDialog"
      :title="t('home.clearHistoryTitle').value"
      :description="t('home.clearHistoryDesc').value"
      :confirm-text="t('common.clear').value"
      danger
      @confirm="confirmClearAllRecords"
    />

    <WxDialogCorrection
      v-if="currentCorrectionRecord"
      :id="currentCorrectionRecord.id"
      v-model:is-open="showAICorrectionDialog"
      :content="currentCorrectionRecord.result"
      :ai-content="currentCorrectionRecord.aiContent"
      :file-path="currentCorrectionFilePath"
      :segments="currentCorrectionRecord.segments"
      :config="configStore.aiCorrection"
      @saved="onCorrectionSaved"
    />
  </div>
</template>

<style scoped>
.zero-width-space {
  width: 0;
  height: 0;
  overflow: hidden;
}
</style>
