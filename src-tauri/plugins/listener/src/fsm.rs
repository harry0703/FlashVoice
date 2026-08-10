use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use statig::prelude::*;

use tauri::Manager;
use tauri_specta::Event;

use futures_util::StreamExt;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

use flashvoice_audio::AsyncSource;

use crate::SessionEvent;

const SAMPLE_RATE: u32 = 16000;

const RECORDING_SAMPLE_RATE: u32 = 48000;

const AUDIO_AMPLITUDE_THROTTLE: Duration = Duration::from_millis(100);

// Bounded frames provide backpressure when inference falls behind capture.
// An unbounded sample queue would hide latency while continuously growing memory.
const STT_CHANNEL_CAPACITY_FRAMES: usize = 64;

/// Creates a recording path after constraining the IPC-provided session ID to a
/// safe file name. Debug consoles can invoke native commands directly, so the
/// frontend's UUID generation is not treated as a security boundary.
fn recording_file_path(recordings_dir: &Path, session_id: &str) -> Result<PathBuf, crate::Error> {
    if !is_safe_session_id(session_id) {
        return Err(crate::Error::Other(
            "Invalid recording session id".to_string(),
        ));
    }

    Ok(recordings_dir.join(format!("{session_id}.wav")))
}

pub(crate) fn is_safe_session_id(session_id: &str) -> bool {
    !session_id.is_empty()
        && session_id.len() <= 128
        && session_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// Owns the resources and background tasks for one live recording session.
pub struct Session {
    app: tauri::AppHandle,

    session_id: Option<String>,

    session_config: Option<crate::commands::SessionConfig>,

    silence_stream_tx: Option<std::sync::mpsc::Sender<()>>,

    session_state_tx: Option<tokio::sync::watch::Sender<State>>,

    capture_stop_tx: Option<broadcast::Sender<()>>,

    tasks: Option<JoinSet<()>>,
}

impl Session {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self {
            app,
            session_id: None,
            session_config: None,
            silence_stream_tx: None,
            tasks: None,
            session_state_tx: None,
            capture_stop_tx: None,
        }
    }

    #[tracing::instrument(skip_all)]
    async fn setup_resources(&mut self, id: impl Into<String>) -> Result<(), crate::Error> {
        let session_id = id.into();
        self.session_id = Some(session_id.clone());

        let config = self
            .session_config
            .as_ref()
            .ok_or(crate::Error::Other(
                "Session configuration not found".to_string(),
            ))?
            .clone();

        tracing::info!("[listener] setup recording resources");

        let (session_state_tx, session_state_rx) =
            tokio::sync::watch::channel(State::RunningActive {});
        self.session_state_tx = Some(session_state_tx);

        let (stt_done_tx, stt_done_rx) = tokio::sync::mpsc::channel::<()>(1);
        let (capture_stop_tx, _) = broadcast::channel(1);
        self.capture_stop_tx = Some(capture_stop_tx.clone());

        let stt_client = setup_stt_client(&self.app, &config).await?;

        let (stt_tx, stt_rx) = mpsc::channel::<Vec<f32>>(STT_CHANNEL_CAPACITY_FRAMES);

        {
            let silence_stream_tx = flashvoice_audio::AudioOutput::silence();
            self.silence_stream_tx = Some(silence_stream_tx);
        }

        let mut tasks = JoinSet::new();

        self.spawn_audio_capture_task(
            &mut tasks,
            &config,
            stt_tx.clone(),
            session_state_rx.clone(),
            capture_stop_tx.subscribe(),
        );

        if config.save_audio {
            self.spawn_wav_recording_task(
                &mut tasks,
                session_id.clone(),
                &config,
                capture_stop_tx.subscribe(),
            )?;
        }

        self.spawn_stt_task(
            &mut tasks,
            stt_client,
            stt_rx,
            stt_done_tx,
            capture_stop_tx.subscribe(),
        );

        self.spawn_stop_monitor_task(&mut tasks, stt_done_rx);

        self.tasks = Some(tasks);

        Ok(())
    }

    /// Captures and mixes 16 kHz microphone and system audio, emits throttled
    /// amplitude updates, and feeds bounded frames to speech recognition.
    fn spawn_audio_capture_task(
        &self,
        tasks: &mut JoinSet<()>,
        config: &crate::commands::SessionConfig,
        stt_tx: mpsc::Sender<Vec<f32>>,
        mut session_state_rx: tokio::sync::watch::Receiver<State>,
        mut stop_rx: broadcast::Receiver<()>,
    ) {
        let app = self.app.clone();
        let record_mic = config.record_mic;
        let record_system = config.record_system;

        tasks.spawn(async move {
            tracing::info!("[listener] task: audio capture task started, mic: {}, system: {}", record_mic, record_system);

            let mut mic_stream = if record_mic {
                match flashvoice_audio::AudioInput::try_from_mic() {
                    Some(mut input) => match input.try_stream() {
                        Some(stream) => {
                            tracing::info!("[listener] task: microphone available");
                            Some(stream.resample(SAMPLE_RATE).chunks(1024))
                        }
                        None => {
                            tracing::warn!("[listener] task: microphone stream creation failed");
                            None
                        }
                    },
                    None => {
                        tracing::warn!("[listener] task: microphone not available");
                        None
                    }
                }
            } else {
                None
            };

            let mut speaker_stream = if record_system {
                match flashvoice_audio::AudioInput::try_from_speaker(None)
                    .and_then(|mut input| input.try_stream())
                {
                    Some(stream) => {
                        tracing::info!(
                            "[listener] task: speaker original sample rate: {} Hz",
                            stream.sample_rate()
                        );
                        Some(stream.resample(SAMPLE_RATE).chunks(1024))
                    }
                    None => {
                        tracing::warn!("[listener] task: speaker stream unavailable");
                        None
                    }
                }
            } else {
                None
            };

            let mut last_broadcast = Instant::now();
            let mut total_samples = 0u64;

            loop {
                if stop_rx.try_recv().is_ok() {
                    tracing::info!("[listener] task: audio capture received stop signal");
                    break;
                }

                if matches!(*session_state_rx.borrow(), State::RunningPaused {}) {
                    let _ = session_state_rx.changed().await;
                    continue;
                }

                let mic_chunk = if let Some(ref mut stream) = mic_stream {
                    tokio::select! {
                        _ = stop_rx.recv() => {
                            tracing::info!("[listener] task: microphone capture received stop signal");
                            break;
                        }
                        result = stream.next() => {
                            match result {
                                Some(chunk) => chunk,
                                None => {
                                    tracing::warn!("[listener] task: microphone stream ended");
                                    vec![0.0; 1024]
                                }
                            }
                        }
                    }
                } else {
                    vec![0.0; 1024]
                };

                let speaker_chunk = if let Some(ref mut stream) = speaker_stream {
                    tokio::select! {
                        _ = stop_rx.recv() => {
                            tracing::info!("[listener] task: speaker capture received stop signal");
                            break;
                        }
                        result = stream.next() => {
                            match result {
                                Some(chunk) => chunk,
                                None => {
                                    tracing::warn!("[listener] task: speaker stream ended");
                                    vec![0.0; 1024]
                                }
                            }
                        }
                    }
                } else {
                    vec![0.0; 1024]
                };

                let now = Instant::now();
                if now.duration_since(last_broadcast) >= AUDIO_AMPLITUDE_THROTTLE {
                    if let Err(e) = SessionEvent::from((&mic_chunk, &speaker_chunk)).emit(&app) {
                        tracing::error!("[listener] task: broadcast audio waveform failed: {:?}", e);
                    }
                    last_broadcast = now;
                }

                let min_len = mic_chunk.len().min(speaker_chunk.len());
                let mut mixed_chunk = Vec::with_capacity(min_len);
                for i in 0..min_len {
                    let mic_sample = mic_chunk.get(i).copied().unwrap_or(0.0);
                    let speaker_sample = speaker_chunk.get(i).copied().unwrap_or(0.0);
                    let mixed = (mic_sample + speaker_sample).clamp(-1.0, 1.0);
                    mixed_chunk.push(mixed);
                    total_samples += 1;
                }

                if stt_tx.send(mixed_chunk).await.is_err() {
                    tracing::error!("[listener] task: stt channel closed");
                    return;
                }

                if total_samples % SAMPLE_RATE as u64 == 0 {
                    let duration_secs = total_samples as f64 / SAMPLE_RATE as f64;
                    tracing::debug!("[listener] task: audio capture progress: {:.1} seconds", duration_secs);
                }
            }

            drop(stt_tx);
            let duration_secs = total_samples as f64 / SAMPLE_RATE as f64;
            tracing::info!("[listener] task: audio capture task completed, duration: {:.2} seconds", duration_secs);
        });
    }

    /// Records independent 48 kHz streams as 24-bit stereo WAV without coupling
    /// archival quality to the lower-rate inference stream.
    fn spawn_wav_recording_task(
        &self,
        tasks: &mut JoinSet<()>,
        session_id: String,
        config: &crate::commands::SessionConfig,
        mut stop_rx: broadcast::Receiver<()>,
    ) -> Result<(), crate::Error> {
        let app_dir = self.app.path().app_data_dir().map_err(|error| {
            crate::Error::Other(format!("Failed to resolve app data dir: {error}"))
        })?;
        let record_mic = config.record_mic;
        let record_system = config.record_system;
        let dir = app_dir.join("recordings");
        std::fs::create_dir_all(&dir)?;
        let path = recording_file_path(&dir, &session_id)?;

        tasks.spawn(async move {
            tracing::info!(session_id, "[listener] task: wav recording started");

            let mut hq_mic_stream = if record_mic {
                match flashvoice_audio::AudioInput::try_from_mic() {
                    Some(mut input) => input
                        .try_stream()
                        .map(|stream| stream.resample(RECORDING_SAMPLE_RATE).chunks(1024)),
                    None => None,
                }
            } else {
                None
            };

            let mut hq_speaker_stream = if record_system {
                flashvoice_audio::AudioInput::try_from_speaker(None)
                    .and_then(|mut input| input.try_stream())
                    .map(|stream| stream.resample(RECORDING_SAMPLE_RATE).chunks(1024))
            } else {
                None
            };

            let wav_spec = hound::WavSpec {
                channels: 2,
                sample_rate: RECORDING_SAMPLE_RATE,
                bits_per_sample: 24,
                sample_format: hound::SampleFormat::Int,
            };

            let wav_result = if path.exists() {
                hound::WavWriter::append(&path)
            } else {
                hound::WavWriter::create(&path, wav_spec)
            };
            let mut wav = match wav_result {
                Ok(writer) => writer,
                Err(error) => {
                    tracing::error!(%error, session_id, "[listener] task: failed to open wav file");
                    return;
                }
            };

            let mut sample_count = 0;

            'recording: loop {
                if stop_rx.try_recv().is_ok() {
                    tracing::info!("[listener] task: wav recording received stop signal");
                    break;
                }

                let mic_chunk = if let Some(ref mut stream) = hq_mic_stream {
                    tokio::select! {
                        _ = stop_rx.recv() => break,
                        result = stream.next() => {
                            match result {
                                Some(chunk) => chunk,
                                None => vec![0.0; 1024],
                            }
                        }
                    }
                } else {
                    vec![0.0; 1024]
                };

                let speaker_chunk = if let Some(ref mut stream) = hq_speaker_stream {
                    tokio::select! {
                        _ = stop_rx.recv() => break,
                        result = stream.next() => {
                            match result {
                                Some(chunk) => chunk,
                                None => vec![0.0; 1024],
                            }
                        }
                    }
                } else {
                    vec![0.0; 1024]
                };

                let min_len = mic_chunk.len().min(speaker_chunk.len());
                for i in 0..min_len {
                    let left_sample = mic_chunk.get(i).copied().unwrap_or(0.0);
                    let right_sample = speaker_chunk.get(i).copied().unwrap_or(0.0);

                    let left_i24 = (left_sample.clamp(-1.0, 1.0) * 8388607.0) as i32;
                    let right_i24 = (right_sample.clamp(-1.0, 1.0) * 8388607.0) as i32;

                    for sample in [left_i24, right_i24] {
                        if let Err(error) = wav.write_sample(sample) {
                            tracing::error!(%error, session_id, "[listener] task: failed to write wav sample");
                            break 'recording;
                        }
                    }

                    sample_count += 1;
                }
            }

            if let Err(error) = wav.finalize() {
                tracing::error!(%error, session_id, "[listener] task: failed to finalize wav file");
                return;
            }
            let duration_secs = sample_count as f64 / RECORDING_SAMPLE_RATE as f64;
            tracing::info!(
                "[listener] task: wav recording completed, duration: {:.2} seconds, file id: {}",
                duration_secs,
                session_id
            );
        });

        Ok(())
    }

    /// Drains the inference channel and signals completion only after buffered
    /// audio has been processed, which enables graceful session shutdown.
    fn spawn_stt_task(
        &self,
        tasks: &mut JoinSet<()>,
        stt_client: crate::stt_client::SttClient,
        stt_rx: mpsc::Receiver<Vec<f32>>,
        stt_done_tx: mpsc::Sender<()>,
        mut stop_rx: broadcast::Receiver<()>,
    ) {
        let app = self.app.clone();
        let session_id = self.session_id.clone().unwrap_or_default();

        tasks.spawn(async move {
            tracing::info!("[listener] task: stt task started");

            let audio_stream = flashvoice_audio::ReceiverStreamSource::new(stt_rx, SAMPLE_RATE);

            let mut listen_stream = match stt_client.from_audio(audio_stream).await {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!("[listener] task: stt stream creation failed: {:?}", e);
                    let _ = stt_done_tx.send(()).await;
                    return;
                }
            };

            let mut result_count = 0;
            let mut total_words = 0;
            let start_time = Instant::now();
            let mut stop_received = false;

            loop {
                tokio::select! {
                    result = listen_stream.next() => {
                        match result {
                            Some(chunk) => {
                                result_count += 1;
                                total_words += chunk.words.len();

                                let _ = SessionEvent::RecognitionResult {
                                    session_id: session_id.clone(),
                                    words: chunk.words,
                                }
                                .emit(&app);
                            }
                            None => {
                                tracing::info!("[listener] task: stt stream ended normally");
                                break;
                            }
                        }
                    }
                    _ = stop_rx.recv(), if !stop_received => {
                        tracing::info!("[listener] task: stt received stop signal, waiting for stt to process remaining data...");
                        stop_received = true;
                    }
                    _ = tokio::time::sleep(Duration::from_secs(30)), if stop_received => {
                        tracing::warn!(
                            "[listener] task: stt is still draining buffered audio after stop"
                        );
                    }
                }
            }

            let total_duration = start_time.elapsed().as_secs_f32();
            tracing::info!(
                "[listener] task: stt task completed, result blocks: {}, words: {}, duration: {:.1} seconds",
                result_count,
                total_words,
                total_duration
            );

            let _ = stt_done_tx.send(()).await;
        });
    }

    /// Converts recognition completion into the state machine's internal stop
    /// event so the public stop command can wait for a fully inactive session.
    fn spawn_stop_monitor_task(
        &self,
        tasks: &mut JoinSet<()>,
        mut stt_done_rx: mpsc::Receiver<()>,
    ) {
        let app_handle = self.app.clone();

        tasks.spawn(async move {
            tracing::info!("[listener] task: stop monitor task started");

            if stt_done_rx.recv().await.is_some() {
                tracing::info!(
                    "[listener] task: stt completed signal received, triggering InternalStop"
                );

                if let Some(state) = app_handle.try_state::<crate::SharedState>() {
                    let mut guard = state.lock().await;
                    guard
                        .fsm
                        .handle(&crate::fsm::StateEvent::InternalStop)
                        .await;
                }
            }
        });
    }
}

