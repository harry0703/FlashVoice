import { describe, expect, it } from 'vitest';
import { SttModels } from '@/lib/models';

/**
 * Model metadata is part of the download supply chain. An incorrect filename, size, or hash prevents first-time
 * setup, so these tests validate format and uniqueness without network access.
 */
describe('speech-recognition model metadata', () => {
  it('provides valid and unique integrity metadata for every model', () => {
    const filenames = new Set<string>();

    for (const model of SttModels) {
      expect(model.filename).toMatch(/^[a-z0-9][a-z0-9.-]*\.onnx$/);
      expect(model.size).toBeGreaterThan(0);
      expect(model.sha256).toMatch(/^[a-f0-9]{64}$/);
      expect(filenames.has(model.filename)).toBe(false);
      filenames.add(model.filename);
    }
  });
});
