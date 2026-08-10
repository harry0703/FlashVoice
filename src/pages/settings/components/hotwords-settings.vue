<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useConfigStore } from '@/stores/config';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Info, BookA } from '@lucide/vue';
import WxSettingsHeader from './wx-settings-header.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import WxDialogConfirmAlert from '@/components/custom/wx-dialog-confirm-alert.vue';
import { useI18n } from '@/lib/i18n/composable';

const { t } = useI18n();

const configStore = useConfigStore();

const textContent = ref('');

const isInitialized = ref(false);

const showClearDialog = ref(false);

const arrayToText = (arr: string[]): string => {
  return arr.join('\n');
};

const textToArray = (text: string): string[] => {
  const lines = text
    .split('\n')
    .map(line => line.replace(/[^\p{L}\p{N} ]/gu, '').trim())
    .filter(line => line.length > 0);
  return [...new Set(lines)];
};

watch(
  () => configStore.keywords,
  newVal => {
    if (!isInitialized.value) {
      textContent.value = arrayToText(newVal ?? []);
      isInitialized.value = true;
    }
  },
  { immediate: true }
);

watch(textContent, newVal => {
  if (isInitialized.value) {
    configStore.keywords = textToArray(newVal);
  }
});

const hotwordsCount = computed(() => configStore.keywords?.length ?? 0);

const showClearConfirm = () => {
  showClearDialog.value = true;
};

const confirmClear = () => {
  textContent.value = '';
  configStore.keywords = [];
};
</script>

<template>
  <div class="space-y-4 px-1">
    <WxSettingsHeader
      :icon="BookA"
      :title="t('settings.hotwords.title').value"
      :description="t('settings.hotwords.desc').value"
    >
    </WxSettingsHeader>

    <Alert variant="default" class="border-amber-500/30 bg-amber-500/5">
      <Info class="h-4 w-4 text-amber-500" />
      <AlertDescription class="flex items-center justify-between">
        <span class="text-sm text-muted-foreground">
          {{ t('settings.hotwords.notice').value }}
        </span>
      </AlertDescription>
    </Alert>

    <section class="space-y-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-foreground">
          <Label class="text-sm font-medium">{{ t('settings.hotwords.listTitle').value }}</Label>
          <Badge variant="secondary" class="text-xs h-5 px-1.5 font-normal">
            {{ t('settings.hotwords.itemCount', { count: hotwordsCount }).value }}
          </Badge>
        </div>
        <Button
          :disabled="hotwordsCount === 0"
          variant="ghost"
          size="sm"
          class="h-auto px-2 py-1 text-xs text-muted-foreground hover:text-destructive"
          @click="showClearConfirm"
        >
          {{ t('common.clear').value }}
        </Button>
      </div>

      <Textarea
        v-model="textContent"
        :placeholder="t('settings.hotwords.placeholder').value"
        class="min-h-[220px] font-mono text-sm resize-y leading-relaxed text-foreground"
      />

      <div class="text-xs text-muted-foreground space-y-1">
        <p>• {{ t('settings.hotwords.tip1').value }}</p>
        <p>• {{ t('settings.hotwords.tip2').value }}</p>
      </div>
    </section>

    <WxDialogConfirmAlert
      v-model:open="showClearDialog"
      :title="t('settings.hotwords.clearTitle').value"
      :description="t('settings.hotwords.clearDesc').value"
      :confirm-text="t('common.clear').value"
      danger
      @confirm="confirmClear"
    />
  </div>
</template>
