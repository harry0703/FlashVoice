<script setup lang="ts">
import { computed, type Component } from 'vue';
import { Button } from '@/components/ui/button';
import { AlertCircle, Settings, RefreshCw, Loader2 } from '@lucide/vue';
import { useI18n } from '@/lib/i18n';

const { t } = useI18n();

export interface PermissionPromptProps {
  variant?: 'warning' | 'success';

  size?: 'sm' | 'default';

  icon?: Component;

  title?: string;

  description?: string;

  showRequest?: boolean;

  showSettings?: boolean;

  showRestart?: boolean;

  requestText?: string;

  isRequesting?: boolean;

  settingsText?: string;

  restartText?: string;
}

const props = withDefaults(defineProps<PermissionPromptProps>(), {
  variant: 'warning',
  size: 'default',
  icon: () => AlertCircle,
  title: undefined,
  description: undefined,
  showRequest: undefined,
  showSettings: undefined,
  showRestart: undefined,
  requestText: undefined,
  isRequesting: false,
  settingsText: undefined,
  restartText: undefined,
});

const emit = defineEmits<{
  request: [];

  settings: [];

  restart: [];
}>();

const colorClasses = computed(() => {
  const colors = {
    warning: {
      border: 'border-amber-500/30',
      bg: 'bg-amber-500/5',
      iconBg: 'bg-amber-500/10',
      iconText: 'text-amber-500',
      titleText: 'text-amber-600 dark:text-amber-400',
    },
    success: {
      border: 'border-green-500/30',
      bg: 'bg-green-500/5',
      iconBg: 'bg-green-500/10',
      iconText: 'text-green-500',
      titleText: 'text-green-600 dark:text-green-400',
    },
  };
  return colors[props.variant];
});

const sizeConfig = computed(() => {
  if (props.size === 'sm') {
    return {
      padding: 'p-3',
      gap: 'gap-2',
      iconSize: 'w-4 h-4',
      titleSize: 'text-sm',
      descSize: 'text-xs',
      buttonHeight: 'h-7 text-xs',
      settingsIconSize: 'w-3 h-3',
      restartIconSize: 'w-3 h-3',
      showIconBg: false,
    };
  }
  return {
    padding: 'p-4',
    gap: 'gap-3',
    iconSize: 'w-5 h-5',
    titleSize: 'font-medium',
    descSize: 'text-xs',
    buttonHeight: '',
    settingsIconSize: 'w-4 h-4',
    restartIconSize: 'w-4 h-4',
    showIconBg: true,
  };
});

const shouldShowRequest = computed(() => {
  if (props.showRequest !== undefined) return props.showRequest;
  return props.variant === 'warning';
});

const shouldShowSettings = computed(() => {
  if (props.showSettings !== undefined) return props.showSettings;
  return props.variant === 'warning';
});

const shouldShowRestart = computed(() => {
  if (props.showRestart !== undefined) return props.showRestart;
  return props.variant === 'success';
});

const requestButtonText = computed(() => {
  return props.requestText ?? t('components.permissionPrompt.requestAuth').value;
});

const restartButtonText = computed(() => {
  return props.restartText ?? t('components.permissionPrompt.restartNow').value;
});

const settingsButtonText = computed(() => {
  if (props.settingsText) return props.settingsText;
  return props.size === 'sm'
    ? t('components.permissionPrompt.openSettings').value
    : t('components.permissionPrompt.openSettings').value;
});
</script>

<template>
  <div
    class="flex items-center justify-between rounded-lg border"
    :class="[colorClasses.border, colorClasses.bg, sizeConfig.padding]"
  >
    <div class="flex items-center" :class="sizeConfig.gap">
      <template v-if="sizeConfig.showIconBg">
        <div class="flex items-center justify-center w-10 h-10 rounded-full" :class="colorClasses.iconBg">
          <component :is="icon" :class="[sizeConfig.iconSize, colorClasses.iconText]" />
        </div>
      </template>
      <template v-else>
        <component :is="icon" class="shrink-0" :class="[sizeConfig.iconSize, colorClasses.iconText]" />
      </template>

      <div>
        <div v-if="title || $slots.title" :class="[sizeConfig.titleSize, colorClasses.titleText]">
          <slot name="title">{{ title }}</slot>
        </div>
        <div v-if="description || $slots.description" class="text-muted-foreground mt-0.5" :class="sizeConfig.descSize">
          <slot name="description">{{ description }}</slot>
        </div>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <Button
        v-if="shouldShowRequest"
        variant="outline"
        size="sm"
        :disabled="isRequesting"
        :aria-busy="isRequesting"
        :class="sizeConfig.buttonHeight"
        @click="emit('request')"
      >
        <Loader2 v-if="isRequesting" :class="[sizeConfig.settingsIconSize, 'mr-1 animate-spin']" aria-hidden="true" />
        {{ requestButtonText }}
      </Button>

      <Button
        v-if="shouldShowSettings"
        variant="outline"
        size="sm"
        :class="sizeConfig.buttonHeight"
        @click="emit('settings')"
      >
        <Settings :class="[sizeConfig.settingsIconSize, 'mr-1']" />
        {{ settingsButtonText }}
      </Button>

      <Button
        v-if="shouldShowRestart"
        variant="outline"
        size="sm"
        :class="sizeConfig.buttonHeight"
        @click="emit('restart')"
      >
        <RefreshCw :class="[sizeConfig.restartIconSize, 'mr-1']" />
        {{ restartButtonText }}
      </Button>

      <slot></slot>
    </div>
  </div>
</template>
