import { defineStore } from 'pinia';
import { SttModels, type SttModel, type SttModelStatus } from '@/lib/models';
import { FileUtils, ToastUtils, getErrorMessage } from '@/lib/utils';
import { useConfigStore } from './config';
import { ProductInfo } from '@/lib/models/product';
import { useI18n } from '@/lib/i18n/composable';
import { createLogger } from '@/lib/utils/logger';
import { I18nService } from '@/lib/i18n/service';

const { t } = useI18n();
const logger = createLogger('ModelStore');

/**
 * Global STT model download and availability state that survives settings-page navigation.
 */
export const useModelStore = defineStore('model', {
  state: () => ({
    /**
     * Model state keyed by filename, including availability, active download, and progress.
     */
    modelStatuses: SttModels.reduce(
      (acc, model) => {
        acc[model.filename] = { exists: false, valid: false, downloading: false, progress: 0 };
        return acc;
      },
      {} as Record<string, SttModelStatus>
    ),
    /** Whether model state has initialized. */
    isInitialized: false,
  }),

  getters: {
    /**
     * Every desktop platform uses Sherpa/SenseVoice ONNX to avoid duplicate download, inference, and support paths.
     */
    platformSttModels: () => SttModels,
    /**
     * Return whether a model is downloading.
     */
    isDownloading:
      state =>
      (filename: string): boolean => {
        return state.modelStatuses[filename]?.downloading ?? false;
      },

    /**
     * Return model download progress.
     */
    getProgress:
      state =>
      (filename: string): number => {
        return state.modelStatuses[filename]?.progress ?? 0;
      },

    /**
     * Return whether a model exists locally.
     */
    modelExists:
      state =>
      (filename: string): boolean => {
        return state.modelStatuses[filename]?.valid ?? false;
      },

    /**
     * Return all active model downloads.
     */
    downloadingModels: state => {
      return Object.entries(state.modelStatuses)
        .filter(([_, status]) => status.downloading)
        .map(([filename]) => filename);
    },
  },

  actions: {
    /**
     * Initialize state by checking every supported model.
     */
    async init() {
      if (this.isInitialized) return;

      await this.refreshModelStatuses();

      this.isInitialized = true;
    },

    /**
     * Refresh model availability.
     */
    async refreshModelStatuses() {
      for (const model of SttModels) {
        const exists = await FileUtils.modelExists(model.filename);
        const status = this.modelStatuses[model.filename];
        if (status) {
          status.exists = exists;
          try {
            status.valid = exists && (await FileUtils.getModelSize(model.filename)) === model.size;
            if (exists && !status.valid) {
              logger.warn('Speech-recognition model is incomplete or corrupted', {
                modelFilename: model.filename,
              });
            }
          } catch (error) {
            // A metadata permission failure is inconclusive. Keep an existing
            // model usable and let the native loader perform the final check.
            status.valid = exists;
            logger.warn('Could not validate speech-recognition model size', {
              error,
              modelFilename: model.filename,
            });
          }
        }
      }
    },

    /**
     * Download a model with integrity validation.
     */
    async downloadModel(model: SttModel) {
      const status = this.modelStatuses[model.filename];
      if (!status || status.downloading) return;

      status.downloading = true;
      status.progress = 0;
      const filePath = FileUtils.getModelFilePath(model.filename);
      let url = model.url;
      if (!url) {
        url = `${ProductInfo.serviceBaseUrl}/api/downloads/${model.filename}?type=model`;
      }
      try {
        await FileUtils.downloadFile(
          url,
          filePath,
          model.size,
          model.sha256,
          I18nService.getCurrentLocale(),
          (_downloaded, _total, progress) => {
            // Update progress only while the state entry still exists.
            const currentStatus = this.modelStatuses[model.filename];
            if (currentStatus) {
              currentStatus.progress = progress;
            }
          }
        );

        status.exists = true;
        status.valid = true;
        status.progress = 100;

        // Select a successfully downloaded model automatically.
        const configStore = useConfigStore();
        configStore.model_filename = model.filename;
      } catch (error) {
        await this.refreshModelStatuses();
        logger.error('Failed to download speech-recognition model', { error, modelFilename: model.filename });
        const title = t('components.modelListItem.downloadFailed').value;
        const errorMessage = getErrorMessage(error, '');
        ToastUtils.error(errorMessage ? `${title}: ${errorMessage}` : title);
      } finally {
        status.downloading = false;
      }
    },

    /**
     * Select a local model.
     */
    async selectModel(model: SttModel) {
      const status = this.modelStatuses[model.filename];
      if (!status?.valid) {
        ToastUtils.error(t('components.modelListItem.modelNotFound').value + ': ' + t(model.titleKey).value);
        return;
      }
      const configStore = useConfigStore();
      configStore.model_filename = model.filename;
    },

    /**
     * Return state for one model filename.
     */
    getModelStatus(filename: string): SttModelStatus | undefined {
      return this.modelStatuses[filename];
    },
  },
});
