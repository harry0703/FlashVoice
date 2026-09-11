import { describe, expect, it } from 'vitest';
import { getErrorMessage } from '@/lib/utils/error';

describe('error-message normalization', () => {
  it('reads native Error messages', () => {
    expect(getErrorMessage(new Error('connection refused'))).toBe('connection refused');
  });

  it('preserves string errors returned by Tauri commands', () => {
    expect(getErrorMessage('Download failed: HTTP 403 Forbidden')).toBe('Download failed: HTTP 403 Forbidden');
  });

  it('reads message fields from SDK error objects', () => {
    expect(getErrorMessage({ message: 'request timed out', status: 408 })).toBe('request timed out');
  });

  it('uses the caller fallback for empty or unsupported errors', () => {
    expect(getErrorMessage('', 'Download failed')).toBe('Download failed');
    expect(getErrorMessage(new Error(''), 'Download failed')).toBe('Download failed');
    expect(getErrorMessage({ status: 500 }, 'Download failed')).toBe('Download failed');
    expect(getErrorMessage(null, 'Download failed')).toBe('Download failed');
  });
});
