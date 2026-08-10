<script setup lang="ts">
import { Keyboard } from '@lucide/vue';
import { HotkeyUtils } from '@/lib/utils/hotkey';
import { useConfigStore } from '@/stores/config';
import { useI18n } from '@/lib/i18n/composable';
import { useUIStore } from '@/stores/ui';
import { SettingsTabs } from '@/lib/models/ui';

const configStore = useConfigStore();
const { t } = useI18n();

function openRecordSettings() {
  useUIStore().openSettings(SettingsTabs.Record);
}
</script>

<template>
  <div class="flex-1">
    <div v-for="shortcut in configStore.shortcutItems" :key="shortcut.id">
      <div v-if="shortcut.keys.length > 0 && shortcut.usageTip" class="text-sm text-muted-foreground mt-1">
        <span class="font-medium">{{ t(shortcut.name).value }}: </span>
        <span class="whitespace-pre-wrap">{{ t(shortcut.usageTip).value.split('{keys}')[0] }}</span>
        <KbdGroup class="inline-flex mx-1">
          <Kbd v-for="key in shortcut.keys" :key="key" class="text-primary shadow-xs border border-border rounded-sm">
            {{ HotkeyUtils.getDisplaySymbol(key) }}
          </Kbd>
        </KbdGroup>
        <span class="whitespace-pre-wrap">{{ t(shortcut.usageTip).value.split('{keys}')[1] }}</span>
      </div>
      <div v-else>
        <div class="flex items-center text-sm text-muted-foreground">
          <div class="font-medium">{{ t(shortcut.name) }}:&nbsp;</div>
          <div>{{ t(shortcut.description) }}</div>
          <div
            class="flex items-center gap-1 cursor-pointer hover:text-primary text-xs ml-2"
            @click="openRecordSettings"
          >
            <Keyboard class="w-3 h-3" />
            {{ t('home.setShortcut') }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
