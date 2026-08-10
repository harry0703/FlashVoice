import { RecordingService } from './recording';
import { commands as keyhookCommands, events as keyhookEvents } from '@tauri-keyhook';
import { useConfigStore } from '@/stores/config';
import { useAppInfoStore } from '@/stores/appinfo';
import { usePermissionStore } from '@/stores/permission';
import { HotkeyUtils } from '@/lib/utils/hotkey';
import { RecordingIndicatorType, type ShortcutConfig } from '@/lib/models';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('ShortcutService');

/**
 * Global shortcut service that maps keyboard events to recording actions.
 * The frontend state machine owns matching behavior and no longer depends on a backend block list.
 */
export class ShortcutService {
  // Recording and listener state.
  private static isPushTalkActive = false; // Push-to-talk recording is active.
  private static isToggleTalkActive = false; // Toggle-to-talk recording is active.
  private static isPaused = false; // Shortcut handling is paused while settings are edited.
  private static isMac = false;
  private static isInitialized = false; // Initialization completed successfully.

  // Physical-key state machine.
  private static pressedKeys = new Set<string>(); // Keys currently held down.

  // Edge-trigger state prevents repeated toggle actions while keys remain held.
  private static toggleTalkLastMatch = false;

  // Serialize asynchronous transitions to handle rapid press-and-release sequences without races.
  private static pushTalkStartingPromise: Promise<void> | null = null;
  private static pushTalkStoppingPromise: Promise<void> | null = null;
  private static pushTalkPendingStop = false;
  private static pushTalkPendingStart = false;
  private static toggleTalkOperationPromise: Promise<void> | null = null;

  // Active shortcut configuration.
  private static pushTalkConfig: ShortcutConfig = {
    keys: [],
    block: true,
  };

  private static toggleTalkConfig: ShortcutConfig = {
    keys: [],
    block: true,
  };

  private static unlistenKeyhook: (() => void) | null = null;

  /**
   * Return whether accessibility permission allows shortcut initialization.
   */
  static async checkPermission(): Promise<boolean> {
    const permissionStore = usePermissionStore();
    return permissionStore.hasAccessibilityPermission;
  }

  /**
   * Initialize global shortcut handling without prompting for accessibility permission.
   * @param forceCheck Recheck permission even when the service is already initialized.
   * @returns Whether initialization succeeded.
   */
  static async init(forceCheck = false): Promise<boolean> {
    // Reuse a healthy service unless the caller explicitly requests another permission check.
    if (this.isInitialized && !forceCheck) {
      return true;
    }

    try {
      // Resolve platform-specific behavior.
      const appInfo = useAppInfoStore();
      this.isMac = appInfo.isMac;

      // Check accessibility permission without opening a system prompt.
      const permissionStore = usePermissionStore();
      if (!permissionStore.hasAccessibilityPermission) {
        logger.info('Shortcut service not started because accessibility permission is unavailable');
        return false;
      }

      // Load persisted shortcut configuration.
      this.loadConfigFromStore();

      // Start the native key hook.
      await keyhookCommands.startListen();

      // Subscribe to native keyboard events.
      await this.setupEventListeners();

      this.isInitialized = true;
      // Do not log shortcut values: they add little diagnostic value and reveal user preferences.
      logger.info('Shortcut service initialized');
      return true;
    } catch (error) {
      logger.error('Failed to initialize shortcut service', { error });
      return false;
    }
  }

  /**
   * Return whether the service is initialized.
   */
  static getInitialized(): boolean {
    return this.isInitialized;
  }

  /**
   * Load shortcut configuration from the config store.
   */
  private static loadConfigFromStore(): void {
    const configStore = useConfigStore();
    if (configStore.shortcuts?.pushTalk) {
      this.pushTalkConfig = { ...configStore.shortcuts.pushTalk };
    }
    if (configStore.shortcuts?.toggleTalk) {
      this.toggleTalkConfig = { ...configStore.shortcuts.toggleTalk };
    }
  }

  private static async setupEventListeners() {
    // Subscribe to keyboard events.
    if (!this.unlistenKeyhook) {
      const unlisten = await keyhookEvents.keyEventPayload.listen(event => {
        this.handleKeyEvent(event.payload);
      });
      this.unlistenKeyhook = unlisten;
    }
  }

