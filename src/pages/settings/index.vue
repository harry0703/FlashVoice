<script setup lang="ts">
import { computed } from 'vue';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import RecordSettings from './components/record-settings.vue';
import TranscribeSettings from './components/transcribe-settings.vue';
import HotwordsSettings from './components/hotwords-settings.vue';
import SystemSettings from './components/system-settings.vue';
import AISettings from './components/ai-settings.vue';

import { Mic, FileText, Settings as SettingsIcon, Sparkles, BookText } from '@lucide/vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { useUIStore } from '@/stores/ui';
import type { SettingsTab } from '@/lib/models/ui';
import { useI18n } from '@/lib/i18n/composable';

const uiStore = useUIStore();
const { t } = useI18n();

const activeTab = computed({
  get: () => uiStore.settingsTab,
  set: (value: SettingsTab) => {
    uiStore.settingsTab = value;
  },
});
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden">
    <div class="flex-1 overflow-hidden">
      <div class="h-full flex flex-col pt-6 pb-2">
        <Tabs v-model="activeTab" class="w-full h-full flex flex-col">
          <TabsList class="grid grid-cols-5 max-w-4xl min-w-md mx-auto">
            <TabsTrigger value="record" class="flex items-center gap-2">
              <Mic class="w-4 h-4" />
              <span>{{ t('settings.tabs.record').value }}</span>
            </TabsTrigger>
            <TabsTrigger value="transcribe" class="flex items-center gap-2">
              <FileText class="w-4 h-4" />
              <span>{{ t('settings.tabs.transcribe').value }}</span>
            </TabsTrigger>
            <TabsTrigger value="hotwords" class="flex items-center gap-2">
              <BookText class="w-4 h-4" />
              <span>{{ t('settings.tabs.hotwords').value }}</span>
            </TabsTrigger>
            <TabsTrigger value="ai" class="flex items-center gap-2">
              <Sparkles class="w-4 h-4" />
              <span>{{ t('settings.tabs.ai').value }}</span>
            </TabsTrigger>
            <TabsTrigger value="system" class="flex items-center gap-2">
              <SettingsIcon class="w-4 h-4" />
              <span>{{ t('settings.tabs.system').value }}</span>
            </TabsTrigger>
          </TabsList>

          <ScrollArea class="flex-1 mt-6 min-h-0">
            <div class="max-w-4xl mx-auto px-6">
              <TabsContent value="record" class="mt-0">
                <KeepAlive>
                  <RecordSettings />
                </KeepAlive>
              </TabsContent>
              <TabsContent value="transcribe" class="mt-0">
                <KeepAlive>
                  <TranscribeSettings />
                </KeepAlive>
              </TabsContent>
              <TabsContent value="hotwords" class="mt-0">
                <KeepAlive>
                  <HotwordsSettings />
                </KeepAlive>
              </TabsContent>
              <TabsContent value="ai" class="mt-0">
                <KeepAlive>
                  <AISettings />
                </KeepAlive>
              </TabsContent>
              <TabsContent value="system" class="mt-0">
                <KeepAlive>
                  <SystemSettings />
                </KeepAlive>
              </TabsContent>
            </div>
          </ScrollArea>
        </Tabs>
      </div>
    </div>
  </div>
</template>
