use anyhow::Result;
use futures_util::Stream;
use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::thread;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

#[cfg(target_os = "windows")]
use wasapi::*;

const CAPTURE_CHANNEL_CAPACITY: usize = 32;

pub struct SpeakerInput {
    sample_rate_override: Option<u32>,
}

impl SpeakerInput {
    pub fn new(sample_rate_override: Option<u32>) -> Result<Self> {
        #[cfg(target_os = "windows")]
        {
            let hr = initialize_mta();
            if hr.is_err() {
                warn!("Failed to initialize COM MTA: {:?}", hr);
                let hr2 = initialize_sta();
                if hr2.is_err() {
                    error!("Failed to initialize COM STA: {:?}", hr2);
                    return Err(anyhow::anyhow!("Failed to initialize COM library"));
                }
            }
            debug!("COM library initialized successfully");
        }

        Ok(Self {
            sample_rate_override,
        })
    }

    pub fn stream(self) -> SpeakerStream {
        SpeakerStream::new(self.sample_rate_override)
    }
}

pub struct SpeakerStream {
    #[cfg(target_os = "windows")]
    receiver: mpsc::Receiver<Vec<f32>>,
    #[cfg(target_os = "windows")]
    current_chunk: std::vec::IntoIter<f32>,
    #[cfg(target_os = "windows")]
    stop_signal: Arc<AtomicBool>,
    #[cfg(target_os = "windows")]
    dropped_samples: Arc<AtomicU64>,
    #[cfg(not(target_os = "windows"))]
    sample_rate_override: Option<u32>,
    sample_rate: u32,
}

