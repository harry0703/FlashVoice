//! Streaming SenseVoice adapter used by live recording sessions.

use crate::interfaces::{ListenOutputChunk, RecordingSegment};
use crate::SessionEvent;
use futures_util::Stream;
use sherpa_rs::sense_voice::{SenseVoiceConfig, SenseVoiceRecognizer};
use sherpa_rs::silero_vad::{SileroVad, SileroVadConfig};
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tauri_specta::Event;
use tokio::sync::Mutex;

const TARGET_SAMPLE_RATE: u32 = 16000;

const VAD_WINDOW_SIZE: usize = 512;
const PARTIAL_INTERVAL_SAMPLES: u64 = TARGET_SAMPLE_RATE as u64 / 4;
const MAX_QUEUED_RECOGNITIONS: usize = 8;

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
    pub fn model_path(mut self, path: impl Into<String>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    pub fn language(mut self, lang: impl Into<String>) -> Self {
        self.language = lang.into();
        self
    }

    pub fn threads(mut self, threads: i32) -> Self {
        self.threads = threads;
        self
    }

    pub fn use_itn(mut self, use_itn: bool) -> Self {
        self.use_itn = use_itn;
        self
    }

    pub fn vad_threshold(mut self, threshold: f32) -> Self {
        self.vad_threshold = threshold;
        self
    }

    pub fn min_silence_duration(mut self, duration: f32) -> Self {
        self.min_silence_duration = duration;
        self
    }

    pub fn min_speech_duration(mut self, duration: f32) -> Self {
        self.min_speech_duration = duration;
        self
    }

    pub fn max_speech_duration(mut self, duration: f32) -> Self {
        self.max_speech_duration = duration;
        self
    }

    pub fn build<R: tauri::Runtime>(
        self,
        app: &tauri::AppHandle<R>,
    ) -> Result<SenseVoiceSherpaClient, Box<dyn std::error::Error + Send + Sync>> {
        let model_path = self.model_path.ok_or("Model path is required")?;
        let tokens_path = write_sensevoice_model_tokens_to_temp()?;

        let _ = SessionEvent::EngineLoading.emit(app);

        tracing::info!("[listener] loading SenseVoice model");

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

        tracing::info!("[listener] SenseVoice model loaded");

        let _ = SessionEvent::EngineReady.emit(app);

        Ok(SenseVoiceSherpaClient {
            recognizer: Arc::new(Mutex::new(recognizer)),
            vad_threshold: self.vad_threshold,
            min_silence_duration: self.min_silence_duration,
            min_speech_duration: self.min_speech_duration,
            max_speech_duration: self.max_speech_duration,
        })
    }
}

#[derive(Clone)]
pub struct SenseVoiceSherpaClient {
    recognizer: Arc<Mutex<SenseVoiceRecognizer>>,
    vad_threshold: f32,
    min_silence_duration: f32,
    min_speech_duration: f32,
    max_speech_duration: f32,
}

impl SenseVoiceSherpaClient {
    pub fn builder() -> SenseVoiceSherpaClientBuilder {
        SenseVoiceSherpaClientBuilder::default()
    }

    pub async fn from_audio<S>(
        &self,
        audio_stream: S,
    ) -> Result<impl Stream<Item = ListenOutputChunk>, Box<dyn std::error::Error + Send + Sync>>
    where
        S: Stream<Item = f32> + Send + Unpin + 'static,
    {
        let vad_model_path = write_vad_model_to_temp()?;

        let vad_config = SileroVadConfig {
            model: vad_model_path,
            window_size: VAD_WINDOW_SIZE as i32,
            threshold: self.vad_threshold,
            min_silence_duration: self.min_silence_duration,
            min_speech_duration: self.min_speech_duration,
            max_speech_duration: self.max_speech_duration,
            ..Default::default()
        };

        let vad = SileroVad::new(vad_config, 20.0)?;

        Ok(SenseVoiceSherpaStream::new(
            audio_stream,
            self.recognizer.clone(),
            vad,
        ))
    }
}

