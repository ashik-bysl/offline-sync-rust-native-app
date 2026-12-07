/// Minimal logging adapter so the sample stays dependency-free.
/// Replace with `tracing` + `tracing-subscriber` for a production application.
pub fn info(message: impl AsRef<str>) {
    eprintln!("[INFO] {}", message.as_ref());
}

pub fn error(message: impl AsRef<str>) {
    eprintln!("[ERROR] {}", message.as_ref());
}
