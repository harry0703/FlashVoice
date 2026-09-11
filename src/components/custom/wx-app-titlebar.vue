<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { useAppInfoStore } from '@/stores';
import WxWindowControls from './wx-window-controls.vue';
import WxIconLogo from '@/components/icon/wx-icon-logo.vue';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { events as windowsEvents } from '@tauri-windows';
import { useI18n } from '@/lib/i18n/composable';
const { t } = useI18n();
const appInfoStore = useAppInfoStore();

const isWindows = ref(false);
const isFullScreen = ref(false);
const isMaximized = ref(false);

let unlistenWindowStateChanged: UnlistenFn | null = null;

onMounted(async () => {
  unlistenWindowStateChanged = await windowsEvents.windowStateChanged.listen(event => {
    const { is_fullscreen, is_maximized } = event.payload;
    if (is_fullscreen !== isFullScreen.value) {
      isFullScreen.value = is_fullscreen;
    }
    if (is_maximized !== isMaximized.value) {
      isMaximized.value = is_maximized;
    }
  });
  isWindows.value = appInfoStore.hasCustomTitlebar;
});

onUnmounted(() => {
  if (unlistenWindowStateChanged) {
    unlistenWindowStateChanged();
  }
});
</script>

<template>
  <header data-tauri-drag-region class="flex items-center justify-between h-10 wx-titlebar z-50">
    <div data-tauri-drag-region class="flex items-center justify-between w-full px-4">
      <div v-if="appInfoStore.hasCustomTitlebar" data-tauri-drag-region class="flex items-center justify-center gap-2">
        <WxIconLogo class="w-6 h-6" />
        <div class="text-base text-primary">{{ t('product.name') }}</div>
      </div>
    </div>
    <WxWindowControls v-if="isWindows" :is-maximized="isMaximized" />
  </header>
</template>