fn write_vad_model_to_temp() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    flashvoice_stt_assets::write_silero_vad_to_temp().map_err(|e| e.into())
}

fn write_sensevoice_model_tokens_to_temp(
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    flashvoice_stt_assets::write_sense_voice_tokens_to_temp().map_err(|e| e.into())
}

#[derive(Clone, Copy)]
enum RecognitionKind {
    Partial,
    Final,
}

type RecognitionFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;
type RecognitionRunner = Arc<dyn Fn(Vec<f32>) -> RecognitionFuture + Send + Sync>;

struct RecognitionRequest {
    samples: Vec<f32>,
    kind: RecognitionKind,
    index: u32,
    start_ms: u64,
    end_ms: u64,
}

struct PendingRecognition {
    task: RecognitionFuture,
    kind: RecognitionKind,
    index: u32,
    start_ms: u64,
    end_ms: u64,
}

/// Converts a continuous 16 kHz sample stream into VAD-delimited recognition
/// chunks. Native inference always runs on Tokio's blocking pool so recording
/// never stalls an asynchronous runtime worker.
pub struct SenseVoiceSherpaStream<S> {
    audio_stream: S,
    recognition_runner: RecognitionRunner,
    vad: SileroVad,
    vad_buffer: Vec<f32>,
    speech_buffer: Vec<f32>,
    speech_started: bool,
    next_partial_sample: u64,
    last_partial_texts: HashMap<u32, String>,
    pending_recognition: Option<PendingRecognition>,
    recognition_queue: VecDeque<RecognitionRequest>,
    index_counter: u32,
    total_samples_processed: u64,
    speech_start_sample: u64,
    source_ended: bool,
    vad_flushed: bool,
}

