mod mic;
mod source;
pub mod speaker;
mod stream;

pub use mic::*;
pub use source::*;
pub use speaker::*;
pub use stream::*;

pub use cpal;

use futures_util::Stream;

pub struct AudioOutput {}

impl AudioOutput {
    pub fn to_speaker(bytes: &'static [u8]) -> std::sync::mpsc::Sender<()> {
        use rodio::{Decoder, OutputStream, Sink};
        let (tx, rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            if let Ok((_, stream)) = OutputStream::try_default() {
                let file = std::io::Cursor::new(bytes);
                if let (Ok(source), Ok(sink)) = (Decoder::new(file), Sink::try_new(&stream)) {
                    sink.append(source);

                    let _ = rx.recv_timeout(std::time::Duration::from_secs(3600));
                    sink.stop();
                }
            }
        });

        tx
    }

    pub fn silence() -> std::sync::mpsc::Sender<()> {
        use rodio::{source::Zero, OutputStream, Sink};
        let (tx, rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            if let Ok((_, stream)) = OutputStream::try_default() {
                let Ok(sink) = Sink::try_new(&stream) else {
                    tracing::warn!(
                        "Failed to create the silent output sink; audio keep-awake is disabled"
                    );
                    return;
                };
                sink.append(Zero::<f32>::new(1, 16000));

                let _ = rx.recv();
                sink.stop();
            }
        });

        tx
    }
}

pub enum AudioSource {
    RealtimeMic,
    RealtimeSpeaker,
}

pub struct AudioInput {
    source: AudioSource,
    mic: Option<MicInput>,
    speaker: Option<SpeakerInput>,
}

impl AudioInput {
    pub fn try_from_mic() -> Option<Self> {
        if !has_microphone_device() {
            tracing::info!("No microphone device was detected");
            return None;
        }

        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(MicInput::default)) {
            Ok(mic_input) => Some(Self {
                source: AudioSource::RealtimeMic,
                mic: Some(mic_input),
                speaker: None,
            }),
            Err(_) => {
                tracing::warn!("Failed to initialize microphone input device");
                None
            }
        }
    }

    pub fn try_from_speaker(sample_rate_override: Option<u32>) -> Option<Self> {
        match SpeakerInput::new(sample_rate_override) {
            Ok(speaker) => Some(Self {
                source: AudioSource::RealtimeSpeaker,
                mic: None,
                speaker: Some(speaker),
            }),
            Err(error) => {
                tracing::warn!(%error, "Failed to initialize system-audio input");
                None
            }
        }
    }

    fn build_stream(&mut self) -> Option<AudioStream> {
        match &self.source {
            AudioSource::RealtimeMic => Some(AudioStream::RealtimeMic {
                mic: self.mic.as_ref()?.stream(),
            }),
            AudioSource::RealtimeSpeaker => Some(AudioStream::RealtimeSpeaker {
                speaker: self.speaker.take()?.stream().ok()?,
            }),
        }
    }

    pub fn try_stream(&mut self) -> Option<AudioStream> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.build_stream())) {
            Ok(stream) => stream,
            Err(_) => {
                tracing::warn!("Failed to create audio stream");
                None
            }
        }
    }
}

pub enum AudioStream {
    RealtimeMic { mic: MicStream },
    RealtimeSpeaker { speaker: SpeakerStream },
}

impl Stream for AudioStream {
    type Item = f32;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        use futures_util::StreamExt;

        match &mut *self {
            AudioStream::RealtimeMic { mic } => mic.poll_next_unpin(cx),
            AudioStream::RealtimeSpeaker { speaker } => speaker.poll_next_unpin(cx),
        }
    }
}

impl AsyncSource for AudioStream {
    fn sample_rate(&self) -> u32 {
        match self {
            AudioStream::RealtimeMic { mic } => mic.sample_rate(),
            AudioStream::RealtimeSpeaker { speaker } => speaker.sample_rate(),
        }
    }
}

pub fn has_microphone_device() -> bool {
    use cpal::traits::HostTrait;

    let host = cpal::default_host();
    match host.default_input_device() {
        Some(_) => {
            tracing::debug!("Found the default microphone device");
            true
        }
        None => {
            tracing::debug!("No default microphone device was found");
            match host.input_devices() {
                Ok(mut devices) => {
                    if devices.next().is_some() {
                        tracing::debug!("Found an alternative microphone device");
                        true
                    } else {
                        tracing::debug!("No microphone devices are available");
                        false
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to enumerate audio input devices: {}", e);
                    false
                }
            }
        }
    }
}
