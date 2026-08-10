use std::io;
use std::path::{Component, Path, PathBuf};

/// Resolves an existing ONNX model without allowing absolute paths, nested
/// paths, parent traversal, or symlinks that escape the model directory.
pub fn resolve_existing_model_path(models_dir: &Path, filename: &str) -> io::Result<PathBuf> {
    let relative = Path::new(filename);
    let is_single_normal_component = matches!(
        relative.components().collect::<Vec<_>>().as_slice(),
        [Component::Normal(_)]
    );
    let is_onnx = relative
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("onnx"));

    if filename.trim().is_empty() || !is_single_normal_component || !is_onnx {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "model filename must be a single .onnx basename",
        ));
    }

    let canonical_models_dir = models_dir.canonicalize()?;
    let canonical_model = canonical_models_dir.join(relative).canonicalize()?;

    if !canonical_model.starts_with(&canonical_models_dir) || !canonical_model.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "model path escapes the models directory or is not a file",
        ));
    }

    Ok(canonical_model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_existing_onnx_basename() {
        let dir = tempfile::tempdir().unwrap();
        let model_path = dir.path().join("sense-voice.onnx");
        std::fs::write(&model_path, b"test").unwrap();

        assert_eq!(
            resolve_existing_model_path(dir.path(), "sense-voice.onnx").unwrap(),
            model_path.canonicalize().unwrap()
        );
    }

    #[test]
    fn rejects_parent_absolute_nested_and_wrong_extension() {
        let dir = tempfile::tempdir().unwrap();
        for invalid in [
            "../outside.onnx",
            "/tmp/outside.onnx",
            "nested/model.onnx",
            "model.bin",
            "",
        ] {
            assert!(resolve_existing_model_path(dir.path(), invalid).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_that_escapes_models_directory() {
        use std::os::unix::fs::symlink;

        let models = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside_model = outside.path().join("outside.onnx");
        std::fs::write(&outside_model, b"test").unwrap();
        symlink(&outside_model, models.path().join("linked.onnx")).unwrap();

        assert!(resolve_existing_model_path(models.path(), "linked.onnx").is_err());
    }
}
