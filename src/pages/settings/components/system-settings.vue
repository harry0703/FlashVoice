<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue';
import { Switch } from '@/components/ui/switch';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useThemeStore, useAppInfoStore, useConfigStore, COLOR_THEMES } from '@/stores';
import { WindowService } from '@/lib/services/window';
import { enable, isEnabled, disable } from '@tauri-apps/plugin-autostart';
import { Settings, Moon, Sun, Monitor, Languages, Palette } from '@lucide/vue';
import WxSettingsHeader from './wx-settings-header.vue';
import WxSettingsItem from './wx-settings-item.vue';
import type { BasicColorSchema } from '@vueuse/core';
import type { Component } from 'vue';
import { LOCALE_NAMES, type SupportedLocale } from '@/lib/i18n/types';
import { useI18n } from '@/lib/i18n/composable';
import { createLogger } from '@/lib/utils/logger';

const themeStore = useThemeStore();
const appInfoStore = useAppInfoStore();
const configStore = useConfigStore();
const autoStart = ref(false);
const { t } = useI18n();
const logger = createLogger('SystemSettings');

onMounted(async () => {
  try {
    autoStart.value = await isEnabled();
  } catch (error) {
    logger.error('Failed to read launch-at-login state', { error });
  }
});

watch(autoStart, async val => {
  try {
    if (val) {
      await enable();
    } else {
      await disable();
    }
  } catch (error) {
    logger.error('Failed to update launch-at-login state', { error, enabled: val });
    autoStart.value = !val;
  }
});

watch(
  () => configStore.show_in_dock,
  async val => {
    await WindowService.setDockVisibility(val);
  }
);

interface ThemeOption {
  value: BasicColorSchema;
  label: string;
  icon: Component;
}

const themeOptions = computed<ThemeOption[]>(() => [
  { value: 'light', label: t('settings.theme.light').value, icon: Sun },
  { value: 'dark', label: t('settings.theme.dark').value, icon: Moon },
  { value: 'auto', label: t('settings.theme.system').value, icon: Monitor },
]);

const currentTheme = computed(() => themeStore.userThemePreference);

const currentThemeIcon = computed(() => {
  const option = themeOptions.value.find(t => t.value === currentTheme.value);
  return option?.icon || Monitor;
});

interface LocaleOption {
  value: SupportedLocale;
  label: string;
}

const localeOptions = computed<LocaleOption[]>(() => [
  ...Object.entries(LOCALE_NAMES).map(([value, label]) => ({
    value: value as SupportedLocale,
    label,
  })),
]);

const colorThemes = COLOR_THEMES;
const currentColorTheme = computed(() => configStore.color_theme);

const setColorTheme = (themeId: string) => {
  configStore.color_theme = themeId;
};
</script>

<template>
  <div class="space-y-8 px-1">
    <section class="space-y-4">
      <WxSettingsHeader :icon="Settings" :title="t('settings.general.title').value" />

      <div class="space-y-2">
        <WxSettingsItem
          v-model="autoStart"
          :title="t('settings.general.autoStart').value"
          :description="t('settings.general.autoStartDesc').value"
        />

        <WxSettingsItem
          v-if="appInfoStore.isMac"
          v-model="configStore.show_in_dock"
          :title="
            appInfoStore.isMac ? t('settings.general.showInDock').value : t('settings.general.showInTaskbar').value
          "
        >
          <template #description>
            <p class="text-xs text-muted-foreground mt-1">
              {{ t('settings.general.showInDockDesc', { location: appInfoStore.isMac ? 'Dock' : 'Taskbar' }).value }}
            </p>
          </template>
          <template #default>
            <Switch v-model:model-value="configStore.show_in_dock" />
          </template>
        </WxSettingsItem>
      </div>
    </section>

    <section class="space-y-4">
      <WxSettingsHeader :icon="Languages" :title="t('settings.language.title').value" />

      <div class="space-y-2 text-foreground">
        <Select v-model="configStore.ui_locale">
          <SelectTrigger class="w-full">
            <SelectValue :placeholder="t('settings.transcribe.selectLanguage').value" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem v-for="option in localeOptions" :key="option.value" :value="option.value">
              {{ option.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </section>

    <section class="space-y-4">
      <WxSettingsHeader :icon="currentThemeIcon" :title="t('settings.theme.title').value" />

      <div class="grid grid-cols-3 gap-2">
        <button
          v-for="option in themeOptions"
          :key="option.value"
          type="button"
          :class="[
            'flex flex-row items-center justify-center gap-2 p-4 border rounded-lg transition-all',
            'hover:bg-muted/50 focus:outline-none focus:ring-0 focus:ring-primary focus:ring-offset-0',
            currentTheme === option.value
              ? 'border-accent-foreground bg-muted shadow-sm text-foreground'
              : 'border-border text-muted-foreground',
          ]"
          @click="themeStore.setTheme(option.value)"
        >
          <component :is="option.icon" class="w-5 h-5" />
          <span class="text-sm font-medium">{{ option.label }}</span>
        </button>
      </div>
    </section>

    <section class="space-y-4">
      <WxSettingsHeader :icon="Palette" :title="t('settings.colorTheme.title').value" />

      <div class="grid grid-cols-4 gap-3">
        <button
          v-for="theme in colorThemes"
          :key="theme.id"
          type="button"
          :class="[
            'relative flex flex-col items-center gap-2 p-3 border rounded-lg transition-all',
            'hover:bg-muted/50 focus:outline-none focus:ring-0',
            currentColorTheme === theme.id ? 'border-accent-foreground bg-muted shadow-sm' : 'border-border',
          ]"
          @click="setColorTheme(theme.id)"
        >
          <div class="flex gap-1">
            <div
              class="w-4 h-4 rounded-full border border-border/50"
              :style="{ backgroundColor: theme.previewColors.primary }"
            />
            <div
              class="w-4 h-4 rounded-full border border-border/50"
              :style="{ backgroundColor: theme.previewColors.secondary }"
            />
            <div
              class="w-4 h-4 rounded-full border border-border/50"
              :style="{ backgroundColor: theme.previewColors.accent }"
            />
          </div>
          <span
            :class="[
              'text-xs font-medium truncate w-full text-center',
              currentColorTheme === theme.id ? 'text-foreground' : 'text-muted-foreground',
            ]"
          >
            {{ t(theme.name).value }}
          </span>
          <div
            v-if="currentColorTheme === theme.id"
            class="absolute -top-1 -right-1 w-4 h-4 bg-accent-foreground rounded-full flex items-center justify-center"
          >
            <svg class="w-2.5 h-2.5 text-background" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
            </svg>
          </div>
        </button>
      </div>
    </section>
  </div>
</template>
