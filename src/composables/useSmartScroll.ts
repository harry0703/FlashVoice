import { ref, nextTick, watch, onUnmounted } from 'vue';

export interface UseSmartScrollOptions {
  /**
   * Returns the content value that should trigger smart scrolling when changed.
   */
  watchContent?: () => string | number;
  /**
   * Whether new content should automatically scroll to the bottom.
   */
  autoScroll?: boolean;
  /**
   * Debounce delay in milliseconds.
   */
  debounceDelay?: number;
}

export function useSmartScroll(options: UseSmartScrollOptions = {}) {
  const { watchContent, autoScroll = true, debounceDelay = 100 } = options;

  const scrollContainer = ref<HTMLElement | null>(null);
  const showScrollButton = ref(false);
  let scrollTimeout: NodeJS.Timeout | null = null;

  function isNearBottom(): boolean {
    if (!scrollContainer.value) {
      return true;
    }
    const container = scrollContainer.value;
    // A dynamic threshold avoids unstable button state in both short and tall containers.
    const threshold = Math.max(200, container.clientHeight * 0.1);
    const scrollTop = container.scrollTop;
    const clientHeight = container.clientHeight;
    const scrollHeight = container.scrollHeight;
    const distance = scrollHeight - (scrollTop + clientHeight);
    return distance <= threshold;
  }

  function scrollToBottom() {
    if (scrollContainer.value) {
      const container = scrollContainer.value;
      requestAnimationFrame(() => {
        container.scrollTo({
          top: container.scrollHeight,
          behavior: 'smooth',
        });
      });
    }
  }

  function debouncedScrollToBottom() {
    if (scrollTimeout) {
      clearTimeout(scrollTimeout);
    }
    scrollTimeout = setTimeout(() => {
      scrollToBottom();
      updateButtonState();
    }, debounceDelay);
  }

  function updateButtonState() {
    const nearBottom = isNearBottom();
    const hasScrollableContent = !!(
      scrollContainer.value && scrollContainer.value.scrollHeight > scrollContainer.value.clientHeight
    );

    showScrollButton.value = hasScrollableContent && !nearBottom;
  }

  function handleScroll() {
    updateButtonState();
  }

  // Rebind the listener when Vue replaces the underlying scroll container.
  watch(
    scrollContainer,
    (newContainer, oldContainer) => {
      if (oldContainer) {
        oldContainer.removeEventListener('scroll', handleScroll);
      }

      if (newContainer) {
        newContainer.addEventListener('scroll', handleScroll, { passive: true });
        nextTick(() => {
          updateButtonState();
        });
      }
    },
    { immediate: true }
  );

  if (watchContent) {
    watch(watchContent, (newValue, oldValue) => {
      if (autoScroll && newValue !== oldValue && newValue) {
        nextTick(() => {
          // Preserve the reader's position when they intentionally scroll up.
          if (isNearBottom()) {
            debouncedScrollToBottom();
          } else {
            updateButtonState();
          }
        });
      }
    });
  }

  onUnmounted(() => {
    if (scrollTimeout) {
      clearTimeout(scrollTimeout);
    }
    if (scrollContainer.value) {
      scrollContainer.value.removeEventListener('scroll', handleScroll);
    }
  });

  return {
    scrollContainer,
    showScrollButton,
    scrollToBottom,
    updateButtonState,
    isNearBottom,
    handleScroll,
  };
}
