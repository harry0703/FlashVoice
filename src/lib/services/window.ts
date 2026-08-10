import { commands as windowsCommands } from '@tauri-windows';
import { useConfigStore } from '@/stores/config';
import { createLogger } from '@/lib/utils/logger';

const logger = createLogger('WindowService');

/**
 * Main-window state and lifecycle operations.
 */
export class WindowService {
  static async init(): Promise<void> {
    const configStore = useConfigStore();
    await this.setDockVisibility(configStore.show_in_dock);
  }

  static async showMainWindow(): Promise<void> {
    try {
      await windowsCommands.windowShow({ type: 'main' }, null);
    } catch (error) {
      logger.error('Failed to show main window', { error });
    }
  }
  /**
   * Return whether the main window is maximized.
   */
  static async isMaximized(): Promise<boolean> {
    try {
      return await windowsCommands.windowIsMaximized({ type: 'main' });
    } catch (error) {
      logger.error('Failed to read main-window maximized state', { error });
      return false;
    }
  }

  /**
   * Maximize the main window.
   */
  static async maximize(): Promise<void> {
    try {
      await windowsCommands.windowMaximize({ type: 'main' });
    } catch (error) {
      logger.error('Failed to maximize main window', { error });
    }
  }

  /**
   * Restore the main window from maximized state.
   */
  static async unmaximize(): Promise<void> {
    try {
      await windowsCommands.windowUnmaximize({ type: 'main' });
    } catch (error) {
      logger.error('Failed to restore main window', { error });
    }
  }

  /**
   * Minimize the main window.
   */
  static async minimize(): Promise<void> {
    try {
      await windowsCommands.windowMinimize({ type: 'main' });
    } catch (error) {
      logger.error('Failed to minimize main window', { error });
    }
  }

  /**
   * Close the main window.
   */
  static async close(): Promise<void> {
    try {
      await windowsCommands.windowClose({ type: 'main' });
    } catch (error) {
      logger.error('Failed to close main window', { error });
    }
  }

  /**
   * Set Dock or taskbar icon visibility.
   */
  static async setDockVisibility(visible: boolean): Promise<void> {
    try {
      await windowsCommands.windowSetDockVisibility({ type: 'main' }, visible);
    } catch (error) {
      logger.error('Failed to set Dock or taskbar icon visibility', { error, visible });
    }
  }
}
