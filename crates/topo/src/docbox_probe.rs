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

thread_local! {
    static COUNTS: std::cell::RefCell<std::collections::BTreeMap<String, u64>> = Default::default();
}

pub(crate) fn count(key: String) {
    if std::env::var_os("CAD_DOCBOX_OUT").is_some() {
        COUNTS.with(|c| *c.borrow_mut().entry(key).or_default() += 1);
    }
}

pub(crate) fn take_counts() -> String {
    COUNTS.with(|c| {
        let mut v: Vec<(String, u64)> = std::mem::take(&mut *c.borrow_mut()).into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.iter().take(8).map(|(k, n)| format!("{k}={n}")).collect::<Vec<_>>().join("; ")
    })
}
