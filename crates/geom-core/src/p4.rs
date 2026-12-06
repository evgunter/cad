//! PROBE (boxfinish/probe-4, M24): env-gated instruments, never merged.
//!
//! `BOXFINISH_P4=<path>` appends tab-separated lines to `<path>`. The
//! context (current node kind, finish depth) is GLOBAL, not per
//! thread: the instrumented runs are serial (one leaf at a time,
//! `RAYON_NUM_THREADS=1`), so a decision taken on a pool thread inside a
//! node's `par_map` is still that node's.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BOXFINISH_P4").is_some())
}

static FILE: Mutex<Option<std::fs::File>> = Mutex::new(None);

pub fn line(s: &str) {
    if !on() {
        return;
    }
    let mut f = FILE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if f.is_none() {
        let path = std::env::var_os("BOXFINISH_P4").unwrap();
        *f = Some(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap(),
        );
    }
    let file = f.as_mut().unwrap();
    let _ = writeln!(file, "{s}");
}

/// Whether a drive leaf is being replayed (set by the drive).
pub static IN_LEAF: AtomicBool = AtomicBool::new(false);
/// Node evaluation depth (nested documents nest).
pub static DEPTH: AtomicU64 = AtomicU64::new(0);
static NODE: Mutex<&'static str> = Mutex::new("-");
static FINISH_DEPTH: AtomicU64 = AtomicU64::new(0);

/// Running totals, ns: finish, decide (all Sym decisions), ladder.
pub static FINISH_NS: AtomicU64 = AtomicU64::new(0);
pub static DECIDE_NS: AtomicU64 = AtomicU64::new(0);
pub static LADDER_NS: AtomicU64 = AtomicU64::new(0);
pub static DECISIONS: AtomicU64 = AtomicU64::new(0);
/// Store: ns in `take` (key + lookup), and calls.
pub static TAKE_NS: AtomicU64 = AtomicU64::new(0);
pub static TAKES: AtomicU64 = AtomicU64::new(0);
pub static SETTLE_NS: AtomicU64 = AtomicU64::new(0);

pub fn set_node(kind: &'static str) -> &'static str {
    let mut n = NODE.lock().unwrap();
    core::mem::replace(&mut *n, kind)
}

fn node() -> &'static str {
    *NODE.lock().unwrap()
}

/// Times a finish (tier 3 and the census), wherever it runs.
pub fn finish<R>(work: impl FnOnce() -> R) -> R {
    if !on() {
        return work();
    }
    let outer = FINISH_DEPTH.fetch_add(1, Ordering::Relaxed) == 0;
    let t = std::time::Instant::now();
    let r = work();
    let ns = t.elapsed().as_nanos() as u64;
    FINISH_DEPTH.fetch_sub(1, Ordering::Relaxed);
    if outer {
        FINISH_NS.fetch_add(ns, Ordering::Relaxed);
    }
    r
}

/// (predicate, node kind, phase, outcome) -> [count, ns, numeric ns, ladder ns]
type Agg = BTreeMap<(&'static str, &'static str, &'static str, &'static str), [u64; 4]>;
static AGG: Mutex<Agg> = Mutex::new(BTreeMap::new());
/// Top single decisions: (ns, predicate, node, phase, outcome).
static TOP: Mutex<Vec<(u64, &'static str, &'static str, &'static str, &'static str)>> =
    Mutex::new(Vec::new());

pub fn decided(pred: &'static str, total: u64, numeric: u64, ladder: u64, outcome: &'static str) {
    if !recording() {
        return;
    }
    DECIDE_NS.fetch_add(total, Ordering::Relaxed);
    LADDER_NS.fetch_add(ladder, Ordering::Relaxed);
    DECISIONS.fetch_add(1, Ordering::Relaxed);
    let phase = if FINISH_DEPTH.load(Ordering::Relaxed) > 0 {
        "finish"
    } else {
        "build"
    };
    let node = node();
    {
        let mut agg = AGG.lock().unwrap();
        let r = agg.entry((pred, node, phase, outcome)).or_insert([0; 4]);
        r[0] += 1;
        r[1] += total;
        r[2] += numeric;
        r[3] += ladder;
    }
    let mut top = TOP.lock().unwrap();
    if top.len() < 10 || total > top.last().map_or(0, |t| t.0) {
        top.push((total, pred, node, phase, outcome));
        top.sort_by(|a, b| b.0.cmp(&a.0));
        top.truncate(10);
    }
}

