import { describe, expect, it } from 'vitest';
import { sanitizeLogContext } from '@/lib/utils/logger';

describe('frontend log redaction', () => {
  it('redacts common credential fields recursively while preserving diagnostic context', () => {
    const result = sanitizeLogContext({
      provider: 'Ollama',
      apiKey: 'should-not-appear',
      nested: { authorization: 'Bearer secret', status: 401 },
      error: new Error('connection refused'),
    });

    expect(result).toEqual({
      provider: 'Ollama',
      apiKey: '[REDACTED]',
      nested: { authorization: '[REDACTED]', status: 401 },
      error: { name: 'Error', message: 'connection refused' },
    });
  });

  it('handles circular references without crashing log serialization', () => {
    const context: Record<string, unknown> = { operation: 'test' };
    context.self = context;

    expect(sanitizeLogContext(context)).toEqual({ operation: 'test', self: '[Circular]' });
  });
});
