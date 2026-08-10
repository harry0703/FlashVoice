import { describe, expect, it } from 'vitest';
import { getLocalizedProductUrl, ProductInfo } from '@/lib/models';

describe('product support links', () => {
  it.each([
    ['zh', 'https://flashvoices.com/zh/help'],
    ['tw', 'https://flashvoices.com/tw/help'],
    ['en', 'https://flashvoices.com/help'],
    ['ja', 'https://flashvoices.com/ja/help'],
  ] as const)('builds the %s help center URL', (locale, expectedUrl) => {
    expect(getLocalizedProductUrl(locale, '/help')).toBe(expectedUrl);
  });

  it('normalizes nested website paths without changing the selected locale', () => {
    expect(getLocalizedProductUrl('en', '//help/keyboard-shortcut-rules//')).toBe(
      'https://flashvoices.com/help/keyboard-shortcut-rules'
    );
  });

  it('keeps product support and source-code destinations distinct', () => {
    expect(ProductInfo.website).toBe('https://flashvoices.com');
    expect(ProductInfo.repositoryUrl).toBe('https://github.com/harry0703/FlashVoice');
    expect(ProductInfo.bugReportUrl).toContain('template=bug_report.yml');
    expect(ProductInfo.featureRequestUrl).toContain('template=feature_request.yml');
  });
});
