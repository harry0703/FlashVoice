<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Progress } from '@/components/ui/progress';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  FileAudio,
  Upload,
  Trash2,
  Clock,
  CheckCircle2,
  AlertCircle,
  Play,
  CircleQuestionMark,
  MoreHorizontal,
  Plus,
  Square,
} from '@lucide/vue';
import { open } from '@tauri-apps/plugin-dialog';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { useTranscriptionStore } from '@/stores/transcription';
import { TranscribeLanguageOptions, TranscribeTaskStatus, type TranscribeTask } from '@/lib/models';
import WxCard from '@/components/custom/wx-card.vue';
import WxActionToolbar from '@/components/custom/wx-action-toolbar.vue';
import WxDialogCorrection from '@/components/custom/wx-dialog-correction.vue';
import WxDialogConfirmAlert from '@/components/custom/wx-dialog-confirm-alert.vue';
import WxDialogTranscriptionResult from './components/wx-dialog-transcription-result.vue';
import { useConfigStore } from '@/stores/config';
import { Helper } from '@/lib/utils/helper';
import { Tooltip, TooltipContent, TooltipTrigger, TooltipProvider } from '@/components/ui/tooltip';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FileUtils } from '@/lib/utils/file';
import { ToastUtils } from '@/lib/utils';
import { TranscriptionService } from '@/lib/services/transcription';
import { useI18n } from '@/lib/i18n/composable';
import { createLogger } from '@/lib/utils/logger';

const { t } = useI18n();
const logger = createLogger('TranscribePage');

const TabNames = {
  Active: 'active',
  History: 'history',
};

const transcriptionStore = useTranscriptionStore();
const configStore = useConfigStore();
const selectedLanguage = ref('auto');
const activeTab = ref(TabNames.Active);
const showAICorrectionDialog = ref(false);
const currentCorrectionTask = ref<TranscribeTask | null>(null);
const currentCorrectionFilePath = ref<string>('');
const showResultDialog = ref(false);
const currentResultTask = ref<TranscribeTask | null>(null);
const showDeleteDialog = ref(false);
const showClearHistoryDialog = ref(false);
const taskToDelete = ref<string | null>(null);
let unlistenDragDrop: (() => void) | null = null;

const supportedExtensions = ['mp3', 'wav', 'aac', 'flac', 'm4a', 'mp4'];

onMounted(async () => {
  await transcriptionStore.init();

  const webview = getCurrentWebview();
  unlistenDragDrop = await webview.onDragDropEvent(async event => {
    if (transcriptionStore.isProcessing) return;

    if (event.payload.type === 'over') {
      isDragOver.value = true;
    } else if (event.payload.type === 'drop') {
      isDragOver.value = false;
      const paths = event.payload.paths;
      if (paths && Array.isArray(paths)) {
        await handelAddTasks(paths);
      }
    } else {
      isDragOver.value = false;
    }
  });
});

onUnmounted(() => {
  if (unlistenDragDrop) {
    unlistenDragDrop();
  }
});

async function handelAddTasks(filePaths: string[]) {
  activeTab.value = TabNames.Active;
  for (const filePath of filePaths) {
    const extension = FileUtils.getFileExtension(filePath);
    if (supportedExtensions.includes(extension)) {
      try {
        const fileSize = await FileUtils.getFileSize(filePath);
        await transcriptionStore.addTask(filePath, fileSize);
      } catch (error) {
        logger.error('Failed to read file selected for transcription', {
          error,
          fileName: FileUtils.getFileName(filePath),
        });
        ToastUtils.error(t('fileTranscribe.readFileFailed').value);
      }
    } else {
      ToastUtils.error(t('fileTranscribe.unsupportedFormat', { ext: extension }).value);
    }
  }
}

function handleCorrection(taskId: string) {
  const task = transcriptionStore.completedTasks.find(t => t.id === taskId);
  if (task) {
    currentCorrectionTask.value = task;
    showAICorrectionDialog.value = true;
    currentCorrectionFilePath.value = task.filePath;
  }
}

async function onCorrectionSaved(aiContent: string) {
  if (currentCorrectionTask.value) {
    await transcriptionStore.updateTaskAiContent(currentCorrectionTask.value.id, aiContent);
    currentCorrectionTask.value.aiContent = aiContent;
  }
}

function handleViewResult(task: TranscribeTask) {
  currentResultTask.value = task;
  showResultDialog.value = true;
}

function handleDeleteTask(taskId: string) {
  taskToDelete.value = taskId;
  showDeleteDialog.value = true;
}

