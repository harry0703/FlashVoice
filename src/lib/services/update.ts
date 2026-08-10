import { check, Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { ToastUtils, createLogger } from '@/lib/utils';
import type { ExternalToast } from 'vue-sonner';
import type { Component } from 'vue';
import { h } from 'vue';
import WxUpdateToast from '@/components/custom/wx-update-toast.vue';
import { useAppInfoStore } from '@/stores/appinfo';
import { useI18n } from '@/lib/i18n/composable';
import { I18nService } from '@/lib/i18n/service';
import { commands as miscCommands } from '@tauri-misc';

const logger = createLogger('UpdateService');

function getErrorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * Update download progress.
 */
export interface DownloadProgress {
  chunkLength: number;
  contentLength?: number;
  downloaded: number;
  percentage: number;
}

/**
 * Application update service.
 *
 * Startup checks update navigation state without opening a dialog. User-initiated checks show the dialog directly.
 */
export class UpdateService {
  private static pendingUpdate: Update | null | undefined = undefined;
  private static downloadProgress: DownloadProgress | null = null;
  private static toastId: string | number | null = null;

  private static dismissToast() {
    if (this.toastId) {
      ToastUtils.dismiss(this.toastId);
      this.toastId = null;
    }
  }

  private static toastLoading(message: string, data?: ExternalToast) {
    this.dismissToast();
    this.toastId = ToastUtils.loading(message, data);
  }

  private static toastSuccess(message: string, data?: ExternalToast) {
    this.dismissToast();
    this.toastId = ToastUtils.success(message, data);
  }

  private static toastError(message: string, data?: ExternalToast) {
    this.dismissToast();
    this.toastId = ToastUtils.error(message, data);
  }

  private static toastCustom(component: Component, data?: ExternalToast) {
    this.dismissToast();
    this.toastId = ToastUtils.custom(component, data);
  }

  static appInfoStore() {
    return useAppInfoStore();
  }

  /**
   * Return the initialized i18n translation function.
   */
  private static t(key: string) {
    const { t } = useI18n();
    return t(key).value;
  }

  /**
   * Reset state so another update check can run.
   */
  static resetUpdateState(): void {
    this.pendingUpdate = undefined;
    this.downloadProgress = null;
    this.appInfoStore().clearUpdateInfo();
  }

  static init(): void {
    // Delay the background check so startup work completes first.
    setTimeout(() => {
      // checkForUpdate converts network failures to null; void marks this intentionally detached background task.
      void this.checkForUpdate(true);
    }, 5000);
  }

  /**
   * Check for an available update.
   * @param silent Update store state without opening a dialog when true.
   * @returns Update metadata, or null when no update is available or the check fails.
   */
  static async checkForUpdate(silent = false): Promise<Update | null> {
    try {
      if (this.pendingUpdate === undefined) {
        if (!silent) {
          this.toastLoading(this.t('update.checking'));
        }
        // Rust owns the installation identity, system metadata, and header protocol. The frontend forwards the
        // resulting headers unchanged to the official updater.
        const headers = await miscCommands.getUpdateRequestHeaders(I18nService.getCurrentLocale());
        this.pendingUpdate = await check({ headers });
      }

      if (this.pendingUpdate) {
        // Update navigation notification state.
        this.appInfoStore().setUpdateInfo(this.pendingUpdate);

        if (!silent) {
          // User-initiated checks display details immediately.
          this.showUpdateDialog();
        }

        return this.pendingUpdate;
      } else {
        if (!silent) {
          this.toastSuccess(this.t('update.latestVersion'));
        }

        return null;
      }
    } catch (error: unknown) {
      logger.error('Failed to check for updates', { error });

      if (!silent) {
        this.toastError(this.t('update.checkFailed'), {
          description: getErrorMessage(error),
        });
      }

      return null;
    }
  }

  /**
   * Show update details after a user action.
   */
  static showUpdateDialog(): void {
    if (!this.pendingUpdate) {
      logger.warn('No update is available');
      return;
    }

    this.toastCustom(
      h(WxUpdateToast, {
        update: this.pendingUpdate,
        onUpdate: () => {
          this.dismissToast();
          this.startDownload();
        },
        onCancel: () => {
          this.dismissToast();
        },
      }),
      {
        duration: 6000 * 1000,
        closeButton: false,
      }
    );
  }

  /**
   * Download the available update.
   */
  static async startDownload(): Promise<void> {
    if (!this.pendingUpdate) {
      this.toastError(this.t('update.noUpdateAvailable'));
      return;
    }

    let downloadSuccess = false;
    try {
      this.downloadProgress = {
        chunkLength: 0,
        downloaded: 0,
        percentage: 0,
      };

      this.toastLoading(this.t('update.downloading'));

      await this.pendingUpdate.downloadAndInstall(
        event => {
          if (event.event === 'Started') {
            this.downloadProgress = {
              chunkLength: 0,
              contentLength: event.data.contentLength,
              downloaded: 0,
              percentage: 0,
            };
          } else if (event.event === 'Progress') {
            if (this.downloadProgress) {
              this.downloadProgress.downloaded += event.data.chunkLength;
              if (this.downloadProgress.contentLength) {
                this.downloadProgress.percentage = Math.round(
                  (this.downloadProgress.downloaded / this.downloadProgress.contentLength) * 100
                );
              }
            }
          } else if (event.event === 'Finished') {
            downloadSuccess = true;
            this.toastSuccess(this.t('update.downloadComplete'), {
              description: this.t('update.downloadCompleteDesc'),
            });
          }
        },
        {
          headers: {},
        }
      );
    } catch (error: unknown) {
      logger.error('Failed to download update', { error });
      downloadSuccess = false;
      this.toastError(this.t('update.downloadFailed'), {
        description: getErrorMessage(error),
        action: {
          label: this.t('update.retry'),
          onClick: () => this.startDownload(),
        },
        duration: 30 * 1000,
      });
    }

    // Restart automatically after a successful download to complete installation.
    if (downloadSuccess) {
      setTimeout(() => {
        this.installUpdate();
      }, 2000);
    }
  }

  /**
   * Install the downloaded update and restart the application.
   */
  static async installUpdate(): Promise<void> {
    try {
      this.toastLoading(this.t('update.installing'), {
        description: this.t('update.installingDesc'),
      });

      // Restart to apply the update.
      await relaunch();
    } catch (error) {
      logger.error('Failed to install update', { error });

      this.toastError(this.t('update.installFailed'), {
        description: error instanceof Error ? error.message : this.t('update.installError'),
        action: {
          label: this.t('update.retry'),
          onClick: () => this.installUpdate(),
        },
      });
    }
  }
}
