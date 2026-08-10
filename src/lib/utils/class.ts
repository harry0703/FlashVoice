/**
 * Tailwind CSS class-name utilities.
 *
 * Combines conditional classes and resolves conflicting Tailwind utilities.
 */
import { type ClassValue, clsx } from 'clsx';
import { twMerge } from 'tailwind-merge';

export class ClassUtils {
  /**
   * Merge strings, arrays, and conditional objects into one conflict-free class string.
   */
  static cn(...inputs: ClassValue[]): string {
    return twMerge(clsx(inputs));
  }
}

// Preserve the conventional cn helper used throughout Vue components.
export const cn = ClassUtils.cn;
