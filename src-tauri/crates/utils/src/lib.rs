mod path;
mod system;

pub use path::resolve_existing_model_path;
pub use system::{get_system_info, SystemInfo};

use std::path::Path;

/// Applies deterministic trailing-whitespace formatting to generated bindings.
/// Keeping this formatter dependency-free makes generation identical in CI and
/// in minimal Rust development environments.
pub fn format_generated_typescript(path: &Path) -> std::io::Result<()> {
    let source = std::fs::read_to_string(path)?;
    let mut formatted = source
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    if source.ends_with('\n') {
        formatted.push('\n');
    }
    std::fs::write(path, formatted)
}
