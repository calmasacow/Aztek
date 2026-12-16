use std::path::Path;

/// A complete MEL string literal. Keep the original Path for filesystem operations.
pub fn mel_path(path: &Path) -> String {
    let path = path.to_str().expect("MEL fixture paths must be UTF-8");
    let text = path.replace(std::path::MAIN_SEPARATOR, "/")
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    format!("\"{text}\"")
}
