import type { SupportedLocale } from '@/lib/i18n/types';

const GITHUB_REPOSITORY_URL = 'https://github.com/harry0703/FlashVoice';

export const ProductInfo = {
  name: 'FlashVoice',
  description: 'Local-first voice dictation with on-device speech recognition and optional AI proofreading.',
  repositoryUrl: GITHUB_REPOSITORY_URL,
  website: 'https://flashvoices.com',
  issueChooserUrl: `${GITHUB_REPOSITORY_URL}/issues/new/choose`,
  bugReportUrl: `${GITHUB_REPOSITORY_URL}/issues/new?template=bug_report.yml`,
  featureRequestUrl: `${GITHUB_REPOSITORY_URL}/issues/new?template=feature_request.yml`,
  releasesUrl: `${GITHUB_REPOSITORY_URL}/releases`,
  licensesUrl: `${GITHUB_REPOSITORY_URL}/blob/main/LICENSE`,
  developerName: 'harry0703',

  // The official service only distributes models and signed updates. Keep it separate from the project homepage so
  // downstream distributors can change repository links without breaking downloads and forks can replace it explicitly.
  serviceBaseUrl: 'https://flashvoices.com',
};

/**
 * Build an official website URL that follows the language currently selected in the desktop application.
 */
export function getLocalizedProductUrl(locale: SupportedLocale, path: string): string {
  const normalizedPath = `/${path.trim().replace(/^\/+|\/+$/g, '')}`;
  const localePrefix = locale === 'en' ? '' : `/${locale}`;
  return new URL(`${localePrefix}${normalizedPath}`, ProductInfo.website).toString();
}
