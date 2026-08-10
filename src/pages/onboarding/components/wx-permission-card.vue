<script setup lang="ts">
import { computed, type Component } from 'vue';
import { ExternalLink, Loader2 } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { motion } from 'motion-v';
import { useI18n } from '@/lib/i18n/composable';

const { t } = useI18n();

interface Props {
  icon: Component;

  title: string;

  description: string;

  isGranted: boolean;

  isRequesting?: boolean;

  animationDelay?: number;

  showRequestButton?: boolean;

  showSettingsButton?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  animationDelay: 0,
  isRequesting: false,
  showRequestButton: true,
  showSettingsButton: true,
});

const emit = defineEmits<{
  (e: 'request'): void;
  (e: 'openSettings'): void;
}>();

const containerClass = computed(() =>
  props.isGranted ? 'border-primary bg-primary/5 ring-1 ring-primary/20' : 'border-border hover:bg-muted/30'
);

const iconWrapperClass = computed(() => (props.isGranted ? 'bg-primary/10' : 'bg-muted'));

const iconClass = computed(() => (props.isGranted ? 'text-primary' : 'text-muted-foreground'));
</script>

<template>
  <motion.div
    class="flex items-center justify-between p-4 rounded-xl border transition-colors text-primary"
    :class="containerClass"
    :initial="{ opacity: 0, y: 20 }"
    :animate="{ opacity: 1, y: 0 }"
    :transition="{ delay: animationDelay }"
  >
    <div class="flex items-center gap-3">
      <div class="w-10 h-10 rounded-full flex items-center justify-center transition-colors" :class="iconWrapperClass">
        <component :is="icon" class="w-5 h-5 transition-colors" :class="iconClass" />
      </div>
      <div>
        <div class="text-sm font-medium">{{ title }}</div>
        <div class="text-xs text-muted-foreground">{{ description }}</div>
      </div>
    </div>
    <div class="flex items-center gap-2">
      <Badge v-if="isGranted" variant="default" class="rounded-full">
        {{ t('common.authorized').value }}
      </Badge>
      <template v-if="!isGranted">
        <Button
          v-if="showRequestButton"
          size="sm"
          :disabled="isRequesting"
          :aria-busy="isRequesting"
          @click="emit('request')"
        >
          <Loader2 v-if="isRequesting" class="w-3.5 h-3.5 mr-1 animate-spin" aria-hidden="true" />
          {{ t('common.authorize').value }}
        </Button>
        <Button v-if="showSettingsButton" size="sm" variant="outline" @click="emit('openSettings')">
          <ExternalLink class="w-3 h-3 mr-1" />
          {{ t('common.openSettings').value }}
        </Button>
      </template>
    </div>
  </motion.div>
</template>
