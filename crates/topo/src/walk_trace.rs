//! **Probe only (`embedgate/runaway-walks`)**: where the at-rest
//! embedding question's time goes. `RW_TRACE=<file>` turns it on; every
//! ask appends its pairs' table when it ends, and the running table every
//! five seconds, so a run that is stopped still says where it was. It
//! reads clocks and counts and decides nothing.
#![allow(dead_code, clippy::disallowed_methods, clippy::print_stderr)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static OUT: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();
static ASKS: AtomicU64 = AtomicU64::new(0);

fn out() -> Option<&'static Mutex<std::fs::File>> {
    START.get_or_init(Instant::now);
    OUT.get_or_init(|| {
        let path = std::env::var_os("RW_TRACE")?;
        std::fs::File::create(path).ok().map(Mutex::new)
    })
    .as_ref()
}

/// Whether the trace is on.
pub(crate) fn on() -> bool {
    out().is_some()
}

fn put(line: &str) {
    let t = START.get().map_or(0.0, |s| s.elapsed().as_secs_f64());
    if let Some(f) = out()
        && let Ok(mut f) = f.lock()
    {
        let _ = writeln!(f, "{t:.2}\t{line}");
    }
}

#[derive(Default)]
struct Pair {
    what: String,
    ns: u128,
    before_ns: u128,
    before_cuts: u64,
    tasks: u64,
    decisions: u64,
    cuts: u64,
    deepest: u32,
    ends: BTreeMap<&'static str, (u64, u128)>,
    levels: Vec<u32>,
}

struct Ask {
    id: u64,
    name: String,
    at: Instant,
    beat: Instant,
    pairs: Vec<Pair>,
    phases: BTreeMap<&'static str, (u64, u128)>,
}

thread_local! {
    static OPEN: RefCell<Vec<Ask>> = const { RefCell::new(Vec::new()) };
}

/// Spline cuts taken so far on this thread; `0` where nothing counts.
pub(crate) fn cuts() -> u64 {
    #[cfg(any(test, feature = "test-support"))]
    return geom_core::spline::restrictions::total();
    #[cfg(not(any(test, feature = "test-support")))]
    0
}

/// A face as an ask reads it: its carrier and its boundary's points, so
/// one face asked in two questions shows as one.
pub(crate) fn face_print<T: geom_core::Real>(
    body: &crate::Body<T>,
    face: crate::FaceKey,
    surface: &geom::Surface<geom_core::Interval>,
) -> String {
    use std::hash::{Hash as _, Hasher as _};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{surface:?}").hash(&mut h);
    let mut points: Vec<String> = body
        .face(face)
        .map(|f| {
            f.boundary()
                .map(|m| format!("{:?}", body.member_point(&m)))
                .collect()
        })
        .unwrap_or_default();
    points.sort();
    points.hash(&mut h);
    format!("{:08x}", h.finish() as u32)
}

/// An ask starts; asks nest.
pub(crate) fn begin(name: String) {
    if !on() {
        return;
    }
    let id = ASKS.fetch_add(1, Ordering::Relaxed);
    put(&format!("BEGIN\t{id}\t{name}"));
    let now = Instant::now();
    OPEN.with(|o| {
        o.borrow_mut().push(Ask {
            id,
            name,
            at: now,
            beat: now,
            pairs: Vec::new(),
            phases: BTreeMap::new(),
        });
    });
}

fn table(tag: &str, ask: &Ask, verdict: &str) {
    put(&format!(
        "{tag}\t{}\t{}\t{:.3}s\t{verdict}\tphases {}",
        ask.id,
        ask.name,
        ask.at.elapsed().as_secs_f64(),
        ask.phases
            .iter()
            .map(|(k, (n, ns))| format!("{k}={n}/{:.3}s", *ns as f64 / 1e9))
            .collect::<Vec<_>>()
            .join(" "),
    ));
    let mut by: Vec<(usize, &Pair)> = ask.pairs.iter().enumerate().collect();
    by.sort_by_key(|(_, p)| core::cmp::Reverse(p.ns + p.before_ns));
    for (k, p) in by
        .into_iter()
        .take(if tag == "END" { usize::MAX } else { 6 })
    {
        put(&format!(
            "  PAIR\t{}\t{k}\t{}\twalk {:.3}s before {:.3}s\ttasks {}\tdec {}\tcuts {}+{}\tdeep {}\tends {}\tlevels {:?}",
            ask.id,
            p.what,
            p.ns as f64 / 1e9,
            p.before_ns as f64 / 1e9,
            p.tasks,
            p.decisions,
            p.before_cuts,
            p.cuts,
            p.deepest,
            p.ends
                .iter()
                .map(|(k, (n, ns))| format!("{k}={n}/{:.2}s", *ns as f64 / 1e9))
                .collect::<Vec<_>>()
                .join(" "),
            p.levels,
        ));
    }
}

