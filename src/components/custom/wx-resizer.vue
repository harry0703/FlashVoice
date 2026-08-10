<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { cn } from '@/lib/utils';

interface Props {
  direction?: 'horizontal' | 'vertical';
  position?: 'left' | 'right' | 'top' | 'bottom';
  tooltip?: string;
  currentWidth?: number;
}

const props = withDefaults(defineProps<Props>(), {
  direction: 'vertical',
  position: 'right',
  tooltip: 'Drag to resize; double-click to reset',
  currentWidth: 0,
});

const emit = defineEmits<{
  resize: [newWidth: number];
  reset: [];
  dragStart: [];
  dragEnd: [];
}>();

const isDragging = ref(false);
const startPosition = ref(0);
const initialWidth = ref(0);

const handleDoubleClick = () => {
  emit('reset');
};

const handleMouseDown = (event: MouseEvent) => {
  isDragging.value = true;
  startPosition.value = props.direction === 'vertical' ? event.clientX : event.clientY;
  initialWidth.value = props.currentWidth;

  emit('dragStart');

  event.preventDefault();
  event.stopPropagation();

  document.body.style.userSelect = 'none';
  document.body.style.cursor = props.direction === 'vertical' ? 'col-resize' : 'row-resize';

  document.body.classList.add('is-resizing');
};

const handleMouseMove = (event: MouseEvent) => {
  if (!isDragging.value) return;

  const currentPosition = props.direction === 'vertical' ? event.clientX : event.clientY;
  const delta = currentPosition - startPosition.value;

  let adjustedDelta = delta;
  if (props.position === 'left') {
    adjustedDelta = -delta;
  }

  const newWidth = Math.max(100, initialWidth.value + adjustedDelta);
  emit('resize', newWidth);
};

const handleMouseUp = () => {
  if (!isDragging.value) return;

  isDragging.value = false;

  emit('dragEnd');

  document.body.style.userSelect = '';
  document.body.style.cursor = '';
  document.body.classList.remove('is-resizing');
};

onMounted(() => {
  document.addEventListener('mousemove', handleMouseMove);
  document.addEventListener('mouseup', handleMouseUp);
});

const cleanup = () => {
  isDragging.value = false;
  document.body.style.userSelect = '';
  document.body.style.cursor = '';
  document.body.classList.remove('is-resizing');
};

onUnmounted(() => {
  cleanup();
  document.removeEventListener('mousemove', handleMouseMove);
  document.removeEventListener('mouseup', handleMouseUp);
});
</script>

<template>
  <div
    class="wx-resizer"
    :class="[
      'group relative flex-shrink-0 transition-colors duration-200 z-10',
      {
        'cursor-col-resize': direction === 'vertical',
        'cursor-row-resize': direction === 'horizontal',
      },
      {
        'bg-blue-500/40': isDragging,
        'bg-border hover:bg-border dark:hover:bg-border': !isDragging,
      },
    ]"
    :title="tooltip"
    @mousedown="handleMouseDown"
    @dblclick="handleDoubleClick"
  >
    <div
      :class="[
        'absolute',
        {
          'w-0.5 h-full -left-0.25 top-0': direction === 'vertical',
          'w-full h-0.5 left-0 -top-0.25': direction === 'horizontal',
        },
      ]"
    />

    <div
      :class="[
        'absolute bg-cursor dark:bg-cursor opacity-0 group-hover:opacity-60 transition-opacity duration-200 rounded-full',
        cn({
          'top-1/2 w-[3px] h-1/4 left-[-2px] -translate-y-1/2': direction === 'vertical' && position === 'right',
          'top-1/2 w-[3px] h-1/4 right-[-2px] -translate-y-1/2': direction === 'vertical' && position === 'left',
          'left-1/2 top-1/2 w-12 h-[3px] -translate-x-1/2 -translate-y-1/2': direction === 'horizontal',
        }),
        {
          'opacity-100': isDragging,
        },
      ]"
    />
  </div>
</template>
