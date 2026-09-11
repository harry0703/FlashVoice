import { type SessionEvent as ListenerSessionEvent, events as listenerEvents } from '@tauri-listener';
import { commands as textinjectCommands } from '@tauri-textinject';
import type { Event, UnlistenFn } from '@tauri-apps/api/event';
import { emit, listen } from '@tauri-apps/api/event';
import { commands as listenerCommands } from '@tauri-listener';
import { commands as windowsCommands } from '@tauri-windows';
import { commands as miscCommands } from '@tauri-misc';
import { ShortcutService } from './shortcut';
import { Helper, ToastUtils, createLogger, getErrorMessage } from '@/lib/utils';
import { useAppInfoStore } from '@/stores/appinfo';
import { useConfigStore } from '@/stores/config';
import { useRecordingStore } from '@/stores/recording';
import { useUIStore } from '@/stores/ui';
import { usePermissionStore } from '@/stores/permission';
import {
  RecordingEventCancelRecording,
  RecordingEventIndicatorTypeChanged,
  RecordingEventStopRecording,
  RecordingEventRequestSync,
  RecordingIndicatorType,
  RecordingState,
  type RecordingAudioAmplitude,
  type RecordingOptions,
} from '@/lib/models';
import { SettingsTabs } from '../models/ui';
import { useI18n } from '../i18n';
import { canStartRecordingSession, isCurrentRecordingSession } from './recording-lifecycle';

const logger = createLogger('RecordingService');

/**
 * Coordinates recording state, native events, and recording controls.
 */
export class RecordingService {
  private static didListenEvents = false;
  /** Native-event unsubscribe functions released during teardown or hot reload. */
  private static eventUnlisteners: UnlistenFn[] = [];
  /** Distinguishes cancellation from a normal stop. */
  private static isCancelled = false;
  /** Active backend session used to reject late or cross-session native events. */
  private static activeSessionId: string | null = null;
  /** Asynchronous cleanup task that blocks the next recording until completion. */
  private static finalizationPromise: Promise<void> | null = null;
  static get appInfoStore() {
    return useAppInfoStore();
  }
  static get configStore() {
    return useConfigStore();
  }
  static get recordingStore() {
    return useRecordingStore();
  }
  static get uiStore() {
    return useUIStore();
  }
  private static get permissionStore() {
    return usePermissionStore();
  }
  /**
   * Initialize the recording service.
   */
  static async init(): Promise<void> {
    await this.setupEventListeners();
  }

  static async getSessionConfig(options?: RecordingOptions): Promise<RecordingOptions> {
    const defaults: RecordingOptions = {
      language: this.configStore.language,
      save_audio: this.configStore.save_audio,
      record_mic: this.configStore.record_mic,
      record_system: this.configStore.record_system,
      indicatorType: RecordingIndicatorType.ToggleToTalk,
      keywords: this.configStore.keywords,
      model_filename: this.configStore.model_filename,
    };

    options = Helper.mergeWithDefaults(defaults, options);
    return options;
  }

  /**
   * Load the selected speech-recognition model.
   */
  static async loadModel(options?: RecordingOptions): Promise<void> {
    options = await this.getSessionConfig(options);
    if (!options.model_filename) {
      return;
    }
    await listenerCommands.loadModel(options);
  }

