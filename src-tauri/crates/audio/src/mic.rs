use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use futures_util::Stream;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::sync::mpsc;

const CAPTURE_CHANNEL_CAPACITY: usize = 32;

/// Default microphone and its native capture format.
pub struct MicInput {
    _host: cpal::Host,
    device: cpal::Device,
    config: cpal::SupportedStreamConfig,
}

impl Default for MicInput {
    fn default() -> Self {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .expect("Failed to get default input device");
        let config = device
            .default_input_config()
            .expect("Failed to get default input config");
        Self {
            _host: host,
            device,
            config,
        }
    }
}

impl MicInput {
    /// Start mono microphone capture. The bounded channel intentionally drops
    /// whole callback buffers if downstream processing falls behind, preventing
    /// an unbounded allocation on long recording sessions.
    pub fn stream(&self) -> MicStream {
        let (tx, rx) = mpsc::channel(CAPTURE_CHANNEL_CAPACITY);
        let (stop_tx, stop_rx) = std::sync::mpsc::channel();
        let config = self.config.clone();
        let device = self.device.clone();
        let sample_rate = config.sample_rate().0;
        let dropped_samples = Arc::new(AtomicU64::new(0));
        let capture_dropped_samples = dropped_samples.clone();

        std::thread::spawn(move || {
            let stream =
                match build_stream_for_format(&device, &config, tx, capture_dropped_samples) {
                    Ok(stream) => stream,
                    Err(error) => {
                        tracing::error!(%error, "Failed to build microphone input stream");
                        return;
                    }
                };

            if let Err(error) = stream.play() {
                tracing::error!(%error, "Failed to start microphone input stream");
                return;
            }

            let _ = stop_rx.recv();
            drop(stream);
        });

        MicStream {
            stop_tx,
            receiver: rx,
            current_chunk: Vec::new().into_iter(),
            sample_rate,
            dropped_samples,
        }
    }
}

fn build_stream_for_format(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    tx: mpsc::Sender<Vec<f32>>,
    dropped_samples: Arc<AtomicU64>,
) -> Result<cpal::Stream, cpal::BuildStreamError> {
    match config.sample_format() {
        cpal::SampleFormat::I8 => build_stream::<i8>(device, config, tx, dropped_samples),
        cpal::SampleFormat::I16 => build_stream::<i16>(device, config, tx, dropped_samples),
        cpal::SampleFormat::I32 => build_stream::<i32>(device, config, tx, dropped_samples),
        cpal::SampleFormat::I64 => build_stream::<i64>(device, config, tx, dropped_samples),
        cpal::SampleFormat::U8 => build_stream::<u8>(device, config, tx, dropped_samples),
        cpal::SampleFormat::U16 => build_stream::<u16>(device, config, tx, dropped_samples),
        cpal::SampleFormat::U32 => build_stream::<u32>(device, config, tx, dropped_samples),
        cpal::SampleFormat::U64 => build_stream::<u64>(device, config, tx, dropped_samples),
        cpal::SampleFormat::F32 => build_stream::<f32>(device, config, tx, dropped_samples),
        cpal::SampleFormat::F64 => build_stream::<f64>(device, config, tx, dropped_samples),
        sample_format => {
            tracing::error!(%sample_format, "Unsupported microphone sample format");
            build_stream::<f32>(device, config, tx, dropped_samples)
        }
    }
}

fn build_stream<S>(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    tx: mpsc::Sender<Vec<f32>>,
    dropped_samples: Arc<AtomicU64>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    S: SizedSample,
    f32: FromSample<S>,
{
    let channels = config.channels() as usize;
    device.build_input_stream::<S, _, _>(
        &config.config(),
        move |data: &[S], _| {
            let mono = data
                .iter()
                .step_by(channels)
                .map(|sample| f32::from_sample(*sample))
                .collect();
            if let Err(mpsc::error::TrySendError::Full(samples)) = tx.try_send(mono) {
                dropped_samples.fetch_add(samples.len() as u64, Ordering::Relaxed);
            }
        },
        |error| tracing::error!(%error, "Microphone input stream failed"),
        None,
    )
}

/// Asynchronous mono samples captured from the default microphone.
pub struct MicStream {
    stop_tx: std::sync::mpsc::Sender<()>,
    receiver: mpsc::Receiver<Vec<f32>>,
    current_chunk: std::vec::IntoIter<f32>,
    sample_rate: u32,
    dropped_samples: Arc<AtomicU64>,
}

impl Drop for MicStream {
    fn drop(&mut self) {
        let _ = self.stop_tx.send(());
        let dropped_samples = self.dropped_samples.load(Ordering::Relaxed);
        if dropped_samples > 0 {
            tracing::warn!(
                dropped_samples,
                "Microphone samples were dropped because downstream processing fell behind"
            );
        }
    }
}

impl Stream for MicStream {
    type Item = f32;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            if let Some(sample) = self.current_chunk.next() {
                return Poll::Ready(Some(sample));
            }

            match self.receiver.poll_recv(cx) {
                Poll::Ready(Some(chunk)) => self.current_chunk = chunk.into_iter(),
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl crate::AsyncSource for MicStream {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::StreamExt;

    #[tokio::test]
    #[ignore = "requires a physical microphone and system permission; run manually"]
    async fn captures_microphone_samples() {
        let mic = MicInput::default();
        let mut stream = mic.stream();
        let buffer = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            let mut buffer = Vec::new();
            while let Some(sample) = stream.next().await {
                buffer.push(sample);
                if buffer.len() > 6_000 {
                    break;
                }
            }
            buffer
        })
        .await
        .expect("microphone did not produce samples within five seconds");

        assert!(buffer.iter().any(|sample| *sample != 0.0));
    }
}
