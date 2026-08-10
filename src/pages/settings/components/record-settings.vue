<script setup lang="ts">
import { computed, watch } from 'vue';
import { Button } from '@/components/ui/button';
import WxPermissionPrompt from '@/components/custom/wx-permission-prompt.vue';
import WxShortcutCard from '@/components/custom/wx-shortcut-card.vue';
import { Mic, Volume2, Keyboard, Check, Hand, Settings } from '@lucide/vue';
import WxSettingsHeader from './wx-settings-header.vue';
import WxSettingsItem from './wx-settings-item.vue';
import { ShortcutType } from '@/lib/models';
import { useConfigStore } from '@/stores/config';
import { useAppInfoStore } from '@/stores/appinfo';
import { usePermissionStore } from '@/stores/permission';
import { FileUtils, ToastUtils } from '@/lib/utils';
import { relaunch } from '@tauri-apps/plugin-process';
import { useI18n } from '@/lib/i18n/composable';
import { commands as miscCommands } from '@tauri-misc';
import { createLogger } from '@/lib/utils/logger';

const { t } = useI18n();
const logger = createLogger('RecordingSettings');

// Stores
const configStore = useConfigStore();
const appInfo = useAppInfoStore();
const permissionStore = usePermissionStore();
const isMac = computed(() => appInfo.isMac);

watch(
  () => permissionStore.hasMicrophonePermission,
  hasPermission => {
    if (!hasPermission && configStore.record_mic) {
      configStore.record_mic = false;
    }
  }
);

watch(
  () => permissionStore.hasSystemAudioPermission,
  hasPermission => {
    if (!hasPermission && configStore.record_system) {
      configStore.record_system = false;
    }
  }
);

watch(
  () => configStore.play_sound_effects,
  newValue => {
    if (newValue) {
      miscCommands.playSoundEffect('DictationStart');
    }
  }
);

const openRecordingsDir = async () => {
  await FileUtils.openPath(FileUtils.recordingsDir);
};

async function restartApp() {
  try {
    await relaunch();
  } catch (error) {
    logger.error('Failed to restart application', { error });
    ToastUtils.error(t('common.restartFailed').value);
  }
}
</script>

<template>
  <div class="space-y-8 px-1">
    <section class="space-y-4">
      <WxSettingsHeader :icon="Keyboard" :title="t('settings.shortcut.title').value"> </WxSettingsHeader>

      <WxPermissionPrompt
        v-if="permissionStore.shouldShowAccessibilityPrompt"
        size="sm"
        :icon="Hand"
        :title="t('settings.shortcut.accessibilityNeeded').value"
        :description="t('settings.shortcut.accessibilityDesc').value"
        @request="permissionStore.requestAccessibilityPermission"
        @settings="permissionStore.openAccessibilitySettings"
      />

      <WxPermissionPrompt
        v-if="permissionStore.accessibilityJustGranted"
        size="sm"
        variant="success"
        :icon="Check"
        :title="t('settings.shortcut.accessibilityGranted').value"
        :description="t('settings.shortcut.accessibilityGrantedDesc').value"
        @restart="restartApp"
      />

      <div class="space-y-2">
        <WxSettingsItem
          v-for="shortcut in configStore.shortcutItems"
          :key="shortcut.id"
          :title="t(shortcut.name).value"
          :description="t(shortcut.description).value"
        >
          <WxShortcutCard
            v-if="shortcut.editable"
            compact
            show-delete
            :shortcut-type="shortcut.id as ShortcutType"
            :is-mac="isMac"
          />
        </WxSettingsItem>
      </div>
    </section>

    <div class="space-y-4">
      <WxSettingsHeader :icon="Mic" :title="t('settings.record.sourceTitle').value" />
      <div class="space-y-2">
        <WxSettingsItem
          v-model="configStore.record_mic"
          :icon="Mic"
          :title="t('settings.record.microphone').value"
          :description="t('settings.record.microphoneDesc').value"
          :disabled="isMac && !permissionStore.hasMicrophonePermission"
        >
          <template #footer>
            <WxPermissionPrompt
              v-if="permissionStore.shouldShowMicrophonePrompt"
              size="sm"
              class="mt-3"
              :title="t('settings.record.needMicPermission').value"
              :is-requesting="permissionStore.isRequestingMicrophone"
              @request="permissionStore.requestMicrophonePermission"
              @settings="permissionStore.openMicrophoneSettings"
            />
          </template>
        </WxSettingsItem>

        <WxSettingsItem
          v-model="configStore.record_system"
          :icon="Volume2"
          :title="t('settings.record.systemAudio').value"
          :description="t('settings.record.systemAudioDesc').value"
          :disabled="isMac && !permissionStore.hasSystemAudioPermission"
        >
          <template #footer>
            <WxPermissionPrompt
              v-if="permissionStore.shouldShowSystemAudioPrompt"
              size="sm"
              class="mt-3"
              :title="t('settings.record.needSystemAudioPermission').value"
              :is-requesting="permissionStore.isRequestingSystemAudio"
              @request="permissionStore.requestSystemAudioPermission"
              @settings="permissionStore.openSystemAudioSettings"
            />
          </template>
        </WxSettingsItem>
      </div>
    </div>

    <div class="space-y-4">
      <WxSettingsHeader :icon="Settings" :title="t('settings.general.title').value" />
      <div class="space-y-2">
        <WxSettingsItem
          v-model="configStore.show_live_text"
          :title="t('settings.record.showTranscriptionText').value"
          :description="t('settings.record.showTranscriptionTextDesc').value"
        />

        <WxSettingsItem
          v-model="configStore.play_sound_effects"
          :title="t('settings.record.playSoundEffects').value"
          :description="t('settings.record.playSoundEffectsDesc').value"
        />

        <WxSettingsItem
          v-model="configStore.auto_inject_text"
          :title="t('settings.record.autoInjectText').value"
          :description="t('settings.record.autoInjectTextDesc').value"
        />

        <WxSettingsItem
          v-model="configStore.save_audio"
          :title="t('settings.record.saveRecording').value"
          :description="t('settings.record.saveRecordingDesc').value"
        />

        <WxSettingsItem :title="t('settings.record.storageLocation').value" :description="FileUtils.recordingsDir">
          <Button variant="outline" size="sm" class="text-foreground" @click="openRecordingsDir">
            {{ t('settings.record.openRecordingFolder').value }}
          </Button>
        </WxSettingsItem>
      </div>
    </div>
  </div>
</template>
