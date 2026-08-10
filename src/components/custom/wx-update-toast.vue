<script setup lang="ts">
import { Helper } from '@/lib/utils';
import { Check } from '@lucide/vue';
import { useI18n } from '@/lib/i18n';
import type { Update } from '@tauri-apps/plugin-updater';

const { t } = useI18n();

interface Props {
  update: Update;
}

const props = defineProps<Props>();
const { version, body, date } = props.update;

const emit = defineEmits<{
  update: [];
  cancel: [];
}>();

const handleUpdate = () => {
  emit('update');
};

const handleCancel = () => {
  emit('cancel');
};
</script>

<template>
  <div class="wx-update-dialog">
    <div class="flex items-start gap-3">
      <div class="flex-1 min-w-0">
        <div class="flex items-center justify-start gap-2">
          <div class="shrink-0 w-6 h-6 rounded-full bg-green-100 dark:bg-green-800 flex items-center justify-center">
            <Check class="w-4 h-4 text-green-600 dark:text-green-300" />
          </div>

          <div class="flex items-center gap-1">
            <div class="text-sm font-medium text-foreground">
              {{ t('components.updateToast.newVersionFound').value }} v{{ version }}
            </div>
            <span v-if="date" class="text-xs text-muted-foreground"> ({{ Helper.formatDate(date) }}) </span>
          </div>
        </div>
        <div v-if="body" class="text-sm text-muted-foreground mt-4 mb-2 max-h-64 overflow-y-auto">
          <div class="whitespace-pre-wrap" v-html="body"></div>
        </div>
      </div>
    </div>

    <div class="flex items-center justify-end gap-2 mt-4 pt-3 border-t border-border/30 text-primary">
      <Button variant="ghost" @click="handleCancel"> {{ t('components.updateToast.cancel').value }} </Button>
      <Button variant="default" @click="handleUpdate"> {{ t('components.updateToast.updateNow').value }} </Button>
    </div>
  </div>
</template>

<style>
@reference "@/assets/main.css";

.wx-update-dialog {
  @apply p-4 bg-background border border-border rounded-2xl  max-w-md min-w-sm shadow-2xl;
}
.wx-update-dialog a {
  @apply text-blue-500 hover:text-blue-600;
}
</style>