async fn setup_stt_client<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    session_config: &crate::commands::SessionConfig,
) -> Result<crate::stt_client::SttClient, crate::Error> {
    let config = session_config.to_stt_config(app)?;
    tracing::info!("[listener] setup speech recognition client");
    crate::stt_client_manager::SttClientManager::get_or_create_client(app, config).await
}

/// Events accepted by the recording-session state machine.
pub enum StateEvent {
    Start(String, crate::commands::SessionConfig),

    Stop,

    Pause,

    Resume,

    InternalStop,
}

#[state_machine(
    initial = "State::inactive()",
    on_transition = "Self::on_transition",
    state(derive(Debug, Clone, PartialEq))
)]
impl Session {
    #[superstate]
    async fn common(&mut self, event: &StateEvent) -> Response<State> {
        let _ = event;
        Super
    }

    #[state(superstate = "common", entry_action = "enter_running_active")]
    async fn running_active(&mut self, event: &StateEvent) -> Response<State> {
        match event {
            StateEvent::Start(incoming_session_id, _) => match &self.session_id {
                Some(current_id) if current_id != incoming_session_id => {
                    Transition(State::inactive())
                }
                _ => Handled,
            },
            StateEvent::Stop => Transition(State::stopping()),
            StateEvent::Pause => Transition(State::running_paused()),
            StateEvent::Resume => Handled,
            StateEvent::InternalStop => Transition(State::inactive()),
        }
    }

