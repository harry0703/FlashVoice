import { defineStore } from 'pinia';
import { UpdateService } from '@/lib/services/update';
import { WindowService } from '@/lib/services/window';
import { UIPages, SettingsTabs, type UIPage, type SettingsTab } from '@/lib/models/ui';

/**
 * Global UI state.
 */
export const useUIStore = defineStore('ui', {
  state: () => ({
    currentPage: UIPages.Home,
    /** Active settings tab. */
    settingsTab: SettingsTabs.Record as SettingsTab,
  }),
  getters: {},

  actions: {
    navigateTo(page: UIPage) {
      this.currentPage = page;
    },
    async openMainWindow() {
      await WindowService.showMainWindow();
    },
    /**
     * Open settings and optionally select a tab.
     */
    async openSettings(tab?: SettingsTab) {
      if (tab) {
        this.settingsTab = tab;
      }
      await this.openMainWindow();
      this.navigateTo(UIPages.Settings);
    },
    showAbout() {
      this.navigateTo(UIPages.About);
    },
    async checkUpdate() {
      this.navigateTo(UIPages.About);
      await UpdateService.checkForUpdate();
    },
  },
});