  /**
   * Process one physical key event.
   */
  private static handleKeyEvent(payload: { keycode: string; rawCode: number; eventType: string }) {
    if (this.isPaused) return;

    const { keycode, rawCode, eventType } = payload;

    // Normalize the native key name.
    let mappedKey = HotkeyUtils.mapRawToName(rawCode, this.isMac);
    if (!mappedKey) {
      if (keycode && keycode !== 'Other' && keycode !== 'Unknown') {
        mappedKey = keycode;
      } else {
        return; // Ignore unknown keys.
      }
    }

    // Update the physical-key state.
    if (eventType === 'down') {
      this.pressedKeys.add(mappedKey);
    } else if (eventType === 'up') {
      this.pressedKeys.delete(mappedKey);
    }
    // Evaluate both shortcut state machines.
    this.checkTriggers();
  }

  /**
   * Evaluate shortcut transitions after a key event.
   */
  private static checkTriggers() {
    // 1. Evaluate push-to-talk.
    const pressTalkKeys = this.pushTalkConfig.keys;

    if (pressTalkKeys.length > 0) {
      // A full match requires every configured key to be held.
      const isAllPressed = pressTalkKeys.every(k => this.pressedKeys.has(k));
      // A partial match means at least one configured key remains held.
      const isAnyPressed = pressTalkKeys.some(k => this.pressedKeys.has(k));

      if (!this.isPushTalkActive) {
        // Start when all keys become pressed.
        if (isAllPressed) {
          this.startPressToTalk();
        }
      } else {
        // Keep recording while any configured key is held; stop only after all are released.
        if (!isAnyPressed) {
          this.stopPressToTalk();
        }
      }
    }

    // 2. Evaluate toggle-to-talk.
    const toggleTalkKeys = this.toggleTalkConfig.keys;
    if (toggleTalkKeys.length > 0) {
      const isAllPressed = toggleTalkKeys.every(k => this.pressedKeys.has(k));

      // Trigger only on the rising edge from no match to a full match.
      if (isAllPressed && !this.toggleTalkLastMatch) {
        this.toggleTalk();
      }

      this.toggleTalkLastMatch = isAllPressed;
    }
  }

  /**
   * Return whether any push-to-talk key is currently held.
   */
  private static isPressTalkKeysPressed(): boolean {
    const pressTalkKeys = this.pushTalkConfig.keys;
    if (pressTalkKeys.length === 0) return false;
    return pressTalkKeys.every(k => this.pressedKeys.has(k));
  }

  private static async startPressToTalk() {
    // Ignore duplicate starts while recording is active.
    if (this.isPushTalkActive) return;

    // Ignore duplicate requests while startup is already running.
    if (this.pushTalkStartingPromise) {
      return;
    }

    // Queue a new start when a previous stop is still running.
    if (this.pushTalkStoppingPromise) {
      this.pushTalkPendingStart = true;
      return;
    }

    this.isPushTalkActive = true;
    this.pushTalkPendingStop = false;
    this.pushTalkPendingStart = false;
    // Store the promise so rapid key transitions can join the same startup operation.
    this.pushTalkStartingPromise = (async () => {
      try {
        await RecordingService.startRecording({
          indicatorType: RecordingIndicatorType.PushToTalk,
        });
      } catch (error) {
        logger.error('Failed to start push-to-talk recording', { error });
        // Restore idle state after a failed start.
        this.isPushTalkActive = false;
        this.pushTalkPendingStop = false;
      }
    })();

    try {
      await this.pushTalkStartingPromise;
    } finally {
      this.pushTalkStartingPromise = null;

      // Stop immediately after startup if a release arrived while startup was pending.
      if (this.pushTalkPendingStop || !this.isPressTalkKeysPressed()) {
        this.pushTalkPendingStop = false;
        await this.doStopPressToTalk();
      }
    }
  }

  /**
   * Execute the serialized push-to-talk stop operation.
   */
  private static async doStopPressToTalk() {
    if (!this.isPushTalkActive) return;

    // Join the existing stop operation.
    if (this.pushTalkStoppingPromise) {
      return;
    }

    this.isPushTalkActive = false;
    this.pushTalkPendingStart = false;
    // Store the promise so concurrent stop requests share one backend transition.
    this.pushTalkStoppingPromise = (async () => {
      try {
        await RecordingService.stopRecording();
      } catch (error) {
        logger.error('Failed to stop push-to-talk recording', { error });
      }
    })();

    try {
      await this.pushTalkStoppingPromise;
    } finally {
      this.pushTalkStoppingPromise = null;

      // Restart only when the shortcut is still held after stopping.
      if (this.pushTalkPendingStart && this.isPressTalkKeysPressed()) {
        this.pushTalkPendingStart = false;
        await this.startPressToTalk();
      } else {
        this.pushTalkPendingStart = false;
      }
    }
  }

