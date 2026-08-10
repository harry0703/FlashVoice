//! SenseVoice transcription adapter backed by `sherpa-rs`.
//!
//! This implementation performs voice-activity detection before recognition and is used by the file-transcription
//! pipeline on supported desktop platforms.

use crate::models::TranscriptionSegment;
use crate::Result;
use sherpa_rs::sense_voice::{SenseVoiceConfig, SenseVoiceRecognizer};
use sherpa_rs::silero_vad::{SileroVad, SileroVadConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;

/// SenseVoice requires mono 16 kHz samples.
const TARGET_SAMPLE_RATE: u32 = 16000;

/// Silero VAD consumes fixed-size sample windows.
const VAD_WINDOW_SIZE: usize = 512;

/// Builder for the SenseVoice recognizer and its voice-activity thresholds.
pub struct SenseVoiceSherpaClientBuilder {
    model_path: Option<String>,
    language: String,
    threads: i32,
    use_itn: bool,
    vad_threshold: f32,
    min_silence_duration: f32,
    min_speech_duration: f32,
    max_speech_duration: f32,
}

impl Default for SenseVoiceSherpaClientBuilder {
    fn default() -> Self {
        Self {
            model_path: None,
            language: "auto".to_string(),
            threads: 4,
            use_itn: true,
            vad_threshold: 0.3,
            min_silence_duration: 0.2,
            min_speech_duration: 0.2,
            max_speech_duration: 15.0,
        }
    }
}

impl SenseVoiceSherpaClientBuilder {
    /// Set the ONNX model path.
    pub fn model_path(mut self, path: impl Into<String>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    /// Set the recognition language or automatic-detection mode.
    pub fn language(mut self, lang: impl Into<String>) -> Self {
        self.language = lang.into();
        self
    }

    /// Set the number of inference threads.
    pub fn threads(mut self, threads: i32) -> Self {
        self.threads = threads;
        self
    }

    /// Enable inverse text normalization in the recognizer.
    pub fn use_itn(mut self, use_itn: bool) -> Self {
        self.use_itn = use_itn;
        self
    }

    /// Set the VAD probability threshold.
    pub fn vad_threshold(mut self, threshold: f32) -> Self {
        self.vad_threshold = threshold;
        self
    }

    /// Set the silence duration that closes a speech segment.
    pub fn min_silence_duration(mut self, duration: f32) -> Self {
        self.min_silence_duration = duration;
        self
    }

    /// Set the shortest speech segment accepted by VAD.
    pub fn min_speech_duration(mut self, duration: f32) -> Self {
        self.min_speech_duration = duration;
        self
    }

    /// Set the maximum duration of one speech segment.
    pub fn max_speech_duration(mut self, duration: f32) -> Self {
        self.max_speech_duration = duration;
        self
    }

    /// Create the recognizer after validating the required model path.
    pub fn build(
        self,
    ) -> std::result::Result<SenseVoiceSherpaClient, Box<dyn std::error::Error + Send + Sync>> {
        let model_path = self.model_path.ok_or("Model path is required")?;
        let tokens_path = write_sensevoice_model_tokens_to_temp()?;

        tracing::info!("[transcriber] loading SenseVoice model");

        let sense_voice_config = SenseVoiceConfig {
            model: model_path.clone(),
            tokens: tokens_path.clone(),
            provider: None,
            num_threads: Some(self.threads),
            debug: false,
            language: self.language.clone(),
            use_itn: self.use_itn,
        };

        let recognizer = SenseVoiceRecognizer::new(sense_voice_config)?;

        tracing::info!("[transcriber] SenseVoice model loaded");

        Ok(SenseVoiceSherpaClient {
            recognizer: Arc::new(Mutex::new(recognizer)),
            vad_threshold: self.vad_threshold,
            min_silence_duration: self.min_silence_duration,
            min_speech_duration: self.min_speech_duration,
            max_speech_duration: self.max_speech_duration,
        })
    }
}

/// Thread-safe SenseVoice recognizer with VAD configuration.
#[derive(Clone)]
pub struct SenseVoiceSherpaClient {
    recognizer: Arc<Mutex<SenseVoiceRecognizer>>,
    vad_threshold: f32,
    min_silence_duration: f32,
    min_speech_duration: f32,
    max_speech_duration: f32,
}

impl SenseVoiceSherpaClient {
    /// Create a recognizer builder with production defaults.
    pub fn builder() -> SenseVoiceSherpaClientBuilder {
        SenseVoiceSherpaClientBuilder::default()
    }

    /// Start a bounded-memory transcription session that accepts arbitrary
    /// chunks of mono 16 kHz samples.
    pub(crate) fn start_session(&self) -> Result<SenseVoiceTranscriptionSession> {
        let vad_model_path = write_vad_model_to_temp()
            .map_err(|e| anyhow::anyhow!("Failed to write VAD model: {e}"))?;

        let vad_config = SileroVadConfig {
            model: vad_model_path,
            window_size: VAD_WINDOW_SIZE as i32,
            threshold: self.vad_threshold,
            min_silence_duration: self.min_silence_duration,
            min_speech_duration: self.min_speech_duration,
            max_speech_duration: self.max_speech_duration,
            ..Default::default()
        };

        let vad = SileroVad::new(vad_config, 20.0)
            .map_err(|e| anyhow::anyhow!("Failed to create VAD: {e}"))?;

        Ok(SenseVoiceTranscriptionSession {
            recognizer: self.recognizer.clone(),
            vad,
            pending_samples: Vec::with_capacity(VAD_WINDOW_SIZE),
            segments: Vec::new(),
            full_text: String::new(),
            finished: false,
        })
    }
}

/// Incremental VAD and recognition state for one file-transcription task.
pub(crate) struct SenseVoiceTranscriptionSession {
    recognizer: Arc<Mutex<SenseVoiceRecognizer>>,
    vad: SileroVad,
    pending_samples: Vec<f32>,
    segments: Vec<TranscriptionSegment>,
    full_text: String,
    finished: bool,
}

impl SenseVoiceTranscriptionSession {
    /// Feed samples into fixed VAD windows while retaining at most one partial
    /// window between decoder packets.
    pub(crate) fn push_samples(&mut self, samples: &[f32], cancel: &AtomicBool) -> Result<()> {
        if self.finished {
            return Err(anyhow::anyhow!("transcription session already finished").into());
        }

        let mut offset = 0;
        while offset < samples.len() {
            if cancel.load(Ordering::Relaxed) {
                return Err(crate::error::Error::Cancelled);
            }

            let available = VAD_WINDOW_SIZE - self.pending_samples.len();
            let take = available.min(samples.len() - offset);
            self.pending_samples
                .extend_from_slice(&samples[offset..offset + take]);
            offset += take;

            if self.pending_samples.len() == VAD_WINDOW_SIZE {
                self.vad
                    .accept_waveform(std::mem::take(&mut self.pending_samples));
                self.pending_samples = Vec::with_capacity(VAD_WINDOW_SIZE);
                self.recognize_ready_segments(cancel)?;
            }
        }

        Ok(())
    }

    /// Flush the last partial VAD window and any trailing speech.
    pub(crate) fn finish(&mut self, cancel: &AtomicBool) -> Result<()> {
        if self.finished {
            return Ok(());
        }

        if !self.pending_samples.is_empty() {
            self.pending_samples.resize(VAD_WINDOW_SIZE, 0.0);
            self.vad
                .accept_waveform(std::mem::take(&mut self.pending_samples));
        }
        self.vad.flush();
        self.recognize_ready_segments(cancel)?;
        self.finished = true;
        Ok(())
    }

    fn recognize_ready_segments(&mut self, cancel: &AtomicBool) -> Result<()> {
        while !self.vad.is_empty() {
            if cancel.load(Ordering::Relaxed) {
                return Err(crate::error::Error::Cancelled);
            }
            let segment = self.vad.front();
            self.vad.pop();

            // Concurrent file tasks share the cached model. Waiting here keeps
            // every VAD segment instead of dropping audio under contention.
            let mut recognizer = self.recognizer.blocking_lock();
            let result = recognizer.transcribe(TARGET_SAMPLE_RATE, &segment.samples);
            drop(recognizer);

            if !result.text.trim().is_empty() {
                let start_ms = segment.start as f32 / TARGET_SAMPLE_RATE as f32 * 1000.0;
                let duration_ms = segment.samples.len() as f32 / TARGET_SAMPLE_RATE as f32 * 1000.0;

                let seg = TranscriptionSegment {
                    start_ms: start_ms as i32,
                    end_ms: (start_ms + duration_ms) as i32,
                    text: result.text.clone(),
                };

                self.segments.push(seg);
                self.full_text.push_str(&result.text);
            }
        }

        Ok(())
    }

    pub(crate) fn segments(&self) -> &[TranscriptionSegment] {
        &self.segments
    }

    pub(crate) fn full_text(&self) -> &str {
        &self.full_text
    }

    pub(crate) fn into_segments(self) -> Vec<TranscriptionSegment> {
        self.segments
    }
}

/// Materialize the embedded VAD asset for the native recognizer.
fn write_vad_model_to_temp() -> std::result::Result<String, Box<dyn std::error::Error + Send + Sync>>
{
    flashvoice_stt_assets::write_silero_vad_to_temp().map_err(|e| e.into())
}

/// Materialize the embedded SenseVoice vocabulary for the native recognizer.
fn write_sensevoice_model_tokens_to_temp(
) -> std::result::Result<String, Box<dyn std::error::Error + Send + Sync>> {
    flashvoice_stt_assets::write_sense_voice_tokens_to_temp().map_err(|e| e.into())
}
