import type { RecordingSegment, SessionConfig } from '@tauri-listener';
import {
  AIProviderType,
  createDefaultAICorrectionConfig,
  createDefaultProviderConfig,
  getProviderMeta,
  type AICorrectionConfig,
  type RecordingItem,
  type ShortcutsConfig,
  type TranscribeTask,
  TranscribeOutputFormat,
  TranscribeTaskStatus,
} from '@/lib/models';
import type { SupportedLocale } from '@/lib/i18n/types';

type JsonObject = Record<string, unknown>;

export function isJsonObject(value: unknown): value is JsonObject {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * A local record ID becomes a WAV filename, so treat even application-owned JSON as untrusted input. Accept UUID
 * hyphens and simple alphanumeric or underscore IDs; reject separators, dots, empty values, and oversized names.
 */
export function isSafeLocalRecordId(value: unknown): value is string {
  return typeof value === 'string' && value.length > 0 && value.length <= 128 && /^[A-Za-z0-9_-]+$/.test(value);
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

function stringOr(value: unknown, fallback = ''): string {
  return typeof value === 'string' ? value : fallback;
}

function numberOr(value: unknown, fallback: number, min: number, max: number): number {
  return isFiniteNumber(value) ? Math.min(max, Math.max(min, value)) : fallback;
}

function normalizeSegments(value: unknown): RecordingSegment[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((entry, index) => {
    if (!isJsonObject(entry) || typeof entry.text !== 'string') return [];
    return [
      {
        index: isFiniteNumber(entry.index) ? entry.index : index,
        text: entry.text,
        start_ms: isFiniteNumber(entry.start_ms) ? entry.start_ms : null,
        end_ms: isFiniteNumber(entry.end_ms) ? entry.end_ms : null,
      },
    ];
  });
}

/** Remove unusable recording history while restoring safe defaults for recoverable missing fields. */
export function normalizeRecordingItems(value: unknown): RecordingItem[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap(entry => {
    if (!isJsonObject(entry) || !isSafeLocalRecordId(entry.id) || !isFiniteNumber(entry.createdAt)) return [];
    return [
      {
        id: entry.id,
        createdAt: entry.createdAt,
        result: stringOr(entry.result),
        aiContent: stringOr(entry.aiContent),
        segments: normalizeSegments(entry.segments),
        saveAudio: typeof entry.saveAudio === 'boolean' ? entry.saveAudio : false,
        fileSize: numberOr(entry.fileSize, 0, 0, Number.MAX_SAFE_INTEGER),
        duration: numberOr(entry.duration, 0, 0, Number.MAX_SAFE_INTEGER),
      },
    ];
  });
}

const taskStatuses = new Set(Object.values(TranscribeTaskStatus));
const outputFormats = new Set(Object.values(TranscribeOutputFormat));

/** Validate transcription history so malformed fields in valid JSON cannot break sorting or scheduling. */
export function normalizeTranscriptionTasks(value: unknown): TranscribeTask[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap(entry => {
    if (
      !isJsonObject(entry) ||
      typeof entry.id !== 'string' ||
      typeof entry.filePath !== 'string' ||
      !isFiniteNumber(entry.createdAt)
    ) {
      return [];
    }
    const status = taskStatuses.has(entry.status as TranscribeTaskStatus)
      ? (entry.status as TranscribeTaskStatus)
      : TranscribeTaskStatus.Error;
    const outputFormat = outputFormats.has(entry.outputFormat as TranscribeOutputFormat)
      ? (entry.outputFormat as TranscribeOutputFormat)
      : TranscribeOutputFormat.Text;
    return [
      {
        id: entry.id,
        filePath: entry.filePath,
        fileSize: numberOr(entry.fileSize, 0, 0, Number.MAX_SAFE_INTEGER),
        status,
        progress: numberOr(entry.progress, 0, 0, 100),
        language: stringOr(entry.language, 'auto'),
        outputFormat,
        createdAt: entry.createdAt,
        duration: numberOr(entry.duration, 0, 0, Number.MAX_SAFE_INTEGER),
        error: typeof entry.error === 'string' ? entry.error : undefined,
        result: stringOr(entry.result),
        segments: normalizeSegments(entry.segments).map(({ start_ms, end_ms, text }) => ({
          start_ms: start_ms ?? 0,
          end_ms: end_ms ?? 0,
          text,
        })),
        aiContent: stringOr(entry.aiContent),
      },
    ];
  });
}

function isProvider(value: unknown): value is AIProviderType {
  return typeof value === 'string' && Object.values(AIProviderType).includes(value as AIProviderType);
}

function normalizeAICorrection(value: unknown): AICorrectionConfig {
  const defaults = createDefaultAICorrectionConfig();
  if (!isJsonObject(value)) return defaults;

  const byProvider = new Map(defaults.providers.map(provider => [provider.provider, provider]));
  if (Array.isArray(value.providers)) {
    for (const entry of value.providers) {
      if (!isJsonObject(entry) || !isProvider(entry.provider)) continue;
      const fallback = createDefaultProviderConfig(entry.provider);
      const fixedTemperature = getProviderMeta(entry.provider).fixedTemperature;
      byProvider.set(entry.provider, {
        provider: entry.provider,
        // Model identifiers belong to the user. Do not silently replace one while loading configuration because a
        // replacement may change reasoning behavior, latency, and cost. Let the provider report an unavailable model.
        model: stringOr(entry.model, fallback.model),
        apiKey: stringOr(entry.apiKey),
        endpoint: stringOr(entry.endpoint, fallback.endpoint),
        temperature: fixedTemperature ?? numberOr(entry.temperature, fallback.temperature, 0, 2),
        maxTokens: Math.round(numberOr(entry.maxTokens, fallback.maxTokens, 0, 1_000_000)),
        timeout: Math.round(numberOr(entry.timeout, fallback.timeout, 1, 3600)),
      });
    }
  }

  return {
    enabledForPushTalk:
      typeof value.enabledForPushTalk === 'boolean' ? value.enabledForPushTalk : defaults.enabledForPushTalk,
    enabledForToggleTalk:
      typeof value.enabledForToggleTalk === 'boolean' ? value.enabledForToggleTalk : defaults.enabledForToggleTalk,
    provider: isProvider(value.provider) ? value.provider : defaults.provider,
    providers: Array.from(byProvider.values()),
    systemPrompt: stringOr(value.systemPrompt, defaults.systemPrompt),
  };
}

function normalizeShortcuts(value: unknown): ShortcutsConfig | undefined {
  if (!isJsonObject(value)) return undefined;
  const normalizeShortcut = (entry: unknown) => {
    if (!isJsonObject(entry) || !Array.isArray(entry.keys)) return undefined;
    const keys = entry.keys.filter((key): key is string => typeof key === 'string');
    return { keys, block: typeof entry.block === 'boolean' ? entry.block : true };
  };
  const pushTalk = normalizeShortcut(value.pushTalk);
  const toggleTalk = normalizeShortcut(value.toggleTalk);
  return pushTalk && toggleTalk ? { pushTalk, toggleTalk } : undefined;
}

export interface ValidatedConfigPatch extends Partial<SessionConfig> {
  shortcuts?: ShortcutsConfig;
  aiCorrection?: AICorrectionConfig;
  show_in_dock?: boolean;
  ui_locale?: SupportedLocale;
  color_theme?: string;
  show_live_text?: boolean;
  play_sound_effects?: boolean;
  auto_inject_text?: boolean;
}

/** Return only recognized, correctly typed fields so unknown values cannot enter Pinia state. */
export function normalizeConfigPatch(value: unknown): ValidatedConfigPatch | null {
  if (!isJsonObject(value)) return null;
  const patch: ValidatedConfigPatch = {};
  const booleanFields = [
    'record_mic',
    'record_system',
    'save_audio',
    'show_in_dock',
    'show_live_text',
    'play_sound_effects',
    'auto_inject_text',
  ] as const;
  for (const field of booleanFields) {
    if (typeof value[field] === 'boolean') patch[field] = value[field];
  }
  if (typeof value.language === 'string') patch.language = value.language;
  if (typeof value.model_filename === 'string') patch.model_filename = value.model_filename;
  if (Array.isArray(value.keywords))
    patch.keywords = value.keywords.filter((item): item is string => typeof item === 'string');
  if (typeof value.color_theme === 'string' && value.color_theme) patch.color_theme = value.color_theme;
  if (['zh', 'tw', 'en', 'ja'].includes(value.ui_locale as string)) {
    patch.ui_locale = value.ui_locale as SupportedLocale;
  }
  const shortcuts = normalizeShortcuts(value.shortcuts);
  if (shortcuts) patch.shortcuts = shortcuts;
  patch.aiCorrection = normalizeAICorrection(value.aiCorrection);
  return patch;
}
