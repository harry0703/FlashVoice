/** Transcription-language options represented by i18n keys. */
export const TranscribeLanguageOptions: { value: string; labelKey: string }[] = [
  { value: 'auto', labelKey: 'transcribeLanguages.auto' },
  { value: 'zh', labelKey: 'transcribeLanguages.zh' },
  { value: 'en', labelKey: 'transcribeLanguages.en' },
  { value: 'yue', labelKey: 'transcribeLanguages.yue' },
  { value: 'ja', labelKey: 'transcribeLanguages.ja' },
  { value: 'ko', labelKey: 'transcribeLanguages.ko' },
];

export enum TranscribeTaskStatus {
  Pending = 'pending',
  Processing = 'processing',
  Completed = 'completed',
  Error = 'error',
}

export enum TranscribeOutputFormat {
  Text = 'text',
  Srt = 'srt',
}

export type TranscribeSegment = { start_ms: number; end_ms: number; text: string };

export interface TranscribeTask {
  id: string;
  filePath: string;
  fileSize: number;
  status: TranscribeTaskStatus;
  progress: number;
  language: string;
  outputFormat: TranscribeOutputFormat;
  createdAt: number;
  duration: number;
  error?: string;
  result: string;
  segments?: TranscribeSegment[];
  aiContent: string;
}
