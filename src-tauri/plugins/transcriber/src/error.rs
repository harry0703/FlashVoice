use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    Anyhow(#[from] anyhow::Error),
    #[error("Transcription cancelled")]
    Cancelled,
    #[error("Task not found")]
    TaskNotFound,
    #[error("Task already exists")]
    TaskAlreadyExists,
    #[error("Model not loaded")]
    ModelNotLoaded,
    #[error("Invalid model path: {0}")]
    InvalidModelPath(String),
    #[error("Transcription input is not authorized: {0}")]
    InputNotAllowed(String),
    #[error("Transcription input is too large: {0}")]
    InputTooLarge(String),
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
