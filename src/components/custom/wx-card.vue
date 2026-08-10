<script setup lang="ts">
import { cn } from '@/lib/utils';

interface Props {
  class?: string;
}

const props = withDefaults(defineProps<Props>(), {
  class: '',
});
</script>
<template>
  <div
    :class="
      cn(
        'flex-col p-4 space-y-2 border border-border rounded-lg group transition-colors cursor-pointer',
        'hover:bg-muted/30 hover:border-primary/50',
        'has-data-[state=open]:bg-muted/30 has-data-[state=open]:border-primary/50',
        props.class
      )
    "
  >
    <slot />
  </div>
</template>
