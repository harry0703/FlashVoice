import { defineStore } from 'pinia';
import { commands as permCommands, type PermissionsStatus } from '@tauri-permissions';
import { useAppInfoStore } from './appinfo';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('PermissionStore');

/**
 * macOS permission state.
 */
interface PermissionState {
  /** Microphone permission. */
  microphone: boolean;
  /** System-audio permission. */
  systemAudio: boolean;
  /** Accessibility permission. */
  accessibility: boolean;
  /** Whether a permission check is running. */
  isChecking: boolean;
  /** Whether the initial permission check completed. */
  isInitialized: boolean;
  /** Whether a microphone permission request is in progress. */
  isRequestingMicrophone: boolean;
  /** Whether a system-audio permission request is in progress. */
  isRequestingSystemAudio: boolean;
  /** Whether accessibility was just granted and a restart hint should appear. */
  accessibilityJustGranted: boolean;
  /** Permission polling timer. */
  _pollingIntervalId: ReturnType<typeof setInterval> | null;
}

export const usePermissionStore = defineStore('permission', {
  state: (): PermissionState => ({
    microphone: false,
    systemAudio: false,
    accessibility: false,
    isChecking: false,
    isInitialized: false,
    isRequestingMicrophone: false,
    isRequestingSystemAudio: false,
    accessibilityJustGranted: false,
    _pollingIntervalId: null,
  }),

  getters: {
    /**
     * Whether the current platform requires these permission checks.
     */
    needsPermissionCheck(): boolean {
      const appInfo = useAppInfoStore();
      return appInfo.isMac;
    },

    /**
     * Whether accessibility permission is granted.
     */
    hasAccessibilityPermission(): boolean {
      if (!this.needsPermissionCheck) return true;
      return this.accessibility;
    },

    /**
     * Whether microphone permission is granted.
     */
    hasMicrophonePermission(): boolean {
      if (!this.needsPermissionCheck) return true;
      return this.microphone;
    },

    /**
     * Whether system-audio permission is granted.
     */
    hasSystemAudioPermission(): boolean {
      if (!this.needsPermissionCheck) return true;
      return this.systemAudio;
    },

    /**
     * Whether all required permissions are granted.
     */
    hasAllRequiredPermissions(): boolean {
      if (!this.needsPermissionCheck) return true;
      return this.microphone && this.accessibility;
    },

    /**
     * Return all permission states.
     */
    allPermissions(): PermissionsStatus {
      return {
        microphone: this.microphone,
        systemAudio: this.systemAudio,
        accessibility: this.accessibility,
      };
    },

    /**
     * Show the accessibility prompt only after the initial check to avoid startup flicker.
     */
    shouldShowAccessibilityPrompt(): boolean {
      return this.isInitialized && !this.hasAccessibilityPermission;
    },

    /**
     * Whether the microphone prompt should appear.
     */
    shouldShowMicrophonePrompt(): boolean {
      return this.isInitialized && !this.hasMicrophonePermission;
    },

    /**
     * Whether the system-audio prompt should appear.
     */
    shouldShowSystemAudioPrompt(): boolean {
      return this.isInitialized && !this.hasSystemAudioPermission;
    },
  },

  actions: {
    /**
     * Initialize permission state and start polling.
     */
    async init(): Promise<void> {
      if (this.isInitialized) return;

      await this.checkAllPermissions();
      this.isInitialized = true;

      // Poll continuously on macOS to detect both grants and revocations.
      this.startPolling();
    },

    /**
     * Refresh all permission states.
     */
    async checkAllPermissions(): Promise<PermissionsStatus> {
      const appInfo = useAppInfoStore();
      if (!appInfo.isMac) {
        this.microphone = true;
        this.systemAudio = true;
        this.accessibility = true;
        return this.allPermissions;
      }

      this.isChecking = true;
      try {
        // Preserve the previous accessibility state to detect transitions.
        const wasAccessibilityGranted = this.accessibility;

        const status = await permCommands.getAllPermissionsStatus();
        this.microphone = status.microphone;
        this.systemAudio = status.systemAudio;
        this.accessibility = status.accessibility;

        // Detect accessibility changes at runtime.
        if (this.isInitialized) {
          if (!wasAccessibilityGranted && this.accessibility) {
            // A new grant requires a restart hint.
            this.accessibilityJustGranted = true;
          } else if (wasAccessibilityGranted && !this.accessibility) {
            // A revocation clears the restart hint and restores the permission prompt.
            this.accessibilityJustGranted = false;
          }
        }

        return this.allPermissions;
      } catch (error) {
        logger.error('Failed to check system permissions', { error });
        return this.allPermissions;
      } finally {
        this.isChecking = false;
      }
    },

    /**
     * Start macOS permission polling.
     */
    startPolling(): void {
      const appInfo = useAppInfoStore();
      if (!appInfo.isMac) return;

      // Do not create duplicate polling timers.
      if (this._pollingIntervalId) return;

      this._pollingIntervalId = setInterval(() => {
        this.checkAllPermissions();
      }, 2000);
    },

    /**
     * Stop permission polling.
     */
    stopPolling(): void {
      if (this._pollingIntervalId) {
        clearInterval(this._pollingIntervalId);
        this._pollingIntervalId = null;
      }
    },

    /**
     * Request accessibility permission.
     */
    async requestAccessibilityPermission(): Promise<boolean> {
      try {
        await permCommands.requestAccessibilityPermission();
        await this.checkAllPermissions();
        return this.accessibility;
      } catch (error) {
        logger.error('Failed to request accessibility permission', { error });
        return false;
      }
    },

    /**
     * Open accessibility settings.
     */
    async openAccessibilitySettings(): Promise<void> {
      try {
        await permCommands.openAccessibilitySettings();
      } catch (error) {
        logger.error('Failed to open accessibility settings', { error });
      }
    },

    /**
     * Request microphone permission.
     */
    async requestMicrophonePermission(): Promise<boolean> {
      if (this.isRequestingMicrophone) return this.microphone;

      this.isRequestingMicrophone = true;
      try {
        await permCommands.requestMicrophonePermission();
        await this.checkAllPermissions();
        return this.microphone;
      } catch (error) {
        logger.error('Failed to request microphone permission', { error });
        return false;
      } finally {
        this.isRequestingMicrophone = false;
      }
    },

    /**
     * Open microphone settings.
     */
    async openMicrophoneSettings(): Promise<void> {
      try {
        await permCommands.openMicrophoneSettings();
      } catch (error) {
        logger.error('Failed to open microphone settings', { error });
      }
    },

    /**
     * Request system-audio permission.
     */
    async requestSystemAudioPermission(): Promise<boolean> {
      if (this.isRequestingSystemAudio) return this.systemAudio;

      this.isRequestingSystemAudio = true;
      try {
        await permCommands.requestSystemAudioPermission();
        await this.checkAllPermissions();
        return this.systemAudio;
      } catch (error) {
        logger.error('Failed to request system-audio permission', { error });
        return false;
      } finally {
        this.isRequestingSystemAudio = false;
      }
    },

    /**
     * Open system-audio settings.
     */
    async openSystemAudioSettings(): Promise<void> {
      try {
        await permCommands.openSystemAudioSettings();
      } catch (error) {
        logger.error('Failed to open system-audio settings', { error });
      }
    },

    /**
     * Clear the newly granted accessibility flag.
     */
    clearAccessibilityJustGranted(): void {
      this.accessibilityJustGranted = false;
    },

    /**
     * Dispose polling resources.
     */
    destroy(): void {
      this.stopPolling();
    },
  },
});
