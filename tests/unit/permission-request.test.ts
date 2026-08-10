import { createPinia, setActivePinia } from 'pinia';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const permissionCommands = vi.hoisted(() => ({
  getAllPermissionsStatus: vi.fn(),
  requestMicrophonePermission: vi.fn(),
  requestSystemAudioPermission: vi.fn(),
  requestAccessibilityPermission: vi.fn(),
  openMicrophoneSettings: vi.fn(),
  openSystemAudioSettings: vi.fn(),
  openAccessibilitySettings: vi.fn(),
}));

vi.mock('@tauri-permissions', () => ({
  commands: permissionCommands,
}));

import { useAppInfoStore } from '@/stores/appinfo';
import { usePermissionStore } from '@/stores/permission';

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return { promise, resolve, reject };
}

describe('permission request concurrency', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    useAppInfoStore().platform = 'macos';
    vi.clearAllMocks();
    permissionCommands.getAllPermissionsStatus.mockResolvedValue({
      microphone: true,
      systemAudio: true,
      accessibility: true,
    });
  });

  it('runs only one microphone request at a time', async () => {
    const pendingRequest = deferred<boolean>();
    permissionCommands.requestMicrophonePermission.mockReturnValue(pendingRequest.promise);
    const store = usePermissionStore();

    const firstRequest = store.requestMicrophonePermission();
    expect(store.isRequestingMicrophone).toBe(true);

    await expect(store.requestMicrophonePermission()).resolves.toBe(false);
    expect(permissionCommands.requestMicrophonePermission).toHaveBeenCalledOnce();

    pendingRequest.resolve(true);
    await expect(firstRequest).resolves.toBe(true);
    expect(store.isRequestingMicrophone).toBe(false);
  });

  it('keeps microphone and system-audio requests independent', async () => {
    const microphoneRequest = deferred<boolean>();
    const systemAudioRequest = deferred<boolean>();
    permissionCommands.requestMicrophonePermission.mockReturnValue(microphoneRequest.promise);
    permissionCommands.requestSystemAudioPermission.mockReturnValue(systemAudioRequest.promise);
    const store = usePermissionStore();

    const microphoneResult = store.requestMicrophonePermission();
    const systemAudioResult = store.requestSystemAudioPermission();

    expect(store.isRequestingMicrophone).toBe(true);
    expect(store.isRequestingSystemAudio).toBe(true);
    expect(permissionCommands.requestMicrophonePermission).toHaveBeenCalledOnce();
    expect(permissionCommands.requestSystemAudioPermission).toHaveBeenCalledOnce();

    microphoneRequest.resolve(true);
    systemAudioRequest.resolve(true);
    await expect(Promise.all([microphoneResult, systemAudioResult])).resolves.toEqual([true, true]);
    expect(store.isRequestingMicrophone).toBe(false);
    expect(store.isRequestingSystemAudio).toBe(false);
  });

  it('clears the request state after a native command failure', async () => {
    permissionCommands.requestSystemAudioPermission.mockRejectedValue(new Error('native request failed'));
    const store = usePermissionStore();

    await expect(store.requestSystemAudioPermission()).resolves.toBe(false);

    expect(store.isRequestingSystemAudio).toBe(false);
    expect(permissionCommands.requestSystemAudioPermission).toHaveBeenCalledOnce();
  });
});
