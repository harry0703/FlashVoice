import { defineStore } from 'pinia';
import { commands, events, type TranscriptionProgress } from '@tauri-transcriber';
import { FileUtils, ToastUtils } from '@/lib/utils';
import { TranscribeOutputFormat, type TranscribeTask, TranscribeTaskStatus } from '@/lib/models';
import { v4 as uuidv4 } from 'uuid';
import { type UnlistenFn } from '@tauri-apps/api/event';
import { useConfigStore } from './config';
import { useI18n } from '@/lib/i18n/composable';
// Stores import concrete modules directly to prevent circular dependencies through barrel exports.
import { useUIStore } from './ui';
import { SettingsTabs } from '@/lib/models/ui';
import { normalizeTranscriptionTasks } from '@/lib/persistence/validation';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('TranscriptionStore');

export const useTranscriptionStore = defineStore('transcription', {
  state: () => ({
    tasks: [] as TranscribeTask[],
    isInitialized: false,
    unlisten: null as null | UnlistenFn,
    shouldStop: false,
    /** Whether a newly completed task should show a notification badge. */
    hasNewCompletedTasks: false,
  }),

  getters: {
    pendingTasks: state =>
      state.tasks.filter(t => t.status === TranscribeTaskStatus.Pending || t.status === TranscribeTaskStatus.Error),
    activeTasks: state =>
      state.tasks.filter(
        t =>
          t.status === TranscribeTaskStatus.Pending ||
          t.status === TranscribeTaskStatus.Processing ||
          t.status === TranscribeTaskStatus.Error
      ),
    completedTasks: state => state.tasks.filter(t => t.status === TranscribeTaskStatus.Completed),
    isProcessing: state => state.tasks.some(t => t.status === TranscribeTaskStatus.Processing),
  },

  actions: {
    async init() {
      if (this.isInitialized) return;
      await this.loadTasks();

      // Listen to events
      this.unlisten = await events.transcriptionEvent.listen(event => {
        const payload = event.payload;
        if ('Progress' in payload) {
          this.handleProgress(payload.Progress);
        }
      });

      this.isInitialized = true;
    },

    async stopAllTasks() {
      this.shouldStop = true;
      const processingTask = this.tasks.find(t => t.status === TranscribeTaskStatus.Processing);
      if (processingTask) {
        const result = await commands.cancelTranscription(processingTask.id);
        if (result.status === 'error') {
          logger.error('Failed to cancel file transcription', { taskId: processingTask.id, error: result.error });
        }
      }
    },

    handleProgress(data: TranscriptionProgress) {
      const task = this.tasks.find(t => t.id === data.id);
      if (task) {
        // The backend already emits an integer percentage from 0 to 100.
        task.progress = data.progress;
        if (data.current_text) {
          task.result = data.current_text;
        }
        if (data.segments) {
          task.segments = data.segments;
        }
      }
    },

    async loadTasks() {
      const filePath = FileUtils.transcriptionsConfigFile;
      const content = await FileUtils.readJsonFile(filePath);
      if (content) {
        this.tasks = normalizeTranscriptionTasks(content);
        // Reset processing tasks to error on load
        this.tasks.forEach(t => {
          if (t.status === TranscribeTaskStatus.Processing) {
            t.status = TranscribeTaskStatus.Error;
            t.error = 'Interrupted';
          }
        });
      }
    },

    async saveTasks() {
      if (!this.isInitialized) return;
      const filePath = FileUtils.transcriptionsConfigFile;
      await FileUtils.writeJsonFile(filePath, this.tasks);
    },

    async addTask(filePath: string, fileSize: number) {
      const task: TranscribeTask = {
        id: uuidv4(),
        filePath,
        fileSize,
        status: TranscribeTaskStatus.Pending,
        progress: 0,
        language: 'auto',
        outputFormat: TranscribeOutputFormat.Text,
        createdAt: Date.now(),
        duration: 0,
        result: '',
        aiContent: '',
        segments: [],
      };
      this.tasks.unshift(task);
      await this.saveTasks();
      return task;
    },

    async startAllPendingTasks(language?: string) {
      // Ensure the selected model exists before processing.
      const configStore = useConfigStore();
      const { t } = useI18n();
      const exists = await FileUtils.modelExists(configStore.model_filename);
      if (!exists) {
        ToastUtils.error(t('components.modelListItem.modelNotFound').value, {
          action: {
            label: t('common.openSettings').value,
            onClick: () => {
              const uiStore = useUIStore();
              uiStore.openSettings(SettingsTabs.Transcribe);
            },
          },
        });
        return;
      }

      this.shouldStop = false;
      if (this.pendingTasks.length === 0) return;

      if (language) {
        this.pendingTasks.forEach(t => {
          t.language = language;
        });
      }
      for (const task of this.pendingTasks) {
        // update task status to processing
        task.status = TranscribeTaskStatus.Pending;
      }
      await this.saveTasks();

      for (const task of this.pendingTasks) {
        if (this.shouldStop) break;
        // Re-check status in case it changed during previous processing
        await this.startTask(task.id);
      }

      // Unload model when all tasks are done (or stopped)
      await this.unloadModel();
    },

    async startTask(taskId: string) {
      if (this.shouldStop) return;
      const task = this.tasks.find(t => t.id === taskId);
      if (!task) return;

      task.status = TranscribeTaskStatus.Processing;
      task.progress = 0;
      task.error = undefined;

      const configStore = useConfigStore();

      try {
        const result = await commands.transcribe(task.id, task.filePath, {
          lang: task.language,
          model_filename: configStore.model_filename || '',
        });

        if (result.status === 'ok') {
          task.status = TranscribeTaskStatus.Completed;
          task.result = result.data.text;
          task.progress = 100;
          task.duration = result.data.duration_ms;
          task.segments = result.data.segments;
          // Show the completion badge.
          this.hasNewCompletedTasks = true;
        } else {
          // Explicit batch cancellation returns the current task to Pending for later retry. Model and file failures
          // remain Error so a real fault is not hidden as cancellation.
          task.status = this.shouldStop ? TranscribeTaskStatus.Pending : TranscribeTaskStatus.Error;
          task.error = this.shouldStop ? undefined : result.error;
        }
      } catch (e: any) {
        task.status = this.shouldStop ? TranscribeTaskStatus.Pending : TranscribeTaskStatus.Error;
        task.error = this.shouldStop ? undefined : e.toString();
      }

      await this.saveTasks();
    },

    async removeTask(taskId: string) {
      const task = this.tasks.find(t => t.id === taskId);
      // Do not delete a task while it is processing.
      if (task && task.status === TranscribeTaskStatus.Processing) {
        return;
      }
      this.tasks = this.tasks.filter(t => t.id !== taskId);
      await this.saveTasks();
    },

    async updateTaskAiContent(taskId: string, aiContent: string) {
      const task = this.tasks.find(t => t.id === taskId);
      if (task) {
        task.aiContent = aiContent;
        await this.saveTasks();
      }
    },

    async clearHistory() {
      this.tasks = this.tasks.filter(
        t =>
          t.status === TranscribeTaskStatus.Pending ||
          t.status === TranscribeTaskStatus.Processing ||
          t.status === TranscribeTaskStatus.Error
      );
      await this.saveTasks();
    },

    /** Clear the newly completed task badge. */
    clearNewCompletedFlag() {
      this.hasNewCompletedTasks = false;
    },

    async unloadModel() {
      try {
        await commands.unloadModel();
        logger.info('Speech-recognition model unloaded');
      } catch (error) {
        logger.error('Failed to unload speech-recognition model', { error });
      }
    },

    /** Release native progress listeners only with the root component so navigation cannot lose background progress. */
    destroy() {
      this.unlisten?.();
      this.unlisten = null;
      this.isInitialized = false;
    },
  },
});
