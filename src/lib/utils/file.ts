import { appDataDir, join as pathJoin } from '@tauri-apps/api/path';
import { openPath, revealItemInDir } from '@tauri-apps/plugin-opener';
import { Channel, convertFileSrc } from '@tauri-apps/api/core';
import { exists, readFile, readTextFile, writeTextFile, mkdir, remove, rename, stat } from '@tauri-apps/plugin-fs';
import { save, type SaveDialogOptions } from '@tauri-apps/plugin-dialog';
import { commands as miscCommands, type DownloadProgress } from '@tauri-misc';
import { createLogger } from './logger';
import { isSafeLocalRecordId } from '@/lib/persistence/validation';

const logger = createLogger('FileUtils');
export class FileUtils {
  /**
   * Per-path JSON write queues.
   *
   * Settings, transcription progress, and recording state can save in rapid succession. Concurrent truncation could
   * let an older request overwrite newer state or leave partial JSON. Serialize each path while allowing unrelated
   * files to write concurrently.
   */
  private static readonly jsonWriteQueues = new Map<string, Promise<void>>();

  private static _appDataDir: string;

  private static _modelsDir: string;
  private static _recordingsDir: string;
  private static _transcriptionsDir: string;
  private static _logsDir: string;

  private static _configFile: string;
  private static _onboardingConfigFile: string;
  private static _recordingsConfigFile: string;
  private static _transcriptionsConfigFile: string;
  private static isInitialized = false;

  static get appDataDir(): string {
    return this._appDataDir;
  }
  static get modelsDir(): string {
    return this._modelsDir;
  }
  static get recordingsDir(): string {
    return this._recordingsDir;
  }
  static get transcriptionsDir(): string {
    return this._transcriptionsDir;
  }
  static get logsDir(): string {
    return this._logsDir;
  }

  static get configFile(): string {
    return this._configFile;
  }
  static get onboardingConfigFile(): string {
    return this._onboardingConfigFile;
  }
  static get recordingsConfigFile(): string {
    return this._recordingsConfigFile;
  }
  static get transcriptionsConfigFile(): string {
    return this._transcriptionsConfigFile;
  }

  static async init(): Promise<void> {
    if (this.isInitialized) return;

    const root = await appDataDir();

    this._appDataDir = root;

    this._modelsDir = await pathJoin(root, 'models');
    this._recordingsDir = await pathJoin(root, 'recordings');
    this._transcriptionsDir = await pathJoin(root, 'transcriptions');
    this._logsDir = await pathJoin(root, 'logs');

    const dirs = [this._modelsDir, this._recordingsDir, this._transcriptionsDir];
    // Ensure directories exist before initialization completes so immediate saves cannot race directory creation.
    await Promise.all(dirs.map(dir => mkdir(dir, { recursive: true })));

    this._configFile = await pathJoin(root, 'fv_config.json');
    this._onboardingConfigFile = await pathJoin(root, 'fv_onboarding.json');
    this._recordingsConfigFile = await pathJoin(root, 'fv_recordings.json');
    this._transcriptionsConfigFile = await pathJoin(root, 'fv_transcriptions.json');

    this.isInitialized = true;
  }

  /**
   * Join an initialized application directory with one trusted child name.
   *
   * These getters are synchronous, while Tauri's general-purpose path helpers are asynchronous. App directories are
   * already normalized by Tauri, so preserving their separator avoids a browser-side Node path polyfill.
   */
  private static joinAppPath(directory: string, childName: string): string {
    const separator = directory.includes('\\') && !directory.includes('/') ? '\\' : '/';
    return `${directory.replace(/[\\/]+$/, '')}${separator}${childName.replace(/^[\\/]+/, '')}`;
  }

  static getRecordingFilePath(sessionId: string): string {
    if (!isSafeLocalRecordId(sessionId)) {
      throw new Error('Invalid recording session id');
    }
    return this.joinAppPath(this.recordingsDir, `${sessionId}.wav`);
  }

