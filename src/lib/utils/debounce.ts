/**
 * Debounce repeated calls and execute only the last call within a time window.
 * Supports arguments, cancellation, immediate execution, and runtime updates.
 */
export class Debounce<T extends (...args: any[]) => any> {
  private timer: NodeJS.Timeout | null = null;
  private callback: T;
  private delay: number;
  private immediate: boolean;

  /**
   * Create a debounced callback.
   */
  constructor(callback: T, delay: number = 300, immediate: boolean = false) {
    this.callback = callback;
    this.delay = delay;
    this.immediate = immediate;
  }

  /**
   * Schedule the callback with the provided arguments.
   */
  public run(...args: Parameters<T>): void {
    const callNow = this.immediate && !this.timer;

    if (this.timer) {
      clearTimeout(this.timer);
    }

    this.timer = setTimeout(() => {
      this.timer = null;
      if (!this.immediate) {
        this.callback(...args);
      }
    }, this.delay);

    if (callNow) {
      this.callback(...args);
    }
  }

  /**
   * Cancel the pending callback.
   */
  public cancel(): void {
    if (this.timer) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }

  /**
   * Execute immediately and clear any pending callback.
   */
  public flush(...args: Parameters<T>): void {
    this.cancel();
    this.callback(...args);
  }

  /**
   * Return whether a callback is pending.
   */
  public isPending(): boolean {
    return this.timer !== null;
  }

  /**
   * Update the delay in milliseconds.
   */
  public setDelay(newDelay: number): void {
    this.delay = newDelay;
  }

  /**
   * Replace the callback.
   */
  public setCallback(newCallback: T): void {
    this.callback = newCallback;
  }

  /**
   * Release pending resources.
   */
  public destroy(): void {
    this.cancel();
  }
}

/**
 * Create a callable debounce wrapper with cancel, flush, pending, and destroy controls.
 */
export function debounce<T extends (...args: any[]) => any>(
  callback: T,
  delay: number = 300,
  immediate: boolean = false
): {
  (...args: Parameters<T>): void;
  cancel: () => void;
  flush: (...args: Parameters<T>) => void;
  isPending: () => boolean;
} {
  const debounceInstance = new Debounce(callback, delay, immediate);

  const debouncedFunction = (...args: Parameters<T>) => {
    debounceInstance.run(...args);
  };

  // Expose lifecycle controls on the callable wrapper.
  debouncedFunction.cancel = () => debounceInstance.cancel();
  debouncedFunction.flush = (...args: Parameters<T>) => debounceInstance.flush(...args);
  debouncedFunction.isPending = () => debounceInstance.isPending();

  return debouncedFunction;
}

/**
 * Throttle a callback to at most one execution per time window.
 */
export class Throttle<T extends (...args: any[]) => any> {
  private timer: NodeJS.Timeout | null = null;
  private lastExecTime: number = 0;
  private callback: T;
  private delay: number;
  private leading: boolean;
  private trailing: boolean;

  /**
   * Create a throttled callback with configurable leading and trailing execution.
   */
  constructor(callback: T, delay: number = 300, leading: boolean = true, trailing: boolean = true) {
    this.callback = callback;
    this.delay = delay;
    this.leading = leading;
    this.trailing = trailing;
  }

  /**
   * Execute or schedule the callback with the provided arguments.
   */
  public run(...args: Parameters<T>): void {
    const now = Date.now();
    const timeSinceLastExec = now - this.lastExecTime;

    if (this.lastExecTime === 0 && this.leading) {
      this.lastExecTime = now;
      this.callback(...args);
      return;
    }

    if (timeSinceLastExec >= this.delay) {
      this.lastExecTime = now;
      this.callback(...args);
    } else if (this.trailing) {
      if (this.timer) {
        clearTimeout(this.timer);
      }
      this.timer = setTimeout(() => {
        this.lastExecTime = Date.now();
        this.callback(...args);
        this.timer = null;
      }, this.delay - timeSinceLastExec);
    }
  }

  /**
   * Cancel pending trailing execution.
   */
  public cancel(): void {
    if (this.timer) {
      clearTimeout(this.timer);
      this.timer = null;
    }
    this.lastExecTime = 0;
  }

  /**
   * Release pending resources.
   */
  public destroy(): void {
    this.cancel();
  }
}
