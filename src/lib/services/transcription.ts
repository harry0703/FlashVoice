import { TranscribeLanguageOptions, type TranscribeTask } from '@/lib/models';
import { I18nService } from '@/lib/i18n/service';

/**
 * Formatting helpers for transcription results.
 */
export class TranscriptionService {
  /**
   * Convert milliseconds to an SRT timecode.
   * @param ms Time in milliseconds.
   * @returns SRT timecode in HH:MM:SS,mmm format.
   */
  private static msToSrtTime(ms: number): string {
    const hours = Math.floor(ms / 3600000);
    const minutes = Math.floor((ms % 3600000) / 60000);
    const seconds = Math.floor((ms % 60000) / 1000);
    const milliseconds = ms % 1000;

    return (
      `${hours.toString().padStart(2, '0')}:` +
      `${minutes.toString().padStart(2, '0')}:` +
      `${seconds.toString().padStart(2, '0')},` +
      `${milliseconds.toString().padStart(3, '0')}`
    );
  }

  /**
   * Convert a language code to its localized display name.
   */
  static languageCodeToName(code: string): string {
    const option = TranscribeLanguageOptions.find(option => option.value === code);
    if (option) {
      return I18nService.t(option.labelKey);
    }
    return I18nService.t('transcribeLanguages.auto');
  }
  /**
   * Convert a transcription task to SRT subtitles.
   * @param task Transcription task.
   * @returns SRT-formatted subtitle text.
   *
   * @example SRT output:
   * ```
   * 1
   * 00:00:00,300 --> 00:00:07,000
   * Card games and video games can be addictive.
   *
   * 2
   * 00:00:07,200 --> 00:00:13,700
   * This can harm our health.
   * ```
   */
  static toSrt(task: TranscribeTask): string {
    if (!task.segments || task.segments.length === 0) {
      return '';
    }

    return task.segments
      .map((segment, index) => {
        const startTime = this.msToSrtTime(segment.start_ms);
        const endTime = this.msToSrtTime(segment.end_ms);
        const sequenceNumber = index + 1;

        // Trim trailing punctuation from each SRT segment before formatting.
        const text = segment.text.replace(/[\p{P}\p{S}]+$/u, '').trimEnd();
        return `${sequenceNumber}\n${startTime} --> ${endTime}\n${text}`;
      })
      .join('\n\n');
  }

  /**
   * Convert a transcription task to plain text by joining all segments.
   */
  static toText(task: TranscribeTask): string {
    if (!task.segments || task.segments.length === 0) {
      return task.result || '';
    }

    return task.segments.map(segment => segment.text).join('');
  }
}
