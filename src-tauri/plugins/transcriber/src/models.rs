use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TranscriptionOptions {
    pub lang: String,
    pub model_filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub enum TranscriptionEvent {
    Progress(TranscriptionProgress),
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// Progress snapshot for one file-transcription task.
pub struct TranscriptionProgress {
    pub id: String,
    /// Rounded completion percentage from 0 to 100.
    pub progress: i32,
    pub current_text: String,
    pub segments: Option<Vec<TranscriptionSegment>>,
    pub is_final: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TranscriptionResult {
    pub id: String,
    pub text: String,
    pub duration_ms: i32,
    pub segments: Vec<TranscriptionSegment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TranscriptionSegment {
    pub start_ms: i32,
    pub end_ms: i32,
    pub text: String,
}
