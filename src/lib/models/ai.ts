/**
 * Supported AI provider types.
 */
export enum AIProviderType {
  OpenAI = 'OpenAI',
  Anthropic = 'Anthropic',
  Google = 'Google',
  DeepSeek = 'DeepSeek',
  Doubao = 'Doubao', // ByteDance Doubao
  Zhipu = 'Zhipu', // Zhipu GLM
  Qwen = 'Qwen', // Alibaba Qwen
  Kimi = 'Kimi', // Moonshot Kimi
  OpenRouter = 'OpenRouter',
  Ollama = 'Ollama',
  Custom = 'Custom', // OpenAI-compatible API
}

export const DEFAULT_PROVIDER = AIProviderType.OpenAI;

/**
 * Configuration for one AI provider.
 */
export interface AIProviderConfig {
  /** Provider type. */
  provider: AIProviderType;
  /** Model identifier. */
  model: string;
  /** API key. */
  apiKey: string;
  /** API endpoint. */
  endpoint: string;
  /** Sampling temperature from 0 to 2. */
  temperature: number;
  /** Maximum output tokens; 0 means no explicit limit. */
  maxTokens: number;
  /** Request timeout in seconds. */
  timeout: number;
}

/**
 * Complete AI proofreading configuration.
 */
export interface AICorrectionConfig {
  /** Whether AI proofreading is enabled for push-to-talk. */
  enabledForPushTalk: boolean;
  /** Whether AI proofreading is enabled for toggle-to-talk. */
  enabledForToggleTalk: boolean;
  /** Currently selected provider. */
  provider: AIProviderType;
  /** Independent configuration for every provider. */
  providers: AIProviderConfig[];
  /** Shared system prompt used by every provider. */
  systemPrompt: string;
}

/**
 * Metadata used to present and initialize an AI provider.
 */
export interface AIProviderMeta {
  /** i18n key for the display name. */
  labelKey: string;
  /** Provider type. */
  type: AIProviderType;
  /** Default API endpoint. */
  defaultEndpoint: string;
  /** Recommended model identifiers. */
  models: string[];
  /** Default model identifier. */
  defaultModel: string;
  /** Whether the provider requires an API key. */
  requiresApiKey: boolean;
  /** Provider-mandated sampling temperature, when users cannot configure it. */
  fixedTemperature?: number;
  /** Official documentation URL. */
  docsUrl?: string;
}

/**
 * Provider metadata, defaults, and recommended models.
 */
export const AI_PROVIDERS_META: AIProviderMeta[] = [
  {
    labelKey: 'aiProviders.openai',
    type: AIProviderType.OpenAI,
    defaultEndpoint: 'https://api.openai.com/v1',
    // Luna is the best default for frequent proofreading. Terra trades higher cost for quality, while Sol is the
    // flagship option for users who prioritize capability over latency and price.
    models: ['gpt-5.6-luna', 'gpt-5.6-terra', 'gpt-5.6-sol'],
    defaultModel: 'gpt-5.6-luna',
    requiresApiKey: true,
    docsUrl: 'https://developers.openai.com/api/docs/models',
  },
  {
    labelKey: 'aiProviders.anthropic',
    type: AIProviderType.Anthropic,
    defaultEndpoint: 'https://api.anthropic.com',
    // Haiku is Anthropic's low-latency model and is sufficient for correction and paragraphing.
    // Sonnet remains available as the higher-quality alternative.
    models: ['claude-haiku-4-5-20251001', 'claude-sonnet-5'],
    defaultModel: 'claude-haiku-4-5-20251001',
    requiresApiKey: true,
    docsUrl: 'https://platform.claude.com/docs/en/about-claude/models/overview',
  },
  {
    labelKey: 'aiProviders.google',
    type: AIProviderType.Google,
    defaultEndpoint: 'https://generativelanguage.googleapis.com',
    // Recommend stable releases only: Flash-Lite targets low latency and high throughput; Flash favors quality.
    models: ['gemini-3.1-flash-lite', 'gemini-3.5-flash'],
    defaultModel: 'gemini-3.1-flash-lite',
    requiresApiKey: true,
    docsUrl: 'https://ai.google.dev/gemini-api/docs/models/gemini',
  },
  {
    labelKey: 'aiProviders.openrouter',
    type: AIProviderType.OpenRouter,
    defaultEndpoint: 'https://openrouter.ai/api/v1',
    // Default to a stable low-latency, low-cost model while keeping two mainstream providers as alternatives.
    models: ['google/gemini-3.1-flash-lite', 'openai/gpt-5.4-mini', 'anthropic/claude-haiku-4.5'],
    defaultModel: 'google/gemini-3.1-flash-lite',
    requiresApiKey: true,
    docsUrl: 'https://openrouter.ai/models',
  },
  {
    labelKey: 'aiProviders.deepseek',
    type: AIProviderType.DeepSeek,
    defaultEndpoint: 'https://api.deepseek.com',
    models: ['deepseek-v4-flash', 'deepseek-v4-pro'],
    defaultModel: 'deepseek-v4-flash',
    requiresApiKey: true,
    docsUrl: 'https://api-docs.deepseek.com/',
  },
  {
    labelKey: 'aiProviders.doubao',
    type: AIProviderType.Doubao,
    defaultEndpoint: 'https://ark.cn-beijing.volces.com/api/v3',
    // Lite balances quality and cost for proofreading, while Mini prioritizes response speed.
    models: ['doubao-seed-2-0-lite-260428', 'doubao-seed-2-0-mini-260428'],
    defaultModel: 'doubao-seed-2-0-lite-260428',
    requiresApiKey: true,
    docsUrl: 'https://www.volcengine.com/docs/82379/1874970',
  },
  {
    labelKey: 'aiProviders.zhipu',
    type: AIProviderType.Zhipu,
    defaultEndpoint: 'https://open.bigmodel.cn/api/paas/v4',
    // FlashX targets low-latency writing workloads. Flash is the free alternative, and 5.2 is the flagship option.
    models: ['glm-4.7-flashx', 'glm-4.7-flash', 'glm-5.2'],
    defaultModel: 'glm-4.7-flashx',
    requiresApiKey: true,
    docsUrl: 'https://docs.bigmodel.cn/cn/guide/start/quick-start',
  },
  {
    labelKey: 'aiProviders.qwen',
    type: AIProviderType.Qwen,
    defaultEndpoint: 'https://dashscope.aliyuncs.com/compatible-mode/v1',
    // Flash prioritizes response speed; Plus balances quality, speed, and cost. Both are current model families.
    models: ['qwen3.6-flash', 'qwen3.7-plus'],
    defaultModel: 'qwen3.6-flash',
    requiresApiKey: true,
    docsUrl: 'https://help.aliyun.com/zh/model-studio/text-generation-model/',
  },
  {
    labelKey: 'aiProviders.kimi',
    type: AIProviderType.Kimi,
    defaultEndpoint: 'https://api.moonshot.cn/v1',
    // Highspeed is Kimi's recommended low-latency K2.7 endpoint. The API requires temperature to remain exactly 1.
    models: ['kimi-k2.7-code-highspeed'],
    defaultModel: 'kimi-k2.7-code-highspeed',
    requiresApiKey: true,
    fixedTemperature: 1,
    docsUrl: 'https://platform.kimi.com/docs/models',
  },

  {
    labelKey: 'aiProviders.ollama',
    type: AIProviderType.Ollama,
    defaultEndpoint: 'http://localhost:11434/v1',
    // 4B balances local quality and resource use. 2B favors constrained devices; 9B favors quality.
    models: ['qwen3.5:4b', 'qwen3.5:2b', 'qwen3.5:9b'],
    defaultModel: 'qwen3.5:4b',
    requiresApiKey: false,
    docsUrl: 'https://docs.ollama.com/quickstart',
  },
  {
    labelKey: 'aiProviders.custom',
    type: AIProviderType.Custom,
    defaultEndpoint: '',
    models: [],
    defaultModel: '',
    requiresApiKey: true,
  },
];

