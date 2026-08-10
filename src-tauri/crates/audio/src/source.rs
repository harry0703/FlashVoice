use futures_util::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Sample-rate metadata and transformations shared by live audio streams.
pub trait AsyncSource: Stream<Item = f32> {
    fn sample_rate(&self) -> u32;

    fn resample(self, sample_rate: u32) -> ResampledAsyncSource<Self>
    where
        Self: Sized + Unpin,
    {
        ResampledAsyncSource::new(self, sample_rate)
    }
}

/// Linear streaming resampler used for low-latency capture. It stores only two
/// adjacent source samples and therefore has constant memory usage.
pub struct ResampledAsyncSource<S> {
    source: S,
    source_output_ratio: f64,
    sample_position: f64,
    sample_rate: u32,
    previous_sample: f32,
    next_sample: f32,
}

impl<S: AsyncSource> ResampledAsyncSource<S> {
    fn new(source: S, sample_rate: u32) -> Self {
        let source_output_ratio = source.sample_rate() as f64 / sample_rate as f64;
        Self {
            source,
            source_output_ratio,
            sample_position: source_output_ratio,
            sample_rate,
            previous_sample: 0.0,
            next_sample: 0.0,
        }
    }
}

impl<S: AsyncSource + Unpin> Stream for ResampledAsyncSource<S> {
    type Item = f32;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();

        while this.sample_position >= 1.0 {
            this.sample_position -= 1.0;
            match Pin::new(&mut this.source).poll_next(cx) {
                Poll::Ready(Some(sample)) => {
                    this.previous_sample = this.next_sample;
                    this.next_sample = sample;
                }
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }

        let fraction = this.sample_position as f32;
        let sample = this.previous_sample + (this.next_sample - this.previous_sample) * fraction;
        this.sample_position += this.source_output_ratio;
        Poll::Ready(Some(sample))
    }
}

impl<S: AsyncSource + Unpin> AsyncSource for ResampledAsyncSource<S> {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::{stream, StreamExt};

    struct TestSource {
        inner: stream::Iter<std::vec::IntoIter<f32>>,
        sample_rate: u32,
    }

    impl Stream for TestSource {
        type Item = f32;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            Pin::new(&mut self.inner).poll_next(cx)
        }
    }

    impl AsyncSource for TestSource {
        fn sample_rate(&self) -> u32 {
            self.sample_rate
        }
    }

    #[tokio::test]
    async fn resamples_without_buffering_the_complete_stream() {
        let source = TestSource {
            inner: stream::iter(vec![0.0, 1.0, 0.0, -1.0]),
            sample_rate: 4,
        };
        let output: Vec<f32> = source.resample(8).collect().await;

        assert!(output.len().abs_diff(8) <= 1);
        assert!(output.iter().all(|sample| sample.is_finite()));
    }
}
