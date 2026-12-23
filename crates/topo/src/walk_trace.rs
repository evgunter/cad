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

type Stage = (&'static str, u128);

struct Try {
    at: Instant,
    last: Instant,
    stages: Vec<Stage>,
    notes: Vec<(&'static str, &'static str)>,
}

thread_local! {
    static TRY: RefCell<Option<Try>> = const { RefCell::new(None) };
    static TRIES: RefCell<BTreeMap<String, (u64, u128)>> = const { RefCell::new(BTreeMap::new()) };
}

/// The time since the last mark of the open try goes to `name`.
pub(crate) fn mark(name: &'static str) {
    TRY.with(|t| {
        if let Some(t) = t.borrow_mut().as_mut() {
            let now = Instant::now();
            t.stages.push((name, (now - t.last).as_nanos()));
            t.last = now;
        }
    });
}

/// How `what` came out in the open try.
pub(crate) fn note(what: &'static str, how: &'static str) {
    TRY.with(|t| {
        if let Some(t) = t.borrow_mut().as_mut()
            && !t.notes.contains(&(what, how))
        {
            t.notes.push((what, how));
        }
    });
}

/// One certificate try, its stages summed under how it ended.
pub(crate) fn tried(
    split: impl Fn(&crate::injective::Outcome) -> &'static str,
    f: impl FnOnce() -> crate::injective::Outcome,
) -> crate::injective::Outcome {
    if !on() {
        return f();
    }
    let now = Instant::now();
    TRY.with(|t| {
        *t.borrow_mut() = Some(Try {
            at: now,
            last: now,
            stages: Vec::new(),
            notes: Vec::new(),
        });
    });
    let got = f();
    if let Some(t) = TRY.with(|t| t.borrow_mut().take()) {
        let end = split(&got);
        let notes: Vec<String> = t.notes.iter().map(|(a, b)| format!("{a}={b}")).collect();
        TRIES.with(|m| {
            let mut m = m.borrow_mut();
            let mut add = |k: String, ns: u128| {
                let e = m.entry(k).or_default();
                e.0 += 1;
                e.1 += ns;
            };
            for (name, ns) in &t.stages {
                add(format!("STAGE {end}: {name}"), *ns);
            }
            add(format!("STAGE {end}: rest"), t.last.elapsed().as_nanos());
            add(
                format!("HOW {end}: {}", notes.join(", ")),
                t.at.elapsed().as_nanos(),
            );
        });
    }
    got
}

type RowKey = ([[u64; 2]; 9], crate::EdgeKey, [u64; 2]);

thread_local! {
    static SEEN: RefCell<std::collections::HashSet<String>> =
        RefCell::new(std::collections::HashSet::new());
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// One presentation being made, timed as the first of its cell in the ask
/// or as one made before.
pub(crate) struct Presenting(Option<(Instant, bool)>);

pub(crate) fn presenting(key: impl FnOnce() -> String) -> Presenting {
    if !on() || INSIDE.with(|i| i.replace(true)) {
        return Presenting(None);
    }
    let first = SEEN.with(|s| s.borrow_mut().insert(key()));
    Presenting(Some((Instant::now(), first)))
}

impl Drop for Presenting {
    fn drop(&mut self) {
        let Some((at, first)) = self.0 else { return };
        INSIDE.with(|i| i.set(false));
        let ns = at.elapsed().as_nanos();
        OPEN.with(|o| {
            if let Some(ask) = o.borrow_mut().last_mut() {
                let name = if first {
                    "present_first"
                } else {
                    "present_again"
                };
                let e = ask.phases.entry(name).or_default();
                e.0 += 1;
                e.1 += ns;
            }
        });
    }
}

thread_local! {
    static ROWS: RefCell<std::collections::HashMap<RowKey, Option<crate::injective::ChartCurve>>> =
        RefCell::new(std::collections::HashMap::new());
}

/// `RW_ROW=1`: a plane's image of an edge is derived once an ask.
pub(crate) fn plane_row(
    key: RowKey,
    f: impl FnOnce() -> Option<crate::injective::ChartCurve>,
) -> Option<crate::injective::ChartCurve> {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("RW_ROW").is_some())
        || OPEN.with(|o| o.borrow().is_empty())
    {
        return f();
    }
    if let Some(hit) = ROWS.with(|r| r.borrow().get(&key).cloned()) {
        return hit;
    }
    let made = f();
    ROWS.with(|r| r.borrow_mut().insert(key, made.clone()));
    made
}

/// `RW_SKIP=<d>`: past depth `d`, a pair at an odd depth is split without
/// asking its certificate.
pub(crate) fn skips(depth: u32) -> bool {
    static FROM: OnceLock<Option<u32>> = OnceLock::new();
    FROM.get_or_init(|| std::env::var("RW_SKIP").ok()?.parse().ok())
        .is_some_and(|d| depth >= d && depth % 2 == 1)
}

/// `RW_PRES=1` keeps each cell's presentation for the ask; `2` makes it
/// again beside the kept one and compares them.
pub(crate) fn keeps() -> u8 {
    static ON: OnceLock<u8> = OnceLock::new();
    if OPEN.with(|o| o.borrow().is_empty()) {
        return 0;
    }
    *ON.get_or_init(|| {
        std::env::var("RW_PRES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    })
}

/// One more of `name` in the open ask.
pub(crate) fn count(name: &'static str) {
    OPEN.with(|o| {
        if let Some(ask) = o.borrow_mut().last_mut() {
            ask.phases.entry(name).or_default().0 += 1;
        }
    });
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
    ROWS.with(|r| r.borrow_mut().clear());
    SEEN.with(|s| s.borrow_mut().clear());
    crate::injective::forget_kept();
    let id = ASKS.fetch_add(1, Ordering::Relaxed);
    if std::env::var_os("RW_WHO").is_some() {
        let who = std::backtrace::Backtrace::force_capture().to_string();
        let who: Vec<&str> = who
            .lines()
            .filter_map(|l| l.trim().split_once(": ").map(|(_, f)| f))
            .filter(|f| {
                (f.contains("topo::") || f.contains("sweep::") || f.contains("all::"))
                    && !f.contains("walk_trace")
                    && !f.contains("clearance")
                    && !f.contains("closure")
            })
            .take(14)
            .collect();
        put(&format!("WHO\t{id}\t{}", who.join(" < ")));
    }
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
    for (k, (n, ns)) in TRIES.with(|m| core::mem::take(&mut *m.borrow_mut())) {
        put(&format!("TRY\t{k}\t{n}\t{:.4}", ns as f64 / 1e9));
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
