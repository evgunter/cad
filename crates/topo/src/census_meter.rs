//! SCRATCH MEASUREMENT (not for merge): each census run's kind and
//! seconds, one line appended to `$CAD_CENSUS_METER`.
use std::io::Write as _;

pub(crate) fn timed<R>(kind: &str, f: impl FnOnce() -> R) -> R {
    let Some(path) = std::env::var_os("CAD_CENSUS_METER") else {
        return f();
    };
    let from = std::time::Instant::now();
    let out = f();
    let secs = from.elapsed().as_secs_f64();
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = file.write_all(format!("{kind}\t{secs:.9}\n").as_bytes());
    }
    out
}
