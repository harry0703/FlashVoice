/**
 * Shortcut models and interfaces.
 */

/**
 * Persisted shortcut configuration.
 */
export interface ShortcutConfig {
  /** Key combination, such as ['Left Option'] or ['Ctrl', 'Shift', 'A']. */
  keys: string[];
  /** Whether to block the operating system's default behavior. */
  block: boolean;
}

/**
 * Complete shortcut configuration.
 */
export interface ShortcutsConfig {
  /** Push-to-talk shortcut. */
  pushTalk: ShortcutConfig;
  /** Toggle-to-talk shortcut. */
  toggleTalk: ShortcutConfig;
}

/**
 * Shortcut presentation data used by UI components.
 */
export interface ShortcutItem {
  /** Stable identifier. */
  id: string;
  /** Display name or i18n key. */
  name: string;
  /** Description or i18n key. */
  description: string;
  /** Usage hint containing KEYS_PLACEHOLDER. */
  usageTip?: string;
  /** Key combination. */
  keys: string[];
  /** Whether the shortcut is editable. */
  editable: boolean;
}

/**
 * Shortcut identifiers.
 */
export enum ShortcutType {
  /** Push-to-talk mode. */
  PushToTalk = 'push-to-talk',
  /** Toggle-to-talk mode. */
  ToggleToTalk = 'toggle-to-talk',
}

/**
 * Placeholder token used in localized shortcut hints.
 */
export const KEYS_PLACEHOLDER = '{{ KEYS_PLACEHOLDER }}';

/**
 * Default shortcut configuration.
 */
// export const DEFAULT_SHORTCUTS: ShortcutsConfig = {
//   pushTalk: {
//     keys: ['LeftOption'],
//     block: true,
//   },
//   toggleTalk: {
//     keys: ['RightOption'],
//     block: true,
//   },
// };
