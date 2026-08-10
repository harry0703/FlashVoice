use crate::models::TranscriptionSegment;
use crate::stt_client_sensevoice_sherpa::{SenseVoiceSherpaClient, SenseVoiceTranscriptionSession};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Clone)]
pub struct SttClient {
    client: Arc<SenseVoiceSherpaClient>,
}

impl SttClient {
    pub fn new(client: SenseVoiceSherpaClient) -> Self {
        Self {
            client: Arc::new(client),
        }
    }

    pub(crate) fn start_session(&self) -> crate::Result<SttSession> {
        Ok(SttSession {
            inner: self.client.start_session()?,
        })
    }
}

pub(crate) struct SttSession {
    inner: SenseVoiceTranscriptionSession,
}

impl SttSession {
    pub(crate) fn push_samples(
        &mut self,
        samples: &[f32],
        cancel: &AtomicBool,
    ) -> crate::Result<()> {
        self.inner.push_samples(samples, cancel)
    }

    pub(crate) fn finish(&mut self, cancel: &AtomicBool) -> crate::Result<()> {
        self.inner.finish(cancel)
    }

    pub(crate) fn segments(&self) -> &[TranscriptionSegment] {
        self.inner.segments()
    }

    pub(crate) fn full_text(&self) -> &str {
        self.inner.full_text()
    }

    pub(crate) fn into_segments(self) -> Vec<TranscriptionSegment> {
        self.inner.into_segments()
    }
}
