use futures_util::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::sync::mpsc::Receiver;

pub struct ReceiverStreamSource {
    receiver: Receiver<Vec<f32>>,
    current_chunk: std::vec::IntoIter<f32>,
    sample_rate: u32,
}

impl ReceiverStreamSource {
    pub fn new(receiver: Receiver<Vec<f32>>, sample_rate: u32) -> Self {
        Self {
            receiver,
            current_chunk: Vec::new().into_iter(),
            sample_rate,
        }
    }
}

impl crate::AsyncSource for ReceiverStreamSource {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

impl Stream for ReceiverStreamSource {
    type Item = f32;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            if let Some(sample) = self.current_chunk.next() {
                return Poll::Ready(Some(sample));
            }

            match self.receiver.poll_recv(cx) {
                Poll::Ready(Some(chunk)) => {
                    self.current_chunk = chunk.into_iter();
                }
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::StreamExt;

    #[tokio::test]
    async fn flattens_bounded_audio_chunks_in_order() {
        let (tx, rx) = tokio::sync::mpsc::channel(2);
        tx.send(vec![0.1, 0.2]).await.unwrap();
        tx.send(vec![]).await.unwrap();
        drop(tx);

        let samples: Vec<f32> = ReceiverStreamSource::new(rx, 16_000).collect().await;
        assert_eq!(samples, vec![0.1, 0.2]);
    }
}
