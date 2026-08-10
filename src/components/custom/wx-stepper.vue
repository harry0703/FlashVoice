<script setup lang="ts">
import { computed, type Component } from 'vue';
import { Check } from '@lucide/vue';
import { motion } from 'motion-v';

export interface StepItem {
  step: number;
  title: string;
  description?: string;
  icon: Component;
}

interface Props {
  steps: StepItem[];
  currentStep: number;

  size?: 'sm' | 'md' | 'lg';

  showTitle?: boolean;

  showPulse?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  size: 'md',
  showTitle: true,
  showPulse: true,
});

const sizeClasses = computed(() => {
  switch (props.size) {
    case 'sm':
      return {
        circle: 'w-8 h-8',
        icon: 'w-4 h-4',
        title: 'text-sm',
        lineOffset: '-mt-6',
      };
    case 'lg':
      return {
        circle: 'w-12 h-12',
        icon: 'w-6 h-6',
        title: 'text-sm',
        lineOffset: '-mt-6',
      };
    default:
      return {
        circle: 'w-10 h-10',
        icon: 'w-5 h-5',
        title: 'text-xs',
        lineOffset: '-mt-5',
      };
  }
});

function getStepState(step: number): 'completed' | 'active' | 'inactive' {
  if (step < props.currentStep) return 'completed';
  if (step === props.currentStep) return 'active';
  return 'inactive';
}

function isNextStepActive(index: number): boolean {
  const nextStep = props.steps[index + 1];
  if (!nextStep) return false;
  return getStepState(nextStep.step) !== 'inactive';
}
</script>

<template>
  <div class="flex items-center justify-between w-full">
    <template v-for="(item, index) in steps" :key="item.step">
      <div class="flex flex-col items-center relative z-10">
        <motion.div
          class="relative"
          :animate="{
            scale: getStepState(item.step) === 'active' ? 1.1 : 1,
          }"
          :transition="{ type: 'spring', stiffness: 400, damping: 25 }"
        >
          <motion.div
            v-if="showPulse && getStepState(item.step) === 'active'"
            class="absolute inset-0 rounded-full bg-primary/30 dark:bg-white/50"
            :initial="{ scale: 1, opacity: 0 }"
            :animate="{ scale: 1.5, opacity: [0, 0.5, 0] }"
            :transition="{ duration: 2, repeat: Infinity, ease: 'easeOut' }"
          />

          <div
            :class="[
              sizeClasses.circle,
              'rounded-full flex items-center justify-center relative overflow-hidden transition-all duration-300',
              getStepState(item.step) === 'completed'
                ? 'bg-primary text-primary-foreground'
                : getStepState(item.step) === 'active'
                  ? 'bg-primary text-primary-foreground shadow-lg shadow-primary/30'
                  : 'bg-muted text-muted-foreground',
            ]"
          >
            <motion.div
              v-if="getStepState(item.step) === 'completed'"
              :initial="{ scale: 0, rotate: -180 }"
              :animate="{ scale: 1, rotate: 0 }"
              :transition="{ type: 'spring', stiffness: 300, damping: 20 }"
            >
              <Check :class="sizeClasses.icon" />
            </motion.div>
            <component :is="item.icon" v-else :class="sizeClasses.icon" />
          </div>
        </motion.div>

        <motion.span
          v-if="showTitle"
          class="max-w-40 truncate"
          :class="[
            sizeClasses.title,
            'mt-2 font-medium whitespace-nowrap transition-colors duration-200 ',
            getStepState(item.step) === 'active'
              ? 'text-primary'
              : getStepState(item.step) === 'completed'
                ? 'text-foreground'
                : 'text-muted-foreground',
          ]"
          :animate="{
            opacity: getStepState(item.step) === 'inactive' ? 0.6 : 1,
          }"
        >
          {{ item.title }}
        </motion.span>
      </div>

      <div
        v-if="index < steps.length - 1"
        :class="['flex-1 h-0.5 mx-0 bg-muted rounded-full overflow-hidden relative', sizeClasses.lineOffset]"
      >
        <motion.div
          class="absolute inset-y-0 left-0 bg-primary rounded-full"
          :initial="{ width: '0%' }"
          :animate="{
            width: isNextStepActive(index) ? '100%' : '0%',
          }"
          :transition="{ duration: 0.5, ease: 'easeInOut' }"
        />
      </div>
    </template>
  </div>
</template>
