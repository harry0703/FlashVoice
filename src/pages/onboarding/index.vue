<script setup lang="ts">
import party from 'party-js';
import { ref, computed, onMounted, watch } from 'vue';
import {
  ChevronRight,
  ChevronLeft,
  Keyboard,
  Download,
  PartyPopper,
  Mic,
  Volume2,
  Hand,
  FingerprintPattern,
  ArrowRight,
  ExternalLink,
} from '@lucide/vue';
import WxPermissionCard from './components/wx-permission-card.vue';
import WxDialogAlert from '@/components/custom/wx-dialog-alert.vue';
import WxStepper from '@/components/custom/wx-stepper.vue';
import WxModelListItem from '@/components/custom/wx-model-list-item.vue';
import WxShortcutCard from '@/components/custom/wx-shortcut-card.vue';
import { DialogContentRaw } from '@/components/ui/dialog';
import type { StepItem } from '@/components/custom/wx-stepper.vue';
import { Button } from '@/components/ui/button';
import { useOnboardingStore } from '@/stores/onboarding';
import { useConfigStore } from '@/stores/config';
import { useAppInfoStore } from '@/stores/appinfo';
import { usePermissionStore } from '@/stores/permission';
import { useModelStore } from '@/stores/model';
import { type SttModel, getLocalizedProductUrl, ShortcutType } from '@/lib/models';
import { motion, AnimatePresence } from 'motion-v';
import WxIconLogo from '@/components/icon/wx-icon-logo.vue';
import { useI18n } from '@/lib/i18n/composable';
import { Helper } from '@/lib/utils';

const onboardingStore = useOnboardingStore();
const configStore = useConfigStore();
const appInfoStore = useAppInfoStore();
const permissionStore = usePermissionStore();
const modelStore = useModelStore();
const { t, locale } = useI18n();

const isMac = computed(() => appInfoStore.isMac);

// macOS requires an additional permission step; other platforms skip it while
// retaining contiguous step numbers for the shared stepper component.
const steps = computed<StepItem[]>(() => {
  const baseSteps: StepItem[] = [];
  let stepNumber = 1;

  baseSteps.push({
    step: stepNumber++,
    title: t('onboarding.downloadModel').value,
    description: t('onboarding.downloadModel').value,
    icon: Download,
  });

  if (isMac.value) {
    baseSteps.push({
      step: stepNumber++,
      title: t('onboarding.authorizePermissions').value,
      description: t('onboarding.authorizePermissions').value,
      icon: FingerprintPattern,
    });
  }

  baseSteps.push({
    step: stepNumber++,
    title: t('onboarding.setShortcut').value,
    description: t('onboarding.setShortcut').value,
    icon: Keyboard,
  });

  baseSteps.push({
    step: stepNumber++,
    title: t('onboarding.startUsing').value,
    description: t('onboarding.startUsing').value,
    icon: PartyPopper,
  });

  return baseSteps;
});

const totalSteps = computed(() => steps.value.length);
const currentStep = computed(() => onboardingStore.currentStep);

const slideDirection = ref<'left' | 'right'>('right');

const allPermissionsGranted = computed(() => {
  if (!isMac.value) return true;
  return permissionStore.hasAllRequiredPermissions;
});

const hasShortcutConfigured = computed(() => true);

const selectedModel = ref<SttModel | null>(null);

const hasModelDownloaded = computed(() => {
  return Object.values(modelStore.modelStatuses).some(status => status.valid);
});

async function downloadModel(model: SttModel) {
  selectedModel.value = model;
  await modelStore.downloadModel(model);
}

async function selectModel(model: SttModel) {
  await modelStore.selectModel(model);
}

function canProceed(): boolean {
  const stepIndex = currentStep.value;

  if (isMac.value) {
    switch (stepIndex) {
      case 1:
        return hasModelDownloaded.value;
      case 2:
        return allPermissionsGranted.value;
      case 3:
        return hasShortcutConfigured.value;
      case 4:
        return true;
      default:
        return true;
    }
  } else {
    switch (stepIndex) {
      case 1:
        return hasModelDownloaded.value;
      case 2:
        return hasShortcutConfigured.value;
      case 3:
        return true;
      default:
        return true;
    }
  }
}

function nextStep() {
  if (currentStep.value < totalSteps.value) {
    const isEnteringFinalStep = currentStep.value + 1 === totalSteps.value;
    slideDirection.value = 'right';
    onboardingStore.nextStep();

    if (isEnteringFinalStep && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      // Wait until the final step transition has mounted its target element.
      setTimeout(() => {
        party.confetti(document.querySelector('.complete-container') as HTMLElement, {
          count: party.variation.range(30, 50),
          spread: party.variation.range(35, 45),
        });
      }, 400);
    }
  } else {
    completeOnboarding();
  }
}

