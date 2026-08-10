import { createPinia, setActivePinia } from 'pinia';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AIProviderType, createDefaultAICorrectionConfig, type AICorrectionConfig } from '@/lib/models';

const { tauriFetchMock } = vi.hoisted(() => ({
  tauriFetchMock: vi.fn(),
}));

// Use in-memory responses to verify the complete request path without reading API keys, using the network, or billing.
vi.mock('@tauri-apps/plugin-http', () => ({
  fetch: tauriFetchMock,
}));

import { LLMService } from '@/lib/services/llm';

function createProviderConfig(provider: AIProviderType): AICorrectionConfig {
  const config = createDefaultAICorrectionConfig();
  config.provider = provider;

  const providerConfig = config.providers.find(item => item.provider === provider);
  if (!providerConfig) throw new Error(`Test configuration is missing the ${provider} provider`);

  Object.assign(providerConfig, {
    apiKey: 'test-api-key',
    temperature: 0.1,
  });
  return config;
}

describe('LLM request boundaries', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    tauriFetchMock.mockReset();
  });

  it('preserves compatible-provider 400 details while enforcing Kimi request parameters', async () => {
    tauriFetchMock.mockResolvedValue(
      new Response(JSON.stringify({ error: { message: 'mock request completed' } }), {
        status: 400,
        statusText: 'Bad Request',
        headers: { 'content-type': 'application/json' },
      })
    );
    const systemWarning = vi.spyOn(console, 'warn').mockImplementation(() => undefined);
    const onError = vi.fn();

    try {
      await expect(
        LLMService.correctText('This is a test transcription.', createProviderConfig(AIProviderType.Kimi), { onError })
      ).rejects.toMatchObject({
        message: 'mock request completed',
        statusCode: 400,
      });

      expect(onError).toHaveBeenCalledTimes(1);
      expect(onError.mock.calls[0]?.[0]).toMatchObject({ statusCode: 400 });
      expect(tauriFetchMock).toHaveBeenCalledTimes(1);

      const requestInit = tauriFetchMock.mock.calls[0]?.[1] as RequestInit | undefined;
      const requestHeaders = new Headers(requestInit?.headers);
      const requestBody = JSON.parse(String(requestInit?.body)) as Record<string, unknown>;
      expect(requestHeaders.get('authorization')).toBe('Bearer test-api-key');
      expect(requestBody.temperature).toBe(1);
      expect(requestBody).not.toHaveProperty('stream_options');
      expect(requestBody).not.toHaveProperty('thinking');
      expect(systemWarning).not.toHaveBeenCalledWith(expect.stringContaining('System messages in the prompt'));
    } finally {
      systemWarning.mockRestore();
    }
  });

  it.each([
    {
      provider: AIProviderType.OpenAI,
      expectedOption: ['reasoning_effort', 'none'] as const,
    },
    {
      provider: AIProviderType.Doubao,
      expectedOption: ['thinking', { type: 'disabled' }] as const,
    },
    {
      provider: AIProviderType.Zhipu,
      expectedOption: ['thinking', { type: 'disabled' }] as const,
    },
    {
      provider: AIProviderType.DeepSeek,
      expectedOption: ['thinking', { type: 'disabled' }] as const,
    },
    {
      provider: AIProviderType.Qwen,
      expectedOption: ['enable_thinking', false] as const,
    },
  ])('disables thinking in the final $provider request body', async ({ provider, expectedOption }) => {
    tauriFetchMock.mockResolvedValue(
      new Response(JSON.stringify({ error: { message: 'mock request completed' } }), {
        status: 400,
        statusText: 'Bad Request',
        headers: { 'content-type': 'application/json' },
      })
    );

    await expect(
      LLMService.correctText('Text that needs fast proofreading.', createProviderConfig(provider))
    ).rejects.toThrow('mock request completed');

    expect(tauriFetchMock).toHaveBeenCalledTimes(1);
    const requestInit = tauriFetchMock.mock.calls[0]?.[1] as RequestInit | undefined;
    const requestBody = JSON.parse(String(requestInit?.body)) as Record<string, unknown>;
    expect(requestBody.temperature).toBe(0.1);
    expect(requestBody[expectedOption[0]]).toEqual(expectedOption[1]);
  });

  it.each([
    { apiKey: '', expectedAuthorization: null },
    { apiKey: '   ', expectedAuthorization: null },
    { apiKey: 'local-proxy-key', expectedAuthorization: 'Bearer local-proxy-key' },
  ])(
    'handles optional Ollama authentication without a default credential',
    async ({ apiKey, expectedAuthorization }) => {
      tauriFetchMock.mockResolvedValue(
        new Response(JSON.stringify({ error: { message: 'mock request completed' } }), {
          status: 400,
          statusText: 'Bad Request',
          headers: { 'content-type': 'application/json' },
        })
      );
      const config = createProviderConfig(AIProviderType.Ollama);
      const ollamaConfig = config.providers.find(item => item.provider === AIProviderType.Ollama);
      if (!ollamaConfig) throw new Error('Test configuration is missing the Ollama provider');
      ollamaConfig.apiKey = apiKey;

      await expect(LLMService.correctText('Local proofreading request.', config)).rejects.toThrow(
        'mock request completed'
      );

      expect(tauriFetchMock).toHaveBeenCalledTimes(1);
      const requestInit = tauriFetchMock.mock.calls[0]?.[1] as RequestInit | undefined;
      const requestHeaders = new Headers(requestInit?.headers);
      const requestBody = JSON.parse(String(requestInit?.body)) as Record<string, unknown>;
      expect(requestHeaders.get('authorization')).toBe(expectedAuthorization);
      expect(requestBody.reasoning_effort).toBe('none');
    }
  );

  it('consumes a standard compatible-provider SSE stream and returns only proofread text', async () => {
    const chunks = [
      {
        id: 'chatcmpl-test',
        object: 'chat.completion.chunk',
        created: 1,
        model: 'kimi-k2.7-code-highspeed',
        choices: [{ index: 0, delta: { content: 'Proofread ' }, finish_reason: null }],
      },
      {
        id: 'chatcmpl-test',
        object: 'chat.completion.chunk',
        created: 1,
        model: 'kimi-k2.7-code-highspeed',
        choices: [{ index: 0, delta: { content: 'complete text' }, finish_reason: null }],
      },
      {
        id: 'chatcmpl-test',
        object: 'chat.completion.chunk',
        created: 1,
        model: 'kimi-k2.7-code-highspeed',
        choices: [{ index: 0, delta: {}, finish_reason: 'stop' }],
      },
    ];
    const body = `${chunks.map(chunk => `data: ${JSON.stringify(chunk)}\n\n`).join('')}data: [DONE]\n\n`;
    tauriFetchMock.mockResolvedValue(
      new Response(body, {
        status: 200,
        headers: { 'content-type': 'text/event-stream' },
      })
    );
    const onUpdate = vi.fn();
    const onComplete = vi.fn();

    await expect(
      LLMService.correctText('Text that needs proofreading.', createProviderConfig(AIProviderType.Kimi), {
        onUpdate,
        onComplete,
      })
    ).resolves.toBe('Proofread complete text');

    expect(onUpdate).toHaveBeenNthCalledWith(1, 'Proofread ', expect.any(Number));
    expect(onUpdate).toHaveBeenNthCalledWith(2, 'complete text', expect.any(Number));
    expect(onComplete).toHaveBeenCalledExactlyOnceWith('Proofread complete text');
  });
});
