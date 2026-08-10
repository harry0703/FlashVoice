import { RecordingState } from '@/lib/models';

/**
 * Determine whether a new recording session may start.
 *
 * After capture stops, the backend may already be inactive while the frontend still saves history, runs AI
 * proofreading, or injects text. These operations share the indicator and current-session state, so the next
 * recording must wait until the complete cleanup sequence finishes.
 */
export function canStartRecordingSession(
  state: RecordingState,
  activeSessionId: string | null,
  isFinalizing: boolean
): boolean {
  if (activeSessionId || isFinalizing) return false;
  return state === RecordingState.Idle || state === RecordingState.EngineReady;
}

/**
 * Accept a native event only for the active session that owns it.
 *
 * This check rejects recognition events that arrive while the backend cleans up asynchronously, preventing a
 * previous result from being attached to the next recording.
 */
export function isCurrentRecordingSession(activeSessionId: string | null, eventSessionId: string): boolean {
  return Boolean(activeSessionId && eventSessionId && activeSessionId === eventSessionId);
}
