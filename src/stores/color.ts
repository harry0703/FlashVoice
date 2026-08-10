import { defineStore } from 'pinia';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('ColorThemeStore');

// Theme metadata.
export interface ColorTheme {
  id: string;
  name: string;
  description: string;
  // Preview colors used by the settings UI.
  previewColors: {
    primary: string;
    secondary: string;
    accent: string;
  };
}

// Available themes.
export const COLOR_THEMES: ColorTheme[] = [
  {
    id: 'default',
    name: 'settings.colorTheme.themes.default',
    description: 'settings.colorTheme.themes.defaultDesc',
    previewColors: {
      primary: '#171717',
      secondary: '#f5f5f5',
      accent: '#f5f5f5',
    },
  },
  {
    id: 'amethyst-haze',
    name: 'settings.colorTheme.themes.amethystHaze',
    description: 'settings.colorTheme.themes.amethystHazeDesc',
    previewColors: {
      primary: '#8a79ab',
      secondary: '#dfd9ec',
      accent: '#e6a5b8',
    },
  },
  {
    id: 'amber-minimal',
    name: 'settings.colorTheme.themes.amberMinimal',
    description: 'settings.colorTheme.themes.amberMinimalDesc',
    previewColors: {
      primary: '#f59e0b',
      secondary: '#f3f4f6',
      accent: '#fffbeb',
    },
  },
  {
    id: 'bubblegum',
    name: 'settings.colorTheme.themes.bubblegum',
    description: 'settings.colorTheme.themes.bubblegumDesc',
    previewColors: {
      primary: '#d04f99',
      secondary: '#8acfd1',
      accent: '#fbe2a7',
    },
  },
  {
    id: 'claude',
    name: 'settings.colorTheme.themes.claude',
    description: 'settings.colorTheme.themes.claudeDesc',
    previewColors: {
      primary: '#c96442',
      secondary: '#e9e6dc',
      accent: '#e9e6dc',
    },
  },
  {
    id: 'claymorphism',
    name: 'settings.colorTheme.themes.claymorphism',
    description: 'settings.colorTheme.themes.claymorphismDesc',
    previewColors: {
      primary: '#6366f1',
      secondary: '#d6d3d1',
      accent: '#f3e5f5',
    },
  },
  {
    id: 'elegant-luxury',
    name: 'settings.colorTheme.themes.elegantLuxury',
    description: 'settings.colorTheme.themes.elegantLuxuryDesc',
    previewColors: {
      primary: '#9b2c2c',
      secondary: '#fdf2d6',
      accent: '#fef3c7',
    },
  },
  {
    id: 'nature',
    name: 'settings.colorTheme.themes.nature',
    description: 'settings.colorTheme.themes.natureDesc',
    previewColors: {
      primary: '#2e7d32',
      secondary: '#e8f5e9',
      accent: '#c8e6c9',
    },
  },
];

// Identifier for the injected theme style element.
const THEME_STYLE_ID = 'color-theme-style';

export const useColorStore = defineStore('color', {
  state: () => ({
    isInitialized: false,
    currentThemeId: 'default',
    themeCache: new Map<string, string>(),
  }),

  getters: {
    // Return all available themes.
    themes: () => COLOR_THEMES,

    // Return current theme metadata.
    currentTheme: state => COLOR_THEMES.find(t => t.id === state.currentThemeId),
  },

  actions: {
    /**
     * Initialize the selected color theme.
     */
    async init(themeId: string): Promise<void> {
      if (this.isInitialized) return;

      await this.applyTheme(themeId);
      this.isInitialized = true;
    },

    /**
     * Load and apply a theme by identifier.
     */
    async applyTheme(themeId: string): Promise<void> {
      // Reject unknown theme identifiers.
      const theme = COLOR_THEMES.find(t => t.id === themeId);
      if (!theme) {
        logger.warn('Unknown color theme; using the default theme', { themeId });
        themeId = 'default';
      }

      try {
        // Load theme CSS.
        const cssContent = await this.loadThemeCSS(themeId);

        // Apply theme styles.
        this.applyThemeStyles(cssContent);
        this.currentThemeId = themeId;
      } catch (error) {
        logger.error('Failed to apply color theme', { error, themeId });
        // Fall back to the default theme after a custom-theme failure.
        if (themeId !== 'default') {
          await this.applyTheme('default');
        }
      }
    },

    /**
     * Set a theme from external callers.
     */
    async setTheme(themeId: string): Promise<void> {
      await this.applyTheme(themeId);
    },

    /**
     * Load and cache theme CSS.
     */
    async loadThemeCSS(themeId: string): Promise<string> {
      // Reuse cached CSS.
      if (this.themeCache.has(themeId)) {
        return this.themeCache.get(themeId)!;
      }

      // Import theme CSS on demand.
      const themeModule = await import(`@/assets/themes/${themeId}.css?raw`);
      const cssContent = themeModule.default;

      // Cache the resolved CSS.
      this.themeCache.set(themeId, cssContent);

      return cssContent;
    },

    /**
     * Inject theme styles into the document.
     */
    applyThemeStyles(cssContent: string): void {
      // Remove the previous injected theme.
      const existingStyle = document.getElementById(THEME_STYLE_ID);
      if (existingStyle) {
        existingStyle.remove();
      }

      // Retain only :root and .dark variable declarations.
      const variablesCSS = this.extractCSSVariables(cssContent);

      // Create the replacement style element.
      const styleElement = document.createElement('style');
      styleElement.id = THEME_STYLE_ID;
      styleElement.textContent = variablesCSS;

      // Append last so theme variables override defaults.
      document.head.appendChild(styleElement);
    },

    /**
     * Extract :root and .dark variable blocks from complete theme CSS.
     */
    extractCSSVariables(cssContent: string): string {
      // Match both supported variable scopes.
      const rootMatch = cssContent.match(/:root\s*\{([^}]+)\}/);
      const darkMatch = cssContent.match(/\.dark\s*\{([^}]+)\}/);

      let result = '';

      if (rootMatch) {
        result += `:root {\n${rootMatch[1]}\n}\n`;
      }

      if (darkMatch) {
        result += `.dark {\n${darkMatch[1]}\n}\n`;
      }

      return result;
    },
  },
});
