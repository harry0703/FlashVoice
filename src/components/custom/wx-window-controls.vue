<script setup lang="ts">
import { Button } from '@/components/ui/button';
import { commands } from '@tauri-windows';
import { Minus, Square, X, Copy } from '@lucide/vue';
import { createLogger } from '@/lib/utils/logger';
import { useI18n } from '@/lib/i18n';

const logger = createLogger('WindowControls');
const { t } = useI18n();

interface Props {
  isMaximized?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  isMaximized: false,
});

const minimizeWindow = async () => {
  try {
    await commands.windowMinimize({ type: 'main' });
  } catch (error) {
    logger.error('Failed to minimize main window', { error });
  }
};

const toggleMaximize = async () => {
  try {
    if (props.isMaximized) {
      await commands.windowUnmaximize({ type: 'main' });
    } else {
      await commands.windowMaximize({ type: 'main' });
    }
  } catch (error) {
    logger.error('Failed to toggle main-window maximized state', { error, isMaximized: props.isMaximized });
  }
};

const closeWindow = async () => {
  try {
    await commands.windowClose({ type: 'main' });
  } catch (error) {
    logger.error('Failed to close main window', { error });
  }
};
</script>

<template>
  <div class="flex items-center p-0 m-0 h-full text-primary">
    <Button
      size="sm"
      variant="ghost"
      :aria-label="t('common.minimize').value"
      class="window-control-btn hover:bg-gray-200 dark:hover:bg-gray-700"
      @click="minimizeWindow"
    >
      <Minus class="h-4 w-4" />
    </Button>

    <Button
      size="sm"
      variant="ghost"
      :aria-label="t(props.isMaximized ? 'common.restore' : 'common.maximize').value"
      class="window-control-btn hover:bg-gray-200 dark:hover:bg-gray-700"
      @click="toggleMaximize"
    >
      <Square v-if="!props.isMaximized" class="h-4 w-4" />
      <Copy v-else class="h-4 w-4" />
    </Button>

    <Button
      size="sm"
      variant="ghost"
      :aria-label="t('common.close').value"
      class="window-control-btn hover:bg-red-600 hover:text-white dark:hover:bg-red-600"
      @click="closeWindow"
    >
      <X class="h-4 w-4" />
    </Button>
  </div>
</template>

<style scoped>
@reference "@/assets/main.css";

.window-control-btn {
  @apply p-0 rounded-none h-full;
  aspect-ratio: 1 / 1;
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>
