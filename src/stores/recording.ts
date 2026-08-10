import { type RecordingSegment } from '@tauri-listener';
import { defineStore } from 'pinia';
import {
  RecordingState,
  RecordingIndicatorType,
  type RecordingItem,
  type RecordingAudioAmplitude,
  type AICorrectionProgress,
  RecordingEventAudioAmplitudeChanged,
  RecordingEventRecordingDurationChanged,
  RecordingEventAICorrectionProgressChanged,
  RecordingEventStateChanged,
  RecordingEventCurrentSegmentChanged,
} from '@/lib/models';
import { FileUtils, createLogger } from '@/lib/utils';
import { v4 as uuidv4 } from 'uuid';
import { emit } from '@tauri-apps/api/event';
import { useConfigStore } from './config';
import { normalizeRecordingItems } from '@/lib/persistence/validation';

const logger = createLogger('RecordingStore');

/**
 * Cross-window events are a secondary synchronization channel and must not interrupt the recording state machine.
 * Log only event names on failure so the console never exposes dictated content.
 */
function emitSafely<T>(event: string, payload: T): void {
  void emit(event, payload).catch(error =>
    logger.error('Failed to emit cross-window recording event', { event, error })
  );
}

/**
 * Recording state store.
 *
 * ## State transitions
 *
 * ```
 * ┌──────────────────────────────────────────────────────────────┐
 * │                       State transitions                      │
 * ├──────────────────────────────────────────────────────────────┤
 * │                                                              │
 * │  Idle ──► EngineLoading ──► EngineReady ──► Recording       │
 * │   ▲                              │              │            │
 * │   │                              │              ▼            │
 * │   │                              │       RecordingPaused     │
 * │   │                              │              │            │
 * │   │                              ▼              │            │
 * │   │                         EngineError        │            │
 * │   │                              │              │            │
 * │   │◄─────────────────────────────┘              │            │
 * │   │                                             │            │
 * │   │         ┌───────────────────────────────────┘            │
 * │   │         ▼                                                │
 * │   │    Stopping ──► AICorrection ──► Idle                   │
 * │   │         │                                                │
 * │   └─────────┴────────────────────────────────────────────────┤
 * │                                                              │
 * └──────────────────────────────────────────────────────────────┘
 * ```
 *
 * ## Timer rules
 * - Recording: start the timer and reset duration.
 * - RecordingPaused: stop the timer and preserve duration.
 * - Stopping/AICorrection: stop the timer and preserve duration for persistence.
 * - Idle: stop the timer and reset duration after saving.
 * - Other states: stop the timer and preserve duration.
 */