  static async getRecordingFileUrl(sessionId: string): Promise<string> {
    const filePath = this.getRecordingFilePath(sessionId);
    return await this.convertFilePathToUrl(filePath);
  }

  static async convertFilePathToUrl(filePath: string): Promise<string> {
    if (!filePath) {
      return '';
    }
    if (!(await exists(filePath))) {
      return '';
    }
    // On Linux (WebKitGTK), GStreamer powers HTML5 <audio> and does not support
    // Tauri's custom `asset://` URI scheme, causing the audio player to fail with "Error".
    // Converting the local file into a Blob URL allows WebKitGTK to stream it from memory via appsrc.
    const isLinux = typeof window !== 'undefined' && /linux/i.test(navigator.userAgent);
    if (isLinux) {
      try {
        const bytes = await readFile(filePath);
        const ext = this.getFileExtension(filePath);
        const mimeType = ext === 'wav' ? 'audio/wav' : ext === 'mp3' ? 'audio/mpeg' : ext === 'm4a' ? 'audio/mp4' : 'audio/wav';
        const blob = new Blob([bytes], { type: mimeType });
        return URL.createObjectURL(blob);
      } catch (error) {
        logger.warn('Failed to create audio blob URL on Linux, falling back to convertFileSrc', { error, filePath });
      }
    }
    return convertFileSrc(filePath);
  }

  static async deleteRecordingsDir(): Promise<void> {
    if (await exists(this.recordingsDir)) {
      await remove(this.recordingsDir, {
        recursive: true,
      });
    }
  }

  static async deleteRecordingFile(sessionId: string): Promise<void> {
    const filePath = this.getRecordingFilePath(sessionId);
    if (await exists(filePath)) {
      await remove(filePath);
    }
  }

  /* Model file operations. */
  static async modelExists(filename?: string | null): Promise<boolean> {
    if (!filename) {
      return false;
    }
    const modelsDir = this.modelsDir;
    const filePath = this.joinAppPath(modelsDir, filename);
    return await exists(filePath);
  }

  // Return the downloaded model size.
  static async getModelSize(filename: string): Promise<number> {
    const modelsDir = this.modelsDir;
    const filePath = this.joinAppPath(modelsDir, filename);
    if (!(await exists(filePath))) {
      return 0;
    }
    return await this.getFileSize(filePath);
  }

  // Return the complete model path.
  static getModelFilePath(filename: string): string {
    return this.joinAppPath(this.modelsDir, filename);
  }

  /**
   * Download a model through the Rust backend.
   *
   * Streaming writes avoid holding the model in memory. The backend validates size and SHA-256 before renaming the
   * temporary file to its final path.
   *
   * @param expectedSize Exact expected size and maximum bytes accepted by the backend.
   * @param expectedSha256 Expected digest; a mismatch removes the temporary file.
   * @param language Current interface language used as anonymous request metadata.
   * @param onProgress Receives downloaded bytes, total bytes, and percentage from 0 to 100.
   */
  static async downloadFile(
    url: string,
    filePath: string,
    expectedSize: number,
    expectedSha256: string,
    language: string,
    onProgress: (loaded: number, total: number, progress: number) => void
  ): Promise<string> {
    try {
      // Create the progress callback channel.
      const progressChannel = new Channel<DownloadProgress>();
      progressChannel.onmessage = (progress: DownloadProgress) => {
        onProgress(progress.downloaded, progress.total, progress.progress);
      };

      logger.info('Starting speech-model download', { expectedSize });
      const resultPath = await miscCommands.downloadFile(
        url,
        filePath,
        expectedSize,
        expectedSha256,
        language,
        progressChannel
      );
      logger.info('Speech-model download completed', { expectedSize });

      return resultPath;
    } catch (error) {
      logger.error('Speech-model download failed', { error, expectedSize });
      throw error;
    }
  }

