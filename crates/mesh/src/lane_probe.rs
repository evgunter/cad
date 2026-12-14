//! LANE SCRATCH PROBE — not to be committed. Logs per-face cure counts to
//! the file `LANE_FOLD_LOG` names; `LANE_NO_REMOVAL` turns the rule off.
use std::cell::RefCell;
use std::io::Write;

#[derive(Default, Clone)]
pub(crate) struct Face {
    pub barred_corr_first: usize,
    pub barred_fold_centre: usize,
    pub nodes_out: usize,
    pub kinds: [usize; 4], // folds by count of non-boundary corners
    pub nu: usize,
    pub rims: (usize, usize),
    pub colnote: String,
    pub win: (f64, f64, f64, f64),
    pub rimpts: (Vec<f64>, Vec<f64>),
}

thread_local! {
    pub(crate) static CUR: RefCell<Face> = RefCell::new(Face::default());
}

pub(crate) fn off() -> bool {
    std::env::var_os("LANE_NO_REMOVAL").is_some()
}

pub(crate) fn note_correction(barred_first: bool) {
    if barred_first {
        CUR.with(|c| c.borrow_mut().barred_corr_first += 1);
    }
}

pub(crate) fn with(f: impl FnOnce(&mut Face)) {
    CUR.with(|c| f(&mut c.borrow_mut()));
}

pub(crate) fn flush(line: &str) {
    let face = CUR.with(|c| std::mem::take(&mut *c.borrow_mut()));
    let Some(p) = std::env::var_os("LANE_FOLD_LOG") else {
        return;
    };
    let test = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| "?".into());
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .unwrap();
    let line = format!(
        "{test}\t{line}\tout={}\tkinds={:?}\tbarred_corr={}\tbarred_centre={}\tnu={}\trims={:?}\tlabel={}\twin={:.3?}\trimpts={:.3?}\tcols={}\n",
        face.nodes_out,
        face.kinds,
        face.barred_corr_first,
        face.barred_fold_centre,
        face.nu,
        face.rims,
        label(), face.win, face.rimpts, face.colnote
    );
    f.write_all(line.as_bytes()).unwrap();
}

pub static LABEL_G: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub fn set_label(l: &str) {
    *LABEL_G.lock().unwrap() = l.to_string();
}
pub fn label() -> String {
    LABEL_G.lock().unwrap().clone()
}

pub(crate) fn uedge(line: &str) {
    let Some(p) = std::env::var_os("LANE_UEDGE") else { return };
    use std::io::Write as _;
    let test = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| "?".into());
    let lab = label();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    f.write_all(format!("{test}\t{line}\tlabel={lab}\n").as_bytes()).unwrap();
}
