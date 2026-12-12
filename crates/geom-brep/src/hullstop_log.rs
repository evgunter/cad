//! Scratch instrumentation (never merged): limb 2's outcomes, per test.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::restriction)]
use std::io::Write;
std::thread_local! {
    pub static LAST: core::cell::Cell<&'static str> = const { core::cell::Cell::new("none") };
    pub static SUB: core::cell::Cell<&'static str> = const { core::cell::Cell::new("none") };
}
pub fn test_name() -> String {
    std::fs::read("/proc/self/cmdline")
        .ok()
        .map(|b| {
            let args: Vec<String> = b
                .split(|&c| c == 0)
                .map(|a| String::from_utf8_lossy(a).into_owned())
                .collect();
            args.iter()
                .skip(1)
                .find(|a| !a.is_empty() && !a.starts_with('-'))
                .cloned()
                .unwrap_or_default()
        })
        .unwrap_or_default()
}
pub fn log(line: &str) {
    if let Some(p) = std::env::var_os("HULLSTOP_LOG") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = f.write_all(format!("HS\t{}\t{}\n", test_name(), line).as_bytes());
        }
    }
}
