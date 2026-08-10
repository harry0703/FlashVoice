//! # FlashVoice Tracing Configuration
//! ```no_run
//! let log_dir = std::path::Path::new("./logs");
//! flashvoice_tracing_config::init_once(log_dir);
//! ```

use std::path::Path;
use std::sync::OnceLock;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt::format::FmtSpan, fmt::writer::MakeWriterExt, EnvFilter};

static FILE_WRITER_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

/// Installs the shared tracing subscriber once and retains the asynchronous
/// writer guard for the lifetime of the process.
///
/// # Example
/// ```no_run
/// let log_dir = std::path::Path::new("./logs");
/// flashvoice_tracing_config::init_once(log_dir);
/// ```
fn init(log_dir: &Path) {
    let file_appender = tracing_appender::rolling::daily(log_dir, "flashvoice.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);
    let _ = FILE_WRITER_GUARD.set(guard);
    let combined_writer = std::io::stdout.and(file_writer);

    let env_filter = [
        "symphonia_core=error",
        "symphonia_bundle_mp3=error",
        "symphonia_format_wav=error",
        "symphonia_codec_pcm=error",
    ]
    .into_iter()
    .fold(
        EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        |filter, value| match value.parse() {
            Ok(directive) => filter.add_directive(directive),
            Err(error) => {
                eprintln!("Ignoring invalid log filter directive {value}: {error}");
                filter
            }
        },
    );

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_file(true)
        .with_line_number(true)
        .with_level(true)
        .with_span_events(FmtSpan::NONE)
        .with_writer(combined_writer)
        .init();
}
fn is_initialized() -> bool {
    tracing::dispatcher::has_been_set()
}
pub fn init_once(log_dir: &Path) {
    if !is_initialized() {
        init(log_dir);
    }
}
