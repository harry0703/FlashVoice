<script setup lang="ts">
import { computed } from 'vue';
import { Check, Download, Loader2, ThumbsUp } from '@lucide/vue';
import { Label } from '@/components/ui/label';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Progress } from '@/components/ui/progress';
import WxMetricIndicator from './wx-metric-indicator.vue';
import { Helper } from '@/lib/utils';
import { useI18n } from '@/lib/i18n';
import type { SttModel, SttModelStatus } from '@/lib/models';
import { motion } from 'motion-v';

const { t } = useI18n();

interface Props {
  model: SttModel;

  status?: SttModelStatus;

  selected?: boolean;

  showMetrics?: boolean;

  showRecommendBadge?: boolean;

  showUseButton?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  status: () => ({ exists: false, valid: false, downloading: false, progress: 0 }),
  selected: false,
  showMetrics: false,
  showRecommendBadge: false,
  showUseButton: false,
});

const emit = defineEmits<{
  (e: 'download', model: SttModel): void;

  (e: 'select', model: SttModel): void;
}>();

const isDownloaded = computed(() => props.status?.valid ?? false);
const needsRepair = computed(() => (props.status?.exists ?? false) && !(props.status?.valid ?? false));
const isDownloading = computed(() => props.status?.downloading ?? false);
const downloadProgress = computed(() => props.status?.progress ?? 0);

const handleDownload = () => {
  emit('download', props.model);
};

const handleSelect = () => {
  emit('select', props.model);
};
</script>

<template>
  <div
    class="flex items-center gap-4 p-4 rounded-xl border transition-all"
    :class="[
      selected ? 'border-primary bg-primary/5 ring-1 ring-primary/20' : 'border-border hover:bg-muted/30',
      !isDownloaded && !isDownloading ? 'opacity-90' : '',
    ]"
  >
    <div class="flex-1 min-w-0">
      <div class="flex flex-wrap items-center gap-2 mb-1.5">
        <Label class="text-sm font-medium cursor-pointer text-foreground">{{
          t(model.titleKey).value || model.name
        }}</Label>

        <Badge variant="secondary" class="text-[10px] h-5 px-1.5 font-normal">
          {{ Helper.formatFileSize(model.size) }}
        </Badge>
        <Badge v-if="showRecommendBadge && model.recommended" class="text-[10px] h-5 px-1.5 font-normal">
          <ThumbsUp class="w-3.5 h-3.5" />
        </Badge>
        <Badge v-if="selected" variant="default" class="text-[10px] h-5 px-1.5">
          {{ t('components.modelListItem.currentlyUsed').value }}
        </Badge>
      </div>

      <div v-if="isDownloading" class="flex items-center gap-3" aria-live="polite">
        <span class="text-xs text-muted-foreground whitespace-nowrap">{{
          t('components.modelListItem.downloading').value
        }}</span>
        <Progress :model-value="downloadProgress" class="h-1.5 flex-1" />
        <span class="text-xs text-muted-foreground whitespace-nowrap font-mono"> {{ downloadProgress }}% </span>
      </div>
      <div v-else class="text-xs text-muted-foreground leading-relaxed">
        {{ t(model.descriptionKey) }}
      </div>
    </div>

    <div v-if="showMetrics" class="flex flex-row gap-3 shrink-0">
      <div class="flex flex-col items-center justify-between gap-3">
        <span class="text-xs text-muted-foreground/70">{{ t('components.modelListItem.accuracy').value }}</span>
        <WxMetricIndicator
          :level="model.intelligence"
          active-color="bg-blue-500"
          inactive-color="bg-blue-500/10"
          size="md"
        />
      </div>
      <div class="flex flex-col items-center justify-between gap-3">
        <span class="text-xs text-muted-foreground/70">{{ t('components.modelListItem.speed').value }}</span>
        <WxMetricIndicator
          :level="model.realtime"
          active-color="bg-purple-500"
          inactive-color="bg-purple-500/10"
          size="md"
        />
      </div>
    </div>

    <div class="flex items-center justify-end shrink-0" :class="showMetrics ? 'min-w-28' : ''">
      <template v-if="isDownloaded">
        <motion.div
          v-if="selected"
          class="flex items-center justify-center w-8 h-8 rounded-full bg-primary"
          :initial="{ scale: 0 }"
          :animate="{ scale: 1 }"
          :transition="{ type: 'spring', stiffness: 400, damping: 15 }"
        >
          <Check class="w-4 h-4 text-primary-foreground" />
        </motion.div>
        <Button
          v-else-if="showUseButton"
          variant="outline"
          size="sm"
          class="h-8 text-xs text-foreground"
          @click="handleSelect"
        >
          {{ t('components.modelListItem.use').value }}
        </Button>
        <motion.div
          v-else
          class="flex items-center justify-center w-8 h-8 rounded-full bg-primary/10"
          :initial="{ scale: 0 }"
          :animate="{ scale: 1 }"
          :transition="{ type: 'spring', stiffness: 400, damping: 15 }"
        >
          <Check class="w-4 h-4 text-primary-foreground" />
        </motion.div>
      </template>

      <template v-else-if="isDownloading">
        <Loader2 class="w-5 h-5 animate-spin text-muted-foreground" />
      </template>

      <template v-else>
        <Button variant="outline" size="sm" class="h-8 gap-1.5 text-xs text-foreground" @click="handleDownload">
          <Download class="w-3.5 h-3.5" />
          {{ t(needsRepair ? 'components.modelListItem.repair' : 'components.modelListItem.download').value }}
        </Button>
      </template>
    </div>
  </div>
</template>
