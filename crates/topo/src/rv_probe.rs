//! Review probe (not for merge): env-gated mutation and a hit log.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
use std::io::Write as _;
use std::sync::OnceLock;

pub(crate) fn mutant() -> &'static str {
    static M: OnceLock<String> = OnceLock::new();
    M.get_or_init(|| std::env::var("RV_MUT").unwrap_or_default())
}

pub(crate) fn note(what: core::fmt::Arguments<'_>) {
    static F: OnceLock<Option<String>> = OnceLock::new();
    let Some(path) = F.get_or_init(|| std::env::var("RV_PROBE_FILE").ok()) else {
        return;
    };
    let exe = std::env::args().next().unwrap_or_default();
    let exe = exe.rsplit('/').next().unwrap_or_default().to_owned();
    let test = std::env::var("NEXTEST_TEST_NAME")
        .unwrap_or_else(|_| std::thread::current().name().unwrap_or("?").to_owned());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{exe}\t{test}\t{what}");
    }
}