impl<S> SenseVoiceSherpaStream<S>
where
    S: Stream<Item = f32> + Send + Unpin,
{
    pub fn new(
        audio_stream: S,
        recognizer: Arc<Mutex<SenseVoiceRecognizer>>,
        vad: SileroVad,
    ) -> Self {
        let recognition_runner: RecognitionRunner = Arc::new(move |samples| {
            let recognizer = recognizer.clone();
            Box::pin(async move {
                tokio::task::spawn_blocking(move || {
                    let mut recognizer = recognizer.blocking_lock();
                    recognizer.transcribe(TARGET_SAMPLE_RATE, &samples).text
                })
                .await
                .map_err(|error| error.to_string())
            })
        });

        Self::with_runner(audio_stream, recognition_runner, vad)
    }

    fn with_runner(audio_stream: S, recognition_runner: RecognitionRunner, vad: SileroVad) -> Self {
        Self {
            audio_stream,
            recognition_runner,
            vad,
            vad_buffer: Vec::new(),
            speech_buffer: Vec::new(),
            speech_started: false,
            next_partial_sample: 0,
            last_partial_texts: HashMap::new(),
            pending_recognition: None,
            recognition_queue: VecDeque::new(),
            index_counter: 0,
            total_samples_processed: 0,
            speech_start_sample: 0,
            source_ended: false,
            vad_flushed: false,
        }
    }

    fn start_next_recognition(&mut self) {
        if self.pending_recognition.is_some() {
            return;
        }

        let Some(request) = self.recognition_queue.pop_front() else {
            return;
        };
        let task = (self.recognition_runner)(request.samples);
        self.pending_recognition = Some(PendingRecognition {
            task,
            kind: request.kind,
            index: request.index,
            start_ms: request.start_ms,
            end_ms: request.end_ms,
        });
    }

    fn can_enqueue_final(&self) -> bool {
        self.recognition_queue.len() < MAX_QUEUED_RECOGNITIONS
            || self.recognition_queue.iter().any(|queued| {
                queued.index == self.index_counter
                    && matches!(queued.kind, RecognitionKind::Partial)
            })
    }

    fn enqueue_recognition(
        &mut self,
        samples: Vec<f32>,
        kind: RecognitionKind,
        start_ms: u64,
        end_ms: u64,
    ) -> bool {
        let index = self.index_counter;

        if matches!(kind, RecognitionKind::Partial) {
            if let Some(queued) = self.recognition_queue.iter_mut().find(|queued| {
                queued.index == index && matches!(queued.kind, RecognitionKind::Partial)
            }) {
                queued.samples = samples;
                queued.start_ms = start_ms;
                queued.end_ms = end_ms;
                return true;
            }
        } else {
            // A final result supersedes any partial request for the same segment.
            self.recognition_queue.retain(|queued| {
                queued.index != index || !matches!(queued.kind, RecognitionKind::Partial)
            });
        }

        if self.recognition_queue.len() >= MAX_QUEUED_RECOGNITIONS {
            return false;
        }

        self.recognition_queue.push_back(RecognitionRequest {
            samples,
            kind,
            index,
            start_ms,
            end_ms,
        });

        if matches!(kind, RecognitionKind::Final) {
            // Reserve the next segment index when the final request is accepted.
            // Empty output or a failed native task must not let a later utterance
            // overwrite an already emitted partial segment.
            self.index_counter = self.index_counter.saturating_add(1);
        }

        self.start_next_recognition();
        true
    }

    fn schedule_partial_recognition(&mut self) {
        let start_ms = samples_to_ms(self.speech_start_sample);
        let end_ms = samples_to_ms(self.total_samples_processed);
        self.next_partial_sample = self.total_samples_processed + PARTIAL_INTERVAL_SAMPLES;
        if !self.enqueue_recognition(
            self.speech_buffer.clone(),
            RecognitionKind::Partial,
            start_ms,
            end_ms,
        ) {
            tracing::debug!(
                index = self.index_counter,
                "[listener] skipped partial recognition because the inference queue is full"
            );
        }
    }

    fn schedule_final_recognition(&mut self, samples: Vec<f32>, start_sample: u64) -> bool {
        let start_ms = samples_to_ms(start_sample);
        let end_ms = samples_to_ms(start_sample.saturating_add(samples.len() as u64));
        if !self.enqueue_recognition(samples, RecognitionKind::Final, start_ms, end_ms) {
            return false;
        }

        self.speech_buffer.clear();
        self.speech_started = false;
        true
    }
}

fn samples_to_ms(samples: u64) -> u64 {
    (samples as f64 / TARGET_SAMPLE_RATE as f64 * 1000.0) as u64
}

