<script setup lang="ts">
import { Loader2 } from '@lucide/vue';

const { class: sizeClass = 'w-4 h-4' } = defineProps<{
  class?: string;
}>();
</script>

<template>
  <Loader2 class="animate-spin" :class="sizeClass" />
</template>
