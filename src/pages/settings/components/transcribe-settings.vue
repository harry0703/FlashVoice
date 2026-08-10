<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Button } from '@/components/ui/button';
import { Languages, FolderOpen, Brain } from '@lucide/vue';
import WxSettingsHeader from './wx-settings-header.vue';
import WxModelListItem from '@/components/custom/wx-model-list-item.vue';
import { TranscribeLanguageOptions, type SttModel } from '@/lib/models';
import { useConfigStore, useModelStore } from '@/stores';
import { FileUtils } from '@/lib/utils';
import { onMounted } from 'vue';
import { useI18n } from '@/lib/i18n/composable';

const { t } = useI18n();

const configStore = useConfigStore();
const modelStore = useModelStore();

onMounted(async () => {
  await modelStore.init();
});

const isSelected = (model: SttModel) => {
  return configStore.model_filename === model.filename;
};

const selectModel = async (model: SttModel) => {
  await modelStore.selectModel(model);
};

const downloadModel = async (model: SttModel) => {
  await modelStore.downloadModel(model);
};
</script>

<template>
  <div class="space-y-8 px-1">
    <section class="space-y-4">
      <WxSettingsHeader
        :icon="Languages"
        :title="t('settings.transcribe.languageTitle').value"
        :description="t('settings.transcribe.languageDesc').value"
      />

      <div class="space-y-4">
        <div class="space-y-2 text-foreground">
          <Select v-model="configStore.language">
            <SelectTrigger class="w-full">
              <SelectValue :placeholder="t('settings.transcribe.selectLanguage').value" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem v-for="option in TranscribeLanguageOptions" :key="option.value" :value="option.value">
                {{ t(option.labelKey).value }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>
    </section>

    <section class="space-y-4">
      <WxSettingsHeader
        :icon="Brain"
        :title="t('settings.transcribe.modelTitle').value"
        :description="t('settings.transcribe.modelDesc').value"
      />

      <div class="space-y-2">
        <WxModelListItem
          v-for="model in modelStore.platformSttModels"
          :key="model.filename"
          :model="model"
          :status="modelStore.modelStatuses[model.filename]"
          :selected="isSelected(model)"
          show-metrics
          show-use-button
          @download="downloadModel"
          @select="selectModel"
        />

        <div class="flex justify-end pt-1">
          <Button
            variant="link"
            size="sm"
            class="text-muted-foreground h-auto p-0 text-xs hover:text-foreground transition-colors"
            @click="FileUtils.openPath(FileUtils.modelsDir)"
          >
            <FolderOpen class="w-3.5 h-3.5 mr-1.5" />
            {{ t('settings.transcribe.openModelFolder').value }}
          </Button>
        </div>
      </div>
    </section>
  </div>
</template>
