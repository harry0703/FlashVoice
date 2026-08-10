<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { DialogRoot, DialogPortal, DialogOverlay } from 'reka-ui';
import { cn } from '@/lib/utils';

interface Props {
  open: boolean;

  overlayClass?: HTMLAttributes['class'];
}

const props = withDefaults(defineProps<Props>(), {
  overlayClass: '',
});

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void;
}>();
</script>

<template>
  <DialogRoot :open="open" @update:open="emit('update:open', $event)">
    <DialogPortal>
      <DialogOverlay
        data-tauri-drag-region
        :class="
          cn(
            'fixed inset-0 z-50 bg-black/50 dark:bg-black/60',
            'data-[state=open]:animate-in data-[state=closed]:animate-out',
            'data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0',
            props.overlayClass
          )
        "
      />
      <slot />
    </DialogPortal>
  </DialogRoot>
</template>
