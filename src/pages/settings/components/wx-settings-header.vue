<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{
  icon?: Component;

  title: string;

  description?: string;
}>();
</script>

<template>
  <div class="space-y-1">
    <div class="text-base font-semibold flex items-center gap-2 text-primary">
      <component :is="icon" v-if="icon" class="w-4 h-4" />
      {{ title }}
    </div>
    <p v-if="description" class="text-sm text-muted-foreground">
      {{ description }}
    </p>
    <slot name="description" />
  </div>
</template>
