<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch, defineAsyncComponent } from 'vue';
import { useUIStore, useConfigStore, useThemeStore, usePermissionStore, useColorStore } from '@/stores';
import { RecordingService } from '@/lib/services/recording';
import { ShortcutService } from '@/lib/services/shortcut';
import { UpdateService } from '@/lib/services/update';
import { WindowService } from '@/lib/services/window';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import MainLayout from '@/pages/index.vue';
import { Toaster } from 'vue-sonner';
import { useRecordingStore } from '@/stores/recording';
import { useTranscriptionStore } from '@/stores/transcription';
import { MenuEvents } from '@tauri-trayv2';
import 'vue-sonner/style.css';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('App');

const uiStore = useUIStore();
const configStore = useConfigStore();
const themeStore = useThemeStore();
const colorStore = useColorStore();
const recordingStore = useRecordingStore();
const transcriptionStore = useTranscriptionStore();
const permissionStore = usePermissionStore();
const isIndicator = window.location.pathname.includes('indicator');
const isAppReady = ref(false);
const IndicatorPage = defineAsyncComponent(() => import('@/pages/indicator/index.vue'));
const OnboardingDialog = defineAsyncComponent(() => import('@/pages/onboarding/index.vue'));
const appEventUnlisteners: UnlistenFn[] = [];

watch(
  () => permissionStore.accessibility,
  async (hasPermission, hadPermission) => {
    if (!isAppReady.value) return;

    if (hadPermission && !hasPermission) {
      logger.info('Accessibility permission revoked; stopping shortcut service');
      await ShortcutService.stop();
    }
  }
);

watch(
  () => configStore.color_theme,
  async newTheme => {
    if (isAppReady.value || !isIndicator) {
      await colorStore.applyTheme(newTheme);
    }
  }
);

onMounted(async () => {
  appEventUnlisteners.push(
    await listen(MenuEvents.OpenSettings, () => {
      uiStore.openSettings();
    })
  );

  appEventUnlisteners.push(
    await listen(MenuEvents.CheckUpdate, async () => {
      uiStore.checkUpdate();
    })
  );

  appEventUnlisteners.push(
    await listen(MenuEvents.ShowAbout, () => {
      uiStore.showAbout();
    })
  );

  await colorStore.init(configStore.color_theme);
  if (isIndicator) {
    return;
  }

  await permissionStore.init();

  await Promise.all([themeStore.init(), recordingStore.init(), RecordingService.init(), WindowService.init()]);

  if (permissionStore.hasAccessibilityPermission) {
    await ShortcutService.init();
  }

  isAppReady.value = true;

  void RecordingService.loadModel().catch(error =>
    logger.error('Failed to preload speech-recognition model', { error })
  );

  UpdateService.init();
});

onUnmounted(() => {
  for (const unlisten of appEventUnlisteners.splice(0)) {
    unlisten();
  }
  RecordingService.destroy();
  transcriptionStore.destroy();
  ShortcutService.destroy();
  permissionStore.destroy();
});
</script>

<template>
  <IndicatorPage v-if="isIndicator" />
  <MainLayout v-else />

  <OnboardingDialog v-if="!isIndicator && isAppReady" />
  <Toaster />
</template>
