import { describe, expect, it } from 'vitest';
import en from '@/lib/i18n/locales/en.json';
import ja from '@/lib/i18n/locales/ja.json';
import tw from '@/lib/i18n/locales/tw.json';
import zh from '@/lib/i18n/locales/zh.json';

type LocaleValue = string | { [key: string]: LocaleValue };

function flattenLocale(value: LocaleValue, prefix = ''): Map<string, string> {
  const entries = new Map<string, string>();

  if (typeof value === 'string') {
    entries.set(prefix, value);
    return entries;
  }

  for (const [key, nestedValue] of Object.entries(value)) {
    const path = prefix ? `${prefix}.${key}` : key;
    for (const [nestedPath, translation] of flattenLocale(nestedValue, path)) {
      entries.set(nestedPath, translation);
    }
  }

  return entries;
}

describe('locale resources', () => {
  const reference = flattenLocale(en);
  const locales = { zh, tw, ja };

  it.each(Object.entries(locales))('%s contains the same keys as English', (_locale, messages) => {
    expect([...flattenLocale(messages).keys()].sort()).toEqual([...reference.keys()].sort());
  });

  it.each(Object.entries({ en, ...locales }))('%s contains no empty translations', (_locale, messages) => {
    const emptyKeys = [...flattenLocale(messages).entries()]
      .filter(([, translation]) => translation.trim().length === 0)
      .map(([key]) => key);

    expect(emptyKeys).toEqual([]);
  });
});