/**
 * Default proofreading system prompt.
 */
export const AICorrectionDefaultSystemPrompt = `You are a speech-transcription proofreading assistant.

[Objective]
Correct the user's raw speech-recognition text without changing its meaning. Make it accurate, fluent, and readable, and split it into paragraphs where the meaning calls for it.

[Required tasks]
1. Correct recognition errors, homophone substitutions, spelling, grammar, and punctuation.
2. Preserve the original meaning and all information. Do not add content, remove content, or apply stylistic rewriting.
3. When a transcribed term is phonetically, orthographically, or semantically close to an entry in the user dictionary, replace it with the dictionary's canonical form.
4. Skip dictionary replacement when the user dictionary is empty.
5. Split the text into coherent paragraphs while preserving every piece of information.

[Language rules]
1. Keep the output in the same language as the input.
2. Do not translate or change languages unless the input itself mixes languages.
3. Preserve the structure of multilingual input and correct each language in place.
4. Return plain text without Markdown syntax.

[Output format]
1. Return only the final proofread text, without explanations, notes, or revision marks.
2. Separate paragraphs with normal newline characters.`;

/**
 * Create the default configuration for one provider.
 */
export function createDefaultProviderConfig(providerType: AIProviderType): AIProviderConfig {
  const meta = AI_PROVIDERS_META.find(p => p.type === providerType);
  if (!meta) {
    throw new Error(`Unknown provider type: ${providerType}`);
  }
  return {
    provider: providerType,
    model: meta.defaultModel,
    apiKey: '',
    endpoint: meta.defaultEndpoint,
    temperature: meta.fixedTemperature ?? 0.1,
    maxTokens: 0,
    timeout: 60,
  };
}

/**
 * Create default configurations for all providers.
 */
export function createAllDefaultProviderConfigs(): AIProviderConfig[] {
  return AI_PROVIDERS_META.map(meta => createDefaultProviderConfig(meta.type));
}

/**
 * Create a complete and isolated default proofreading configuration.
 *
 * Vue and Pinia mutate this configuration directly, so callers must not share a module-level object. Otherwise,
 * an API key, model, or prompt written by one store would contaminate later stores and fallback defaults.
 * The factory returns independent provider arrays and objects for initialization, reset, and tests.
 */
export function createDefaultAICorrectionConfig(): AICorrectionConfig {
  return {
    enabledForPushTalk: false,
    enabledForToggleTalk: false,
    provider: DEFAULT_PROVIDER,
    providers: createAllDefaultProviderConfigs(),
    systemPrompt: AICorrectionDefaultSystemPrompt,
  };
}

/**
 * Return the selected provider configuration, or the application default when it is missing.
 */
export function getCurrentProviderConfig(config: AICorrectionConfig): AIProviderConfig {
  const v = config.providers.find(p => p.provider === config.provider);
  if (!v) {
    return createDefaultProviderConfig(DEFAULT_PROVIDER);
  }
  return v;
}
/**
 * Return metadata for a provider, falling back to the application default.
 */
export function getProviderMeta(providerType: AIProviderType): AIProviderMeta {
  const v = AI_PROVIDERS_META.find(p => p.type === providerType);
  if (!v) {
    return AI_PROVIDERS_META.find(p => p.type === DEFAULT_PROVIDER)!;
  }
  return v;
}
