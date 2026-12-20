//! SCRATCH (embed/document-box-measure): measurement only, never for main.

pub(crate) fn log(line: impl FnOnce() -> String) {
    use std::io::Write as _;
    let Some(path) = std::env::var_os("CAD_DOCBOX_OUT") else {
        return;
    };
    let test = std::thread::current().name().unwrap_or("?").to_string();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{test}\t{}", line());
    }
}
