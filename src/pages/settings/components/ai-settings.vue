<script setup lang="ts">
import { ref, computed, nextTick } from 'vue';
import { storeToRefs } from 'pinia';
import { useConfigStore } from '@/stores/config';
import { Brain, FlaskConical, ChevronDown, Sparkles } from '@lucide/vue';
import WxSettingsHeader from './wx-settings-header.vue';
import WxSettingsItem from './wx-settings-item.vue';
import {
  AI_PROVIDERS_META,
  AIProviderType,
  getProviderMeta,
  getCurrentProviderConfig,
  type AIProviderConfig,
} from '@/lib/models';
import { Label } from '@/components/ui/label';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { DomUtils, ToastUtils } from '@/lib/utils';
import { useI18n } from '@/lib/i18n/composable';

const { t } = useI18n();

const configStore = useConfigStore();
const { aiCorrection } = storeToRefs(configStore);

const testText = ref(t('settings.ai.testSampleText').value);
const isTesting = ref(false);
const testResult = ref('');
const testResultRef = ref<HTMLElement | null>(null);

const showAdvancedSettings = ref(false);

const currentProviderMeta = computed(() => {
  return getProviderMeta(aiCorrection.value.provider) || getProviderMeta(AIProviderType.Custom)!;
});

const currentProviderConfig = computed(() => {
  return getCurrentProviderConfig(aiCorrection.value);
});

const updateCurrentConfig = <K extends keyof AIProviderConfig>(key: K, value: AIProviderConfig[K]) => {
  const config = currentProviderConfig.value;
  if (config) {
    // TypeScript cannot retain the key/value relationship for a generic indexed assignment. Object.assign changes
    // only the selected field at runtime, while the generic signature still rejects an incompatible value.
    Object.assign(config, { [key]: value });
  }
};

const handleProviderChange = (value: unknown) => {
  if (typeof value === 'string' && Object.values(AIProviderType).includes(value as AIProviderType)) {
    aiCorrection.value.provider = value as AIProviderType;
  }
};

const handleTest = async () => {
  if (!testText.value.trim()) {
    ToastUtils.error(t('settings.ai.enterTestText').value);
    return;
  }

  const config = currentProviderConfig.value;
  if (!config) {
    ToastUtils.error(t('settings.ai.providerConfigMissing').value);
    return;
  }

  if (currentProviderMeta.value.requiresApiKey && !config.apiKey) {
    ToastUtils.error(t('settings.ai.configureApiKeyFirst').value);
    return;
  }

  isTesting.value = true;
  testResult.value = '';
  try {
    // Load provider SDKs only when the user starts a test so opening Settings does not increase startup work.
    const { LLMService } = await import('@/lib/services/llm');
    await LLMService.correctText(testText.value, aiCorrection.value, {
      onUpdate: (content: string) => {
        testResult.value += content;
        nextTick(() => {
          if (testResultRef.value) {
            const container = testResultRef.value.querySelector('.test-result-container');
            if (container) {
              DomUtils.scrollIntoView(container);
            } else {
              DomUtils.scrollIntoView(testResultRef.value!);
            }
          }
        });
      },
    });
  } catch (error: unknown) {
    const message = error instanceof Error ? error.message : String(error);
    ToastUtils.error(`${t('settings.ai.testFailed').value}: ${message}`);
    testResult.value = message.trim();
  } finally {
    isTesting.value = false;
  }
};

const resetPrompt = () => {
  aiCorrection.value.systemPrompt = t('settings.ai.systemPromptSample').value;
};
</script>

