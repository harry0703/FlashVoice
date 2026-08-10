use serde::{ser::Serializer, Serialize};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
    #[error(transparent)]
    CpalDevicesError(#[from] flashvoice_audio::cpal::DevicesError),
    #[error("start session failed")]
    StartSessionFailed,
    #[error("stop session failed")]
    StopSessionFailed,
    #[error("pause session failed")]
    PauseSessionFailed,
    #[error("resume session failed")]
    ResumeSessionFailed,
    #[error("model file not exist: {0}")]
    ModelFileNotExist(String),
    #[error("{0}")]
    Other(String),
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