  /**
   * Start a recording session.
   */
  static async startRecording(options?: RecordingOptions): Promise<void> {
    if (
      !canStartRecordingSession(
        this.recordingStore.recordingState,
        this.activeSessionId,
        this.finalizationPromise !== null
      )
    ) {
      logger.warn('Ignoring recording start because the previous session is still finishing', {
        state: this.recordingStore.recordingState,
        hasActiveSession: this.activeSessionId !== null,
        isFinalizing: this.finalizationPromise !== null,
      });
      return;
    }

    try {
      options = await this.getSessionConfig(options);
      if (!options.model_filename) {
        await this.uiStore.openMainWindow();
        const { t } = useI18n();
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

      if (!this.configStore.record_mic && !this.configStore.record_system) {
        await this.uiStore.openMainWindow();
        const { t } = useI18n();
        ToastUtils.error(t('settings.record.noSourceSelected').value, {
          action: {
            label: t('common.openSettings').value,
            onClick: () => {
              this.uiStore.openSettings(SettingsTabs.Record);
            },
          },
        });
        return;
      }
      if (this.appInfoStore.isMac) {
        await this.permissionStore.checkAllPermissions();
        if (this.configStore.record_mic) {
          if (!this.permissionStore.hasMicrophonePermission) {
            const { t } = useI18n();
            ToastUtils.error(t('settings.record.needMicPermission').value, {
              action: {
                label: t('common.openSettings').value,
                onClick: () => {
                  void this.permissionStore.openMicrophoneSettings();
                },
              },
            });
            await this.permissionStore.requestMicrophonePermission();
            return;
          }
        }
        if (this.configStore.record_system) {
          if (!this.permissionStore.hasSystemAudioPermission) {
            const { t } = useI18n();
            ToastUtils.error(t('settings.record.needSystemAudioPermission').value, {
              action: {
                label: t('common.openSettings').value,
                onClick: () => {
                  void this.permissionStore.openSystemAudioSettings();
                },
              },
            });
            await this.permissionStore.requestSystemAudioPermission();
            return;
          }
        }
      }

      // Reset cancellation state for the new session.
      this.isCancelled = false;

      const sessionItem = this.recordingStore.newRecordingItem();
      this.activeSessionId = sessionItem.id;
      const indicatorType = options?.indicatorType ?? RecordingIndicatorType.PushToTalk;
      // Preserve the mode so completion can resolve the appropriate AI setting.
      this.recordingStore.setCurrentIndicatorType(indicatorType);
      // Resolve the live-caption preference.
      const showSubtitle = this.configStore.show_live_text;
      // Show the indicator with mode and caption configuration.
      await windowsCommands.windowShow({ type: 'indicator' }, `type=${indicatorType}&subtitle=${showSubtitle}`);
      // Notify an existing indicator because onMounted runs only when the window is first created.
      await emit(RecordingEventIndicatorTypeChanged, indicatorType);

      await listenerCommands.startSession(sessionItem.id, options);

      // Play the optional recording-start sound.
      if (this.configStore.play_sound_effects) {
        miscCommands.playSoundEffect('DictationStart').catch(err => {
          logger.warn('Failed to play recording-start sound', { error: err });
        });
      }
    } catch (error) {
      const failedSessionId = this.activeSessionId;
      this.activeSessionId = null;
      if (failedSessionId) {
        await this.recordingStore.deleteRecordingItem(failedSessionId).catch(deleteError => {
          logger.error('Failed to remove recording history after startup failure', { error: deleteError });
        });
      }
      logger.error('Failed to start recording', { error });
      throw error;
    }
  }

  /**
   * Pause recording.
   */
  static async pauseRecording(): Promise<void> {
    try {
      await listenerCommands.pauseSession();
    } catch (error) {
      logger.error('Failed to pause recording', { error });
      throw error;
    }
  }

  /**
   * Cancel recording and suppress proofreading and text injection from the later inactive event.
   */
  static async cancelRecording(): Promise<void> {
    try {
      // Keep shortcut and recording state synchronized.
      ShortcutService.resetRecordingState();

      // Prevent handleRecordingInactive from running completion side effects.
      this.isCancelled = true;

      await listenerCommands.stopSession();
      await emit(RecordingEventIndicatorTypeChanged, RecordingIndicatorType.None);
      // Hide the indicator.
      await windowsCommands.windowHide({ type: 'indicator' });
      // Remove the incomplete history item.
      await this.recordingStore.deleteCurrentRecordingItem();
      // Restore idle state.
      await this.recordingStore.setState(RecordingState.Idle);
      this.activeSessionId = null;
    } catch (error) {
      logger.error('Failed to cancel recording', { error });
      throw error;
    }
  }
  /**
   * Resume recording.
   */
  static async resumeRecording(): Promise<void> {
    try {
      await listenerCommands.resumeSession();
    } catch (error) {
      logger.error('Failed to resume recording', { error });
      throw error;
    }
  }

  /**
   * Stop recording normally.
   */
  static async stopRecording(): Promise<void> {
    try {
      // Keep shortcut and recording state synchronized.
      ShortcutService.resetRecordingState();

      // The command waits for the backend to reach Inactive.
      await listenerCommands.stopSession();

      // After the command returns, the inactive event updates frontend state. Only the indicator mode changes here.
      await emit(RecordingEventIndicatorTypeChanged, RecordingIndicatorType.None);

      // Resolve whether the active mode enables AI proofreading.
      const currentIndicatorType = this.recordingStore.currentIndicatorType;
      const isAICorrectionEnabled =
        currentIndicatorType === RecordingIndicatorType.PushToTalk
          ? this.configStore.aiCorrection?.enabledForPushTalk
          : currentIndicatorType === RecordingIndicatorType.ToggleToTalk
            ? this.configStore.aiCorrection?.enabledForToggleTalk
            : false;

      // Keep the indicator visible through proofreading; otherwise close it immediately.
      if (!isAICorrectionEnabled) {
        await windowsCommands.windowHide({ type: 'indicator' });
      }
    } catch (error) {
      logger.error('Failed to stop recording', { error });
      throw error;
    }
  }

  /**
   * Handle recording completion after the backend becomes inactive.
   * Run optional AI proofreading, then inject proofread text or fall back to the raw transcription.
   */
  private static async handleRecordingInactive(sessionId: string): Promise<void> {
    // Cancellation intentionally skips all completion side effects.
    if (this.isCancelled) {
      this.isCancelled = false;
      return;
    }

    // Play the optional recording-end sound.
    if (this.configStore.play_sound_effects) {
      miscCommands.playSoundEffect('DictationStop').catch(err => {
        logger.warn('Failed to play recording-end sound', { error: err });
      });
    }

    const aiCorrectionConfig = this.configStore.aiCorrection;
    // Preserve the final text selected for injection.
    let textToInject: string | null = null;
    const sessionItem = this.recordingStore.recordingItems.find(item => item.id === sessionId);
    const resultText = this.recordingStore.formatRecordingResult(sessionItem?.result);

    // Resolve whether the active mode enables AI proofreading.
    const currentIndicatorType = this.recordingStore.currentIndicatorType;
    const isAICorrectionEnabled =
      currentIndicatorType === RecordingIndicatorType.PushToTalk
        ? aiCorrectionConfig?.enabledForPushTalk
        : currentIndicatorType === RecordingIndicatorType.ToggleToTalk
          ? aiCorrectionConfig?.enabledForToggleTalk
          : false;

    // Proofread only non-empty transcription when the mode enables it.
    if (isAICorrectionEnabled && resultText) {
      try {
        // Enter the proofreading state.
        await this.recordingStore.setState(RecordingState.AICorrection);

        // Publish initial progress.
        this.recordingStore.setAICorrectionProgress({
          progress: 0,
          status: 'correcting',
        });

        logger.info('Starting AI proofreading', { textLength: resultText.length });

        // Load provider SDKs lazily because proofreading is optional and should not increase startup parsing cost.
        const { LLMService } = await import('./llm');
        const correctedText = await LLMService.correctText(resultText, aiCorrectionConfig, {
          // Forward streaming progress.
          onUpdate: (_content: string, progress: number) => {
            this.recordingStore.setAICorrectionProgress({
              progress,
              status: 'correcting',
            });
          },
          // Publish successful completion.
          onComplete: (fullText: string) => {
            logger.info('AI proofreading completed', { textLength: fullText.length });
            // Publish 100% only after completion.
            this.recordingStore.setAICorrectionProgress({
              progress: 100,
              status: 'completed',
            });
          },
          // Record streaming callback failures.
          onError: (error: Error) => {
            logger.error('AI proofreading stream callback failed', { error });
            this.recordingStore.setAICorrectionProgress({
              progress: 0,
              status: 'error',
              errorMessage: error.message,
            });
          },
        });

        // Prefer proofread content after success.
        if (correctedText) {
          textToInject = correctedText;
          await this.recordingStore.updateRecordingAiContent(sessionId, correctedText);
        }
      } catch (error) {
        logger.error('AI proofreading failed; falling back to raw transcription', { error });
        // Publish a diagnosable error state.
        this.recordingStore.setAICorrectionProgress({
          progress: 0,
          status: 'error',
          errorMessage: getErrorMessage(error, 'Proofreading failed'),
        });
        // Fall back to raw recognition output.
        textToInject = resultText;
      } finally {
        // Briefly keep the indicator visible so the user can see the final state.
        await new Promise(resolve => setTimeout(resolve, 500));
      }
    } else {
      // Use raw transcription when proofreading is disabled.
      textToInject = resultText;
    }

    // Clear progress for the next session.
    this.recordingStore.setAICorrectionProgress(null);
    // Restore idle state.
    await this.recordingStore.setState(RecordingState.Idle);
    // Hide the indicator.
    await windowsCommands.windowHide({ type: 'indicator' });

    // Inject only after recognition has completed and when automatic injection is enabled.
    if (textToInject && this.configStore.auto_inject_text) {
      await this.injectText(textToInject);
    }
  }

  /**
   * Inject text into the active application.
   * @param text Text to inject.
   */
  private static async injectText(text: string): Promise<void> {
    if (!text || text.trim().length === 0) {
      return;
    }

    logger.info('Injecting dictated text', { textLength: text.length });
    try {
      await textinjectCommands.typeText(text);
      logger.info('Dictated text injection completed');
    } catch (error) {
      logger.error('Failed to inject dictated text', { error });
      let copied = false;
      await Helper.copyToClipboard(text, {
        copiedCallback: () => {
          copied = true;
        },
      });
      const { t } = useI18n();
      ToastUtils.warning(t(copied ? 'common.textInjectionFailedCopied' : 'common.textInjectionFailed').value, {
        action: {
          label: t('common.openSettings').value,
          onClick: () => {
            void this.permissionStore.openAccessibilitySettings();
          },
        },
      });
    }
  }

  /**
   * Register recording event listeners.
   */
  private static async setupEventListeners(): Promise<void> {
    try {
      if (!this.didListenEvents) {
        this.eventUnlisteners.push(
          await listen(RecordingEventStopRecording, () => {
            void this.stopRecording().catch(error => logger.error('Failed to handle recording-stop event', { error }));
          })
        );

        this.eventUnlisteners.push(
          await listen(RecordingEventCancelRecording, () => {
            void this.cancelRecording().catch(error =>
              logger.error('Failed to handle recording-cancel event', { error })
            );
          })
        );

        // The indicator requests current state after mounting.
        this.eventUnlisteners.push(
          await listen(RecordingEventRequestSync, () => {
            // Reply with the current state.
            this.recordingStore.emitStateChange();
            this.recordingStore.emitDurationChange();
          })
        );

        this.eventUnlisteners.push(
          await listenerEvents.sessionEvent.listen(async (event: Event<ListenerSessionEvent>) => {
            const currentState = this.recordingStore.recordingState;

            switch (event.payload?.type) {
              case 'inactive':
                if (!isCurrentRecordingSession(this.activeSessionId, event.payload.session_id)) {
                  logger.warn('Ignoring recording-end event from a non-current session', {
                    hasActiveSession: this.activeSessionId !== null,
                  });
                  break;
                }
                // Run completion and optional proofreading.
                if (!this.finalizationPromise) {
                  const finalization = this.handleRecordingInactive(event.payload.session_id);
                  this.finalizationPromise = finalization;
                  try {
                    await finalization;
                  } finally {
                    if (this.finalizationPromise === finalization) {
                      this.finalizationPromise = null;
                      this.activeSessionId = null;
                    }
                  }
                }
                break;
              case 'running_active':
                if (!isCurrentRecordingSession(this.activeSessionId, event.payload.session_id)) break;
                await this.recordingStore.setState(RecordingState.Recording);
                break;
              case 'running_paused':
                if (!isCurrentRecordingSession(this.activeSessionId, event.payload.session_id)) break;
                // Pause only from Recording.
                if (currentState === RecordingState.Recording) {
                  await this.recordingStore.setState(RecordingState.RecordingPaused);
                }
                break;
              case 'recognition_result':
                if (!isCurrentRecordingSession(this.activeSessionId, event.payload.session_id)) break;
                this.recordingStore.updateCurrentRecordingItemSegments(event.payload?.words);
                break;
              case 'audio_amplitude':
                this.recordingStore.setAudioAmplitude(event.payload as RecordingAudioAmplitude);
                break;
              case 'engine_loading':
                // Enter EngineLoading only from Idle or EngineError.
                await this.recordingStore.setState(RecordingState.EngineLoading);
                break;
              case 'engine_ready':
                // Enter EngineReady only from EngineLoading; a late engine_ready must not overwrite Recording.
                await this.recordingStore.setState(RecordingState.EngineReady);

                break;
              case 'engine_error':
                logger.error('Speech-recognition engine failed', { payload: event.payload });
                // Enter EngineError only from EngineLoading or EngineReady.
                await this.recordingStore.setState(RecordingState.EngineError);

                break;
              case 'stopping':
                if (!isCurrentRecordingSession(this.activeSessionId, event.payload.session_id)) break;
                // Enter Stopping only from Recording or RecordingPaused.
                if (currentState === RecordingState.Recording || currentState === RecordingState.RecordingPaused) {
                  await this.recordingStore.setState(RecordingState.Stopping);
                }
                break;
              default:
                // ListenerSessionEvent is a closed union. This branch means the backend added an unsupported event.
                logger.warn('Received an unsupported recording-session event');
                break;
            }
          })
        );
        this.didListenEvents = true;
      }
    } catch (error) {
      logger.error('Failed to register recording event listeners', { error });
      throw error;
    }
  }

  /**
   * Release every event listener registered by the recording service.
   *
   * The root component rarely unmounts in production, but hot reload and window reconstruction do. Explicit cleanup
   * prevents duplicate handling of data-changing events such as inactive and recognition_result.
   */
  static destroy(): void {
    for (const unlisten of this.eventUnlisteners.splice(0)) {
      unlisten();
    }
    this.didListenEvents = false;
    this.activeSessionId = null;
    this.finalizationPromise = null;
  }
}
