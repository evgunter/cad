//! WIP PROBE ONLY (never merged): a per-run trace of the projectors'
//! iterates, read by the loop-stops measurement probes.
#![allow(missing_docs, clippy::all, clippy::pedantic)]

use std::cell::RefCell;

#[derive(Clone, Copy, Debug)]
pub struct It {
    pub u: f64,
    pub v: f64,
    pub dist: f64,
    pub cos_u: f64,
    pub cos_v: f64,
    pub un: f64,
    pub vn: f64,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub surface: bool,
    pub dom_u: (f64, f64),
    pub dom_v: (f64, f64),
    pub its: Vec<It>,
    /// "cos", "zero", "cycle", "budget", "degen"
    pub exit: &'static str,
}

thread_local! {
    static ON: RefCell<bool> = const { RefCell::new(false) };
    static RUNS: RefCell<Vec<Run>> = const { RefCell::new(Vec::new()) };
    static CUR: RefCell<Option<Run>> = const { RefCell::new(None) };
}

fn env_on() -> bool {
    std::env::var_os("LS_TRACE").is_some()
}

pub fn enable() {
    ON.with(|o| *o.borrow_mut() = true);
}
pub fn take() -> Vec<Run> {
    RUNS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}
/// LS_CYCLE_STOPS set: a cycle stops short (Budget) instead of settling.
pub fn cycle_stops() -> bool {
    std::env::var_os("LS_CYCLE_STOPS").is_some()
}
pub(crate) fn begin(surface: bool, dom_u: (f64, f64), dom_v: (f64, f64)) {
    if !(ON.with(|o| *o.borrow()) || env_on()) {
        return;
    }
    CUR.with(|c| {
        *c.borrow_mut() = Some(Run { surface, dom_u, dom_v, its: Vec::new(), exit: "?" })
    });
}
pub(crate) fn it(i: It) {
    CUR.with(|c| {
        if let Some(r) = c.borrow_mut().as_mut() {
            r.its.push(i);
        }
    });
}
pub(crate) fn end(exit: &'static str) {
    let Some(mut run) = CUR.with(|c| c.borrow_mut().take()) else { return };
    run.exit = exit;
    if let Some(path) = std::env::var_os("LS_TRACE") {
        if exit == "cycle" || exit == "budget" {
            use std::io::Write;
            let name = std::thread::current().name().unwrap_or("?").to_owned();
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let s = summary(&run);
                let _ = writeln!(f, "{name}\t{s}");
            }
        }
    }
    if ON.with(|o| *o.borrow()) {
        RUNS.with(|r| r.borrow_mut().push(run));
    }
}

/// Order-preserving integer image of an f64, so a difference counts floats.
pub fn ord(x: f64) -> i64 {
    let b = x.to_bits() as i64;
    if b < 0 { i64::MIN - b } else { b }
}
pub fn floats(a: f64, b: f64) -> u64 {
    (i128::from(ord(a)) - i128::from(ord(b))).unsigned_abs().min(u128::from(u64::MAX)) as u64
}

/// The cycle a "cycle" exit closed: (period, width_u, width_v, touches an end).
pub fn cycle_of(run: &Run) -> Option<(usize, u64, u64, bool)> {
    let last = run.its.last()?;
    let first = run.its.iter().position(|i| i.u == last.un && i.v == last.vn)?;
    let cyc = &run.its[first..];
    let w = |f: &dyn Fn(&It) -> f64| {
        let lo = cyc.iter().map(|i| ord(f(i))).min().unwrap();
        let hi = cyc.iter().map(|i| ord(f(i))).max().unwrap();
        floats_ord(hi, lo)
    };
    let end = cyc.iter().any(|i| {
        i.u == run.dom_u.0 || i.u == run.dom_u.1 || (run.surface && (i.v == run.dom_v.0 || i.v == run.dom_v.1))
    });
    Some((cyc.len(), w(&|i| i.u), w(&|i| i.v), end))
}

pub fn summary(run: &Run) -> String {
    let cyc = if run.exit == "cycle" { cycle_of(run) } else { None };
    let steps: Vec<u64> = run
        .its
        .iter()
        .map(|i| floats(i.u, i.un).max(if run.surface { floats(i.v, i.vn) } else { 0 }))
        .collect();
    let mincos = run.its.iter().map(|i| i.cos_u.max(i.cos_v)).fold(f64::INFINITY, f64::min);
    format!("exit={} surface={} iters={} cycle={:?} mincos={:e} steps={:?}", run.exit, run.surface, run.its.len(), cyc, mincos, steps)
}

/// LS_CYCLE_MAXW=N set (with LS_TRACE): a cycle wider than N floats stops short.
pub(crate) fn cycle_too_wide() -> bool {
    let Some(n) = std::env::var("LS_CYCLE_MAXW").ok().and_then(|s| s.parse::<u64>().ok()) else {
        return false;
    };
    CUR.with(|c| {
        c.borrow().as_ref().and_then(cycle_of).is_some_and(|(_, wu, wv, _)| wu.max(wv) > n)
    })
}

fn floats_ord(a: i64, b: i64) -> u64 {
    (i128::from(a) - i128::from(b)).unsigned_abs().min(u128::from(u64::MAX)) as u64
}
