import { describe, expect, it } from 'vitest';
import { Helper } from '@/lib/utils/helper';

describe('general formatting helpers', () => {
  it('formats ordinary binary file sizes with bounded precision', () => {
    expect(Helper.formatFileSize(0)).toBe('0 B');
    expect(Helper.formatFileSize(1024)).toBe('1.00 KB');
    expect(Helper.formatFileSize(1536, 1)).toBe('1.5 KB');
  });

  it('handles invalid values and sizes beyond the largest named unit', () => {
    expect(Helper.formatFileSize(Number.NaN)).toBe('0 B');
    expect(Helper.formatFileSize(-1)).toBe('0 B');
    expect(Helper.formatFileSize(1024 ** 6)).toBe('1048576.00 TB');
  });

  it('clamps caller-provided precision to a safe range', () => {
    expect(Helper.formatFileSize(1024, -3)).toBe('1 KB');
    expect(Helper.formatFileSize(1024, 99)).toBe('1.000000 KB');
  });
});
