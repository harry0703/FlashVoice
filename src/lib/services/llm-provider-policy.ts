import type { JSONValue } from 'ai';
import { type AIProviderConfig, AIProviderType, getProviderMeta } from '@/lib/models';

type ThinkingControlProtocol = 'reasoning-effort' | 'thinking-object' | 'enable-thinking';

/**
 * Request-parameter constraints for one provider model family.
 *
 * The application always prefers non-reasoning proofreading because the task has a narrow output contract and is
 * latency-sensitive. Each rule declares only the protocol difference; the resolver owns the final request shape.
 */
interface ModelParameterPolicy {
  provider: AIProviderType;
  modelPattern: RegExp;
  disableThinking?: ThinkingControlProtocol;
}

const MODEL_PARAMETER_POLICIES: readonly ModelParameterPolicy[] = [
  {
    provider: AIProviderType.OpenAI,
    modelPattern: /^gpt-5\.6(?:-(?:luna|terra|sol))?$/i,
    disableThinking: 'reasoning-effort',
  },
  {
    provider: AIProviderType.Doubao,
    modelPattern: /^doubao-seed-2-0-(?:lite|mini|pro)(?:-|$)/i,
    disableThinking: 'thinking-object',
  },
  {
    provider: AIProviderType.Zhipu,
    modelPattern: /^glm-(?:5(?:\.\d+)?|4\.7)(?:-|$)/i,
    disableThinking: 'thinking-object',
  },
  {
    provider: AIProviderType.DeepSeek,
    modelPattern: /^deepseek-v4-(?:flash|pro)(?:-|$)/i,
    disableThinking: 'thinking-object',
  },
  {
    provider: AIProviderType.Qwen,
    modelPattern: /^qwen3\.(?:6|7)(?:-|$)/i,
    disableThinking: 'enable-thinking',
  },
  {
    provider: AIProviderType.Kimi,
    // K2.5 and K2.6 expose a thinking switch. K2.7 Code does not, so its rule intentionally controls only the
    // provider-mandated temperature declared in metadata.
    modelPattern: /^kimi-k2\.(?:5|6)(?:-|$)/i,
    disableThinking: 'thinking-object',
  },
  {
    provider: AIProviderType.Ollama,
    modelPattern: /.+/,
    disableThinking: 'reasoning-effort',
  },
];

export interface LLMCallPolicy {
  temperature: number;
  providerOptions: Record<string, Record<string, JSONValue>> | undefined;
}

/**
 * AI SDK namespaces extension parameters by provider name. Model creation and policy resolution must use the same
 * name or compatible fields such as thinking will not reach the final request body.
 */
export function getOpenAICompatibleProviderName(provider: AIProviderType): string {
  return `openai-compatible-${provider.toLowerCase()}`;
}

function getProviderOptionsName(provider: AIProviderType): string {
  if (provider === AIProviderType.OpenAI) return 'openai';
  if (provider === AIProviderType.Ollama) return 'ollama';
  return getOpenAICompatibleProviderName(provider);
}

function getDisabledThinkingOptions(protocol: ThinkingControlProtocol): Record<string, JSONValue> {
  switch (protocol) {
    case 'reasoning-effort':
      return { reasoningEffort: 'none' };
    case 'thinking-object':
      return { thinking: { type: 'disabled' } };
    case 'enable-thinking':
      return { enable_thinking: false };
  }
}

/**
 * Convert shared user configuration into parameters accepted by the selected model.
 *
 * Provider-mandated temperatures override persisted user values. Thinking controls are emitted only for documented
 * model families, preventing unsupported extension fields from breaking manually configured or legacy models.
 */
export function resolveLLMCallPolicy(config: AIProviderConfig): LLMCallPolicy {
  const meta = getProviderMeta(config.provider);
  const policy = MODEL_PARAMETER_POLICIES.find(
    item => item.provider === config.provider && item.modelPattern.test(config.model.trim())
  );
  const requestBodyOptions = policy?.disableThinking ? getDisabledThinkingOptions(policy.disableThinking) : undefined;

  return {
    temperature: meta.fixedTemperature ?? config.temperature,
    providerOptions: requestBodyOptions
      ? {
          [getProviderOptionsName(config.provider)]: requestBodyOptions,
        }
      : undefined,
  };
}
