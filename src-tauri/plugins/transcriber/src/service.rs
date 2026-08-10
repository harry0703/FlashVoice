use crate::error::Result;
use crate::models::*;
use crate::stt_client::SttClient;
use crate::stt_client_sensevoice_sherpa::SenseVoiceSherpaClient;
use anyhow::Context;
use dashmap::{mapref::entry::Entry, DashMap};
use rubato::{FftFixedIn, Resampler};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tauri::AppHandle;
use tauri_plugin_fs::FsExt;

const MAX_INPUT_FILE_SIZE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_AUDIO_DURATION_SECONDS: u64 = 2 * 60 * 60;

/// Coordinates cancellable file transcription and a reusable native model.
pub struct TranscriberService {
    app: AppHandle,
    tasks: DashMap<String, Arc<AtomicBool>>,
    state_arc: Arc<Mutex<ServiceState>>,
    models_dir: PathBuf,
}

struct ServiceState {
    client: Option<SttClient>,
    loaded_filename: Option<String>,
    loaded_language: Option<String>,
}

fn register_task(tasks: &DashMap<String, Arc<AtomicBool>>, id: &str) -> Result<Arc<AtomicBool>> {
    let cancel_flag = Arc::new(AtomicBool::new(false));
    match tasks.entry(id.to_string()) {
        Entry::Vacant(entry) => {
            entry.insert(cancel_flag.clone());
            Ok(cancel_flag)
        }
        Entry::Occupied(_) => Err(crate::error::Error::TaskAlreadyExists),
    }
}

fn unregister_task(tasks: &DashMap<String, Arc<AtomicBool>>, id: &str) {
    tasks.remove(id);
}

fn cancel_task(tasks: &DashMap<String, Arc<AtomicBool>>, id: &str) -> Result<()> {
    let flag = tasks.get(id).ok_or(crate::error::Error::TaskNotFound)?;
    flag.store(true, Ordering::SeqCst);
    Ok(())
}

impl TranscriberService {
    pub fn new(app: AppHandle, models_dir: PathBuf) -> Self {
        Self {
            app,
            tasks: DashMap::new(),
            state_arc: Arc::new(Mutex::new(ServiceState {
                client: None,
                loaded_filename: None,
                loaded_language: None,
            })),
            models_dir,
        }
    }
    pub fn unload_model(&self) {
        let Ok(mut guard) = self.state_arc.lock() else {
            tracing::error!("[transcriber] model state lock poisoned while unloading");
            return;
        };
        if guard.client.is_some() {
            guard.client = None;
            guard.loaded_filename = None;
            guard.loaded_language = None;
            tracing::info!("Speech recognition model unloaded");
        }
    }

    /// Validates Tauri file authorization before moving CPU-heavy decoding and
    /// inference to a blocking worker. The task entry is removed on every exit.
    pub async fn transcribe(
        &self,
        id: String,
        file_path: String,
        options: TranscriptionOptions,
    ) -> Result<TranscriptionResult> {
        let canonical_input = std::fs::canonicalize(&file_path)?;
        if !canonical_input.is_file() || !self.app.fs_scope().is_allowed(&canonical_input) {
            return Err(crate::error::Error::InputNotAllowed(
                canonical_input.display().to_string(),
            ));
        }
        let file_path = canonical_input.to_string_lossy().to_string();

        let cancel_flag = register_task(&self.tasks, &id)?;

        let app = self.app.clone();
        let id_clone = id.clone();
        let state_arc = self.state_arc.clone();
        let models_dir = self.models_dir.clone();
        let options_clone = options.clone();

        let result = match tokio::task::spawn_blocking(move || {
            let client =
                {
                    let mut guard = state_arc
                        .lock()
                        .map_err(|_| anyhow::anyhow!("transcriber model state lock poisoned"))?;

                    let needs_load = match (
                        &guard.client,
                        &guard.loaded_filename,
                        &guard.loaded_language,
                    ) {
                        (Some(_), Some(name), Some(language)) => {
                            name != &options_clone.model_filename || language != &options_clone.lang
                        }
                        _ => true,
                    };

                    if needs_load {
                        Self::load_client_internal(
                            &mut guard,
                            &models_dir,
                            &options_clone.model_filename,
                            &options_clone.lang,
                        )?
                    } else {
                        guard.client.as_ref().cloned().ok_or_else(|| {
                            anyhow::anyhow!("transcriber client unexpectedly missing")
                        })?
                    }
                };

            process_audio(app, id_clone, file_path, client, cancel_flag)
        })
        .await
        {
            Ok(result) => result,
            Err(error) => Err(anyhow::anyhow!("Task join error: {error}").into()),
        };

        unregister_task(&self.tasks, &id);
        result
    }