/// The ask ends.
pub(crate) fn end(verdict: &str) {
    if !on() {
        return;
    }
    if let Some(ask) = OPEN.with(|o| o.borrow_mut().pop()) {
        table("END", &ask, verdict);
    }
}

/// The open ask's candidates.
pub(crate) fn pairs(of: Vec<String>) {
    if !on() {
        return;
    }
    OPEN.with(|o| {
        if let Some(ask) = o.borrow_mut().last_mut() {
            ask.pairs = of
                .into_iter()
                .map(|what| Pair {
                    what,
                    ..Pair::default()
                })
                .collect();
        }
    });
}

/// Candidate `k`'s two asks before the walk took `at`.
pub(crate) fn before(k: usize, at: Instant, cuts_were: u64) {
    OPEN.with(|o| {
        if let Some(p) = o.borrow_mut().last_mut().and_then(|a| a.pairs.get_mut(k)) {
            p.before_ns += at.elapsed().as_nanos();
            p.before_cuts += cuts() - cuts_were;
        }
    });
}

/// One cell pair of candidate `k` is classified.
pub(crate) fn task(
    k: usize,
    depth: u32,
    at: Instant,
    decisions: u64,
    cuts_were: u64,
    end: &'static str,
) {
    OPEN.with(|o| {
        let mut o = o.borrow_mut();
        let Some(ask) = o.last_mut() else { return };
        let ns = at.elapsed().as_nanos();
        if let Some(p) = ask.pairs.get_mut(k) {
            p.ns += ns;
            p.tasks += 1;
            p.decisions += decisions;
            p.cuts += cuts() - cuts_were;
            p.deepest = p.deepest.max(depth);
            let e = p.ends.entry(end).or_default();
            e.0 += 1;
            e.1 += ns;
            let d = depth as usize;
            if p.levels.len() <= d {
                p.levels.resize(d + 1, 0);
            }
            if let Some(l) = p.levels.get_mut(d) {
                *l += 1;
            }
        }
        if ask.beat.elapsed().as_secs() >= 5 {
            ask.beat = Instant::now();
            table("BEAT", ask, "running");
        }
    });
}

/// `f`, its time counted under `name` in the open ask.
pub(crate) fn phase<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    if !on() {
        return f();
    }
    let at = Instant::now();
    let r = f();
    let ns = at.elapsed().as_nanos();
    OPEN.with(|o| {
        if let Some(ask) = o.borrow_mut().last_mut() {
            let e = ask.phases.entry(name).or_default();
            e.0 += 1;
            e.1 += ns;
        }
    });
    r
}