    #[state(superstate = "common")]
    async fn running_paused(&mut self, event: &StateEvent) -> Response<State> {
        match event {
            StateEvent::Start(incoming_session_id, _) => match &self.session_id {
                Some(current_id) if current_id != incoming_session_id => {
                    Transition(State::inactive())
                }
                _ => Handled,
            },
            StateEvent::Stop => Transition(State::stopping()),
            StateEvent::Pause => Handled,
            StateEvent::Resume => Transition(State::running_active()),
            StateEvent::InternalStop => Transition(State::inactive()),
        }
    }

    #[state(superstate = "common", entry_action = "enter_stopping")]
    async fn stopping(&mut self, event: &StateEvent) -> Response<State> {
        match event {
            StateEvent::InternalStop => {
                tracing::info!("Stopping -> Inactive");
                Transition(State::inactive())
            }
            StateEvent::Start(_, _) | StateEvent::Stop => Transition(State::inactive()),
            _ => Handled,
        }
    }

    #[state(
        superstate = "common",
        entry_action = "enter_inactive",
        exit_action = "exit_inactive"
    )]
    async fn inactive(&mut self, event: &StateEvent) -> Response<State> {
        tracing::info!("[listener] state: Inactive");
        match event {
            StateEvent::Start(id, config) => {
                self.session_config = Some(config.clone());
                match self.setup_resources(id).await {
                    Ok(_) => Transition(State::running_active()),
                    Err(e) => {
                        tracing::error!("[listener] failed to start session: {:?}", e);
                        Transition(State::inactive())
                    }
                }
            }
            StateEvent::Stop => Handled,
            StateEvent::Pause => Handled,
            StateEvent::Resume => Handled,
            StateEvent::InternalStop => Handled,
        }
    }

    #[action]
    async fn enter_stopping(&mut self) {
        tracing::info!("[listener] entering Stopping state");

        if let Some(tx) = &self.capture_stop_tx {
            let _ = tx.send(());
        }
    }

    #[action]
    async fn enter_inactive(&mut self) {
        tracing::info!("[listener] entering Inactive state");

        if let Some(tx) = self.silence_stream_tx.take() {
            let _ = tx.send(());
        }

        self.capture_stop_tx = None;
    }

    #[action]
    async fn exit_inactive(&mut self) {
        tracing::info!("[listener] exiting Inactive state");
    }

    #[action]
    async fn enter_running_active(&mut self) {
        tracing::info!("[listener] entering RunningActive state");
    }

    fn on_transition(&mut self, source: &State, target: &State) {
        tracing::info!("[listener] state transition: {:?} -> {:?}", source, target);

        let cleanup_tasks = if matches!(target, State::Inactive {}) {
            self.tasks.take()
        } else {
            None
        };

        let session_id = self.session_id.clone().unwrap_or_default();
        let emit_result = match target {
            State::RunningActive {} => SessionEvent::RunningActive {
                session_id: session_id.clone(),
            }
            .emit(&self.app),
            State::RunningPaused {} => SessionEvent::RunningPaused {
                session_id: session_id.clone(),
            }
            .emit(&self.app),
            State::Stopping {} => SessionEvent::Stopping {
                session_id: session_id.clone(),
            }
            .emit(&self.app),
            State::Inactive {} => SessionEvent::Inactive { session_id }.emit(&self.app),
        };

        if let Err(e) = emit_result {
            tracing::error!("[listener] failed to send state event: {:?}", e);
        }

        if let Some(tx) = &self.session_state_tx {
            let _ = tx.send(target.clone());
        }

        if let Some(mut tasks) = cleanup_tasks {
            tokio::spawn(async move {
                tracing::info!("[listener] starting task cleanup");
                tasks.abort_all();
                let mut count = 0;
                while let Some(res) = tasks.join_next().await {
                    count += 1;
                    let _ = res;
                }
                tracing::info!("[listener] task cleanup completed, {} tasks", count);
            });
        }
    }
}

