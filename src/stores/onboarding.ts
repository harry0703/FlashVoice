/**
 * Onboarding Store
 *
 * First-run onboarding state for permissions, shortcuts, and model download.
 */
import { defineStore } from 'pinia';
import { FileUtils } from '@/lib/utils';
import { isJsonObject } from '@/lib/persistence/validation';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('OnboardingStore');

/** Onboarding flow state. */
export interface OnboardingState {
  /** Whether onboarding has completed. */
  isCompleted: boolean;
  /** Whether the onboarding dialog is visible. */
  isDialogOpen: boolean;
  /** Current one-based step index. */
  currentStep: number;
  /** Whether state has initialized. */
  isInitialized: boolean;
}

/** Persisted onboarding configuration. */
interface OnboardingConfig {
  isCompleted: boolean;
  completedAt?: number;
}

export const useOnboardingStore = defineStore('onboarding', {
  state: (): OnboardingState => ({
    isCompleted: false,
    isDialogOpen: false,
    currentStep: 1,
    isInitialized: false,
  }),

  getters: {
    /** Whether onboarding should be shown. */
    shouldShowOnboarding: state => !state.isCompleted,

    /** Total steps for the current platform. */
    totalSteps: () => 4,
  },

  actions: {
    /**
     * Initialize onboarding from persisted completion state.
     */
    async init(): Promise<void> {
      if (this.isInitialized) return;

      try {
        const value = await FileUtils.readJsonFile(FileUtils.onboardingConfigFile);
        const config: OnboardingConfig | null =
          isJsonObject(value) && typeof value.isCompleted === 'boolean'
            ? {
                isCompleted: value.isCompleted,
                completedAt: typeof value.completedAt === 'number' ? value.completedAt : undefined,
              }
            : null;

        if (config) {
          this.isCompleted = config.isCompleted;
        } else {
          // First run requires onboarding.
          this.isCompleted = false;
        }

        this.isInitialized = true;

        // Open the flow automatically until it is completed.
        if (!this.isCompleted) {
          logger.info('First-run onboarding opened');
          this.openDialog();
        }
      } catch (error) {
        logger.error('Failed to initialize onboarding state', { error });
        this.isInitialized = true;
      }
    },

    /**
     * Open the onboarding dialog.
     */
    openDialog() {
      this.isDialogOpen = true;
      this.currentStep = 1;
    },

    /**
     * Close the onboarding dialog.
     */
    closeDialog() {
      this.isDialogOpen = false;
    },

    /**
     * Advance to the next step.
     */
    nextStep() {
      if (this.currentStep < this.totalSteps) {
        this.currentStep++;
      }
    },

    /**
     * Return to the previous step.
     */
    prevStep() {
      if (this.currentStep > 1) {
        this.currentStep--;
      }
    },

    /**
     * Move to a specific step.
     */
    goToStep(step: number) {
      if (step >= 1 && step <= this.totalSteps) {
        this.currentStep = step;
      }
    },

    /**
     * Complete onboarding.
     */
    async completeOnboarding() {
      this.isCompleted = true;
      this.isDialogOpen = false;

      try {
        const config: OnboardingConfig = {
          isCompleted: true,
          completedAt: Date.now(),
        };
        await FileUtils.writeJsonFile(FileUtils.onboardingConfigFile, config);
      } catch (error) {
        logger.error('Failed to save onboarding completion state', { error });
      }
    },

    /**
     * Reset onboarding for tests or a guided rerun.
     */
    async resetOnboarding() {
      this.isCompleted = false;
      this.currentStep = 1;

      try {
        const config: OnboardingConfig = {
          isCompleted: false,
        };
        await FileUtils.writeJsonFile(FileUtils.onboardingConfigFile, config);
      } catch (error) {
        logger.error('Failed to reset onboarding state', { error });
      }
    },

    /**
     * Skip onboarding while marking it complete.
     */
    async skipOnboarding() {
      await this.completeOnboarding();
    },
  },
});
