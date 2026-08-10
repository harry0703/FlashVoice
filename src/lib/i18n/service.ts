import { ref, reactive } from 'vue';
import type { I18nLocaleMessages, I18nMessages, SupportedLocale } from './types';
import { SUPPORTED_LOCALES, DEFAULT_LOCALE, I18nEventLocaleChanged } from './types';
import { commands as trayv2Commands } from '@tauri-trayv2';
import { emit } from '@tauri-apps/api/event';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('I18nService');

/**
 * Lightweight JSON-based internationalization service.
 */
export class I18nService {
  // Active locale.
  private static currentLocale = ref<SupportedLocale>(DEFAULT_LOCALE);

  // Message dictionaries by locale.
  private static messages = reactive<I18nMessages>({});

  // Initialization state.
  private static isInitialized = false;

  /**
   * Initialize all dictionaries and activate a locale.
   */
  static async init(locale: SupportedLocale = DEFAULT_LOCALE): Promise<void> {
    if (this.isInitialized) return;

    // Preload supported locales so switching is synchronous.
    await this.loadAllLocales();

    // Apply the initial locale without rebroadcasting during startup.
    this.setLocale(locale);

    this.isInitialized = true;
    logger.info('Internationalization service initialized', { locale });
  }

  /**
   * Load every supported locale dictionary.
   */
  private static async loadAllLocales(): Promise<void> {
    const loadPromises = SUPPORTED_LOCALES.map(async locale => {
      try {
        const module = await import(`./locales/${locale}.json`);
        this.messages[locale] = module.default;
      } catch (error) {
        logger.warn('Failed to load locale resources; using an empty dictionary', { locale, error });
        // Keep the locale available so missing keys fall back predictably.
        this.messages[locale] = {};
      }
    });

    await Promise.all(loadPromises);
  }

  /**
   * Activate a locale and optionally broadcast the change across windows.
   */
  static setLocale(locale: SupportedLocale, emitEvent: boolean = true): void {
    if (!SUPPORTED_LOCALES.includes(locale)) {
      logger.warn('Unsupported locale requested; using the default locale', { locale, fallbackLocale: DEFAULT_LOCALE });
      locale = DEFAULT_LOCALE;
    }

    this.currentLocale.value = locale;
    if (emitEvent) {
      void emit<SupportedLocale>(I18nEventLocaleChanged, locale).catch(error => {
        logger.error('Failed to broadcast locale change', { error, locale });
      });
    } else {
      // Indicator windows consume the broadcast and must not emit another one.
      return;
    }

    // Synchronize the native tray menu.

    trayv2Commands
      .setLocale(locale)
      .then(result => {
        if (result.status !== 'ok') {
          logger.warn('Failed to synchronize tray locale', { error: result.error, locale });
        }
      })
      .catch(err => {
        logger.error('Tray locale command failed', { error: err, locale });
      });
  }

  /**
   * Return the active locale.
   */
  static getCurrentLocale(): SupportedLocale {
    return this.currentLocale.value;
  }

  /**
   * Return a reactive reference to the active locale.
   */
  static getCurrentLocaleRef() {
    return this.currentLocale;
  }

  /**
   * Translate a nested key and interpolate named parameters.
   */
  static t(key: string, params?: Record<string, string | number>): string {
    const locale = this.currentLocale.value;
    const messages = this.messages[locale];

    if (!messages) {
      logger.warn('Active locale has no message dictionary', { locale, key });
    }

    // Resolve nested keys such as settings.title.
    let value = messages ? this.getNestedValue(messages, key) : undefined;

    // A damaged or incomplete locale file must not leave the interface blank. Prefer the English fallback, then
    // expose the key itself so missing resources remain visible and diagnosable during development.
    if (typeof value !== 'string' && locale !== DEFAULT_LOCALE) {
      value = this.getNestedValue(this.messages[DEFAULT_LOCALE] || {}, key);
      if (typeof value === 'string') {
        logger.warn('Translation key missing from active locale; using the default locale', {
          locale,
          fallbackLocale: DEFAULT_LOCALE,
          key,
        });
      }
    }

    if (typeof value !== 'string') {
      logger.warn('Translation key not found', { locale, key });
      return key;
    }

    // Interpolate parameters such as "Hello {name}".
    if (params) {
      return this.replaceParams(value, params);
    }

    return value;
  }

  /**
   * Resolve a nested value from a message dictionary.
   */
  private static getNestedValue(obj: I18nLocaleMessages, path: string): string | I18nLocaleMessages | undefined {
    let current: string | I18nLocaleMessages | undefined = obj;
    for (const key of path.split('.')) {
      if (!current || typeof current !== 'object' || !(key in current)) {
        return undefined;
      }
      current = current[key];
    }
    return current;
  }

  /**
   * Replace named placeholders in a translated string.
   */
  private static replaceParams(template: string, params: Record<string, string | number>): string {
    return template.replace(/\{(\w+)\}/g, (match, key) => {
      return params[key] !== undefined ? String(params[key]) : match;
    });
  }

  /**
   * Return whether a translation exists.
   */
  static hasTranslation(key: string, locale?: SupportedLocale): boolean {
    const targetLocale = locale || this.currentLocale.value;
    const messages = this.messages[targetLocale];

    if (!messages) return false;

    const value = this.getNestedValue(messages, key);
    return typeof value === 'string';
  }

  /**
   * Return every supported locale.
   */
  static getSupportedLocales(): SupportedLocale[] {
    return [...SUPPORTED_LOCALES];
  }
}
