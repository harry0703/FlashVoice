import { describe, expect, it } from 'vitest';
import { RecordingState } from '@/lib/models';
import { canStartRecordingSession, isCurrentRecordingSession } from '@/lib/services/recording-lifecycle';

describe('recording-session lifecycle boundaries', () => {
  it.each([RecordingState.Idle, RecordingState.EngineReady])('allows the first session to start from %s', state => {
    expect(canStartRecordingSession(state, null, false)).toBe(true);
  });

  it.each([
    RecordingState.EngineLoading,
    RecordingState.EngineError,
    RecordingState.Recording,
    RecordingState.RecordingPaused,
    RecordingState.Stopping,
    RecordingState.AICorrection,
    RecordingState.Completed,
  ])('rejects an overlapping session from %s', state => {
    expect(canStartRecordingSession(state, null, false)).toBe(false);
  });

  it('waits for asynchronous cleanup even after state returns to Idle', () => {
    expect(canStartRecordingSession(RecordingState.Idle, null, true)).toBe(false);
    expect(canStartRecordingSession(RecordingState.Idle, 'session-a', false)).toBe(false);
  });

  it('accepts only current-session events and rejects empty or late events', () => {
    expect(isCurrentRecordingSession('session-b', 'session-b')).toBe(true);
    expect(isCurrentRecordingSession('session-b', 'session-a')).toBe(false);
    expect(isCurrentRecordingSession(null, 'session-a')).toBe(false);
    expect(isCurrentRecordingSession('session-a', '')).toBe(false);
  });
});
