export const UIPages = {
  Home: 'home',
  FileTranscribe: 'file-transcribe',
  UrlTranscribe: 'url-transcribe',
  Settings: 'settings',
  About: 'about',
};

export type UIPage = (typeof UIPages)[keyof typeof UIPages];

/**
 * Settings-page tab identifiers.
 */
export const SettingsTabs = {
  Record: 'record',
  Transcribe: 'transcribe',
  Hotwords: 'hotwords',
  AI: 'ai',
  System: 'system',
} as const;

export type SettingsTab = (typeof SettingsTabs)[keyof typeof SettingsTabs];
