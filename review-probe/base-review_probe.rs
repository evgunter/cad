//! Review probe (PR 9340 review): logging and a copy-row-dropping mutant,
//! active only where `REVIEW_PROBE_DIR` is set. Never merged.
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

static COPIES: AtomicUsize = AtomicUsize::new(0);

fn name() -> String {
    std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| {
        std::thread::current()
            .name()
            .unwrap_or("?")
            .to_string()
    })
}

/// Appends one line to this process's log.
pub(crate) fn log(kind: &str, text: &str) {
    let Ok(dir) = std::env::var("REVIEW_PROBE_DIR") else {
        return;
    };
    let bin = std::env::var("NEXTEST_BINARY_ID").unwrap_or_default();
    let path = format!("{dir}/{}.log", std::process::id());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let text = text.replace('\n', " ");
        let _ = writeln!(f, "{bin}\t{}\t{kind}\t{text}", name());
    }
}

/// Whether the copy row about to be pushed is dropped (`REVIEW_DROP` =
/// `all` or the 0-based index of the copy in this process).
pub(crate) fn drop_copy() -> bool {
    let n = COPIES.fetch_add(1, Ordering::SeqCst);
    match std::env::var("REVIEW_DROP") {
        Ok(v) if v == "all" => true,
        Ok(v) => v.parse::<usize>().is_ok_and(|k| k == n),
        Err(_) => false,
    }
}
