<script setup lang="ts">
import { ref, onMounted, watch, nextTick, computed, defineAsyncComponent } from 'vue';
import { useUIStore, useAppInfoStore } from '@/stores';
import HomePage from './home/index.vue';
import WxIconLogo from '@/components/icon/wx-icon-logo.vue';
import { Home, FileAudio, Settings, Info, HelpCircle, Book, Lightbulb, Bug } from '@lucide/vue';
import { Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarTrigger } from '@/components/ui/menubar';
import { UIPages, type UIPage } from '@/lib/models/ui';
import { getLocalizedProductUrl, ProductInfo } from '@/lib/models';
import { Helper } from '@/lib/utils';
import WxAppTitlebar from '@/components/custom/wx-app-titlebar.vue';
import { useI18n } from '@/lib/i18n/composable';

const uiStore = useUIStore();
const appInfoStore = useAppInfoStore();
const { t, locale } = useI18n();

// The home page is the startup path. Load secondary pages on demand to keep their components and provider SDKs out
// of the initial parse and evaluation work.
const FileTranscribePage = defineAsyncComponent(() => import('./transcribe-file/index.vue'));
const SettingsPage = defineAsyncComponent(() => import('./settings/index.vue'));
const AboutPage = defineAsyncComponent(() => import('./about/index.vue'));

const navItems = computed(() => [
  { id: UIPages.Home, label: t('nav.voiceInput').value, icon: Home },
  { id: UIPages.FileTranscribe, label: t('nav.fileTranscribe').value, icon: FileAudio },
  { id: UIPages.Settings, label: t('nav.settings').value, icon: Settings },
  { id: UIPages.About, label: t('nav.about').value, icon: Info },
]);

const navRef = ref<HTMLElement | null>(null);
const indicatorStyle = ref({
  transform: 'translateY(0px)',
  height: '0px',
  opacity: 0,
});

const updateIndicatorPosition = () => {
  if (!navRef.value) return;

  const activeButton = navRef.value.querySelector<HTMLElement>(`[data-page="${uiStore.currentPage}"]`);
  if (!activeButton) {
    indicatorStyle.value.opacity = 0;
    return;
  }

  indicatorStyle.value = {
    transform: `translateY(${activeButton.offsetTop}px)`,
    height: `${activeButton.offsetHeight}px`,
    opacity: 1,
  };
};

watch(
  () => uiStore.currentPage,
  () => {
    nextTick(updateIndicatorPosition);
  }
);

onMounted(() => {
  nextTick(updateIndicatorPosition);
});

const logoSize = 'w-11 h-11';
const subnameSize = computed(() => {
  if (locale.value === 'zh' || locale.value === 'tw' || locale.value === 'ja') {
    return 'text-[10px]';
  }
  return 'text-[8px]';
});
const handleNavClick = (pageId: UIPage) => {
  uiStore.navigateTo(pageId);
  if (pageId === UIPages.About) {
    appInfoStore.markUpdateBadgeSeen();
  }
};
</script>

<template>
  <div class="flex flex-col h-screen w-screen bg-muted overflow-hidden">
    <WxAppTitlebar />

    <div class="flex flex-1 overflow-hidden text-primary">
      <div class="w-[180px] flex flex-col" :class="{ 'mt-2': appInfoStore.hasCustomTitlebar }">
        <div v-if="appInfoStore.isMac" class="flex items-center gap-2 p-3">
          <WxIconLogo :class="logoSize" />
          <div class="flex flex-col">
            <span class="text-xl font-semibold text-primary">{{ t('product.name') }}</span>
            <span class="font-normal text-muted-foreground" :class="subnameSize">{{ t('product.subName') }}</span>
          </div>
        </div>
        <nav ref="navRef" class="flex-1 p-2 space-y-1 relative">
          <div
            class="absolute top-0 left-2 right-2 bg-primary rounded-md transition-all duration-200 ease-out"
            :style="indicatorStyle"
          />
          <button
            v-for="item in navItems"
            :key="item.id"
            :data-page="item.id"
            :title="item.label"
            :class="[
              'relative w-full flex items-center gap-3 p-3 rounded-md text-sm font-medium transition-colors duration-100 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2',
              uiStore.currentPage === item.id
                ? 'text-primary-foreground'
                : 'text-muted-foreground hover:bg-primary/10  hover:text-foreground',
            ]"
            @click="handleNavClick(item.id)"
          >
            <component :is="item.icon" class="w-4 h-4" />
            <span class="truncate" :title="item.label">{{ item.label }}</span>
            <span
              v-if="item.id === UIPages.About && appInfoStore.showUpdateBadge"
              class="absolute top-2 right-2 w-2 h-2 bg-destructive rounded-full animate-pulse"
            />
          </button>
        </nav>
        <div class="px-2 py-4 space-y-0">
          <Menubar class="w-full border-none bg-transparent shadow-none p-0 h-auto">
            <MenubarMenu>
              <MenubarTrigger
                class="w-full flex items-center gap-3 py-3 px-2 rounded-md text-sm font-medium transition-colors text-muted-foreground hover:bg-primary/10 hover:text-foreground cursor-pointer data-[state=open]:bg-primary/10 focus:bg-primary/10 justify-start"
              >
                <HelpCircle class="w-4 h-4" />
                <span class="truncate" :title="t('nav.helpAndFeedback').value">{{
                  t('nav.helpAndFeedback').value
                }}</span>
              </MenubarTrigger>
              <MenubarContent side="top" align="start" class="w-40 ml-1.5">
                <MenubarItem class="py-2" @click="Helper.openUrl(getLocalizedProductUrl(locale, '/help'))">
                  <Book class="mr-2 h-4 w-4" />
                  <span>{{ t('menu.helpCenter').value }}</span>
                </MenubarItem>
                <MenubarItem class="py-2" @click="Helper.openUrl(ProductInfo.featureRequestUrl)">
                  <Lightbulb class="mr-2 h-4 w-4" />
                  <span>{{ t('menu.featureRequest').value }}</span>
                </MenubarItem>
                <MenubarItem class="py-2" @click="Helper.openUrl(ProductInfo.bugReportUrl)">
                  <Bug class="mr-2 h-4 w-4" />
                  <span>{{ t('menu.reportIssue').value }}</span>
                </MenubarItem>
              </MenubarContent>
            </MenubarMenu>
          </Menubar>
        </div>
      </div>

      <div class="flex-1 overflow-hidden bg-background/50 rounded-3xl p-4 m-4">
        <KeepAlive>
          <HomePage v-if="uiStore.currentPage === UIPages.Home" />
        </KeepAlive>
        <KeepAlive>
          <FileTranscribePage v-if="uiStore.currentPage === UIPages.FileTranscribe" />
        </KeepAlive>
        <KeepAlive>
          <SettingsPage v-if="uiStore.currentPage === UIPages.Settings" />
        </KeepAlive>
        <KeepAlive>
          <AboutPage v-if="uiStore.currentPage === UIPages.About" />
        </KeepAlive>
      </div>
    </div>
  </div>
</template>
