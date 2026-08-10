import { createPinia, setActivePinia } from 'pinia';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { TranscribeOutputFormat, TranscribeTaskStatus, type TranscribeTask } from '@/lib/models';

const { cancelTranscription, transcribe } = vi.hoisted(() => ({
  cancelTranscription: vi.fn(),
  transcribe: vi.fn(),
}));

vi.mock('@tauri-transcriber', () => ({
  commands: {
    cancelTranscription,
    transcribe,
    unloadModel: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
  },
  events: {
    transcriptionEvent: {
      listen: vi.fn(),
    },
  },
}));

import { useTranscriptionStore } from '@/stores/transcription';

function createTask(status: TranscribeTaskStatus): TranscribeTask {
  return {
    id: 'task-1',
    filePath: '/tmp/input.mp3',
    fileSize: 1024,
    status,
    progress: 50,
    language: 'auto',
    outputFormat: TranscribeOutputFormat.Text,
    createdAt: 1,
    duration: 0,
    result: '',
    aiContent: '',
    segments: [],
  };
}

describe('file-transcription cancellation boundaries', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    cancelTranscription.mockReset().mockResolvedValue({ status: 'ok', data: null });
    transcribe.mockReset();
  });

  it('sends a cancellation command for the current Processing task', async () => {
    const store = useTranscriptionStore();
    store.tasks = [createTask(TranscribeTaskStatus.Processing)];

    await store.stopAllTasks();

    expect(store.shouldStop).toBe(true);
    expect(cancelTranscription).toHaveBeenCalledExactlyOnceWith('task-1');
  });

  it('returns a waiting transcription to Pending instead of recording a file error', async () => {
    let finishTranscription: ((value: { status: 'error'; error: string }) => void) | undefined;
    transcribe.mockReturnValue(
      new Promise(resolve => {
        finishTranscription = resolve;
      })
    );

    const store = useTranscriptionStore();
    store.tasks = [createTask(TranscribeTaskStatus.Pending)];
    const running = store.startTask('task-1');
    await vi.waitFor(() => expect(store.tasks[0]?.status).toBe(TranscribeTaskStatus.Processing));

    await store.stopAllTasks();
    finishTranscription?.({ status: 'error', error: 'Transcription cancelled' });
    await running;

    expect(store.tasks[0]?.status).toBe(TranscribeTaskStatus.Pending);
    expect(store.tasks[0]?.error).toBeUndefined();
  });
});