async function confirmDeleteTask() {
  if (taskToDelete.value) {
    await transcriptionStore.removeTask(taskToDelete.value);
  }
  showDeleteDialog.value = false;
  taskToDelete.value = null;
}

function handleClearHistory() {
  showClearHistoryDialog.value = true;
}

async function confirmClearHistory() {
  await transcriptionStore.clearHistory();
  showClearHistoryDialog.value = false;
}

async function removeActiveTask(taskId: string) {
  await transcriptionStore.removeTask(taskId);
}

async function startTranscription() {
  await transcriptionStore.startAllPendingTasks(selectedLanguage.value);
}

async function stopTranscription() {
  await transcriptionStore.stopAllTasks();
}

async function selectFile() {
  if (transcriptionStore.isProcessing) return;

  try {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: 'Audio/Video',
          extensions: [...supportedExtensions],
        },
      ],
    });

    if (selected) {
      const files = Array.isArray(selected) ? selected : [selected];
      await handelAddTasks(files);
    }
  } catch (error) {
    ToastUtils.error('Failed to select file', {
      description: error instanceof Error ? error.message : 'Unknown error',
    });
  }
}

const isDragOver = ref(false);

function handleDragOver(e: DragEvent) {
  e.preventDefault();
}

function handleDragLeave(e: DragEvent) {
  e.preventDefault();
}

async function handleDrop(e: DragEvent) {
  e.preventDefault();
  // File handling is done via getCurrentWebview().onDragDropEvent
}

watch(activeTab, newTab => {
  if (newTab === TabNames.History) {
    transcriptionStore.clearNewCompletedFlag();
  }
});
</script>

