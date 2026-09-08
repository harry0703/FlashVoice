use anyhow::Result;
use futures_util::{Stream, StreamExt};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
type PlatformSpeakerInput = macos::SpeakerInput;
#[cfg(target_os = "macos")]
type PlatformSpeakerStream = macos::SpeakerStream;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
type PlatformSpeakerInput = windows::SpeakerInput;
#[cfg(target_os = "windows")]
type PlatformSpeakerStream = windows::SpeakerStream;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
type PlatformSpeakerInput = linux::SpeakerInput;
#[cfg(target_os = "linux")]
type PlatformSpeakerStream = linux::SpeakerStream;

// https://github.com/floneum/floneum/blob/50afe10/interfaces/kalosm-sound/src/source/mic.rs#L41
pub struct SpeakerInput {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    inner: PlatformSpeakerInput,
}

impl SpeakerInput {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    pub fn new(sample_rate_override: Option<u32>) -> Result<Self> {
        let inner = PlatformSpeakerInput::new(sample_rate_override)?;
        Ok(Self { inner })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    pub fn new(sample_rate_override: Option<u32>) -> Result<Self> {
        Err(anyhow::anyhow!(
            "'SpeakerInput::new' is not supported on this platform"
        ))
    }

    #[cfg(target_os = "macos")]
    pub fn stream(self) -> Result<SpeakerStream> {
        let inner = self.inner.stream()?;
        Ok(SpeakerStream { inner })
    }

    #[cfg(target_os = "windows")]
    pub fn stream(self) -> Result<SpeakerStream> {
        let inner = self.inner.stream();
        Ok(SpeakerStream { inner })
    }

    #[cfg(target_os = "linux")]
    pub fn stream(self) -> Result<SpeakerStream> {
        let inner = self.inner.stream()?;
        Ok(SpeakerStream { inner })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    pub fn stream(self) -> Result<SpeakerStream> {
        Err(anyhow::anyhow!(
            "'SpeakerInput::stream' is not supported on this platform"
        ))
    }
}

// https://github.com/floneum/floneum/blob/50afe10/interfaces/kalosm-sound/src/source/mic.rs#L140
pub struct SpeakerStream {
    inner: PlatformSpeakerStream,
}

impl Stream for SpeakerStream {
    type Item = f32;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        {
            self.inner.poll_next_unpin(cx)
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        {
            let _ = (self, cx);
            std::task::Poll::Pending
        }
    }
}

impl crate::AsyncSource for SpeakerStream {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    fn sample_rate(&self) -> u32 {
        0
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use serial_test::serial;

    fn play_sine_for_sec(seconds: u64) -> std::thread::JoinHandle<()> {
        use rodio::{
            cpal::SampleRate,
            source::{Function::Sine, SignalGenerator, Source},
            OutputStream,
        };
        use std::{
            thread::{sleep, spawn},
            time::Duration,
        };

        spawn(move || {
            let (_stream, stream_handle) = OutputStream::try_default().unwrap();
            let source = SignalGenerator::new(SampleRate(44100), 440.0, Sine);

            let source = source
                .convert_samples()
                .take_duration(Duration::from_secs(seconds))
                .amplify(0.01);

            println!("Playing sine for {seconds} seconds");
            stream_handle.play_raw(source).unwrap();
            sleep(Duration::from_secs(seconds));
        })
    }

    #[tokio::test]
    #[serial]
    #[ignore = "requires a physical output device and recording permission; run manually"]
    async fn test_macos() {
        let input = SpeakerInput::new(None).unwrap();
        let mut stream = input.stream().unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let handle = play_sine_for_sec(2);

        let mut buffer = Vec::new();
        while let Some(sample) = stream.next().await {
            buffer.push(sample);
            if buffer.len() > 48000 {
                break;
            }
        }

        handle.join().unwrap();
        assert!(buffer.iter().any(|x| *x != 0.0));
    }

    #[tokio::test]
    #[serial]
    #[ignore = "requires a physical output device and recording permission; run manually"]
    async fn test_macos_concurrent_streams() {
        async fn collect(mut stream: SpeakerStream) -> Vec<f32> {
            let mut buffer = Vec::new();
            while let Some(sample) = stream.next().await {
                buffer.push(sample);
                if buffer.len() > 48000 {
                    break;
                }
            }
            buffer
        }

        let first_stream = SpeakerInput::new(None).unwrap().stream().unwrap();
        let second_stream = SpeakerInput::new(None).unwrap().stream().unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        let handle = play_sine_for_sec(2);

        let (first, second) = tokio::time::timeout(tokio::time::Duration::from_secs(5), async {
            tokio::join!(collect(first_stream), collect(second_stream))
        })
        .await
        .expect("concurrent system-audio streams did not produce samples");

        handle.join().unwrap();
        assert!(first.iter().any(|sample| *sample != 0.0));
        assert!(second.iter().any(|sample| *sample != 0.0));
    }

    #[tokio::test]
    #[serial]
    #[ignore = "requires a physical output device and recording permission; run manually"]
    async fn test_macos_cross_process_audio() {
        let mut stream = SpeakerInput::new(None).unwrap().stream().unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let mut player = std::process::Command::new("/usr/bin/afplay")
            .arg("/System/Library/Sounds/Glass.aiff")
            .spawn()
            .expect("failed to start the macOS system sound player");

        let buffer = tokio::time::timeout(tokio::time::Duration::from_secs(5), async {
            let mut buffer = Vec::new();
            while let Some(sample) = stream.next().await {
                buffer.push(sample);
                if buffer.len() > 48000 {
                    break;
                }
            }
            buffer
        })
        .await
        .expect("cross-process system audio did not produce samples");

        player
            .wait()
            .expect("failed to wait for the system sound player");
        assert!(buffer.iter().any(|sample| *sample != 0.0));
    }
}