impl serde::Serialize for State {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            State::Inactive {} => serializer.serialize_str("inactive"),
            State::RunningActive {} => serializer.serialize_str("running_active"),
            State::RunningPaused {} => serializer.serialize_str("running_paused"),
            State::Stopping {} => serializer.serialize_str("stopping"),
        }
    }
}

impl specta::Type for State {
    fn inline(
        _type_map: &mut specta::TypeCollection,
        _generics: specta::Generics,
    ) -> specta::DataType {
        specta::datatype::PrimitiveType::String.into()
    }
}

#[cfg(test)]
mod tests {
    use super::recording_file_path;
    use std::path::Path;

    #[test]
    fn recording_path_accepts_uuid_like_session_id() {
        let path = recording_file_path(
            Path::new("/tmp/recordings"),
            "4f2a45b1-71fd-46ca-b114-a55045f87ae5",
        )
        .expect("a UUID session ID should be valid");

        assert_eq!(
            path,
            Path::new("/tmp/recordings/4f2a45b1-71fd-46ca-b114-a55045f87ae5.wav")
        );
    }

    #[test]
    fn recording_path_rejects_traversal_and_invalid_names() {
        for invalid in [
            "",
            "../outside",
            "/tmp/outside",
            "folder/file",
            "folder\\file",
            "non-ascii-é",
        ] {
            assert!(
                recording_file_path(Path::new("/tmp/recordings"), invalid).is_err(),
                "unsafe session ID should be rejected: {invalid}"
            );
        }

        assert!(recording_file_path(Path::new("/tmp/recordings"), &"a".repeat(129)).is_err());
    }
}