  private static async stopPressToTalk() {
    // Queue the stop when startup has not completed.
    if (this.pushTalkStartingPromise) {
      this.pushTalkPendingStop = true;
      return;
    }

    // Ignore duplicate stop requests.
    if (this.pushTalkStoppingPromise) {
      return;
    }

    // Otherwise stop immediately.
    await this.doStopPressToTalk();
  }

  private static async toggleTalk() {
    // Ignore another edge while a toggle operation is running to prevent rapid-key races.
    if (this.toggleTalkOperationPromise) {
      return;
    }

    this.toggleTalkOperationPromise = (async () => {
      try {
        if (!this.isToggleTalkActive) {
          this.isToggleTalkActive = true;

          await RecordingService.startRecording({
            indicatorType: RecordingIndicatorType.ToggleToTalk,
          });
        } else {
          this.isToggleTalkActive = false;

          // RecordingService injects text after receiving the inactive event.
          await RecordingService.stopRecording();
        }
      } catch (error) {
        logger.error('Failed to toggle recording state', { error });
        // Reset state after an unsuccessful transition.
        this.isToggleTalkActive = false;
      }
    })();

    try {
      await this.toggleTalkOperationPromise;
    } finally {
      this.toggleTalkOperationPromise = null;
    }
  }

  // --- Public API for UI ---

  /**
   * Update the push-to-talk shortcut immediately.
   */
  static async updatePressTalkKeys(keys: string[], block: boolean = true): Promise<void> {
    this.pushTalkConfig = { keys, block };
    // Persist through the reactive store.
    const configStore = useConfigStore();
    configStore.shortcuts.pushTalk = { keys, block };
    // No Rust notification is required; the frontend reads this configuration directly.
  }

  /**
   * Update the toggle-to-talk shortcut immediately.
   */
  static async updateToggleTalkKeys(keys: string[], block: boolean = true): Promise<void> {
    this.toggleTalkConfig = { keys, block };
    // Persist through the reactive store.
    const configStore = useConfigStore();
    configStore.shortcuts.toggleTalk = { keys, block };
  }

  /**
   * Pause or resume shortcut handling while settings are edited.
   */
  static setPaused(paused: boolean) {
    this.isPaused = paused;
    // Clear physical-key state when pausing so stale presses cannot trigger later.
    if (paused) {
      this.pressedKeys.clear();
      // Stopping push-to-talk is safer than keeping a hold-based recording active while its shortcut changes.
      if (this.isPushTalkActive) this.stopPressToTalk();
      // Toggle-to-talk remains active until the user stops it explicitly.
    }
  }

  static getShortcuts() {
    return {
      pressTalk: this.pushTalkConfig.keys,
      toggleTalk: this.toggleTalkConfig.keys,
    };
  }

  /**
   * Reset shortcut recording state after the UI stops or cancels a recording.
   */
  static resetRecordingState(): void {
    this.isPushTalkActive = false;
    this.isToggleTalkActive = false;
    this.pushTalkPendingStop = false;
    this.pushTalkPendingStart = false;
  }

  /**
   * Stop the shortcut service after permission is revoked, including the native hook and local state.
   */
  static async stop(): Promise<void> {
    if (!this.isInitialized) return;

    try {
      // Remove event subscriptions.
      if (this.unlistenKeyhook) {
        this.unlistenKeyhook();
        this.unlistenKeyhook = null;
      }

      // Stop the native key hook.
      await keyhookCommands.stopListen();

      // Reset all state.
      this.pressedKeys.clear();
      this.isPushTalkActive = false;
      this.isToggleTalkActive = false;
      this.isInitialized = false;

      logger.info('Shortcut service stopped');
    } catch (error) {
      logger.error('Failed to stop shortcut service', { error });
    }
  }

  static destroy() {
    if (this.unlistenKeyhook) {
      this.unlistenKeyhook();
      this.unlistenKeyhook = null;
    }
    // Stop the native hook even if normal service teardown was skipped.
    void keyhookCommands
      .stopListen()
      .catch(error => logger.error('Failed to stop shortcut listener during teardown', { error }));
    this.isInitialized = false;
  }
}