impl<S> Stream for SenseVoiceSherpaStream<S>
where
    S: Stream<Item = f32> + Send + Unpin,
{
    type Item = ListenOutputChunk;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();

        loop {
            if let Some(pending) = this.pending_recognition.as_mut() {
                match Pin::new(&mut pending.task).poll(cx) {
                    Poll::Pending => {}
                    Poll::Ready(result) => {
                        let pending = this
                            .pending_recognition
                            .take()
                            .expect("pending recognition must exist");
                        let text = match result {
                            Ok(text) => text,
                            Err(error) => {
                                tracing::error!(
                                    %error,
                                    index = pending.index,
                                    partial = matches!(pending.kind, RecognitionKind::Partial),
                                    "[listener] recognition task failed"
                                );
                                String::new()
                            }
                        };
                        this.start_next_recognition();

                        let last_partial_text = if matches!(pending.kind, RecognitionKind::Final) {
                            this.last_partial_texts.remove(&pending.index)
                        } else {
                            this.last_partial_texts.get(&pending.index).cloned()
                        };

                        if text.trim().is_empty() {
                            continue;
                        }

                        if matches!(pending.kind, RecognitionKind::Partial)
                            && last_partial_text.as_deref() == Some(text.as_str())
                        {
                            continue;
                        }

                        if matches!(pending.kind, RecognitionKind::Partial) {
                            this.last_partial_texts.insert(pending.index, text.clone());
                        }

                        let word = RecordingSegment {
                            index: pending.index,
                            text,
                            start_ms: Some(pending.start_ms),
                            end_ms: Some(pending.end_ms),
                        };

                        tracing::debug!(
                            index = word.index,
                            text_length = word.text.chars().count(),
                            partial = matches!(pending.kind, RecognitionKind::Partial),
                            "[listener] recognition completed"
                        );

                        return Poll::Ready(Some(ListenOutputChunk { words: vec![word] }));
                    }
                }
            }

            if !this.vad.is_empty() {
                if !this.can_enqueue_final() {
                    return Poll::Pending;
                }
                let segment = this.vad.front();
                this.vad.pop();
                let scheduled =
                    this.schedule_final_recognition(segment.samples, segment.start as u64);
                debug_assert!(scheduled, "queue capacity was checked before scheduling");
                continue;
            }

            if this.source_ended {
                if !this.vad_flushed {
                    if !this.vad_buffer.is_empty() {
                        this.vad_buffer.resize(VAD_WINDOW_SIZE, 0.0);
                        this.vad
                            .accept_waveform(std::mem::take(&mut this.vad_buffer));
                    }
                    this.vad.flush();
                    this.vad_flushed = true;
                    continue;
                }

                if !this.speech_buffer.is_empty() {
                    if !this.can_enqueue_final() {
                        return Poll::Pending;
                    }
                    let start_sample = if this.speech_started {
                        this.speech_start_sample
                    } else {
                        this.total_samples_processed
                            .saturating_sub(this.speech_buffer.len() as u64)
                    };
                    let samples = std::mem::take(&mut this.speech_buffer);
                    let scheduled = this.schedule_final_recognition(samples, start_sample);
                    debug_assert!(scheduled, "queue capacity was checked before scheduling");
                    continue;
                }

                if this.pending_recognition.is_some() || !this.recognition_queue.is_empty() {
                    this.start_next_recognition();
                    return Poll::Pending;
                }

                tracing::info!("[listener] SenseVoice stream ended");
                return Poll::Ready(None);
            }

            let mut samples_read = 0;

            while samples_read < VAD_WINDOW_SIZE {
                match Pin::new(&mut this.audio_stream).poll_next(cx) {
                    Poll::Ready(Some(sample)) => {
                        this.vad_buffer.push(sample);
                        this.speech_buffer.push(sample);
                        this.total_samples_processed += 1;
                        samples_read += 1;
                    }
                    Poll::Ready(None) => {
                        this.source_ended = true;
                        break;
                    }
                    Poll::Pending => {
                        if samples_read == 0 {
                            return Poll::Pending;
                        }
                        break;
                    }
                }
            }

            while this.vad_buffer.len() >= VAD_WINDOW_SIZE {
                let window: Vec<f32> = this.vad_buffer.drain(..VAD_WINDOW_SIZE).collect();
                this.vad.accept_waveform(window);

                if !this.speech_started && this.vad.is_speech() {
                    this.speech_started = true;
                    this.speech_start_sample = this
                        .total_samples_processed
                        .saturating_sub(this.speech_buffer.len() as u64);
                    this.next_partial_sample =
                        this.total_samples_processed + PARTIAL_INTERVAL_SAMPLES;
                    tracing::debug!(
                        "[listener] detected speech start at sample {}",
                        this.speech_start_sample
                    );
                }
            }

            if this.speech_started
                && this.total_samples_processed >= this.next_partial_sample
                && !this.speech_buffer.is_empty()
            {
                this.schedule_partial_recognition();
                continue;
            }

            let max_buffer_size = VAD_WINDOW_SIZE * 10;
            if !this.speech_started && this.speech_buffer.len() > max_buffer_size {
                let drain_size = this.speech_buffer.len() - max_buffer_size;
                this.speech_buffer.drain(0..drain_size);
            }

            if this.source_ended {
                continue;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::{stream, StreamExt};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::Notify;

    struct CountingStream {
        remaining: usize,
        consumed: Arc<AtomicUsize>,
        drained: Arc<Notify>,
    }

    impl Stream for CountingStream {
        type Item = f32;

        fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            if self.remaining == 0 {
                return Poll::Ready(None);
            }

            self.remaining -= 1;
            self.consumed.fetch_add(1, Ordering::Relaxed);
            if self.remaining == 0 {
                self.drained.notify_one();
            }
            Poll::Ready(Some(0.0))
        }
    }

    fn test_vad() -> SileroVad {
        SileroVad::new(
            SileroVadConfig {
                model: write_vad_model_to_temp().expect("VAD model should materialize"),
                window_size: VAD_WINDOW_SIZE as i32,
                threshold: 0.3,
                min_silence_duration: 0.2,
                min_speech_duration: 0.2,
                max_speech_duration: 15.0,
                ..Default::default()
            },
            20.0,
        )
        .expect("VAD should initialize")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn continues_draining_audio_while_recognition_is_pending() {
        let sample_count = VAD_WINDOW_SIZE * 4;
        let consumed = Arc::new(AtomicUsize::new(0));
        let drained = Arc::new(Notify::new());
        let gate = Arc::new(Notify::new());
        let recognition_runner: RecognitionRunner = Arc::new({
            let gate = gate.clone();
            move |_| {
                let gate = gate.clone();
                Box::pin(async move {
                    gate.notified().await;
                    Ok("partial".to_string())
                })
            }
        });
        let mut live_stream = SenseVoiceSherpaStream::with_runner(
            CountingStream {
                remaining: sample_count,
                consumed: consumed.clone(),
                drained: drained.clone(),
            },
            recognition_runner,
            test_vad(),
        );
        assert!(live_stream.enqueue_recognition(
            vec![0.0; VAD_WINDOW_SIZE],
            RecognitionKind::Partial,
            0,
            32,
        ));

        let audio_drained = drained.notified();
        let recognition = tokio::spawn(async move { live_stream.next().await });
        tokio::time::timeout(std::time::Duration::from_secs(1), audio_drained)
            .await
            .expect("audio input should drain while recognition is pending");

        assert_eq!(
            consumed.load(Ordering::Relaxed),
            sample_count,
            "audio input should be drained without waiting for native inference"
        );

        gate.notify_waiters();
        let output = recognition
            .await
            .expect("stream task should complete")
            .expect("partial result should be emitted");
        assert_eq!(output.words[0].text, "partial");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn advances_segment_index_when_final_text_is_empty() {
        let recognition_runner: RecognitionRunner = Arc::new(|samples| {
            Box::pin(async move {
                let text = match samples.first().copied() {
                    Some(1.0) => "first partial",
                    Some(3.0) => "second partial",
                    _ => "",
                };
                Ok(text.to_string())
            })
        });
        let mut live_stream =
            SenseVoiceSherpaStream::with_runner(stream::empty(), recognition_runner, test_vad());

        assert!(live_stream.enqueue_recognition(vec![1.0], RecognitionKind::Partial, 0, 100,));
        assert!(live_stream.enqueue_recognition(vec![2.0], RecognitionKind::Final, 0, 100,));
        assert!(live_stream.enqueue_recognition(vec![3.0], RecognitionKind::Partial, 100, 200,));

        let outputs: Vec<ListenOutputChunk> = live_stream.collect().await;
        let segments: Vec<&RecordingSegment> = outputs
            .iter()
            .flat_map(|output| output.words.iter())
            .collect();

        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].index, 0);
        assert_eq!(segments[0].text, "first partial");
        assert_eq!(segments[1].index, 1);
        assert_eq!(segments[1].text, "second partial");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn coalesces_queued_partial_requests_for_the_same_segment() {
        let gate = Arc::new(Notify::new());
        let recognition_runner: RecognitionRunner = Arc::new({
            let gate = gate.clone();
            move |_| {
                let gate = gate.clone();
                Box::pin(async move {
                    gate.notified().await;
                    Ok("partial".to_string())
                })
            }
        });
        let mut live_stream =
            SenseVoiceSherpaStream::with_runner(stream::empty(), recognition_runner, test_vad());

        for sample_count in 1..=MAX_QUEUED_RECOGNITIONS * 4 {
            assert!(live_stream.enqueue_recognition(
                vec![0.0; sample_count],
                RecognitionKind::Partial,
                0,
                sample_count as u64,
            ));
        }

        assert_eq!(live_stream.recognition_queue.len(), 1);
        assert_eq!(
            live_stream.recognition_queue.front().unwrap().samples.len(),
            MAX_QUEUED_RECOGNITIONS * 4
        );
        gate.notify_waiters();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn keeps_partial_updates_frequent_during_long_utterances() {
        let recognition_runner: RecognitionRunner =
            Arc::new(|_| Box::pin(async move { Ok("partial".to_string()) }));
        let mut live_stream =
            SenseVoiceSherpaStream::with_runner(stream::empty(), recognition_runner, test_vad());
        live_stream.total_samples_processed = TARGET_SAMPLE_RATE as u64 * 12;
        live_stream.speech_buffer = vec![0.0; TARGET_SAMPLE_RATE as usize * 12];

        live_stream.schedule_partial_recognition();

        assert_eq!(
            live_stream.next_partial_sample,
            live_stream.total_samples_processed + PARTIAL_INTERVAL_SAMPLES
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "requires FLASHVOICE_TEST_WAV and FLASHVOICE_TEST_MODEL paths"]
    async fn transcribes_an_external_wav_through_the_live_stream() {
        let wav_path = std::env::var("FLASHVOICE_TEST_WAV")
            .expect("FLASHVOICE_TEST_WAV must point to a mono 16 kHz WAV file");
        let model_path = std::env::var("FLASHVOICE_TEST_MODEL")
            .expect("FLASHVOICE_TEST_MODEL must point to a SenseVoice ONNX model");
        let mut reader = hound::WavReader::open(wav_path).expect("WAV fixture should open");
        let specification = reader.spec();
        assert_eq!(specification.channels, 1);
        assert_eq!(specification.sample_rate, TARGET_SAMPLE_RATE);
        let samples: Vec<f32> = reader
            .samples::<i16>()
            .map(|sample| sample.expect("WAV sample should decode") as f32 / i16::MAX as f32)
            .collect();
        let recognizer = SenseVoiceRecognizer::new(SenseVoiceConfig {
            model: model_path,
            tokens: write_sensevoice_model_tokens_to_temp().expect("tokens should materialize"),
            provider: None,
            num_threads: Some(4),
            debug: false,
            language: "auto".to_string(),
            use_itn: true,
        })
        .expect("SenseVoice model should load");
        let client = SenseVoiceSherpaClient {
            recognizer: Arc::new(Mutex::new(recognizer)),
            vad_threshold: 0.3,
            min_silence_duration: 0.2,
            min_speech_duration: 0.2,
            max_speech_duration: 15.0,
        };
        let outputs: Vec<ListenOutputChunk> = client
            .from_audio(stream::iter(samples))
            .await
            .expect("live stream should initialize")
            .collect()
            .await;
        let text: String = outputs
            .iter()
            .flat_map(|output| output.words.iter())
            .map(|segment| segment.text.as_str())
            .collect();

        eprintln!("LIVE_TRANSCRIPT={text}");
        assert!(!text.trim().is_empty(), "fixture should produce live text");
        assert!(outputs.iter().all(|output| output.words.len() == 1));
        if let Ok(expected_text) = std::env::var("FLASHVOICE_EXPECTED_TEXT") {
            assert!(
                text.contains(&expected_text),
                "live transcript should contain the expected fixture text"
            );
        }
    }
}