  /* Text file operations. */
  static async readTextFile(filePath: string): Promise<string> {
    const tempPath = `${filePath}.tmp`;
    // Windows rename cannot replace an existing file, so writes remove the old target first. If the process exits
    // between deletion and rename, the temporary file still contains complete data and is restored on the next read.
    if (!(await exists(filePath)) && (await exists(tempPath))) {
      await rename(tempPath, filePath);
      logger.warn('Recovered configuration from an interrupted atomic write', { fileName: this.getFileName(filePath) });
    }
    if (!(await exists(filePath))) {
      return '';
    }
    return await readTextFile(filePath);
  }

  static async writeTextFile(filePath: string, content: string): Promise<void> {
    await writeTextFile(filePath, content);
  }

  static async readJsonFile<T = unknown>(filePath: string): Promise<T | null> {
    const content = await this.readTextFile(filePath);
    if (!content) {
      return null;
    }
    try {
      return JSON.parse(content) as T;
    } catch (error) {
      // Quarantine malformed data so the application can start with defaults while preserving diagnostic evidence.
      const corruptPath = `${filePath}.corrupt-${Date.now()}`;
      try {
        await rename(filePath, corruptPath);
        logger.error('Malformed JSON configuration quarantined; using defaults', {
          error,
          backupFileName: this.getFileName(corruptPath),
        });
      } catch (renameError) {
        logger.error('Failed to quarantine malformed JSON configuration', {
          error,
          renameError,
          fileName: this.getFileName(filePath),
        });
      }
      return null;
    }
  }

  static async writeJsonFile(filePath: string, data: unknown): Promise<void> {
    // Snapshot reactive state before entering the queue so later mutations cannot change the requested write.
    const content = JSON.stringify(data, null, 2);
    const previousWrite = this.jsonWriteQueues.get(filePath) ?? Promise.resolve();
    const currentWrite = previousWrite
      .catch(() => {
        // A previous failure must not block later saves; the original caller still receives its rejection.
      })
      .then(async () => {
        const tempPath = `${filePath}.tmp`;
        try {
          // Write complete JSON to a sibling temporary file before replacing the target. On Windows the target must be
          // removed first; readTextFile restores a complete temporary file after an interruption in that small window.
          await writeTextFile(tempPath, content);
          if (await exists(filePath)) {
            await remove(filePath);
          }
          await rename(tempPath, filePath);
        } catch (error) {
          if (await exists(tempPath)) {
            await remove(tempPath).catch(() => undefined);
          }
          throw error;
        }
      });

    this.jsonWriteQueues.set(filePath, currentWrite);
    try {
      await currentWrite;
    } finally {
      if (this.jsonWriteQueues.get(filePath) === currentWrite) {
        this.jsonWriteQueues.delete(filePath);
      }
    }
  }

  static async openPath(filePath: string): Promise<void> {
    await openPath(filePath);
  }

  static async revealItemInDir(filePath: string): Promise<void> {
    await revealItemInDir(filePath);
  }

  static async saveFile(options?: SaveDialogOptions): Promise<string | null> {
    return await save(options);
  }

  // Return file size in bytes.
  static async getFileSize(filePath: string): Promise<number> {
    try {
      const stats = await stat(filePath);
      return stats.size;
    } catch (error) {
      // Zero is a valid empty-file size, so permission and I/O failures must remain errors instead of fake mismatches.
      logger.error('Failed to read file size', { error, fileName: this.getFileName(filePath) });
      throw error;
    }
  }

  // Return the final path component.
  static getFileName(filePath: string): string {
    // Split on either separator to avoid platform-dependent path.basename behavior in the WebView.
    let lastSeparator = filePath.lastIndexOf('/');
    if (lastSeparator === -1) {
      lastSeparator = filePath.lastIndexOf('\\');
    }
    if (lastSeparator === -1) {
      return filePath;
    }
    return filePath.substring(lastSeparator + 1);
  }

  static getFileExtension(filePath: string): string {
    const fileName = this.getFileName(filePath);
    const extensionStart = fileName.lastIndexOf('.');
    if (extensionStart <= 0 || extensionStart === fileName.length - 1) {
      return '';
    }
    return fileName
      .substring(extensionStart + 1)
      .toLowerCase()
      .trim();
  }
}