function prevStep() {
  slideDirection.value = 'left';
  onboardingStore.prevStep();
}

async function completeOnboarding() {
  await onboardingStore.completeOnboarding();
}

async function skipOnboarding() {
  await onboardingStore.skipOnboarding();
}

onMounted(async () => {
  await onboardingStore.init();
  if (onboardingStore.isCompleted) {
    return;
  }
  await modelStore.init();
});

watch(
  () => onboardingStore.isDialogOpen,
  async newVal => {
    if (newVal) {
      // Downloads can finish while the dialog is closed, so refresh instead of
      // trusting the status captured during the initial onboarding mount.
      await modelStore.refreshModelStatuses();
    }
  }
);
</script>

<template>
  <WxDialogAlert :open="onboardingStore.isDialogOpen" @update:open="val => !val && skipOnboarding()">
    <DialogContentRaw
      class="sm:max-w-4xl min-h-[600px] h-[80vh] flex flex-col gap-0 p-6 overflow-hidden rounded-2xl"
      @interact-outside.prevent
    >
      <div class="shrink-0 border-b border-border pb-4">
        <div class="flex items-center gap-2 text-xl font-semibold mb-1 text-primary">
          <WxIconLogo class="w-11 h-11" />
          <div class="flex flex-col">
            <div class="text-xl font-semibold text-primary">
              {{ t('onboarding.welcome', { appName: t('product.name').value }) }}
            </div>
            <div class="text-xs text-muted-foreground font-normal">{{ t('product.description') }}</div>
          </div>
        </div>
      </div>

      <div class="p-6 shrink-0 w-xl mx-auto">
        <WxStepper :steps="steps" :current-step="currentStep" size="sm" />
      </div>

      <div class="flex-1 overflow-hidden relative">
        <AnimatePresence mode="wait">
          <motion.div
            v-if="currentStep === 1"
            key="step-model"
            class="absolute inset-0 overflow-y-auto px-8 py-4"
            :initial="{ opacity: 0, x: slideDirection === 'right' ? 50 : -50 }"
            :animate="{ opacity: 1, x: 0 }"
            :exit="{ opacity: 0, x: slideDirection === 'right' ? -50 : 50 }"
            :transition="{ duration: 0.3, ease: 'easeOut' }"
          >
            <div class="space-y-5">
              <div class="text-center mb-4">
                <p class="text-sm text-muted-foreground">{{ t('onboarding.downloadModelDesc').value }}</p>
              </div>

              <div class="space-y-2.5">
                <WxModelListItem
                  v-for="model in modelStore.platformSttModels"
                  :key="model.filename"
                  :model="model"
                  :status="modelStore.modelStatuses[model.filename]"
                  :selected="configStore.model_filename === model.filename"
                  show-recommend-badge
                  show-metrics
                  show-use-button
                  @download="downloadModel"
                  @select="selectModel"
                />
              </div>
            </div>
          </motion.div>

          <motion.div
            v-else-if="isMac && currentStep === 2"
            key="step-permissions"
            class="absolute inset-0 overflow-y-auto px-8 py-4"
            :initial="{ opacity: 0, x: slideDirection === 'right' ? 50 : -50 }"
            :animate="{ opacity: 1, x: 0 }"
            :exit="{ opacity: 0, x: slideDirection === 'right' ? -50 : 50 }"
            :transition="{ duration: 0.3, ease: 'easeOut' }"
          >
            <div class="space-y-5">
              <div class="text-center mb-4 gap-2 flex flex-row items-center justify-center">
                <div class="text-sm text-muted-foreground">{{ t('onboarding.permissionsNeeded') }}</div>
              </div>

              <div class="space-y-2">
                <WxPermissionCard
                  :icon="Hand"
                  :title="t('onboarding.accessibilityPermission').value"
                  :description="t('onboarding.accessibilityDesc').value"
                  :is-granted="permissionStore.hasAccessibilityPermission"
                  :animation-delay="0.3"
                  @request="permissionStore.requestAccessibilityPermission"
                  @open-settings="permissionStore.openAccessibilitySettings"
                />
                <WxPermissionCard
                  :icon="Mic"
                  :title="t('onboarding.microphonePermission').value"
                  :description="t('onboarding.microphoneDesc').value"
                  :is-granted="permissionStore.hasMicrophonePermission"
                  :is-requesting="permissionStore.isRequestingMicrophone"
                  :animation-delay="0.1"
                  @request="permissionStore.requestMicrophonePermission"
                  @open-settings="permissionStore.openMicrophoneSettings"
                />

                <WxPermissionCard
                  :icon="Volume2"
                  :title="t('onboarding.systemAudioPermission').value"
                  :description="t('onboarding.systemAudioDesc').value"
                  :is-granted="permissionStore.hasSystemAudioPermission"
                  :is-requesting="permissionStore.isRequestingSystemAudio"
                  :animation-delay="0.2"
                  @request="permissionStore.requestSystemAudioPermission"
                  @open-settings="permissionStore.openSystemAudioSettings"
                />
              </div>
            </div>
          </motion.div>

          <motion.div
            v-else-if="(isMac && currentStep === 3) || (!isMac && currentStep === 2)"
            key="step-shortcut"
            class="absolute inset-0 overflow-y-auto px-8 py-4"
            :initial="{ opacity: 0, x: slideDirection === 'right' ? 50 : -50 }"
            :animate="{ opacity: 1, x: 0 }"
            :exit="{ opacity: 0, x: slideDirection === 'right' ? -50 : 50 }"
            :transition="{ duration: 0.3, ease: 'easeOut' }"
          >
            <div class="space-y-4">
              <div class="text-sm text-muted-foreground text-center mb-4 gap-2 flex justify-center items-center">
                <div class="">{{ t('onboarding.setShortcutDesc') }}</div>
                <a
                  class="font-semibold flex justify-center items-center gap-1 hover:underline"
                  :href="Helper.getUrl(getLocalizedProductUrl(locale, '/help/keyboard-shortcut-rules'))"
                  target="_blank"
                >
                  <span>{{ t('common.learnMore') }}</span> <ExternalLink class="w-3 h-3" />
                </a>
              </div>

              <div class="space-y-3 text-primary">
                <WxShortcutCard
                  v-for="(shortcut, index) in configStore.shortcutItems"
                  :key="shortcut.id"
                  :shortcut-type="shortcut.id as ShortcutType"
                  :title="t(shortcut.name).value"
                  :description="t(shortcut.description).value"
                  :animation-delay="0.1 * (index + 1)"
                  show-delete
                  :is-mac="isMac"
                />
              </div>
            </div>
          </motion.div>

          <motion.div
            v-else-if="(isMac && currentStep === 4) || (!isMac && currentStep === 3)"
            key="step-complete"
            class="absolute inset-0 overflow-y-auto px-10 flex flex-col items-center justify-center"
            :initial="{ opacity: 0, scale: 0.9 }"
            :animate="{ opacity: 1, scale: 1 }"
            :exit="{ opacity: 0, scale: 0.9 }"
            :transition="{ duration: 0.4, ease: 'easeOut' }"
          >
            <div class="text-center space-y-6 w-full">
              <motion.div class="rounded-full flex items-center justify-center mx-auto complete-container">
                <PartyPopper class="w-20 h-20 text-primary" />
              </motion.div>

              <motion.div :initial="{ opacity: 0, y: 20 }" :animate="{ opacity: 1, y: 0 }" :transition="{ delay: 0.3 }">
                <h3 class="text-2xl font-semibold mb-2 text-primary">{{ t('onboarding.ready').value }}</h3>
                <div class="text-muted-foreground mx-auto">{{ t('onboarding.readyDesc').value }}</div>
              </motion.div>
            </div>
          </motion.div>
        </AnimatePresence>
      </div>

      <div class="px-6 pt-4 flex items-center justify-between bg-muted/10 shrink-0">
        <div>
          <Button v-if="currentStep > 1" variant="ghost" class="text-primary" @click="prevStep">
            <ChevronLeft class="w-4 h-4 mr-1" />
            {{ t('onboarding.prevStep').value }}
          </Button>
        </div>

        <div class="flex items-center gap-3">
          <Button variant="ghost" class="text-muted-foreground" @click="skipOnboarding">
            {{ t('onboarding.skipGuide').value }}
          </Button>

          <motion.div :while-hover="{ scale: 1.02 }" :while-tap="{ scale: 0.98 }">
            <Button v-if="currentStep < totalSteps" :disabled="!canProceed()" @click="nextStep">
              {{ t('onboarding.nextStep').value }}
              <ChevronRight class="w-4 h-4 ml-1" />
            </Button>

            <Button v-else @click="completeOnboarding">
              {{ t('onboarding.startNow').value }}
              <ArrowRight class="w-4 h-4 ml-1 animate-pulse" />
            </Button>
          </motion.div>
        </div>
      </div>
    </DialogContentRaw>
  </WxDialogAlert>
</template>

<style scoped>
@reference "@assets/main.css";
</style>
