use crate::interfaces::RecordingSegment;

#[derive(serde::Serialize, Clone, specta::Type, tauri_specta::Event)]
#[serde(tag = "type", rename_all = "snake_case")]
/// Session state and recognition events carry a session ID so delayed work from
/// an earlier recording cannot mutate the active recording in the frontend.
pub enum SessionEvent {
    Inactive {
        session_id: String,
    },
    RunningActive {
        session_id: String,
    },
    RunningPaused {
        session_id: String,
    },
    Stopping {
        session_id: String,
    },
    RecognitionResult {
        session_id: String,
        words: Vec<RecordingSegment>,
    },
    AudioAmplitude {
        mic: u16,
        speaker: u16,
    },
    EngineLoading,
    EngineReady,
    EngineError {
        error: String,
    },
}

impl From<(&[f32], &[f32])> for SessionEvent {
    fn from((mic_chunk, speaker_chunk): (&[f32], &[f32])) -> Self {
        let peak_percent = |chunk: &[f32]| {
            let peak = chunk
                .iter()
                .copied()
                .filter(|sample| sample.is_finite())
                .map(f32::abs)
                .fold(0.0_f32, f32::max);
            (peak.clamp(0.0, 1.0) * 100.0).round() as u16
        };

        let mic = peak_percent(mic_chunk);
        let speaker = peak_percent(speaker_chunk);

        Self::AudioAmplitude { mic, speaker }
    }
}

impl From<(&Vec<f32>, &Vec<f32>)> for SessionEvent {
    fn from((mic_chunk, speaker_chunk): (&Vec<f32>, &Vec<f32>)) -> Self {
        Self::from((mic_chunk.as_slice(), speaker_chunk.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::SessionEvent;

    #[test]
    fn amplitude_ignores_non_finite_samples_and_clamps_range() {
        let event = SessionEvent::from((
            [f32::NAN, f32::INFINITY, -0.42].as_slice(),
            [2.0, -3.0].as_slice(),
        ));

        assert!(matches!(
            event,
            SessionEvent::AudioAmplitude {
                mic: 42,
                speaker: 100
            }
        ));
    }

    #[test]
    fn empty_amplitude_is_zero() {
        let event = SessionEvent::from(([].as_slice(), [].as_slice()));
        assert!(matches!(
            event,
            SessionEvent::AudioAmplitude { mic: 0, speaker: 0 }
        ));
    }
}
