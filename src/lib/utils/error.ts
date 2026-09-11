/**
 * Return a useful message for errors from JavaScript, IPC commands, and SDKs.
 *
 * Tauri commands can reject with a plain string rather than an Error instance,
 * while some SDKs return an object containing a message field.
 */
export function getErrorMessage(error: unknown, fallback = 'Unknown error'): string {
  if (error instanceof Error) {
    return error.message.trim() || fallback;
  }

  if (typeof error === 'string') {
    return error.trim() || fallback;
  }

  if (typeof error === 'object' && error !== null && 'message' in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === 'string' && message.trim()) {
      return message.trim();
    }
  }

  return fallback;
}
