use crate::interfaces::ListenOutputChunk;
use crate::stt_client_sensevoice_sherpa::SenseVoiceSherpaClient;
use futures_util::Stream;
use std::pin::Pin;

#[derive(Clone)]
pub struct SttClient {
    client: SenseVoiceSherpaClient,
}

impl SttClient {
    pub fn new(client: SenseVoiceSherpaClient) -> Self {
        Self { client }
    }

    pub async fn from_audio<S>(
        &self,
        audio_stream: S,
    ) -> Result<
        Pin<Box<dyn Stream<Item = ListenOutputChunk> + Send>>,
        Box<dyn std::error::Error + Send + Sync>,
    >
    where
        S: Stream<Item = f32> + Send + Unpin + 'static,
    {
        let stream = self.client.from_audio(audio_stream).await?;
        Ok(Box::pin(stream))
    }
}
