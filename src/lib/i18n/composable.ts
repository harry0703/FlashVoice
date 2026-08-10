import { computed } from 'vue';
import { I18nService } from './service';
import type { SupportedLocale } from './types';

/**
 * Vue composable for i18n functionality
 * Reactive component interface for the i18n service.
 */
export function useI18n() {
  // Reactive active locale.
  const locale = I18nService.getCurrentLocaleRef();

  /**
   * Return a reactive translation for a key and optional interpolation parameters.
   */
  const t = (key: string, params?: Record<string, string | number>) => {
    return computed(() => I18nService.t(key, params));
  };

  /**
   * Activate a locale.
   */
  const setLocale = (newLocale: SupportedLocale, emitEvent: boolean = true) => {
    I18nService.setLocale(newLocale, emitEvent);
  };

  /**
   * Return the active locale.
   */
  const getCurrentLocale = () => {
    return I18nService.getCurrentLocale();
  };

  /**
   * Return whether a translation exists in an optional target locale.
   */
  const hasTranslation = (key: string, targetLocale?: SupportedLocale) => {
    return I18nService.hasTranslation(key, targetLocale);
  };

  /**
   * Return every supported locale.
   */
  const getSupportedLocales = () => {
    return I18nService.getSupportedLocales();
  };

  return {
    locale,
    t,
    setLocale,
    getCurrentLocale,
    hasTranslation,
    getSupportedLocales,
  };
}
