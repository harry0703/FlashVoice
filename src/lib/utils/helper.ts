/**
 * General application helpers.
 */
import { openUrl as openUrlPlugin } from '@tauri-apps/plugin-opener';
import { ProductInfo } from '../models';
import { createLogger } from './logger';

const logger = createLogger('Helper');

export class Helper {
  /**
   * Format a date in an Apple Notes-style compact form: time today, weekday this week, or date when older.
   */
  static formatRelativeDate(date: Date | string): string {
    if (typeof date === 'string') {
      date = new Date(date);
    }
    const today = this.getDaysAgo(0);
    const noteDate = this.getDaysAgo(0, date);

    // Today: show the localized time.
    if (noteDate.getTime() === today.getTime()) {
      return date.toLocaleTimeString(undefined, {
        hour: 'numeric',
        minute: '2-digit',
        hour12: false,
      });
    }

    // Compare calendar days rather than elapsed 24-hour periods.
    const diffTime = today.getTime() - noteDate.getTime();
    const diffDays = Math.floor(diffTime / (1000 * 60 * 60 * 24));

    // Within the previous six days: show the localized weekday.
    if (diffDays >= 1 && diffDays <= 6) {
      return date.toLocaleDateString(undefined, { weekday: 'long' });
    }

    // Older values: show a localized short date.
    const month = date.getMonth() + 1;
    const day = date.getDate();
    return `${date.getFullYear()}/${month}/${day}`;
  }

  /**
   * Format an audio duration from milliseconds.
   * @param humanize Return a readable unit string instead of clock notation.
   */
  static formatDuration(ms?: number | null, humanize?: boolean): string {
    const totalSeconds = Math.max(0, Math.floor((ms || 0) / 1000));
    const h = Math.floor(totalSeconds / 3600);
    const m = Math.floor((totalSeconds % 3600) / 60);
    const s = totalSeconds % 60;

    if (humanize) {
      const parts: string[] = [];
      if (h > 0) parts.push(`${h} hr`);
      if (m > 0 || h > 0) parts.push(`${m} min`);
      parts.push(`${s} sec`);
      return parts.join(' ');
    } else {
      if (h > 0) {
        return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
      } else {
        return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
      }
    }
  }

  static formatDateTime(date: Date | number | string): string {
    if (typeof date === 'string') {
      date = new Date(date);
    }
    if (typeof date === 'number') {
      date = new Date(Number(date));
    }

    return `${date.toLocaleDateString()} ${date.toLocaleTimeString('en-US', {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    })}`;
  }

  static formatDate(date: Date | string): string {
    return new Date(date).toLocaleDateString();
  }

  static formatTime(timestamp: number): string {
    const dt = new Date(timestamp);
    return dt.toLocaleTimeString('en-US', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hour12: false,
    });
  }

  /**
   * Format a byte count using binary size units.
   * @param fractionDigits Decimal places used for GB and larger units.
   */
  static formatFileSize = (bytes: number, fractionDigits: number = 2): string => {
    if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
    const kilobyte = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const index = Math.min(Math.floor(Math.log(bytes) / Math.log(kilobyte)), sizes.length - 1);
    const value = bytes / Math.pow(kilobyte, index);
    const precision = Math.min(6, Math.max(0, Math.floor(fractionDigits)));
    return `${value.toFixed(precision)} ${sizes[index]}`;
  };

  /**
   * Return local midnight for a date N days before today.
   */
  static getDaysAgo(days: number, date?: Date): Date {
    const now = date || new Date();
    const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
    return new Date(today.getTime() - days * 24 * 60 * 60 * 1000);
  }

  // Copy transcription text to the clipboard.
  static async copyToClipboard(
    text?: string,
    options?: {
      copiedCallback?: () => void;
      resetCallback?: () => void;
      failedCallback?: () => void;
      timeout?: number;
    }
  ) {
    if (!text) return;
    const { copiedCallback, resetCallback, failedCallback, timeout = 300 } = options || {};
    try {
      await navigator.clipboard.writeText(text);
      if (copiedCallback) copiedCallback();
    } catch (error) {
      logger.error('Failed to copy transcription to the clipboard', { error });
      if (failedCallback) failedCallback();
    } finally {
      if (resetCallback) setTimeout(() => resetCallback(), timeout);
    }
  }

  static getUrl(
    urlOrPath?: string,
    _options?: {
      utmSource?: string;
      utmMedium?: string;
      noUtm?: boolean;
    }
  ): string {
    const value = urlOrPath?.trim();
    if (!value) return ProductInfo.website;

    // Absolute support and repository links are opened unchanged. Relative paths resolve against the official website.
    try {
      return new URL(value).toString();
    } catch {
      return new URL(value.replace(/^\/+/, ''), `${ProductInfo.website}/`).toString();
    }
  }

  static async openUrl(url: string): Promise<void> {
    await openUrlPlugin(this.getUrl(url));
  }

  /**
   * Merge optional values over a complete default object.
   */
  static mergeWithDefaults<T extends object>(defaults: T, options?: Partial<T>): T {
    const result = { ...defaults };
    if (options) {
      for (const key of Object.keys(defaults) as (keyof T)[]) {
        const value = options[key];
        result[key] = value ?? defaults[key];
      }
    }
    return result;
  }
}
