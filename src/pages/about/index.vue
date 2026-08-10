<script setup lang="ts">
import { onMounted, ref, computed } from 'vue';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Separator } from '@/components/ui/separator';
import { useAppInfoStore } from '@/stores';
import WxIconLogo from '@/components/icon/wx-icon-logo.vue';
import { UpdateService } from '@/lib/services/update';
import { getLocalizedProductUrl, ProductInfo } from '@/lib/models';
import { useI18n } from '@/lib/i18n/composable';
import { Helper } from '@/lib/utils';

const appInfo = useAppInfoStore();
const isCheckingUpdate = ref(false);
const { t, locale } = useI18n();

const updateButtonText = computed(() => {
  if (isCheckingUpdate.value) return t('about.checkingUpdate').value;
  return t('about.checkUpdate').value;
});

const websiteName = computed(() => {
  return t('product.name').value + (locale.value === 'zh' ? ` (${t('product.subName').value})` : '');
});

const footerLinks = computed(() => [
  { label: t('about.helpCenter').value, url: getLocalizedProductUrl(locale.value, '/help') },
  { label: t('about.changelog').value, url: getLocalizedProductUrl(locale.value, '/changelog') },
  { label: t('about.privacy').value, url: getLocalizedProductUrl(locale.value, '/privacy') },
  { label: t('about.licenses').value, url: ProductInfo.licensesUrl },
]);

onMounted(async () => {
  await appInfo.init();
});

async function handleUpdateClick() {
  if (appInfo.hasUpdate) {
    UpdateService.showUpdateDialog();
  } else {
    isCheckingUpdate.value = true;
    try {
      UpdateService.resetUpdateState();
      await UpdateService.checkForUpdate(false);
    } finally {
      isCheckingUpdate.value = false;
    }
  }
}
</script>

<template>
  <div class="flex flex-col h-full p-6">
    <div class="flex-1 flex items-center justify-center">
      <div class="flex flex-col items-center text-center gap-4">
        <WxIconLogo class="w-20 h-20" />

        <div class="flex flex-col items-center gap-1">
          <div class="text-2xl font-bold tracking-tight">{{ t('product.name') }}</div>
          <Badge variant="secondary" class="text-xs font-normal">v{{ appInfo.version || '1.0.0' }}</Badge>
        </div>

        <p class="text-sm text-muted-foreground max-w-xs">{{ t('about.tagline') }}</p>

        <div v-if="appInfo.hasUpdate && appInfo.pendingUpdate" class="flex flex-col items-center gap-2 mt-2">
          <p class="text-xs text-muted-foreground">
            {{ t('about.newVersionAvailable', { version: appInfo.pendingUpdate.version }) }}
          </p>
          <Button size="sm" variant="default" @click="handleUpdateClick">
            {{ t('about.update') }}
          </Button>
        </div>

        <Button v-else :disabled="isCheckingUpdate" variant="outline" size="sm" class="mt-2" @click="handleUpdateClick">
          {{ updateButtonText }}
        </Button>
      </div>
    </div>

    <div class="flex flex-col items-center gap-4">
      <div class="flex items-center gap-1 text-xs text-muted-foreground">
        <template v-for="(link, index) in footerLinks" :key="link.url">
          <button
            class="hover:text-primary hover:underline underline-offset-2 transition-colors px-1"
            @click="Helper.openUrl(link.url)"
          >
            {{ link.label }}
          </button>
          <Separator v-if="index < footerLinks.length - 1" orientation="vertical" class="h-3" />
        </template>
      </div>

      <div class="text-center text-xs text-muted-foreground pb-2 space-y-1">
        <div>
          © 2026
          <a :href="Helper.getUrl(ProductInfo.website)" target="_blank" class="hover:text-primary">
            {{ websiteName }} </a
          >.
          {{ t('about.allRightsReserved') }}
        </div>
      </div>
    </div>
  </div>
</template>
