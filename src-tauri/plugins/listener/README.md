# Listener Plugin

The listener plugin owns live audio capture, SenseVoice speech recognition, optional WAV recording, and the recording-session state machine.

## State machine

```text
Inactive
    │ Start
    ▼
RunningActive ── Pause ──▶ RunningPaused
    ▲                           │
    └────────── Resume ─────────┘
    │ Stop                      │ Stop
    ▼                           ▼
Stopping ── InternalStop ──▶ Inactive
```

| State | Meaning | Accepted operations |
| --- | --- | --- |
| `Inactive` | No recording resources exist. | Start |
| `RunningActive` | Audio capture and recognition are active. | Pause, stop |
| `RunningPaused` | Recognition is paused while the session remains allocated. | Resume, stop |
| `Stopping` | Capture has stopped and buffered recognition work is draining. | Internal completion only |

## Tasks and data flow

Each session coordinates four asynchronous responsibilities:

1. **Audio capture** reads microphone and system audio at 16 kHz, mixes them, emits throttled amplitude events, and sends bounded frames to speech recognition.
2. **WAV recording** uses independent 48 kHz streams and writes 24-bit stereo PCM, with microphone audio on the left and system audio on the right.
3. **Speech recognition** runs Silero VAD and SenseVoice, emits session-scoped results, and signals completion after its input channel closes.
4. **Stop monitoring** waits for recognition completion before moving the state machine back to `Inactive`.

The STT channel is bounded to provide backpressure. This prevents unbounded memory growth when inference falls behind capture and makes stop latency observable instead of hiding it in a large queue.

## Graceful stop

Stopping broadcasts a capture signal. Capture tasks close their output channels and the WAV writer finalizes its file. The recognition task then drains already accepted audio, sends its completion signal, and the monitor dispatches `InternalStop`. The public stop command returns only after the session reaches `Inactive` or its bounded timeout expires.

## Safety boundaries

- Session identifiers use a strict ASCII allowlist before becoming recording file names.
- Every emitted result carries its session identifier so late events cannot mutate a newer session.
- Missing devices or unavailable system audio degrade gracefully when possible instead of terminating the process.
- Logs contain lifecycle metadata and counts, never transcript text or captured audio.

## Frontend integration

The TypeScript bindings expose commands for starting, stopping, pausing, resuming, and querying a session. The frontend listens for state, recognition, and audio-amplitude events. Generated binding names are the source of truth; do not duplicate raw command strings in application code.

## Testing

Run the workspace checks from the repository root:

```bash
pnpm rust:fmt:check
pnpm rust:clippy
pnpm rust:test
```

Physical microphone and system-audio tests are ignored by default and must be run manually on supported hardware with the required operating-system permissions.