/// Writes the decision aggregates under `tag` and clears them.
pub fn dump(tag: &str) {
    if !on() {
        return;
    }
    let agg = core::mem::take(&mut *AGG.lock().unwrap());
    for ((pred, node, phase, outcome), r) in agg {
        line(&format!(
            "DEC\t{tag}\t{pred}\t{node}\t{phase}\t{outcome}\t{}\t{}\t{}\t{}",
            r[0], r[1], r[2], r[3]
        ));
    }
    let top = core::mem::take(&mut *TOP.lock().unwrap());
    for (ns, pred, node, phase, outcome) in top {
        line(&format!(
            "TOPDEC\t{tag}\t{ns}\t{pred}\t{node}\t{phase}\t{outcome}"
        ));
    }
}

/// A 64-bit hash of a value's `Debug`, streamed.
pub fn fingerprint(v: &dyn core::fmt::Debug) -> u64 {
    use std::hash::Hasher as _;
    struct W(std::hash::DefaultHasher);
    impl core::fmt::Write for W {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            self.0.write(s.as_bytes());
            Ok(())
        }
    }
    let mut w = W(std::hash::DefaultHasher::new());
    let _ = core::fmt::write(&mut w, format_args!("{v:?}"));
    w.0.finish()
}

// ---- M24c ----
static TAG: Mutex<String> = Mutex::new(String::new());

pub fn set_tag(s: &str) {
    *TAG.lock().unwrap() = s.to_owned();
}

pub fn tag() -> String {
    TAG.lock().unwrap().clone()
}

fn env_on(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

/// `BOXFINISH_P4_ALL`: record decisions outside drive leaves too.
pub fn all() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_on("BOXFINISH_P4_ALL"))
}

pub fn recording() -> bool {
    on() && (IN_LEAF.load(Ordering::Relaxed) || all())
}

/// `BOXFINISH_P4_DECLOG`: one line per decision.
pub fn declog() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_on("BOXFINISH_P4_DECLOG"))
}

/// `BOXFINISH_P4_FORM=<predicate>`: that predicate's form and every
/// scalar's outcome.
pub fn form_pred() -> Option<&'static str> {
    static P: OnceLock<Option<String>> = OnceLock::new();
    P.get_or_init(|| std::env::var("BOXFINISH_P4_FORM").ok())
        .as_deref()
}

pub fn phase() -> &'static str {
    if FINISH_DEPTH.load(Ordering::Relaxed) > 0 {
        "finish"
    } else {
        "build"
    }
}

pub fn node_kind() -> &'static str {
    node()
}

/// `BOXFINISH_P4_BT`: the calling frames of the kernel crates, outermost last.
pub fn bt() -> String {
    if !env_on("BOXFINISH_P4_BT") {
        return String::new();
    }
    let text = std::backtrace::Backtrace::force_capture().to_string();
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        let Some((_, name)) = l.split_once(": ") else {
            continue;
        };
        if !(name.starts_with("topo::")
            || name.starts_with("geom_brep::")
            || name.starts_with("geom::")
            || name.starts_with("sweep::")
            || name.starts_with("editor_core::")
            || name.starts_with("verbs::")
            || name.starts_with("<topo")
            || name.starts_with("<geom")
            || name.starts_with("<sweep"))
        {
            continue;
        }
        if name.contains("k_stats") || name.contains("p4::") {
            continue;
        }
        // strip hashes and generics
        let mut n = String::new();
        let mut depth = 0;
        for ch in name.chars() {
            match ch {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ if depth == 0 => n.push(ch),
                _ => {}
            }
        }
        let n = n
            .trim_end_matches(|c: char| c.is_ascii_hexdigit() || c == ':' || c == 'h')
            .to_owned();
        if out.last() != Some(&n) {
            out.push(n);
        }
        if out.len() >= 14 {
            break;
        }
    }
    out.join(" < ")
}
