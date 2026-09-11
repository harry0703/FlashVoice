import { defineStore } from 'pinia';
import { commands as miscCommands, type AppInfo } from '@tauri-misc';
import type { Update } from '@tauri-apps/plugin-updater';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('AppInfoStore');

export const useAppInfoStore = defineStore('appinfo', {
  state: (): AppInfo & {
    isInitialized: boolean;
    /** Whether an update is available. */
    hasUpdate: boolean;
    /** Update waiting to be installed. */
    pendingUpdate: Update | null;
    /** Whether the user has viewed the update notification. */
    updateBadgeSeen: boolean;
  } => ({
    name: '',
    version: '',
    description: '',
    authors: '',
    crate_name: '',
    target_arch: '',
    os_version: '',
    cpu_arch: '',
    platform: '',
    os_locale: '',
    os_timezone: '',
    isInitialized: false,
    hasUpdate: false,
    pendingUpdate: null,
    updateBadgeSeen: false,
    env: '',
  }),

  getters: {
    isMac: state => {
      return state.platform === 'macos';
    },
    isWindows: state => {
      return state.platform === 'windows';
    },
    isLinux: state => {
      return state.platform === 'linux';
    },
    hasCustomTitlebar: state => {
      return state.platform === 'windows' || state.platform === 'linux';
    },
    isDev: state => {
      return state.env === 'dev';
    },
    isProd: state => {
      return state.env === 'prod';
    },
    /** Show the update badge only for an unseen update. */
    showUpdateBadge: state => {
      return state.hasUpdate && !state.updateBadgeSeen;
    },
  },

  actions: {
    // Initialize application metadata.
    async init(): Promise<void> {
      if (this.isInitialized) return;

      try {
        const appInfo = await miscCommands.getAppInfo();
        this.$patch({
          ...appInfo,
          isInitialized: true,
        });
      } catch (error) {
        logger.error('Failed to initialize application metadata', { error });
        throw error;
      }
    },

    /**
     * Store an available update.
     */
    setUpdateInfo(update: Update | null): void {
      this.hasUpdate = !!update;
      this.pendingUpdate = update;
      // A new update must make the notification badge visible again.
      if (update) {
        this.updateBadgeSeen = false;
      }
    },

    /**
     * Mark the update notification as viewed.
     */
    markUpdateBadgeSeen(): void {
      this.updateBadgeSeen = true;
    },

    /**
     * Clear update state.
     */
    clearUpdateInfo(): void {
      this.hasUpdate = false;
      this.pendingUpdate = null;
    },
  },
});