impl SpeakerStream {
    pub fn new(sample_rate_override: Option<u32>) -> Self {
        let sample_rate = sample_rate_override.unwrap_or(16000);

        #[cfg(target_os = "windows")]
        {
            let (tx, rx) = mpsc::channel(CAPTURE_CHANNEL_CAPACITY);
            let stop_signal = Arc::new(AtomicBool::new(false));
            let dropped_samples = Arc::new(AtomicU64::new(0));

            let capture_sample_rate = sample_rate;
            let capture_stop_signal = stop_signal.clone();
            let capture_dropped_samples = dropped_samples.clone();
            thread::spawn(move || {
                if let Err(e) = Self::capture_loop(
                    tx,
                    capture_sample_rate,
                    capture_stop_signal,
                    capture_dropped_samples,
                ) {
                    error!("Audio capture loop failed: {}", e);
                }
            });

            Self {
                receiver: rx,
                current_chunk: Vec::new().into_iter(),
                stop_signal,
                dropped_samples,
                sample_rate,
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            warn!("WASAPI system-audio capture is available only on Windows; returning silence");
            Self {
                sample_rate_override,
                sample_rate,
            }
        }
    }

    #[cfg(target_os = "windows")]
    fn capture_loop(
        tx: mpsc::Sender<Vec<f32>>,
        target_sample_rate: u32,
        stop_signal: Arc<AtomicBool>,
        dropped_samples: Arc<AtomicU64>,
    ) -> Result<()> {
        let device = match get_default_device(&Direction::Render) {
            Ok(device) => {
                info!(
                    "Using default audio device: {}",
                    device.get_friendlyname().unwrap_or_default()
                );
                device
            }
            Err(e) => {
                error!("Failed to get the default audio device: {}", e);
                return Err(anyhow::anyhow!(
                    "failed to get the default audio device: {e}"
                ));
            }
        };

        let mut audio_client = device.get_iaudioclient()?;

        let mix_format = audio_client.get_mixformat()?;
        debug!("Device mix format: {:?}", mix_format);

        let desired_format = WaveFormat::new(
            32,                          // store bits per sample
            32,                          // valid bits per sample
            &SampleType::Float,          // sample type
            target_sample_rate as usize, // sample rate
            mix_format.get_nchannels() as usize,
            None, // channel mask
        );

        debug!("Requested capture format: {:?}", desired_format);

        let (def_time, min_time) = audio_client.get_device_period()?;
        debug!(
            "Device default period: {}, minimum period: {}",
            def_time, min_time
        );

        let mode = StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: min_time * 2,
        };

        audio_client.initialize_client(&desired_format, &Direction::Capture, &mode)?;
        debug!("Audio client initialized for loopback capture");

        let h_event = audio_client.set_get_eventhandle()?;
        let buffer_frame_count = audio_client.get_buffer_size()?;
        debug!("Audio buffer frame count: {}", buffer_frame_count);

        let capture_client = audio_client.get_audiocaptureclient()?;
        let mut sample_queue: VecDeque<u8> = VecDeque::with_capacity(
            100 * desired_format.get_blockalign() as usize
                * (1024 + 2 * buffer_frame_count as usize),
        );

        let session_control = audio_client.get_audiosessioncontrol()?;
        debug!(
            "Audio session state before start: {:?}",
            session_control.get_state()
        );

        audio_client.start_stream()?;
        info!("System-audio capture stream started");
        debug!(
            "Audio session state after start: {:?}",
            session_control.get_state()
        );

        let bytes_per_sample = (desired_format.get_bitspersample() / 8) as usize;
        let channels = desired_format.get_nchannels() as usize;
        let bytes_per_frame = bytes_per_sample * channels;
        let mut frame_data = vec![0u8; bytes_per_frame];

        loop {
            if stop_signal.load(Ordering::Relaxed) {
                debug!("Stop signal received; stopping audio capture");
                audio_client.stop_stream().ok();
                return Ok(());
            }

            if h_event.wait_for_event(1000).is_err() {
                if !stop_signal.load(Ordering::Relaxed) {
                    debug!("Timed out waiting for an audio event; continuing");
                }
                continue;
            }

            match capture_client.read_from_device_to_deque(&mut sample_queue) {
                Ok(buffer_info) => {
                    if buffer_info.flags.silent {
                        debug!("Received a silent audio packet");
                    }
                }
                Err(e) => {
                    warn!("Failed to read an audio packet: {}", e);
                    continue;
                }
            }

            let mut captured_samples = Vec::new();
            while sample_queue.len() >= bytes_per_frame {
                if stop_signal.load(Ordering::Relaxed) {
                    debug!("Stop signal received; stopping audio capture");
                    audio_client.stop_stream().ok();
                    return Ok(());
                }

                for byte in frame_data.iter_mut() {
                    if let Some(sample_byte) = sample_queue.pop_front() {
                        *byte = sample_byte;
                    } else {
                        break;
                    }
                }

                if frame_data.len() == bytes_per_frame {
                    if bytes_per_sample == 4 {
                        let mut mixed_sample = 0.0f32;
                        let mut valid_channels = 0;

                        for channel in 0..channels {
                            let offset = channel * 4;
                            if offset + 4 <= frame_data.len() {
                                let sample_bytes = [
                                    frame_data[offset],
                                    frame_data[offset + 1],
                                    frame_data[offset + 2],
                                    frame_data[offset + 3],
                                ];
                                let sample = f32::from_le_bytes(sample_bytes);
                                mixed_sample += sample;
                                valid_channels += 1;
                            }
                        }

                        if valid_channels > 0 {
                            mixed_sample /= valid_channels as f32;
                            captured_samples.push(mixed_sample);
                        }
                    } else {
                        warn!("Unsupported sample format: {} bits", bytes_per_sample * 8);
                    }
                }
            }

            if !captured_samples.is_empty() {
                match tx.try_send(captured_samples) {
                    Ok(()) => {}
                    Err(mpsc::error::TrySendError::Full(samples)) => {
                        dropped_samples.fetch_add(samples.len() as u64, Ordering::Relaxed);
                    }
                    Err(mpsc::error::TrySendError::Closed(_)) => {
                        debug!("Audio receiver closed; stopping capture");
                        audio_client.stop_stream().ok();
                        return Ok(());
                    }
                }
            }
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

impl Stream for SpeakerStream {
    type Item = f32;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        #[cfg(target_os = "windows")]
        {
            loop {
                if let Some(sample) = self.current_chunk.next() {
                    return Poll::Ready(Some(sample));
                }

                match Pin::new(&mut self.receiver).poll_recv(cx) {
                    Poll::Ready(Some(chunk)) => self.current_chunk = chunk.into_iter(),
                    Poll::Ready(None) => {
                        debug!("System-audio capture stream ended");
                        return Poll::Ready(None);
                    }
                    Poll::Pending => return Poll::Pending,
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            Poll::Ready(Some(0.0))
        }
    }
}

impl Drop for SpeakerStream {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        {
            debug!("Releasing SpeakerStream resources");
            self.stop_signal.store(true, Ordering::Relaxed);
            let dropped_samples = self.dropped_samples.load(Ordering::Relaxed);
            if dropped_samples > 0 {
                warn!(
                    dropped_samples,
                    "System-audio samples were dropped because downstream processing fell behind"
                );
            }
        }
    }
}
