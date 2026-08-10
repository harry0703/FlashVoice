export const I18nEventLocaleChanged = 'i18n:locale-changed';
// Internationalization types and locale metadata.
export interface I18nLocaleMessages {
  [key: string]: string | I18nLocaleMessages;
}

export interface I18nMessages {
  [locale: string]: I18nLocaleMessages;
}

// Supported locales: Simplified Chinese, Traditional Chinese, English, and Japanese.
export type SupportedLocale = 'zh' | 'tw' | 'en' | 'ja';

export const SUPPORTED_LOCALES: SupportedLocale[] = ['zh', 'tw', 'en', 'ja'];

// Use English as the open-source default when system detection fails.
export const DEFAULT_LOCALE: SupportedLocale = 'en';

// Native language names shown in the locale selector.
export const LOCALE_NAMES: Record<SupportedLocale, string> = {
  zh: '简体中文',
  tw: '繁體中文',
  en: 'English',
  ja: '日本語',
};

/**
 * Operating-system locale identifiers for native integrations.
 */
export const OS_LOCALES: Record<string, string> = {
  zh: 'zh-CN',
  ja: 'ja-JP',
  tw: 'zh-TW',
  en: 'en-US',
};

/**
 * Parse an operating-system locale into a supported application locale.
 */
export function parseOsLocale(osLocale: string): SupportedLocale {
  if (!osLocale) return DEFAULT_LOCALE;

  const lowerLocale = osLocale.toLowerCase();

  // Traditional Chinese variants.
  if (lowerLocale.includes('hant') || lowerLocale.includes('-tw') || lowerLocale.includes('-hk')) {
    return 'tw';
  }

  // Simplified Chinese variants.
  if (lowerLocale.startsWith('zh')) {
    return 'zh';
  }

  // Japanese.
  if (lowerLocale.startsWith('ja')) {
    return 'ja';
  }

  // English.
  if (lowerLocale.startsWith('en')) {
    return 'en';
  }

  // Preserve the product fallback for unsupported locales.
  return DEFAULT_LOCALE;
}
