import { describe, expect, it } from 'vitest';
import { FileUtils } from '@/lib/utils/file';

describe('file path helpers', () => {
  it.each([
    ['/tmp/recording.MP3', 'mp3'],
    ['C:\\recordings\\meeting.tar.WAV', 'wav'],
    ['/tmp/.hidden', ''],
    ['/tmp/recording.', ''],
    ['', ''],
  ])('extracts a normalized extension from %s', (filePath, expected) => {
    expect(FileUtils.getFileExtension(filePath)).toBe(expected);
  });

  it('joins recording paths with the platform separator supplied by Tauri', () => {
    const mutableFileUtils = FileUtils as unknown as { _recordingsDir: string };
    const previousDirectory = mutableFileUtils._recordingsDir;

    try {
      mutableFileUtils._recordingsDir = '/tmp/flashvoice/';
      expect(FileUtils.getRecordingFilePath('session-1')).toBe('/tmp/flashvoice/session-1.wav');

      mutableFileUtils._recordingsDir = 'C:\\FlashVoice\\recordings\\';
      expect(FileUtils.getRecordingFilePath('session-2')).toBe('C:\\FlashVoice\\recordings\\session-2.wav');
    } finally {
      mutableFileUtils._recordingsDir = previousDirectory;
    }
  });
});
