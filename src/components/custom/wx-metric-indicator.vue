<script setup lang="ts">
import { computed } from 'vue';

interface Props {
  level: number;
  maxLevel?: number;
  activeColor?: string;
  inactiveColor?: string;
  size?: 'sm' | 'md' | 'lg';
}

const props = withDefaults(defineProps<Props>(), {
  maxLevel: 3,
  activeColor: 'bg-primary',
  inactiveColor: 'bg-muted-foreground/30',
  size: 'sm',
});

const indicators = computed(() => {
  const result = [];
  const starValue = props.level / 2;

  for (let i = 0; i < props.maxLevel; i++) {
    const currentStarValue = i + 1;
    let state: 'empty' | 'half' | 'full' = 'empty';

    if (starValue >= currentStarValue) {
      state = 'full';
    } else if (starValue >= currentStarValue - 0.5) {
      state = 'half';
    }

    result.push({
      state,
      index: i,
    });
  }
  return result;
});

const sizeClass = computed(() => {
  switch (props.size) {
    case 'sm':
      return 'h-1.5 w-1.5';
    case 'md':
      return 'h-2 w-2';
    case 'lg':
      return 'h-3 w-3';
    default:
      return 'h-1.5 w-1.5';
  }
});
</script>

<template>
  <div class="flex items-center gap-1">
    <div
      v-for="indicator in indicators"
      :key="indicator.index"
      :class="['rounded-full transition-colors duration-200 relative overflow-hidden', sizeClass]"
    >
      <div v-if="indicator.state === 'empty'" :class="['w-full h-full rounded-full', inactiveColor]" />

      <div v-else-if="indicator.state === 'full'" :class="['w-full h-full rounded-full', activeColor]" />

      <template v-else-if="indicator.state === 'half'">
        <div :class="['w-full h-full rounded-full', inactiveColor]" />
        <div :class="['absolute inset-0 w-1/2 h-full rounded-l-full', activeColor]" />
      </template>
    </div>
  </div>
</template>
