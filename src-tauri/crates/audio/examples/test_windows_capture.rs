#[cfg(target_os = "windows")]
use flashvoice_audio::speaker::SpeakerInput;
#[cfg(target_os = "windows")]
use flashvoice_audio::AsyncSource;
#[cfg(target_os = "windows")]
use futures_util::StreamExt;
#[cfg(target_os = "windows")]
use hound::{WavSpec, WavWriter};
#[cfg(target_os = "windows")]
use std::path::Path;
#[cfg(target_os = "windows")]
use std::time::Duration;
#[cfg(target_os = "windows")]
use tokio::time::timeout;

#[cfg(target_os = "windows")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    println!("Starting the Windows system-audio capture test...");

    let speaker_input = SpeakerInput::new(Some(44100))?;
    let mut stream = speaker_input.stream()?;

    let sample_rate = stream.sample_rate();
    println!("Sample rate: {sample_rate} Hz");
    println!("Capturing system audio for 15 seconds...");
    println!("Make sure the system is playing audio during the test.");

    let output_path = "captured_system_audio.wav";
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16, // 16-bit PCM
        sample_format: hound::SampleFormat::Int,
    };

    let writer = WavWriter::create(output_path, spec)?;
    let mut writer = Some(writer);

    let mut sample_count = 0;
    let mut max_amplitude = 0.0f32;
    let mut min_amplitude = 0.0f32;
    let mut audio_samples = Vec::new();

    let result = timeout(Duration::from_secs(15), async {
        while let Some(sample) = stream.next().await {
            sample_count += 1;
            audio_samples.push(sample);

            if sample > max_amplitude {
                max_amplitude = sample;
            }
            if sample < min_amplitude {
                min_amplitude = sample;
            }

            if sample_count % (sample_rate * 2) == 0 {
                let seconds = sample_count / sample_rate;
                println!(
                    "{seconds}s - processed {sample_count} samples, amplitude range: [{min_amplitude:.4}, {max_amplitude:.4}]"
                );
            }

            if let Some(ref mut wav_writer) = writer {
                let pcm_sample = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                if let Err(e) = wav_writer.write_sample(pcm_sample) {
                    eprintln!("Failed to write the WAV file: {e}");
                    break;
                }
            }
        }
    })
    .await;

    if let Some(wav_writer) = writer {
        wav_writer.finalize()?;
        println!("Audio saved to: {output_path}");
    }

    match result {
        Ok(_) => println!("Audio stream ended normally"),
        Err(_) => println!("Recording completed after the 15-second timeout"),
    }

    println!("\nRecording statistics:");
    println!("   Total samples: {sample_count}");
    println!(
        "   Duration: {:.2} seconds",
        sample_count as f32 / sample_rate as f32
    );
    println!("   Maximum amplitude: {max_amplitude:.4}");
    println!("   Minimum amplitude: {min_amplitude:.4}");
    println!("   Dynamic range: {:.4}", max_amplitude - min_amplitude);

    if max_amplitude > 0.001 {
        println!("Audio signal detected. System-audio capture is working.");

        let rms = calculate_rms(&audio_samples);
        println!("   RMS level: {rms:.4}");

        if rms > 0.01 {
            println!("Audio signal level is healthy.");
        } else {
            println!("Audio signal is weak; consider increasing the system volume.");
        }
    } else {
        println!("No meaningful audio signal was detected.");
        println!("   Verify that:");
        println!("   - the system is playing audio");
        println!("   - the system volume is not muted");
        println!("   - the audio device is working");
    }

    if Path::new(output_path).exists() {
        let file_size = std::fs::metadata(output_path)?.len();
        println!("\nOutput file:");
        println!("   Path: {}", std::fs::canonicalize(output_path)?.display());
        println!(
            "   Size: {file_size} bytes ({:.2} MB)",
            file_size as f64 / 1024.0 / 1024.0
        );
        println!(
            "   Expected duration: {:.1} seconds",
            sample_count as f64 / sample_rate as f64
        );

        println!("\nOpen '{output_path}' in an audio player to verify the recording quality.");
    } else {
        println!("Warning: the output file was not created.");
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("This example supports Windows system-audio capture only.");
}

#[cfg(target_os = "windows")]
fn calculate_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }

    let sum_squares: f32 = samples.iter().map(|&s| s * s).sum();
    (sum_squares / samples.len() as f32).sqrt()
}
