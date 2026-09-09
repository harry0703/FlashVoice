import { defineStore } from 'pinia';
import { watch } from 'vue';
import { type SessionConfig } from '@tauri-listener';
import { FileUtils } from '@/lib/utils';
import {
  type ShortcutsConfig,
  type AICorrectionConfig,
  createDefaultAICorrectionConfig,
  type ShortcutItem,
  ShortcutType,
  SttModels,
  RecordingEventShowLiveTextChanged,
} from '@/lib/models';
import { I18nService } from '@/lib/i18n/service';
import { type SupportedLocale, parseOsLocale } from '@/lib/i18n/types';
import { useAppInfoStore } from './appinfo';
import { emit } from '@tauri-apps/api/event';
import { normalizeConfigPatch } from '@/lib/persistence/validation';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('ConfigStore');

export const useConfigStore = defineStore('config', {
  state: (): SessionConfig & {
    isInitialized: boolean;
    shortcuts: ShortcutsConfig;
    aiCorrection: AICorrectionConfig;
    show_in_dock: boolean;
    ui_locale?: SupportedLocale;
    color_theme: string; // Active color-theme identifier.
    show_live_text: boolean; // Whether the indicator displays live captions.
    play_sound_effects: boolean; // Whether recording start and stop sounds are enabled.
    auto_inject_text: boolean; // Whether completed dictation is injected into the active application.
  } => ({
    record_mic: true,
    record_system: false,
    language: 'auto',
    keywords: [],
    model_filename: '',
    save_audio: true,
    show_in_dock: true,
    ui_locale: undefined, // Follow the operating-system locale.
    color_theme: 'default',
    show_live_text: false,
    play_sound_effects: true,
    auto_inject_text: true,
    shortcuts: {
      pushTalk: {
        keys: [],
        block: true,
      },
      toggleTalk: {
        keys: [],
        block: true,
      },
    },
    // Every Pinia instance owns an isolated object so API keys, models, and prompts cannot contaminate defaults.
    aiCorrection: createDefaultAICorrectionConfig(),
    isInitialized: false,
  }),

  getters: {
    /**
     * Build shortcut presentation data. Text fields are i18n keys and must be translated by the component.
     */
    shortcutItems(state): ShortcutItem[] {
      return [
        {
          id: ShortcutType.PushToTalk,
          name: 'shortcuts.pushToTalkName',
          description: 'shortcuts.pushToTalkDesc',
          usageTip: 'shortcuts.pushToTalkUsageTip',
          keys: state.shortcuts.pushTalk.keys,
          editable: true,
        },
        {
          id: ShortcutType.ToggleToTalk,
          name: 'shortcuts.toggleToTalkName',
          description: 'shortcuts.toggleToTalkDesc',
          usageTip: 'shortcuts.toggleToTalkUsageTip',
          keys: state.shortcuts.toggleTalk.keys,
          editable: true,
        },
      ];
    },
  },

  actions: {
    // Load persisted configuration.
    async loadConfiguration(): Promise<boolean> {
      const filePath = FileUtils.configFile;
      const content = normalizeConfigPatch(await FileUtils.readJsonFile(filePath));
      if (content) {
        this.$patch(content);
        return true;
      }
      return false;
    },
    // Save current configuration.
    async saveConfiguration(): Promise<void> {
      const filePath = FileUtils.configFile;
      /**
       remove the following fields:
         "isInitialized": true,
       */
      const { isInitialized, ...rest } = this.$state;
      await FileUtils.writeJsonFile(filePath, rest);
    },
    // Validate the selected model file.
    async checkModelValidity(): Promise<boolean> {
      // Reject model identifiers outside the supported metadata list.
      const model = SttModels.find(m => m.filename === this.model_filename);
      if (!model) {
        logger.warn('Configured model is not supported', { modelFilename: this.model_filename });
        this.model_filename = '';
        return false;
      }

      if (!(await FileUtils.modelExists(model.filename))) {
        logger.warn('Configured model file does not exist', { modelFilename: model.filename });
        this.model_filename = '';
        return false;
      }

      try {
        // Verify the exact expected size before loading.
        const size = await FileUtils.getModelSize(model.filename);
        if (size !== model.size) {
          logger.error('Model file size mismatch', {
            modelFilename: model.filename,
            actualSize: size,
            expectedSize: model.size,
          });
          this.model_filename = '';
          return false;
        }
      } catch (error) {
        // Metadata permission failure does not prove corruption. Preserve the selection and let the Rust loader report
        // the final result instead of treating an unavailable stat as a zero-byte model.
        logger.warn('Could not validate model size; preserving current selection', {
          error,
          modelFilename: model.filename,
        });
      }
      return true;
    },
    // Initialize configuration and locale state.
    async init(): Promise<void> {
      if (this.isInitialized) return;
      try {
        const v = await this.loadConfiguration();
        // Apply first-run defaults when no persisted configuration exists.
        if (!v) {
          // Initialize platform shortcuts.
          const appInfoStore = useAppInfoStore();
          if (appInfoStore.isMac) {
            this.shortcuts.pushTalk.keys.push('Fn');
            this.shortcuts.toggleTalk.keys.push('RightCmd');
          }
          if (appInfoStore.isWindows) {
            this.shortcuts.pushTalk.keys.push('LeftCtrl');
            this.shortcuts.pushTalk.keys.push('LeftWindows');
            this.shortcuts.toggleTalk.keys.push('RightAlt');
          }
          if (appInfoStore.isLinux) {
            this.shortcuts.pushTalk.keys.push('LeftCtrl', 'LeftShift', 'Space');
            this.shortcuts.toggleTalk.keys.push('LeftAlt', 'Space');
          }
          const uiLanguage = parseOsLocale(appInfoStore.os_locale);
          // Initialize the interface locale.
          this.ui_locale = uiLanguage;

          // Automatic detection is safer than coupling spoken language to the interface locale. A user may keep
          // macOS and FlashVoice in English while dictating in another language.
          this.language = 'auto';
        }
        await this.initI18n();
        await this.checkModelValidity();

        this.isInitialized = true;
        this.setupWatchers();
      } catch (error) {
        // Leave initialization retryable; setting true early would preserve a partially initialized store.
        this.isInitialized = false;
        logger.error('Failed to initialize configuration', { error });
        throw error;
      }
    },

    // Register reactive persistence and synchronization watchers.
    setupWatchers(): void {
      watch(
        [
          () => this.shortcuts,
          () => this.aiCorrection,
          () => this.record_mic,
          () => this.record_system,
          () => this.language,
          () => this.keywords,
          () => this.model_filename,
          () => this.save_audio,
          () => this.show_in_dock,
          () => this.ui_locale,
          () => this.color_theme,
          () => this.show_live_text,
          () => this.play_sound_effects,
          () => this.auto_inject_text,
        ],
        () => {
          if (this.isInitialized) {
            // FileUtils serializes atomic writes per path. Submit one save per change and record asynchronous failure.
            void this.saveConfiguration().catch(error => {
              logger.error('Failed to save configuration', { error });
            });
          }
        },
        { deep: true }
      );

      // Synchronize live-caption changes to the indicator window.
      watch(
        () => this.show_live_text,
        newValue => {
          void emit(RecordingEventShowLiveTextChanged, newValue).catch(error => {
            logger.error('Failed to synchronize live-caption setting', { error });
          });
        }
      );

      // Apply locale changes immediately.
      watch(
        () => this.ui_locale,
        newLocale => {
          const actualLocale = this.resolveLocale(newLocale);
          I18nService.setLocale(actualLocale);
        }
      );
    },

    /**
     * Resolve the effective locale, using the operating-system locale when no override exists.
     */
    resolveLocale(locale?: SupportedLocale): SupportedLocale {
      if (!locale) {
        const appInfoStore = useAppInfoStore();
        return parseOsLocale(appInfoStore.os_locale);
      }
      return locale;
    },

    // Initialize i18n.
    async initI18n(): Promise<void> {
      const actualLocale = this.resolveLocale(this.ui_locale);
      await I18nService.init(actualLocale);
    },

    // Set the interface locale.
    setUILocale(locale: SupportedLocale): void {
      this.ui_locale = locale;
    },
  },
});
