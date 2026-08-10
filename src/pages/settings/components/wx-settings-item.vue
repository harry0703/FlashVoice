<script setup lang="ts">
import type { Component } from 'vue';
import { Switch } from '@/components/ui/switch';

defineProps<{
  title: string;

  description?: string;

  disabled?: boolean;

  icon?: Component;
}>();

const modelValue = defineModel<boolean>();
</script>

<template>
  <div class="p-4 border border-border rounded-lg hover:bg-muted/30 transition-colors">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-3" :class="{ 'flex-1': !icon }">
        <component :is="icon" v-if="icon" class="w-5 h-5 text-muted-foreground shrink-0" />
        <div class="flex-1">
          <div class="text-sm font-medium text-foreground">{{ title }}</div>
          <p v-if="description" class="text-xs text-muted-foreground mt-1">{{ description }}</p>
          <slot name="description" />
        </div>
      </div>
      <slot>
        <Switch v-if="modelValue !== undefined" v-model:model-value="modelValue" :disabled="disabled" />
      </slot>
    </div>
    <slot name="footer" />
  </div>
</template>
