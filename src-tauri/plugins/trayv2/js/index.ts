export * from './bindings.gen';

export const MenuEvents = {
  OpenSettings: 'menu:open-settings',
  CheckUpdate: 'menu:check-update',
  ShowAbout: 'menu:show-about',
} as const;

export type MenuEventType = (typeof MenuEvents)[keyof typeof MenuEvents];