    fn load_client_internal(
        guard: &mut std::sync::MutexGuard<ServiceState>,
        models_dir: &Path,
        model_filename: &str,
        lang: &str,
    ) -> Result<SttClient> {
        let available_threads = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1);
        let threads = (available_threads as f32 / 2.0).ceil() as i32;
        let model_path = flashvoice_utils::resolve_existing_model_path(models_dir, model_filename)
            .map_err(|error| crate::error::Error::InvalidModelPath(error.to_string()))?;
        tracing::info!(
            model_filename,
            language = lang,
            threads,
            "[transcriber] loading speech-recognition model"
        );

        let model_path_str = model_path.to_string_lossy().to_string();

        let sherpa_client = SenseVoiceSherpaClient::builder()
            .model_path(&model_path_str)
            .language(lang)
            .threads(threads)
            .use_itn(true)
            .build()
            .map_err(|e| {
                anyhow::anyhow!("[transcriber] failed to create SenseVoice client: {e}")
            })?;
        let client = SttClient::new(sherpa_client);

        guard.client = Some(client.clone());
        guard.loaded_filename = Some(model_filename.to_string());
        guard.loaded_language = Some(lang.to_string());

        Ok(client)
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        cancel_task(&self.tasks, id)
    }
}

fn process_audio(
    app: AppHandle,
    id: String,
    file_path: String,
    client: SttClient,
    cancel: Arc<AtomicBool>,
) -> Result<TranscriptionResult> {
    const TARGET_SAMPLE_RATE: u32 = 16000;
    use tauri_specta::Event;

    let id_for_callback = id.clone();
    let app_for_callback = app.clone();
    let mut last_progress_percent = -1;
    let mut session = client.start_session()?;

    tracing::info!("[transcriber] streaming audio decoding started");
    let summary = decode_audio_file(&file_path, &cancel, |samples, progress| {
        session.push_samples(samples, cancel.as_ref())?;

        let current_percent = ((progress * 100.0).round() as i32).clamp(0, 99);
        if current_percent != last_progress_percent {
            last_progress_percent = current_percent;
            let payload = TranscriptionProgress {
                id: id_for_callback.clone(),
                progress: current_percent,
                current_text: session.full_text().to_string(),
                segments: Some(session.segments().to_vec()),
                is_final: false,
            };
            let _ = TranscriptionEvent::Progress(payload).emit(&app_for_callback);
        }

        Ok(())
    })?;
    session.finish(cancel.as_ref())?;

    let payload = TranscriptionProgress {
        id: id.clone(),
        progress: 100,
        current_text: session.full_text().to_string(),
        segments: Some(session.segments().to_vec()),
        is_final: false,
    };
    let _ = TranscriptionEvent::Progress(payload).emit(&app);

    tracing::info!(
        source_samples = summary.source_samples,
        target_samples = summary.target_samples,
        source_sample_rate = summary.source_sample_rate,
        "[transcriber] streaming audio processing completed"
    );

    let all_segments = session.into_segments();

    let full_text: String = all_segments.iter().map(|s| s.text.as_str()).collect();

    Ok(TranscriptionResult {
        id,
        text: full_text,
        duration_ms: (summary.target_samples as f64 / TARGET_SAMPLE_RATE as f64 * 1000.0) as i32,
        segments: all_segments,
    })
}

struct DecodeSummary {
    source_sample_rate: u32,
    source_samples: u64,
    target_samples: u64,
}