thread_local! {
    /// Cell readings of a part, and their cuts, in the part being read.
    static READS: std::cell::Cell<(u64, u64, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
    static AT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// A part's cell reading starts.
pub(crate) fn reading() {
    READS.with(|r| {
        let (n, all, _) = r.get();
        r.set((n + 1, all, 0));
    });
}

/// One round of a part's cell reading.
pub(crate) fn cut() {
    if !on() {
        return;
    }
    READS.with(|r| {
        let (n, all, this) = r.get();
        r.set((n, all + 1, this + 1));
        AT.with(|at| {
            let now = Instant::now();
            let from = at.get().unwrap_or(now);
            if from.elapsed().as_secs() >= 5 {
                put(&format!(
                    "  PARTBEAT\treadings {n} cuts {all} in this one {this}"
                ));
                at.set(Some(now));
            } else if at.get().is_none() {
                at.set(Some(now));
            }
        });
    });
}

/// One part asked its distance, or one face asked for a point clear.
pub(crate) fn part<R: core::fmt::Debug>(what: &'static str, f: impl FnOnce() -> R) -> R {
    if !on() {
        return f();
    }
    READS.with(|r| r.set((0, 0, 0)));
    let at = Instant::now();
    let r = f();
    let (n, all, _) = READS.with(std::cell::Cell::get);
    let s = at.elapsed().as_secs_f64();
    if s > 0.05 {
        put(&format!(
            "  PART\t{what}\t{s:.3}s\treadings {n} cuts {all}\t{r:?}"
        ));
    }
    r
}

/// `RW_STATION=1`: the wholeness search reads no distance at a station
/// that is not on the face, which can be no witness.
pub(crate) fn skips_off_face() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RW_STATION").is_some())
}

/// One reading of the wholeness search, or one spent.
pub(crate) fn station(say: impl FnOnce() -> String) {
    if on() {
        put(&format!("  STATION\t{}", say()));
    }
}

/// `RW_PAIRS=<n>`: the pair budget cut to `n`, so a walk that would run
/// for hours reports the readings it lacks. It moves which limit refuses.
pub(crate) fn pairs_budget(held: usize) -> usize {
    static N: OnceLock<Option<usize>> = OnceLock::new();
    N.get_or_init(|| std::env::var("RW_PAIRS").ok()?.parse().ok())
        .unwrap_or(held)
}

/// `RW_NOLEVER=1`: a rate is read at one metre, not at the faces' run.
pub(crate) fn no_lever() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RW_NOLEVER").is_some())
}

/// The first forty stations the point door refuses, each with its error.
pub(crate) fn unplaced(say: impl FnOnce() -> String) {
    static N: AtomicU64 = AtomicU64::new(0);
    if on() && N.fetch_add(1, Ordering::Relaxed) < 40 {
        put(&format!("  UNPLACED\t{}", say()));
    }
}

/// Probe: one more of `name` in this ask.
pub(crate) fn count(name: &'static str) {
    OPEN.with(|o| {
        if let Some(ask) = o.borrow_mut().last_mut() {
            ask.phases.entry(name).or_default().0 += 1;
        }
    });
}

/// Probe: whether each cell pair's shape is written.
pub(crate) fn shapes() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RW_SHAPE").is_some())
}

/// Probe: one cell pair's shape.
pub(crate) fn shape(line: &str) {
    let id = OPEN.with(|o| o.borrow().last().map_or(0, |a| a.id));
    put(&format!("SHAPE\t{id}\t{line}"));
}

/// Probe: how a touching cell's axis is chosen.
#[derive(Clone, Copy)]
pub(crate) enum AxisRule {
    Bend(f64),
    Relative,
    Narrow {
        ratio: f64,
        rel: f64,
    },
    /// [`Self::Narrow`] by the cell's own width, for a pair near two shared edges.
    Two {
        ratio: f64,
        rel: f64,
    },
}

/// Probe: `RW_AXIS`: `bend:<least>`, `rel` or `narrow:<ratio>:<rel>`.
pub(crate) fn axis_rule() -> Option<AxisRule> {
    static BY: std::sync::OnceLock<Option<AxisRule>> = std::sync::OnceLock::new();
    *BY.get_or_init(|| {
        let v = std::env::var("RW_AXIS").ok()?;
        let p: Vec<&str> = v.split(':').collect();
        match p.as_slice() {
            ["bend", x] => Some(AxisRule::Bend(x.parse().ok()?)),
            ["rel"] => Some(AxisRule::Relative),
            ["narrow", a, b] => Some(AxisRule::Narrow {
                ratio: a.parse().ok()?,
                rel: b.parse().ok()?,
            }),
            ["two", a, b] => Some(AxisRule::Two {
                ratio: a.parse().ok()?,
                rel: b.parse().ok()?,
            }),
            _ => None,
        }
    })
}

thread_local! {
    static WHY: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Probe: how the last certificate ended.
pub(crate) fn say_why(why: impl FnOnce() -> String) {
    if shapes() {
        WHY.with(|w| *w.borrow_mut() = why());
    }
}

/// Probe: that, once.
pub(crate) fn why() -> String {
    WHY.with(|w| core::mem::take(&mut *w.borrow_mut()))
}

/// `RW_STRIP=1`: each cell the strip rule halves across.
pub(crate) fn strip(say: impl FnOnce() -> String) {
    static ON: OnceLock<bool> = OnceLock::new();
    if on() && *ON.get_or_init(|| std::env::var_os("RW_STRIP").is_some()) {
        put(&format!("  STRIP\t{}", say()));
    }
}
