//! SCRATCH (embed/round-hole-notch-measure): measurement only, never for main.

thread_local! {
    static COUNTS: std::cell::RefCell<std::collections::BTreeMap<String, u64>> = Default::default();
    static LAST: std::cell::RefCell<std::collections::BTreeMap<String, String>> = Default::default();
}

pub(crate) fn on() -> bool {
    std::env::var_os("CAD_DOCBOX_OUT").is_some()
}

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

pub(crate) fn count(key: impl FnOnce() -> String) {
    if on() {
        COUNTS.with(|c| *c.borrow_mut().entry(key()).or_default() += 1);
    }
}

pub(crate) fn last(key: String, value: impl FnOnce() -> String) {
    if on() {
        LAST.with(|c| {
            c.borrow_mut().insert(key, value());
        });
    }
}

pub(crate) fn take_counts() -> String {
    let mut v: Vec<(String, u64)> =
        COUNTS.with(|c| std::mem::take(&mut *c.borrow_mut()).into_iter().collect());
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let last: Vec<String> = LAST.with(|c| {
        std::mem::take(&mut *c.borrow_mut())
            .into_iter()
            .map(|(k, v)| format!("{k} => {v}"))
            .collect()
    });
    format!(
        "{}\tLAST: {}",
        v.iter().take(30).map(|(k, n)| format!("{k}={n}")).collect::<Vec<_>>().join("; "),
        last.join(" || ")
    )
}

thread_local! {
    static CUR: std::cell::RefCell<String> = Default::default();
}

pub(crate) fn set_cur(v: impl FnOnce() -> String) {
    if on() {
        CUR.with(|c| *c.borrow_mut() = v());
    }
}

pub(crate) fn cur() -> String {
    CUR.with(|c| c.borrow().clone())
}