fn decode_audio_file<F>(
    file_path: &str,
    cancel: &Arc<AtomicBool>,
    mut on_samples: F,
) -> Result<DecodeSummary>
where
    F: FnMut(&[f32], f32) -> Result<()>,
{
    let path = Path::new(file_path);
    validate_input_size(std::fs::metadata(path)?.len())?;
    let file = File::open(path).with_context(|| format!("Failed to open file: {file_path}"))?;

    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension() {
        hint.with_extension(ext.to_str().unwrap_or(""));
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .context("Unsupported media format or failed to parse file")?;

    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .context("No audio track found")?;

    let track_id = track.id;

    let source_sample_rate = track
        .codec_params
        .sample_rate
        .context("Failed to get source sample rate")?;
    let estimated_source_samples = track.codec_params.n_frames;
    if let Some(frame_count) = estimated_source_samples {
        validate_decoded_sample_count(frame_count, source_sample_rate)?;
    }
    let source_channels = track.codec_params.channels.map(|c| c.count()).unwrap_or(2);

    tracing::info!(
        "[transcriber] audio info: sample rate={} Hz, channels={}",
        source_sample_rate,
        source_channels
    );

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .context("Unsupported audio codec")?;

    let mut resampler = StreamingResampler::new(source_sample_rate, 16_000)?;
    let mut source_samples = 0_u64;
    let mut target_samples = 0_u64;
    let mut valid_sample_count = 0_u64;
    let mut out_of_range_count = 0_u64;

    let mut decode_error_count: usize = 0;
    let mut decode_success_count: usize = 0;
    let mut packet_error_count: usize = 0;
    const MAX_CONSECUTIVE_ERRORS: usize = 100;
    let mut consecutive_errors: usize = 0;

    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(crate::error::Error::Cancelled);
        }

        if consecutive_errors >= MAX_CONSECUTIVE_ERRORS {
            return Err(anyhow::anyhow!("File may be corrupted or not a valid audio file").into());
        }

        let packet = match format.next_packet() {
            Ok(packet) => {
                consecutive_errors = 0;
                packet
            }
            Err(symphonia::core::errors::Error::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(symphonia::core::errors::Error::ResetRequired) => {
                decoder.reset();
                consecutive_errors += 1;
                continue;
            }
            Err(err) => {
                packet_error_count += 1;
                consecutive_errors += 1;
                if packet_error_count <= 3 {
                    tracing::warn!(error = %err, "[transcriber] failed to read media packet");
                }
                continue;
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(audio_buf) => {
                let channel_samples = extract_samples(&audio_buf);
                if !channel_samples.is_empty() {
                    let mono = to_mono(&channel_samples);
                    validate_decoded_sample_count(
                        source_samples + mono.len() as u64,
                        source_sample_rate,
                    )?;
                    source_samples += mono.len() as u64;
                    valid_sample_count += mono
                        .iter()
                        .filter(|&&sample| sample.abs() > 1e-10 && sample.is_finite())
                        .count() as u64;
                    out_of_range_count +=
                        mono.iter().filter(|&&sample| sample.abs() > 1.5).count() as u64;

                    let resampled = resampler.push(&mono, cancel.as_ref())?;
                    target_samples += resampled.len() as u64;
                    if !resampled.is_empty() {
                        let progress = estimated_source_samples
                            .filter(|total| *total > 0)
                            .map(|total| source_samples as f32 / total as f32)
                            .unwrap_or(0.0)
                            .clamp(0.0, 0.99);
                        on_samples(&resampled, progress)?;
                    }
                    decode_success_count += 1;
                    consecutive_errors = 0;
                }
            }
            Err(symphonia::core::errors::Error::DecodeError(err)) => {
                decode_error_count += 1;
                consecutive_errors += 1;
                if decode_error_count <= 3 {
                    tracing::warn!(error = %err, "[transcriber] audio packet decode failed");
                }
                continue;
            }
            Err(err) => {
                decode_error_count += 1;
                consecutive_errors += 1;
                if decode_error_count <= 3 {
                    tracing::warn!(error = %err, "[transcriber] unexpected decoder error");
                }
                continue;
            }
        }
    }

    if source_samples == 0 {
        return Err(anyhow::anyhow!("Failed to decode any audio data").into());
    }

    tracing::info!(
        decoded_packets = decode_success_count,
        decode_errors = decode_error_count,
        packet_errors = packet_error_count,
        "[transcriber] audio decoding summary"
    );

    let total_attempts = decode_success_count + decode_error_count;
    if total_attempts > 0 {
        let error_rate = decode_error_count as f64 / total_attempts as f64;
        if error_rate > 0.5 && decode_success_count < 10 {
            return Err(anyhow::anyhow!("Low decoding quality").into());
        }
    }

    let valid_ratio = valid_sample_count as f64 / source_samples as f64;

    if valid_ratio < 0.01 {
        return Err(anyhow::anyhow!("Invalid audio data").into());
    }

    let out_of_range_ratio = out_of_range_count as f64 / source_samples as f64;

    if out_of_range_ratio > 0.3 {
        return Err(anyhow::anyhow!("Invalid audio data").into());
    }

    let final_samples = resampler.finish(cancel.as_ref())?;
    target_samples += final_samples.len() as u64;
    if !final_samples.is_empty() {
        on_samples(&final_samples, 0.99)?;
    }

    Ok(DecodeSummary {
        source_sample_rate,
        source_samples,
        target_samples,
    })
}

fn extract_samples(audio_buf: &AudioBufferRef) -> Vec<Vec<f32>> {
    match audio_buf {
        AudioBufferRef::F32(buf) => {
            let num_channels = buf.spec().channels.count();
            (0..num_channels).map(|ch| buf.chan(ch).to_vec()).collect()
        }
        AudioBufferRef::S32(buf) => {
            let num_channels = buf.spec().channels.count();
            (0..num_channels)
                .map(|ch| {
                    buf.chan(ch)
                        .iter()
                        .map(|&s| s as f32 / i32::MAX as f32)
                        .collect()
                })
                .collect()
        }
        AudioBufferRef::S16(buf) => {
            let num_channels = buf.spec().channels.count();
            (0..num_channels)
                .map(|ch| {
                    buf.chan(ch)
                        .iter()
                        .map(|&s| s as f32 / i16::MAX as f32)
                        .collect()
                })
                .collect()
        }
        AudioBufferRef::U8(buf) => {
            let num_channels = buf.spec().channels.count();
            (0..num_channels)
                .map(|ch| {
                    buf.chan(ch)
                        .iter()
                        .map(|&s| (s as f32 - 128.0) / 128.0)
                        .collect()
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

fn to_mono(samples: &[Vec<f32>]) -> Vec<f32> {
    if samples.is_empty() || samples[0].is_empty() {
        return Vec::new();
    }

    let num_channels = samples.len();
    let num_samples = samples[0].len();

    if num_channels == 1 {
        return samples[0].clone();
    }

    let mut mono = vec![0.0f32; num_samples];
    for channel in samples {
        for (i, &sample) in channel.iter().enumerate() {
            mono[i] += sample;
        }
    }

    let scale = 1.0 / num_channels as f32;
    for sample in &mut mono {
        *sample *= scale;
    }

    mono
}

struct StreamingResampler {
    source_rate: u32,
    target_rate: u32,
    inner: Option<FftFixedIn<f32>>,
    pending: Vec<f32>,
    total_input: u64,
    total_output: u64,
}

impl StreamingResampler {
    const CHUNK_SIZE: usize = 1024;

    fn new(source_rate: u32, target_rate: u32) -> Result<Self> {
        let inner = if source_rate == target_rate {
            None
        } else {
            Some(
                FftFixedIn::<f32>::new(
                    source_rate as usize,
                    target_rate as usize,
                    Self::CHUNK_SIZE,
                    2,
                    1,
                )
                .context("Failed to create streaming resampler")?,
            )
        };

        Ok(Self {
            source_rate,
            target_rate,
            inner,
            pending: Vec::with_capacity(Self::CHUNK_SIZE),
            total_input: 0,
            total_output: 0,
        })
    }

    fn push(&mut self, samples: &[f32], cancel: &AtomicBool) -> Result<Vec<f32>> {
        if cancel.load(Ordering::SeqCst) {
            return Err(crate::error::Error::Cancelled);
        }

        self.total_input += samples.len() as u64;
        let Some(resampler) = self.inner.as_mut() else {
            self.total_output += samples.len() as u64;
            return Ok(samples.to_vec());
        };

        self.pending.extend_from_slice(samples);
        let mut output = Vec::new();
        while self.pending.len() >= Self::CHUNK_SIZE {
            if cancel.load(Ordering::SeqCst) {
                return Err(crate::error::Error::Cancelled);
            }
            let chunk: Vec<f32> = self.pending.drain(..Self::CHUNK_SIZE).collect();
            let resampled = resampler
                .process(&[chunk], None)
                .context("Failed to resample audio chunk")?;
            if let Some(channel) = resampled.first() {
                output.extend_from_slice(channel);
            }
        }

        self.total_output += output.len() as u64;
        Ok(output)
    }

    fn finish(&mut self, cancel: &AtomicBool) -> Result<Vec<f32>> {
        if cancel.load(Ordering::SeqCst) {
            return Err(crate::error::Error::Cancelled);
        }

        let Some(resampler) = self.inner.as_mut() else {
            return Ok(Vec::new());
        };

        let expected_total = (self.total_input as f64 * self.target_rate as f64
            / self.source_rate as f64)
            .round() as u64;
        let mut output = Vec::new();

        if !self.pending.is_empty() {
            let input = [std::mem::take(&mut self.pending)];
            let resampled = resampler
                .process_partial(Some(&input), None)
                .context("Failed to flush partial resampler input")?;
            if let Some(channel) = resampled.first() {
                output.extend_from_slice(channel);
            }
        }

        // FFT resampling retains an overlap window. Empty partial calls release
        // that bounded tail; the expected duration trims zero padding.
        for _ in 0..4 {
            if self.total_output + output.len() as u64 >= expected_total {
                break;
            }
            let resampled = resampler
                .process_partial::<Vec<f32>>(None, None)
                .context("Failed to flush resampler tail")?;
            let Some(channel) = resampled.first() else {
                break;
            };
            if channel.is_empty() {
                break;
            }
            output.extend_from_slice(channel);
        }

        let remaining = expected_total.saturating_sub(self.total_output) as usize;
        output.truncate(remaining);
        self.total_output += output.len() as u64;
        Ok(output)
    }
}

fn validate_input_size(size: u64) -> Result<()> {
    if size > MAX_INPUT_FILE_SIZE_BYTES {
        return Err(crate::error::Error::InputTooLarge(format!(
            "file size {size} bytes exceeds {MAX_INPUT_FILE_SIZE_BYTES} bytes"
        )));
    }
    Ok(())
}

fn validate_decoded_sample_count(sample_count: u64, sample_rate: u32) -> Result<()> {
    let max_samples = u64::from(sample_rate).saturating_mul(MAX_AUDIO_DURATION_SECONDS);
    if sample_count > max_samples {
        return Err(crate::error::Error::InputTooLarge(format!(
            "audio duration exceeds {} hours",
            MAX_AUDIO_DURATION_SECONDS / 60 / 60
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_wav() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().expect("test temporary directory should be created");
        let path = dir.path().join("input.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).expect("test WAV should be created");
        for index in 0..1_600 {
            let sample = ((index as f32 / 10.0).sin() * i16::MAX as f32 * 0.25) as i16;
            writer
                .write_sample(sample)
                .expect("test sample should be written");
        }
        writer.finalize().expect("test WAV should be finalized");
        (dir, path.to_string_lossy().to_string())
    }

    #[test]
    fn accepts_input_exactly_at_resource_limits() {
        assert!(validate_input_size(MAX_INPUT_FILE_SIZE_BYTES).is_ok());
        assert!(validate_decoded_sample_count(16_000 * MAX_AUDIO_DURATION_SECONDS, 16_000).is_ok());
    }

    #[test]
    fn rejects_input_one_unit_above_resource_limits() {
        assert!(validate_input_size(MAX_INPUT_FILE_SIZE_BYTES + 1).is_err());
        assert!(
            validate_decoded_sample_count(16_000 * MAX_AUDIO_DURATION_SECONDS + 1, 16_000).is_err()
        );
    }

    #[test]
    fn decodes_real_wav_through_the_production_decoder() {
        let (_dir, path) = create_test_wav();
        let cancel = Arc::new(AtomicBool::new(false));
        let mut samples = Vec::new();

        let summary = decode_audio_file(&path, &cancel, |chunk, _progress| {
            samples.extend_from_slice(chunk);
            Ok(())
        })
        .expect("valid WAV should decode successfully");

        assert_eq!(summary.source_sample_rate, 16_000);
        assert_eq!(samples.len(), 1_600);
        assert!(samples.iter().any(|sample| sample.abs() > 0.01));
    }

    #[test]
    fn cancellation_stops_decode_and_resample_boundaries() {
        let (_dir, path) = create_test_wav();
        let cancel = Arc::new(AtomicBool::new(true));

        assert!(matches!(
            decode_audio_file(&path, &cancel, |_samples, _progress| Ok(())),
            Err(crate::error::Error::Cancelled)
        ));
        let mut resampler =
            StreamingResampler::new(48_000, 16_000).expect("resampler should initialize");
        assert!(matches!(
            resampler.push(&vec![0.25; 4_096], cancel.as_ref()),
            Err(crate::error::Error::Cancelled)
        ));
    }

    #[test]
    fn streaming_resampler_preserves_expected_duration_across_uneven_chunks() {
        let cancel = AtomicBool::new(false);
        let mut resampler =
            StreamingResampler::new(48_000, 16_000).expect("resampler should initialize");
        let input = vec![0.25; 48_123];
        let mut output = Vec::new();

        for chunk in input.chunks(777) {
            output.extend(
                resampler
                    .push(chunk, &cancel)
                    .expect("streaming chunk should resample"),
            );
        }
        output.extend(
            resampler
                .finish(&cancel)
                .expect("resampler tail should flush"),
        );

        assert_eq!(output.len(), 16_041);
    }

    #[test]
    fn task_registry_rejects_duplicates_cancels_and_cleans_up() {
        let tasks = DashMap::new();
        let cancel_flag =
            register_task(&tasks, "task-1").expect("initial registration should succeed");

        assert!(matches!(
            register_task(&tasks, "task-1"),
            Err(crate::error::Error::TaskAlreadyExists)
        ));
        cancel_task(&tasks, "task-1").expect("registered task should be cancellable");
        assert!(cancel_flag.load(Ordering::SeqCst));

        unregister_task(&tasks, "task-1");
        assert!(!tasks.contains_key("task-1"));
        assert!(matches!(
            cancel_task(&tasks, "task-1"),
            Err(crate::error::Error::TaskNotFound)
        ));
    }

    #[test]
    #[ignore = "requires FLASHVOICE_TEST_AUDIO and FLASHVOICE_TEST_MODEL paths"]
    fn transcribes_an_external_audio_fixture_through_the_streaming_pipeline() {
        let audio_path = std::env::var("FLASHVOICE_TEST_AUDIO")
            .expect("FLASHVOICE_TEST_AUDIO must point to an audio file");
        let model_path = std::env::var("FLASHVOICE_TEST_MODEL")
            .expect("FLASHVOICE_TEST_MODEL must point to a SenseVoice ONNX model");
        let cancel = Arc::new(AtomicBool::new(false));
        let client = SttClient::new(
            SenseVoiceSherpaClient::builder()
                .model_path(model_path)
                .language("auto")
                .threads(4)
                .use_itn(true)
                .build()
                .expect("SenseVoice model should load"),
        );
        let mut session = client
            .start_session()
            .expect("VAD session should initialize");
        let mut reference_samples = Vec::new();

        let summary = decode_audio_file(&audio_path, &cancel, |samples, _progress| {
            reference_samples.extend_from_slice(samples);
            session.push_samples(samples, cancel.as_ref())
        })
        .expect("audio fixture should decode and resample");
        session
            .finish(cancel.as_ref())
            .expect("transcription should finish");

        let text = session.full_text().trim().to_string();
        eprintln!(
            "TRANSCRIPT_DURATION_MS={}\nTRANSCRIPT={text}",
            summary.target_samples * 1000 / 16_000
        );
        assert!(!text.is_empty(), "fixture should produce a transcript");
        assert!(
            !session.segments().is_empty(),
            "fixture should produce segments"
        );
        if let Ok(expected_text) = std::env::var("FLASHVOICE_EXPECTED_TEXT") {
            assert!(
                text.contains(&expected_text),
                "file transcript should contain the expected fixture text"
            );
        }

        let mut reference_session = client
            .start_session()
            .expect("reference VAD session should initialize");
        reference_session
            .push_samples(&reference_samples, cancel.as_ref())
            .expect("complete reference buffer should be accepted");
        reference_session
            .finish(cancel.as_ref())
            .expect("reference transcription should finish");
        assert_eq!(
            text,
            reference_session.full_text().trim(),
            "streamed packets and a complete buffer must produce identical text"
        );
    }
}