<template>
  <div class="space-y-8 px-1">
    <div class="space-y-4">
      <WxSettingsHeader
        :icon="Sparkles"
        :title="t('settings.ai.autoCorrection').value"
        :description="t('settings.ai.autoCorrectionDesc').value"
      />

      <div class="space-y-2">
        <WxSettingsItem
          v-model="aiCorrection.enabledForPushTalk"
          :title="t('shortcuts.pushToTalkName').value"
          :description="t('shortcuts.pushToTalkDesc').value"
        />
        <WxSettingsItem
          v-model="aiCorrection.enabledForToggleTalk"
          :title="t('shortcuts.toggleToTalkName').value"
          :description="t('shortcuts.toggleToTalkDesc').value"
        />
      </div>
    </div>

    <div class="space-y-6 text-foreground">
      <WxSettingsHeader
        :icon="Brain"
        :title="t('settings.ai.modelConfig').value"
        :description="t('settings.ai.modelConfigDesc').value"
      />

      <div class="space-y-1">
        <Label>{{ t('settings.ai.provider').value }}</Label>
        <Select :model-value="aiCorrection.provider" @update:model-value="handleProviderChange">
          <SelectTrigger class="w-full">
            <SelectValue :placeholder="t('settings.ai.selectProvider').value" />
          </SelectTrigger>
          <SelectContent>
            <SelectGroup>
              <SelectItem v-for="provider in AI_PROVIDERS_META" :key="provider.type" :value="provider.type">
                {{ t(provider.labelKey).value }}
              </SelectItem>
            </SelectGroup>
          </SelectContent>
        </Select>
        <p class="text-xs text-muted-foreground">
          {{ t('settings.ai.providerDesc').value }}
          <a
            v-if="currentProviderMeta.docsUrl"
            :href="currentProviderMeta.docsUrl"
            target="_blank"
            class="text-blue-500 ml-2 hover:text-blue-600"
          >
            {{ t('settings.ai.viewDocs').value }}
          </a>
        </p>
      </div>
      <div class="space-y-1">
        <Label>{{ t('settings.ai.model').value }}</Label>
        <Input
          :model-value="currentProviderConfig.model"
          :placeholder="currentProviderMeta.defaultModel || 'model-name'"
          @update:model-value="v => updateCurrentConfig('model', String(v))"
        />
        <p v-if="currentProviderMeta.models.length > 0" class="text-xs text-muted-foreground">
          {{ t('settings.ai.recommended').value }}:
          <Button
            v-for="model in currentProviderMeta.models"
            :key="model"
            variant="link"
            size="sm"
            class="px-1 hover:underline cursor-pointer text-xs font-normal text-foreground"
            @click="updateCurrentConfig('model', model)"
          >
            {{ model }}
          </Button>
        </p>
      </div>

      <div class="grid grid-cols-1 gap-4">
        <div class="space-y-1">
          <Label>{{ t('settings.ai.apiEndpoint').value }}</Label>
          <Input
            :model-value="currentProviderConfig.endpoint"
            :placeholder="currentProviderMeta.defaultEndpoint || 'https://api.example.com/v1'"
            @update:model-value="v => updateCurrentConfig('endpoint', String(v))"
          />
          <p class="text-xs text-muted-foreground">
            {{ t('settings.ai.apiEndpointDesc', { provider: t(currentProviderMeta.labelKey).value }).value }}
          </p>
        </div>

        <div class="space-y-1">
          <Label>{{ t('settings.ai.apiKey').value }}</Label>
          <Input
            :model-value="currentProviderConfig.apiKey"
            type="password"
            placeholder="sk-..."
            @update:model-value="v => updateCurrentConfig('apiKey', String(v))"
          />
          <p class="text-xs text-muted-foreground">
            <template v-if="currentProviderMeta.requiresApiKey">
              {{ t('settings.ai.apiKeyDesc', { provider: t(currentProviderMeta.labelKey).value }).value }}
            </template>
            <template v-else>{{
              t('settings.ai.apiKeyNotRequired', { provider: t(currentProviderMeta.labelKey).value }).value
            }}</template>
          </p>
        </div>
      </div>

      <div class="space-y-1">
        <div class="flex items-center justify-between">
          <Label>{{ t('settings.ai.systemPrompt').value }}</Label>
          <Button
            variant="ghost"
            size="sm"
            class="h-auto p-1 text-xs text-muted-foreground hover:text-foreground"
            @click="resetPrompt"
          >
            {{ t('settings.ai.resetDefault').value }}
          </Button>
        </div>
        <Textarea
          v-model="aiCorrection.systemPrompt"
          :placeholder="t('settings.ai.promptPlaceholder').value"
          class="min-h-[400px] font-mono text-sm resize-y"
        />
        <p class="text-xs text-muted-foreground">{{ t('settings.ai.promptDesc').value }}</p>
      </div>

      <div class="space-y-4">
        <button
          type="button"
          class="flex items-center gap-2 text-sm text-muted-foreground hover:text-foreground transition-colors cursor-pointer"
          @click="showAdvancedSettings = !showAdvancedSettings"
        >
          <ChevronDown
            class="size-4 transition-transform duration-200"
            :class="{ 'rotate-180': showAdvancedSettings }"
          />
          <span>{{ t('settings.ai.advancedSettings').value }}</span>
        </button>

        <Transition name="collapse">
          <div v-show="showAdvancedSettings" class="space-y-6 pl-6 border-l-2 border-muted">
            <div class="grid grid-cols-2 gap-4">
              <div class="space-y-1">
                <Label>{{ t('settings.ai.temperature').value }}</Label>
                <Input
                  type="number"
                  :model-value="currentProviderMeta.fixedTemperature ?? currentProviderConfig.temperature"
                  step="0.1"
                  min="0"
                  max="2"
                  :disabled="currentProviderMeta.fixedTemperature !== undefined"
                  @update:model-value="v => updateCurrentConfig('temperature', Number(v))"
                />
                <p class="text-xs text-muted-foreground">
                  <template v-if="currentProviderMeta.fixedTemperature !== undefined">
                    {{
                      t('settings.ai.temperatureFixedDesc', {
                        provider: t(currentProviderMeta.labelKey).value,
                        value: currentProviderMeta.fixedTemperature,
                      }).value
                    }}
                  </template>
                  <template v-else>{{ t('settings.ai.temperatureDesc').value }}</template>
                </p>
              </div>
              <div class="space-y-1">
                <Label>{{ t('settings.ai.maxTokens').value }}</Label>
                <Input
                  type="number"
                  :model-value="currentProviderConfig.maxTokens"
                  step="1"
                  min="0"
                  @update:model-value="v => updateCurrentConfig('maxTokens', Number(v))"
                />
                <p class="text-xs text-muted-foreground">{{ t('settings.ai.maxTokensDesc').value }}</p>
              </div>
            </div>
          </div>
        </Transition>
      </div>

      <WxSettingsHeader
        :icon="FlaskConical"
        :title="t('settings.ai.testTitle').value"
        :description="t('settings.ai.testDesc').value"
      />
      <div class="space-y-4">
        <div class="space-y-1">
          <Textarea v-model="testText" placeholder="" rows="3" />
        </div>

        <Button :disabled="isTesting" class="w-full sm:w-auto" @click="handleTest">
          <span v-if="isTesting">{{ t('settings.ai.testing').value }}</span>
          <span v-else>{{ t('settings.ai.testButton').value }}</span>
        </Button>

        <div v-if="testResult" ref="testResultRef" class="space-y-2">
          <Label>{{ t('settings.ai.testResult').value }}</Label>
          <div class="test-result-container p-3 rounded-md bg-muted text-sm whitespace-pre-wrap select-text">
            {{ testResult }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.collapse-enter-active,
.collapse-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
  transform-origin: top;
}

.collapse-enter-from,
.collapse-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}
</style>
