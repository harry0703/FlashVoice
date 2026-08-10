<script setup lang="ts">
import { computed, type HTMLAttributes } from 'vue';
import { DialogContentRaw, DialogHeader, DialogTitle, DialogDescription, DialogFooter } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { useI18n } from '@/lib/i18n';
import WxDialogAlert from './wx-dialog-alert.vue';

const { t } = useI18n();

interface Props {
  open: boolean;

  title: string;

  description?: string;

  cancelText?: string;

  confirmText?: string;

  danger?: boolean;

  contentClass?: HTMLAttributes['class'];

  overlayClass?: HTMLAttributes['class'];
}

const props = withDefaults(defineProps<Props>(), {
  description: '',
  cancelText: undefined,
  confirmText: undefined,
  danger: false,
  contentClass: '',
  overlayClass: '',
});

const cancelButtonText = computed(() => props.cancelText ?? t('common.cancel').value);

const confirmButtonText = computed(() => props.confirmText ?? t('common.confirm').value);

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void;
  (e: 'confirm'): void;
  (e: 'cancel'): void;
}>();

const handleConfirm = () => {
  emit('confirm');
  emit('update:open', false);
};

const handleCancel = () => {
  emit('cancel');
  emit('update:open', false);
};
</script>

<template>
  <WxDialogAlert :open="open" :overlay-class="overlayClass" @update:open="emit('update:open', $event)">
    <DialogContentRaw :class="cn('sm:max-w-md', props.contentClass)">
      <DialogHeader>
        <DialogTitle class="text-primary">{{ title }}</DialogTitle>
        <DialogDescription v-if="description">
          {{ description }}
        </DialogDescription>
      </DialogHeader>

      <slot />

      <DialogFooter>
        <Button variant="outline" class="text-primary" @click="handleCancel">
          {{ cancelButtonText }}
        </Button>
        <Button
          :class="{ 'bg-destructive text-destructive-foreground hover:bg-destructive/90': danger }"
          @click="handleConfirm"
        >
          {{ confirmButtonText }}
        </Button>
      </DialogFooter>
    </DialogContentRaw>
  </WxDialogAlert>
</template>
