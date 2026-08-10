//! STT Assets

pub const SILERO_VAD_MODEL: &[u8] = include_bytes!("../assets/silero_vad.onnx");

pub const SENSE_VOICE_TOKENS: &[u8] = include_bytes!("../assets/sense-voice.onnx.tokens.txt");

/// Materializes the embedded Silero VAD model in the system temporary directory.
/// The length check replaces stale files left by earlier application versions.
pub fn write_silero_vad_to_temp() -> std::io::Result<String> {
    let temp_dir = std::env::temp_dir();
    let vad_path = temp_dir.join("flash-voice-silero-vad.onnx");

    if !vad_path.exists()
        || std::fs::metadata(&vad_path)
            .map(|m| m.len() as usize != SILERO_VAD_MODEL.len())
            .unwrap_or(true)
    {
        std::fs::write(&vad_path, SILERO_VAD_MODEL)?;
    }

    Ok(vad_path.to_string_lossy().to_string())
}

/// Materializes the embedded SenseVoice vocabulary for the native recognizer.
pub fn write_sense_voice_tokens_to_temp() -> std::io::Result<String> {
    let temp_dir = std::env::temp_dir();
    let tokens_path = temp_dir.join("flash-voice-sensevoice-tokens.txt");

    if !tokens_path.exists()
        || std::fs::metadata(&tokens_path)
            .map(|m| m.len() as usize != SENSE_VOICE_TOKENS.len())
            .unwrap_or(true)
    {
        std::fs::write(&tokens_path, SENSE_VOICE_TOKENS)?;
    }

    Ok(tokens_path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_silero_vad_to_temp() {
        let path = write_silero_vad_to_temp().unwrap();
        let file_size = std::fs::metadata(path).unwrap().len();
        assert_eq!(file_size, SILERO_VAD_MODEL.len() as u64);
    }

    #[test]
    fn test_write_sense_voice_tokens_to_temp() {
        let path = write_sense_voice_tokens_to_temp().unwrap();
        let file_size = std::fs::metadata(path).unwrap().len();
        assert_eq!(file_size, SENSE_VOICE_TOKENS.len() as u64);
    }
}
