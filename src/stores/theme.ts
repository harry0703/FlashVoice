import { defineStore } from 'pinia';
import { useColorMode, type BasicColorSchema } from '@vueuse/core';

const THEME_PREFERENCE_KEY = 'theme-preference';

export const useThemeStore = defineStore('theme', {
  state: () => ({
    isInitialized: false,
    userThemePreference: (function () {
      const saved = localStorage.getItem(THEME_PREFERENCE_KEY);
      return (saved as BasicColorSchema) || 'auto';
    })(),
  }),

  getters: {
    // Access VueUse color mode.
    colorMode: () => useColorMode(),
  },

  actions: {
    // Initialize theme state.
    async init(): Promise<void> {
      if (this.isInitialized) return;

      const savedPreference = this.userThemePreference;
      this.colorMode.value = savedPreference;
      this.isInitialized = true;
    },

    // Apply a theme mode.
    setTheme(theme: BasicColorSchema): void {
      this.userThemePreference = theme;
      localStorage.setItem(THEME_PREFERENCE_KEY, theme);
      this.colorMode.value = theme;
    },
  },
});
