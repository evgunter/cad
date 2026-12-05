//! PROBE (oneround/null-joint measurement branch only): temporary
//! instrumentation. Writes nothing unless `NULLPROBE_DIR` is set.

use std::collections::HashSet;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

static SINK: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
static SEEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn sink() -> Option<&'static Mutex<std::fs::File>> {
    SINK.get_or_init(|| {
        let dir = std::env::var_os("NULLPROBE_DIR")?;
        let path = std::path::Path::new(&dir).join(format!("{}.log", std::process::id()));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    })
    .as_ref()
}

/// Whether the probe writes at all.
pub fn enabled() -> bool {
    sink().is_some()
}

/// The running test's name, as best the process knows it.
pub fn test_name() -> String {
    if let Ok(n) = std::env::var("NEXTEST_TEST_NAME") {
        return n;
    }
    std::thread::current().name().unwrap_or("?").to_string()
}

fn binary() -> String {
    std::env::args()
        .next()
        .and_then(|a| {
            std::path::Path::new(&a)
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

/// Appends one tab-separated record, prefixed with binary and test.
pub fn emit(record: &str) {
    if let Some(m) = sink() {
        let line = format!("{}\t{}\t{}\n", binary(), test_name(), record);
        if let Ok(mut f) = m.lock() {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

/// A scalar's `f64` view through the bit channel (an interval's low end).
pub fn f64_of<T: geom_core::Real>(x: &T) -> Option<f64> {
    geom_core::bit_identity::repr_bits(x).map(|(lo, hi, dec)| {
        let _ = (hi, dec);
        f64::from_bits(lo)
    })
}

/// Bitwise identity of two scalars (`None` without a bit channel).
pub fn same_bits<T: geom_core::Real>(a: &T, b: &T) -> Option<bool> {
    Some(geom_core::bit_identity::repr_bits(a)? == geom_core::bit_identity::repr_bits(b)?)
}

/// A read of a placeholder carrier's geometry at `loc` through
/// `getter`: logged once per (getter, location, test) per process,
/// with a filtered backtrace the first time a location is seen.
pub fn read(getter: &str, loc: &std::panic::Location<'_>) {
    if !enabled() {
        return;
    }
    let key = format!("{getter}@{}:{}", loc.file(), loc.line());
    let first_loc;
    {
        let seen = SEEN.get_or_init(|| Mutex::new(HashSet::new()));
        let mut s = seen.lock().unwrap_or_else(|e| e.into_inner());
        let tk = format!("{key}#{}", test_name());
        if !s.insert(tk) {
            return;
        }
        first_loc = s.insert(key.clone());
    }
    let mut rec = format!("READ\t{getter}\t{}:{}", loc.file(), loc.line());
    if first_loc {
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let frames: Vec<String> = bt
            .lines()
            .filter(|l| l.contains("at ./crates/") || l.contains("at /home/user/cad/crates/"))
            .map(|l| l.trim().trim_start_matches("at ").to_string())
            .filter(|l| !l.contains("null_probe.rs"))
            .take(12)
            .collect();
        rec.push_str("\tBT\t");
        rec.push_str(&frames.join(" <- "));
    }
    emit(&rec);
}
