import { toast } from 'vue-sonner';
import { markRaw, type Component } from 'vue';
import type { ExternalToast } from 'vue-sonner';

/**
 * Toast manager that replaces the previous notification to avoid visual stacking.
 */
export class ToastUtils {
  private static defaultData: ExternalToast = {
    duration: 3000,
    closeButton: false,
    position: 'bottom-right',
  };
  // Identifier of the currently visible toast.
  private static currentToastId: string | number | null = null;

  /**
   * Dismiss the current toast.
   */
  private static dismissCurrent() {
    if (this.currentToastId) {
      this.dismiss(this.currentToastId);
      this.currentToastId = null;
    }
  }

  static dismiss(toastId: string | number) {
    toast.dismiss(toastId);
  }

  static custom(component: Component, data?: ExternalToast) {
    this.currentToastId = toast.custom(markRaw(component), { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Show a success message.
   */
  static success(message: string, data?: ExternalToast) {
    // this.dismissCurrent();
    this.currentToastId = toast.success(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  static errorCenter(message: string, action?: { label: string; onClick: () => void }) {
    this.error(message, {
      position: 'top-center',
      richColors: false,
      action,
    });
  }

  /**
   * Show an error message.
   */
  static error(message: string, data?: ExternalToast) {
    // this.dismissCurrent();
    this.currentToastId = toast.error(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Show an informational message.
   */
  static info(message: string, data?: ExternalToast) {
    // this.dismissCurrent();
    this.currentToastId = toast.info(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Show a warning message.
   */
  static warning(message: string, data?: ExternalToast) {
    // this.dismissCurrent();
    this.currentToastId = toast.warning(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Show a loading message.
   */
  static loading(message: string, data?: ExternalToast) {
    // this.dismissCurrent();
    this.currentToastId = toast.loading(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Show a neutral message.
   */
  static message(message: string, data?: ExternalToast) {
    this.dismissCurrent();
    this.currentToastId = toast(message, { ...this.defaultData, ...data });
    return this.currentToastId;
  }

  /**
   * Dismiss every toast.
   */
  static dismissAll() {
    toast.dismiss();
    this.currentToastId = null;
  }
}
