import type { RecordingSegment } from '@tauri-listener';
import type { SessionConfig } from '@tauri-listener';

export const RecordingEventIndicatorTypeChanged = 'recording:indicator-type-changed';
export const RecordingEventStopRecording = 'recording:stop-recording';
export const RecordingEventCancelRecording = 'recording:cancel-recording';
export const RecordingEventAudioAmplitudeChanged = 'recording:audio-amplitude-changed';
export const RecordingEventRecordingDurationChanged = 'recording:recording-duration-changed';
/** AI proofreading progress event. */
export const RecordingEventAICorrectionProgressChanged = 'recording:ai-correction-progress-changed';
/** Recording-state event used for cross-window synchronization. */
export const RecordingEventStateChanged = 'recording:state-changed';
/** State-sync request emitted after the indicator window mounts. */
export const RecordingEventRequestSync = 'recording:request-sync';
/** Current recognition segment event used by live captions. */
export const RecordingEventCurrentSegmentChanged = 'recording:current-segment-changed';
/** Live-caption preference event used for cross-window synchronization. */
export const RecordingEventShowLiveTextChanged = 'recording:show-live-text-changed';

/**
 * Payload for recording-state events.
 */
export interface RecordingStateChangePayload {
  state: RecordingState;
  duration: number;
  currentItemId: string | null;
}

/**
 * AI proofreading progress.
 */
export interface AICorrectionProgress {
  /** Completion percentage from 0 to 100. */
  progress: number;
  /** Current state: correcting, completed, or error. */
  status: 'correcting' | 'completed' | 'error';
  /** Error details, present only when status is error. */
  errorMessage?: string;
}
/**
 * Recording audio amplitude.
 */
export interface RecordingAudioAmplitude {
  mic: number;
  speaker: number;
}

export interface RecordingOptions extends SessionConfig {
  indicatorType?: RecordingIndicatorType;
}

export enum RecordingState {
  Idle = 'idle', // No active recording.
  EngineLoading = 'engine_loading', // The speech engine is loading.
  EngineReady = 'engine_loaded', // The speech engine is ready.
  EngineError = 'engine_error', // The speech engine failed.
  Recording = 'recording', // Audio capture is active.
  RecordingPaused = 'recording_paused', // Audio capture is paused.
  Stopping = 'stopping', // Remaining audio is being processed.
  AICorrection = 'ai_correction', // AI proofreading is running.
  Completed = 'completed', // The recording session completed.
}

export enum RecordingIndicatorType {
  None = 'none',
  /** Push-to-talk mode. */
  PushToTalk = 'push-to-talk',
  /** Toggle-to-talk mode. */
  ToggleToTalk = 'toggle-to-talk',
}

export interface RecordingItem {
  id: string;
  createdAt: number;
  result: string;
  aiContent: string;
  segments: RecordingSegment[];
  saveAudio: boolean;
  fileSize: number;
  duration: number;
}