export const useRecordingStore = defineStore('recording', {
  state: (): {
    audioAmplitude: RecordingAudioAmplitude | null;
    recordingState: RecordingState;
    recordingItems: RecordingItem[];
    isInitialized: boolean;
    currentRecordingItem: RecordingItem | null;
    recordingTimer?: number;
    /** Recording start timestamp. */
    recordingStartTime: number;
    /** Recording duration in milliseconds. */
    recordingDuration: number;
    /** AI proofreading progress. */
    aiCorrectionProgress: AICorrectionProgress | null;
    /** Current recording mode. */
    currentIndicatorType: RecordingIndicatorType;
    /** Current live-caption text. */
    currentSubtitleText: string;
  } => ({
    audioAmplitude: null,
    recordingState: RecordingState.Idle,
    recordingItems: [],
    isInitialized: false,
    currentRecordingItem: null,
    recordingTimer: undefined,
    recordingStartTime: 0,
    recordingDuration: 0,
    aiCorrectionProgress: null,
    currentIndicatorType: RecordingIndicatorType.None,
    currentSubtitleText: '',
  }),
  getters: {
    /** Whether a recording exists, including paused state. */
    isRecording(state): boolean {
      return [RecordingState.Recording, RecordingState.RecordingPaused].includes(state.recordingState);
    },
    /** Whether audio capture is actively running. */
    isActiveRecording(state): boolean {
      return state.recordingState === RecordingState.Recording;
    },
  },
  actions: {
    async loadRecordingItems() {
      const filePath = FileUtils.recordingsConfigFile;
      const content = await FileUtils.readJsonFile(filePath);
      this.recordingItems = normalizeRecordingItems(content);
      this.recordingItems.sort((a, b) => b.createdAt - a.createdAt);
    },
    async saveRecordingItems() {
      if (this.isInitialized) {
        const filePath = FileUtils.recordingsConfigFile;
        await FileUtils.writeJsonFile(filePath, this.recordingItems);
      }
    },
    async init(): Promise<void> {
      if (this.isInitialized) return;
      await this.loadRecordingItems();
      this.isInitialized = true;
    },

    /**
     * Stop the duration timer.
     */
    stopTimer() {
      if (this.recordingTimer) {
        window.clearTimeout(this.recordingTimer);
        this.recordingTimer = undefined;
      }
    },

    /**
     * Create a recursive timeout that compensates for execution delay and browser timer throttling.
     */
    createTimerTick() {
      const tick = () => {
        const now = Date.now();
        this.recordingDuration = now - this.recordingStartTime;
        this.emitDurationChange();

        // Align the next callback to a whole elapsed second and compensate for execution delay.
        const elapsed = this.recordingDuration;
        const nextSecond = Math.ceil(elapsed / 1000) * 1000;
        const delay = Math.max(100, nextSecond - elapsed + 50); // Keep a 100 ms floor and 50 ms safety margin.

        this.recordingTimer = window.setTimeout(tick, delay);
      };
      return tick;
    },

    /**
     * Start the timer and reset duration.
     */
    startTimer() {
      this.stopTimer();
      this.recordingStartTime = Date.now();
      this.recordingDuration = 0;
      this.emitDurationChange();

      // Run the first tick after one second.
      this.recordingTimer = window.setTimeout(this.createTimerTick(), 1000);
    },

    /**
     * Resume the timer while preserving paused duration.
     */
    resumeTimer() {
      this.stopTimer();
      const pausedDuration = this.recordingDuration;
      this.recordingStartTime = Date.now() - pausedDuration;

      // Align resumption to the next whole elapsed second.
      const elapsed = pausedDuration;
      const nextSecond = Math.ceil(elapsed / 1000) * 1000;
      const delay = Math.max(100, nextSecond - elapsed + 50);

      this.recordingTimer = window.setTimeout(this.createTimerTick(), delay);
    },

    /**
     * Emit duration changes across windows.
     */
    emitDurationChange() {
      emitSafely(RecordingEventRecordingDurationChanged, this.recordingDuration);
    },

    /**
     * Emit recording state across windows.
     */
    emitStateChange() {
      emitSafely(RecordingEventStateChanged, {
        state: this.recordingState,
        duration: this.recordingDuration,
        currentItemId: this.currentRecordingItem?.id ?? null,
      });
    },

    /**
     * Transition to a recording state and apply its timer behavior.
     */
    async setState(state: RecordingState) {
      const prevState = this.recordingState;
      this.recordingState = state;

      // Apply timer behavior for the new state.
      switch (state) {
        case RecordingState.Recording:
          // Start fresh unless this transition resumes a paused recording.
          if (prevState !== RecordingState.RecordingPaused) {
            this.startTimer();
          } else {
            // Resume without resetting duration.
            this.resumeTimer();
          }
          // Recording is critical; publish immediately through both state and duration channels.
          this.emitStateChange();
          this.emitDurationChange();
          // Repeat once after mount time so a newly created indicator receives the state.
          setTimeout(() => {
            if (this.recordingState === RecordingState.Recording) {
              this.emitStateChange();
              this.emitDurationChange();
            }
          }, 100);
          return; // Events were already emitted above.

        case RecordingState.RecordingPaused:
          // Preserve duration while paused.
          this.stopTimer();
          break;

        case RecordingState.Stopping:
        case RecordingState.AICorrection:
          // Preserve duration while stopping or proofreading.
          this.stopTimer();
          break;

        case RecordingState.Idle:
          // Clear captions, persist the completed item, and reset in Idle.
          this.stopTimer();
          this.clearCurrentSubtitle();
          await this.handleIdleState();
          break;

        default:
          // Other states preserve duration without running the timer.
          this.stopTimer();
          break;
      }

      // Publish the completed transition.
      this.emitStateChange();
    },

    /**
     * Finalize persistence when entering Idle.
     */
    async handleIdleState() {
      if (this.currentRecordingItem) {
        if (!this.currentRecordingItem.result) {
          // Remove empty recordings.
          await this.deleteCurrentRecordingItem();
        } else {
          // Persist recordings that contain recognized text.
          if (this.currentRecordingItem.saveAudio) {
            const filePath = FileUtils.getRecordingFilePath(this.currentRecordingItem.id);
            try {
              this.currentRecordingItem.fileSize = await FileUtils.getFileSize(filePath);
            } catch {
              // Rust already wrote the audio. Metadata failure must not discard transcription history; keep size zero.
            }
          }
          this.currentRecordingItem.duration = this.recordingDuration;
          await this.saveRecordingItems();
        }
        // Clear the active item after persistence.
        this.currentRecordingItem = null;
      }

      // Reset timer state for the next recording.
      this.recordingDuration = 0;
      this.recordingStartTime = 0;
    },
    setAudioAmplitude(audioAmplitude: RecordingAudioAmplitude | null) {
      this.audioAmplitude = audioAmplitude;
      emitSafely(RecordingEventAudioAmplitudeChanged, audioAmplitude);
    },
    newRecordingItem(): RecordingItem {
      const configStore = useConfigStore();
      this.currentRecordingItem = {
        id: uuidv4(),
        createdAt: Date.now(),
        result: '',
        aiContent: '',
        segments: [],
        saveAudio: configStore.save_audio ?? false,
        fileSize: 0,
        duration: 0,
      };
      this.recordingItems.unshift(this.currentRecordingItem);
      return this.currentRecordingItem;
    },
    async deleteRecordingItem(id: string): Promise<void> {
      this.recordingItems = this.recordingItems.filter(item => item.id !== id);
      await this.saveRecordingItems();
      await FileUtils.deleteRecordingFile(id);
    },
    async deleteCurrentRecordingItem(): Promise<void> {
      if (this.currentRecordingItem) {
        await this.deleteRecordingItem(this.currentRecordingItem.id);
      }
      this.currentRecordingItem = null;
    },
    async clearAllRecordings(): Promise<void> {
      this.recordingItems = [];
      await this.saveRecordingItems();
      await FileUtils.deleteRecordingsDir();
    },
    async updateRecordingAiContent(id: string, aiContent: string): Promise<void> {
      const item = this.recordingItems.find(item => item.id === id);
      if (item) {
        item.aiContent = aiContent;
        await this.saveRecordingItems();
      }
    },
    updateCurrentRecordingItemSegments(words: RecordingSegment[]): void {
      if (!this.currentRecordingItem) return;

      for (const word of words) {
        const text = this.formatRecordingResult(word.text);
        // Append only meaningful normalized text.
        if (!text) continue;

        const segments = this.currentRecordingItem.segments;
        const lastSegment = segments[segments.length - 1];

        // Segments arrive in order, so only the tail can match an update.
        if (lastSegment?.index === word.index) {
          lastSegment.text = text;
          lastSegment.end_ms = word.end_ms;
        } else {
          this.currentRecordingItem.segments.push({
            index: word.index,
            text: text,
            start_ms: word.start_ms,
            end_ms: word.end_ms,
          });
        }
      }

      // Rebuild the aggregate result.
      const parseSegments = (segments?: RecordingSegment[] | null): string =>
        this.formatRecordingResult(segments?.map(w => w.text).join(' ') ?? '');
      this.currentRecordingItem.result = parseSegments(this.currentRecordingItem.segments);

      // Publish the latest caption.
      this.emitCurrentSubtitle();
    },

    /**
     * Send the latest recognized segment to the indicator window.
     */
    emitCurrentSubtitle(): void {
      if (!this.currentRecordingItem) {
        this.currentSubtitleText = '';
        emitSafely(RecordingEventCurrentSegmentChanged, '');
        return;
      }

      const segments = this.currentRecordingItem.segments;
      if (segments.length === 0) {
        this.currentSubtitleText = '';
        emitSafely(RecordingEventCurrentSegmentChanged, '');
        return;
      }

      // Use the final segment as the current caption.
      const lastSegment = segments[segments.length - 1];
      const subtitleText = lastSegment?.text ?? '';
      this.currentSubtitleText = subtitleText;

      // Send the aggregate result so the indicator can render complete live text.
      emitSafely(RecordingEventCurrentSegmentChanged, this.currentRecordingItem.result);
    },

    /**
     * Clear live captions after completion or cancellation.
     */
    clearCurrentSubtitle(): void {
      this.currentSubtitleText = '';
      emitSafely(RecordingEventCurrentSegmentChanged, '');
    },

    /**
     * Set AI proofreading progress.
     */
    setAICorrectionProgress(progress: AICorrectionProgress | null): void {
      this.aiCorrectionProgress = progress;
      // Notify the indicator window.
      emitSafely(RecordingEventAICorrectionProgressChanged, progress);
    },

    /**
     * Set the current recording mode.
     */
    setCurrentIndicatorType(indicatorType: RecordingIndicatorType): void {
      this.currentIndicatorType = indicatorType;
    },
    /**
     * Normalize recognition output and remove common silence artifacts.
     */
    formatRecordingResult(text?: string): string {
      const formatText = (text?: string): string => {
        if (!text) {
          if (!this.currentRecordingItem) return '';
          text = this.currentRecordingItem.result;
        }

        text = text.trim();
        if (!text) {
          return '';
        }

        // A single character followed by punctuation is commonly an ASR silence artifact.
        if (/^.[\p{P}]+$/u.test(text)) {
          return '';
        }

        if (text === 'Yeah.' || text === 'Okay.' || text === 'The.') {
          return '';
        }

        // Remove leading punctuation.
        text = text.replace(/^[\p{P}\s]+/gu, '');

        // Reject text that becomes empty after cleanup.
        if (!text || text.trim().length === 0) {
          return '';
        }

        // Reject punctuation-only results.
        if (/^[\p{P}]+$/u.test(text)) {
          return '';
        }

        // Collapse repeated punctuation.
        text = text.replace(/([\p{P}])\1+/gu, '$1');

        // Collapse repeated whitespace.
        text = text.replace(/\s+/g, ' ');

        return text.trim();
      };
      const formattedText = formatText(text);
      return formattedText;
    },
  },
});