<template>
  <div class="flex flex-col h-full relative" @dragover="handleDragOver" @dragleave="handleDragLeave" @drop="handleDrop">
    <div
      v-if="isDragOver"
      class="absolute inset-0 z-50 bg-background/80 backdrop-blur-sm flex items-center justify-center border-2 border-dashed border-primary m-4 rounded-lg pointer-events-none"
    >
      <div class="flex flex-col items-center gap-4 text-primary">
        <Upload class="w-16 h-16" />
        <p class="text-2xl font-medium">{{ t('fileTranscribe.dropToAdd').value }}</p>
      </div>
    </div>

    <Tabs v-model="activeTab" :default-value="TabNames.Active" class="flex-1 flex flex-col overflow-hidden">
      <div class="px-6 py-4 border-b border-border flex flex-col gap-4">
        <div class="flex items-center justify-between">
          <div>
            <h2 class="text-lg font-semibold">{{ t('fileTranscribe.title').value }}</h2>
            <p class="text-sm text-muted-foreground mt-1">
              {{ t('fileTranscribe.desc').value }}
            </p>
          </div>
          <div class="flex items-center gap-3">
            <Button
              :disabled="transcriptionStore.isProcessing"
              size="icon"
              :aria-label="t('fileTranscribe.addLocalFile').value"
              class="hover:scale-110 transition-all duration-200 rounded-full"
              @click="selectFile"
            >
              <Plus class="w-4 h-4" />
            </Button>
          </div>
        </div>

        <TabsList>
          <TabsTrigger :value="TabNames.Active" class="min-w-40 flex gap-2">
            <span>{{ t('fileTranscribe.inProgress').value }}</span>
            <Badge
              v-if="transcriptionStore.activeTasks.length"
              variant="secondary"
              class="h-5 px-1.5 min-w-5 rounded-2xl text-muted-foreground bg-muted"
              :class="{ 'text-primary': activeTab === TabNames.Active }"
              >{{ transcriptionStore.activeTasks.length }}</Badge
            >
          </TabsTrigger>
          <TabsTrigger :value="TabNames.History" class="min-w-40 relative">
            <div class="flex items-center justify-between w-full">
              <div class="flex flex-1 min-w-0 items-center gap-2 justify-center">
                <span>{{ t('fileTranscribe.completed').value }}</span>
                <Badge
                  v-if="transcriptionStore.completedTasks.length"
                  variant="secondary"
                  class="h-5 px-1.5 min-w-5 text-muted-foreground rounded-2xl bg-muted"
                  :class="{ 'text-primary': activeTab === TabNames.History }"
                  >{{ transcriptionStore.completedTasks.length }}</Badge
                >
              </div>
              <DropdownMenu>
                <DropdownMenuTrigger as-child>
                  <Button
                    variant="ghost"
                    size="icon"
                    class="text-muted-foreground rounded-full w-6 h-6"
                    :aria-label="t('common.moreActions').value"
                  >
                    <MoreHorizontal class="w-3 h-3" />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                  <DropdownMenuItem
                    class="font-normal hover:text-destructive!"
                    :disabled="transcriptionStore.completedTasks.length === 0"
                    @click="handleClearHistory"
                  >
                    <Trash2 class="w-4 h-4 mr-2" />
                    <span>{{ t('fileTranscribe.clearHistory').value }}</span>
                  </DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            </div>
            <span
              v-if="transcriptionStore.hasNewCompletedTasks && activeTab !== TabNames.History"
              class="absolute -top-1 -right-1 w-2 h-2 bg-destructive rounded-full animate-pulse"
            />
          </TabsTrigger>
        </TabsList>
      </div>

      <ScrollArea>
        <TabsContent :value="TabNames.Active" class="flex-1 p-6 m-0">
          <div class="max-w-4xl mx-auto space-y-4">
            <div
              v-if="transcriptionStore.activeTasks.length === 0"
              class="flex flex-col gap-4 items-center justify-center py-20 text-center text-muted-foreground"
            >
              <FileAudio class="w-16 h-16 text-muted-foreground/50" />
              <p class="text-sm text-muted-foreground">
                {{ t('fileTranscribe.supportedFormats', { formats: supportedExtensions.join(', ') }).value }}
              </p>
              <Button @click="selectFile">
                <Upload class="w-4 h-4 mr-2" />
                {{ t('fileTranscribe.addLocalFile').value }}
              </Button>
              {{ t('fileTranscribe.orDragHere').value }}
            </div>

            <WxCard v-for="task in transcriptionStore.activeTasks" v-else :key="task.id">
              <div class="flex-1 min-w-0 space-y-1">
                <div class="flex items-center justify-between gap-2">
                  <div class="font-medium truncate text-base">{{ FileUtils.getFileName(task.filePath) }}</div>
                  <WxActionToolbar
                    :id="task.id"
                    :always-show="true"
                    :file-path="task.filePath"
                    :show-copy="false"
                    :show-play="false"
                    :show-correction="false"
                    :show-delete="true"
                    :show-reveal-in-dir="true"
                    :disable-delete="task.status === TranscribeTaskStatus.Processing"
                    @delete="removeActiveTask(task.id)"
                  />
                </div>
                <div class="flex items-center justify-between gap-2 text-sm text-muted-foreground">
                  <div class="w-24">{{ Helper.formatFileSize(task.fileSize) }}</div>
                  <div class="w-full flex items-center gap-2 px-3">
                    <div
                      v-if="task.status === TranscribeTaskStatus.Processing"
                      class="flex flex-1 min-w-0 items-center gap-5"
                    >
                      <div class="text-primary font-medium whitespace-nowrap">
                        {{ task.result ? t('fileTranscribe.transcribing').value : t('fileTranscribe.decoding').value }}
                      </div>
                      <Progress :model-value="task.progress" class="h-2" />
                      <div class="text-muted-foreground font-mono whitespace-nowrap">{{ task.progress }}%</div>
                    </div>

                    <div
                      v-else-if="task.status === TranscribeTaskStatus.Pending"
                      class="text-sm text-muted-foreground flex flex-1 min-w-0 justify-end"
                    >
                      {{ t('fileTranscribe.waitingStart').value }}
                    </div>
                    <div
                      v-else-if="task.status === TranscribeTaskStatus.Error"
                      class="text-sm text-destructive flex flex-1 min-w-0 justify-end items-center gap-1"
                    >
                      <AlertCircle class="w-4 h-4" />
                      <span>{{ task.error }}</span>
                    </div>
                  </div>
                </div>
              </div>
            </WxCard>
          </div>
        </TabsContent>
      </ScrollArea>
      <ScrollArea>
        <TabsContent :value="TabNames.History" class="flex-1 p-6 m-0">
          <div class="max-w-4xl mx-auto space-y-4">
            <div
              v-if="transcriptionStore.completedTasks.length === 0"
              class="flex flex-col items-center justify-center py-20 text-center text-muted-foreground"
            >
              <Clock class="w-10 h-10 mb-4 opacity-20" />
              <p>{{ t('fileTranscribe.noHistory').value }}</p>
            </div>

            <WxCard v-for="task in transcriptionStore.completedTasks" :key="task.id" @click="handleViewResult(task)">
              <div class="flex justify-between items-start gap-4">
                <div class="flex items-center gap-3 min-w-0 flex-1">
                  <CheckCircle2
                    v-if="task.status === TranscribeTaskStatus.Completed"
                    class="w-6 h-6 text-green-500 shrink-0"
                  />
                  <div class="flex flex-col gap-1 min-w-0">
                    <div class="font-medium truncate text-base">{{ FileUtils.getFileName(task.filePath) }}</div>
                    <div class="text-xs text-muted-foreground flex items-center gap-4 flex-wrap">
                      <span>{{ Helper.formatDateTime(task.createdAt) }}</span>
                      <span v-if="task.duration">
                        {{ t('common.duration').value }}: {{ Helper.formatDuration(task.duration) }}
                      </span>
                      <span v-if="task.language">
                        {{ t('common.language').value }}: {{ TranscriptionService.languageCodeToName(task.language) }}
                      </span>
                    </div>
                  </div>
                </div>

                <WxActionToolbar
                  :id="task.id"
                  :text="task.result || ''"
                  :file-path="task.filePath"
                  :show-play="false"
                  :show-copy="false"
                  :show-correction="true"
                  :show-reveal-in-dir="true"
                  @delete="handleDeleteTask(task.id)"
                  @correction="handleCorrection(task.id)"
                />
              </div>
              <div v-if="task.result" class="relative">
                <div class="p-2 text-sm leading-relaxed truncate text-muted-foreground">
                  {{ task.result }}
                </div>
              </div>
            </WxCard>
          </div>
        </TabsContent>
      </ScrollArea>
    </Tabs>

    <div
      v-if="activeTab === TabNames.Active && transcriptionStore.activeTasks.length > 0"
      class="p-4 flex justify-between items-center"
    >
      <div class="flex items-center gap-4">
        <div class="flex items-center gap-2">
          <div class="text-sm text-muted-foreground">{{ t('fileTranscribe.transcribeLanguage').value }}</div>
          <Select v-model="selectedLanguage" class="w-[200px]" :disabled="transcriptionStore.isProcessing">
            <SelectTrigger>
              <SelectValue :placeholder="t('settings.transcribe.selectLanguage').value" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem v-for="option in TranscribeLanguageOptions" :key="option.value" :value="option.value">
                {{ t(option.labelKey).value }}
              </SelectItem>
            </SelectContent>
          </Select>
          <TooltipProvider>
            <Tooltip>
              <TooltipTrigger>
                <CircleQuestionMark class="w-4 h-4 text-muted-foreground cursor-help" />
              </TooltipTrigger>
              <TooltipContent>
                <p>{{ t('fileTranscribe.languageTip').value }}</p>
              </TooltipContent>
            </Tooltip>
          </TooltipProvider>
        </div>
      </div>
      <Button
        v-if="!transcriptionStore.isProcessing"
        size="lg"
        :disabled="transcriptionStore.isProcessing"
        @click="startTranscription"
      >
        <Play class="w-4 h-4 mr-2" />
        {{
          transcriptionStore.isProcessing
            ? t('fileTranscribe.transcribing2').value
            : `${t('fileTranscribe.startTranscribe').value} (${transcriptionStore.pendingTasks.length})`
        }}
      </Button>
      <Button v-else variant="destructive" size="lg" @click="stopTranscription">
        <Square class="w-4 h-4 mr-2" />
        {{ t('fileTranscribe.cancelTranscribe').value }}
      </Button>
    </div>

    <WxDialogCorrection
      v-if="currentCorrectionTask"
      :id="currentCorrectionTask.id"
      v-model:is-open="showAICorrectionDialog"
      :content="currentCorrectionTask.result || ''"
      :segments="currentCorrectionTask.segments"
      :file-path="currentCorrectionFilePath"
      :ai-content="currentCorrectionTask.aiContent"
      :config="configStore.aiCorrection"
      @saved="onCorrectionSaved"
    />

    <WxDialogTranscriptionResult v-model:is-open="showResultDialog" :task="currentResultTask" />

    <WxDialogConfirmAlert
      v-model:open="showDeleteDialog"
      :title="t('fileTranscribe.deleteRecord').value"
      :description="t('fileTranscribe.deleteRecordDesc').value"
      :confirm-text="t('common.delete').value"
      danger
      @confirm="confirmDeleteTask"
    />

    <WxDialogConfirmAlert
      v-model:open="showClearHistoryDialog"
      :title="t('fileTranscribe.clearHistoryTitle').value"
      :description="t('fileTranscribe.clearHistoryDesc').value"
      :confirm-text="t('common.clear').value"
      danger
      @confirm="confirmClearHistory"
    />
  </div>
</template>
