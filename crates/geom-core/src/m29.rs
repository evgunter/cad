//! **M29 probe (reach-census lane; never merges)**: counts the crossings
//! of the lift doors (a value's bracket taken to plain `Interval`) inside
//! a drive's leaves and inside member rebuilds, by call site and by where
//! the lifted width came from, and the undecided reads by predicate and
//! scalar. Off unless the environment sets `M29`; it reads values and
//! records counts, and changes nothing any lane computes.
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::Location;
use std::sync::OnceLock;


/// Whether the probe is on (`M29` set in the environment).
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("M29").is_some())
}

/// The width classes of a crossing.
pub const POINT: usize = 0; // zero width
pub const ROUNDING: usize = 1; // width, expression reaches no wide parameter and no opaque
pub const PARAM: usize = 2; // width, expression reaches a parameter whose bracket has width
pub const OPAQUE: usize = 3; // width, expression reaches an opaque/hull/free/unknown node but no wide parameter
pub const NOEXPR: usize = 4; // width, the scalar carries no expression (already plain Interval)
pub const NOSESSION: usize = 5; // width, a Sym outside a readable session
pub const CLASSES: usize = 6;

/// What the thread is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Off,
    Leaf,
    Member,
}

#[derive(Default)]
pub struct Tally {
    pub crossings: HashMap<String, [u64; CLASSES]>,
    /// (predicate, scalar kind) -> undecided count; scalar kind "sym", "interval", "f64", other.
    pub undecided: HashMap<(&'static str, &'static str), u64>,
    pub invalid: HashMap<(&'static str, &'static str), u64>,
    /// The deciding node's first escalation's predicate, where the leaf
    /// did not settle on its log.
    pub first: Option<&'static str>,
    /// Member builds: per predicate, outcomes (negative, zero, positive, undecided).
    pub signs: HashMap<&'static str, [u64; 4]>,
    /// Bracket reads of a pair value (a `Sym`): per (reader file, kind) the count.
    pub pair_reads: HashMap<(String, &'static str), u64>,
    /// Distinct expression nodes whose bracket was read: pruning readers, the rest.
    pub pair_nodes_prune: std::collections::HashSet<u128>,
    pub pair_nodes_rest: std::collections::HashSet<u128>,
}

struct Ctx {
    mode: Mode,
    tags: Vec<&'static str>,
    tally: Tally,
    memo: HashMap<u64, usize>,
}

thread_local! {
    static CTX: RefCell<Ctx> = RefCell::new(Ctx {
        mode: Mode::Off,
        tags: Vec::new(),
        tally: Tally::default(),
        memo: HashMap::new(),
    });
}

/// Starts a tally in `mode`, dropping any earlier one.
pub fn begin(mode: Mode) {
    if !on() {
        return;
    }
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        c.mode = mode;
        c.tally = Tally::default();
        c.memo.clear();
    });
}

/// Ends the tally and hands it back.
pub fn end() -> Tally {
    if !on() {
        return Tally::default();
    }
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        c.mode = Mode::Off;
        c.memo.clear();
        core::mem::take(&mut c.tally)
    })
}

fn active() -> bool {
    on() && CTX.with(|c| c.try_borrow().map(|c| c.mode != Mode::Off).unwrap_or(false))
}

/// A site tag held while a statement lifts through a sealed lift or a
/// path passed as a function, whose own location is not the site's.
pub struct Scope(bool);

impl Drop for Scope {
    fn drop(&mut self) {
        if self.0 {
            CTX.with(|c| {
                c.borrow_mut().tags.pop();
            });
        }
    }
}

/// Tags the crossings made while the guard lives with `site`.
pub fn scope(site: &'static str) -> Scope {
    if !on() {
        return Scope(false);
    }
    CTX.with(|c| c.borrow_mut().tags.push(site));
    Scope(true)
}

fn site_of(loc: &'static Location<'static>) -> String {
    let file = loc.file();
    let indirect = file.ends_with("geom-core/src/lift.rs")
        || (file.ends_with("geom-core/src/interval.rs"));
    if indirect
        && let Some(tag) = CTX.with(|c| c.borrow().tags.last().copied())
    {
        return tag.to_string();
    }
    let short = file.split("crates/").last().unwrap_or(file);
    format!("{short}:{}", loc.line())
}

/// The class of a value of width `width` whose expression classifies as
/// `expr` (`None`: the scalar carries none).
fn class(width: f64, expr: Option<usize>) -> usize {
    if !(width > 0.0) {
        // NaN (poison) and zero width alike: not a width from anything.
        return POINT;
    }
    expr.unwrap_or(NOEXPR)
}

/// Records one crossing of a lift door at `loc`.
pub fn cross<T: crate::real::Bounds>(loc: &'static Location<'static>, x: T) {
    if !active() {
        return;
    }
    let width = crate::real::Bounds::hi(x) - crate::real::Bounds::lo(x);
    let expr = if width > 0.0 {
        x.expression().map(crate::real::Expression::m29_class)
    } else {
        None
    };
    let k = class(width, expr);
    let site = site_of(loc);
    if let Some(id) = x.expression().and_then(crate::real::Expression::m29_node) {
        pair_lift(&site, id);
    }
    CTX.with(|c| {
        c.borrow_mut().tally.crossings.entry(site).or_insert([0; CLASSES])[k] += 1;
    });
}

/// Records one crossing at a named site, of a plain interval's ends (no
/// expression in reach).
pub fn cross_bracket(site: &'static str, lo: f64, hi: f64) {
    if !active() {
        return;
    }
    let k = class(hi - lo, None);
    CTX.with(|c| {
        c.borrow_mut()
            .tally
            .crossings
            .entry(site.to_string())
            .or_insert([0; CLASSES])[k] += 1;
    });
}

/// Records one crossing at a named site, of a scalar (its expression read).
pub fn cross_named<T: crate::real::Bounds>(site: &'static str, x: T) {
    if !active() {
        return;
    }
    let width = crate::real::Bounds::hi(x) - crate::real::Bounds::lo(x);
    let expr = if width > 0.0 {
        x.expression().map(crate::real::Expression::m29_class)
    } else {
        None
    };
    let k = class(width, expr);
    CTX.with(|c| {
        c.borrow_mut()
            .tally
            .crossings
            .entry(site.to_string())
            .or_insert([0; CLASSES])[k] += 1;
    });
}

/// The memo the expression classifier keeps for one tally.
pub(crate) fn memo_get(id: u64) -> Option<usize> {
    CTX.with(|c| c.try_borrow().ok().and_then(|c| c.memo.get(&id).copied()))
}

pub(crate) fn memo_put(id: u64, k: usize) {
    CTX.with(|c| {
        if let Ok(mut c) = c.try_borrow_mut() {
            c.memo.insert(id, k);
        }
    });
}

/// Records an undecided (or invalid) read of predicate `name` at scalar `T`.
pub fn undecided<T>(name: &'static str, invalid: bool) {
    if !active() {
        return;
    }
    let t = core::any::type_name::<T>();
    let kind = if t.contains("Sym<") {
        "sym"
    } else if t.contains("Dual<") {
        "dual"
    } else if t.contains("Interval") {
        "interval"
    } else if t == "f64" {
        "f64"
    } else {
        "other"
    };
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        let map = if invalid {
            &mut c.tally.invalid
        } else {
            &mut c.tally.undecided
        };
        *map.entry((name, kind)).or_insert(0) += 1;
    });
}

/// Appends one line to the file `M29_OUT` names (stderr where unset).
pub fn emit(line: &str) {
    use std::io::Write as _;
    static OUT: OnceLock<std::sync::Mutex<Option<std::fs::File>>> = OnceLock::new();
    let out = OUT.get_or_init(|| {
        std::sync::Mutex::new(std::env::var_os("M29_OUT").and_then(|p| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
                .ok()
        }))
    });
    let mut g = out.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match g.as_mut() {
        Some(f) => {
            let _ = writeln!(f, "{line}");
        }
        None => eprintln!("{line}"),
    }
}

/// A tally rendered as `site=c0/c1/.../c5;...` and `pred@kind=n;...`.
pub fn render(t: &Tally) -> (String, String, String) {
    let mut cs: Vec<_> = t.crossings.iter().collect();
    cs.sort();
    let c = cs
        .iter()
        .map(|(s, v)| format!("{s}={}", v.map(|x| x.to_string()).join("/")))
        .collect::<Vec<_>>()
        .join(";");
    let r = |m: &HashMap<(&'static str, &'static str), u64>| {
        let mut v: Vec<_> = m.iter().collect();
        v.sort();
        v.iter()
            .map(|((n, k), c)| format!("{n}@{k}={c}"))
            .collect::<Vec<_>>()
            .join(";")
    };
    (c, r(&t.undecided), r(&t.invalid))
}

/// Notes the predicate of the escalation that decides the leaf.
pub fn note_first(name: Option<&'static str>) {
    if !active() {
        return;
    }
    CTX.with(|c| c.borrow_mut().tally.first = Some(name.unwrap_or("<unnamed>")));
}

/// Notes one decided outcome of `name` in a member build
/// (0 negative, 1 zero, 2 positive, 3 undecided).
pub fn outcome(name: &'static str, k: usize) {
    if !active() {
        return;
    }
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        if c.mode == Mode::Member {
            c.tally.signs.entry(name).or_insert([0; 4])[k] += 1;
        }
    });
}

fn prune_reader(file: &str) -> bool {
    file.contains("crates/bvh/")
        || file.ends_with("topo/src/boxes.rs")
        || file.contains("topo/src/boxes/")
        || file.ends_with("geom/src/curves/boxes.rs")
        || file.contains("separation")
        || file.ends_with("aabb.rs")
}

/// Notes one bracket read of a pair value whose node is `node`.
pub fn pair_read(loc: &'static Location<'static>, node: u128, kind: &'static str) {
    if !active() {
        return;
    }
    let file = loc.file();
    if file.ends_with("geom-core/src/m29.rs")
        || file.ends_with("geom-core/src/interval.rs")
        || file.ends_with("geom-core/src/lift.rs")
        || file.ends_with("geom-core/src/sym.rs")
    {
        return;
    }
    let short = file.split("crates/").last().unwrap_or(file).to_string();
    let prune = prune_reader(file);
    CTX.with(|c| {
        let Ok(mut c) = c.try_borrow_mut() else { return };
        *c.tally.pair_reads.entry((short, kind)).or_insert(0) += 1;
        if prune {
            c.tally.pair_nodes_prune.insert(node);
        } else {
            c.tally.pair_nodes_rest.insert(node);
        }
    });
}

/// Notes a lift crossing of a pair value (counted with the bracket reads).
pub(crate) fn pair_lift(site: &str, node: u128) {
    CTX.with(|c| {
        let Ok(mut c) = c.try_borrow_mut() else { return };
        *c.tally.pair_reads.entry((site.to_string(), "lift")).or_insert(0) += 1;
        c.tally.pair_nodes_rest.insert(node);
    });
}

/// The pair-read summary: per kind total, distinct nodes (prune/rest), top files.
pub fn render_pairs(t: &Tally) -> String {
    let mut by_kind: HashMap<&str, u64> = HashMap::new();
    let mut prune_n = 0u64;
    let mut by_file: HashMap<&str, u64> = HashMap::new();
    for ((f, k), n) in &t.pair_reads {
        *by_kind.entry(k).or_insert(0) += n;
        *by_file.entry(f.split(':').next().unwrap_or(f)).or_insert(0) += n;
        if prune_reader(f) {
            prune_n += n;
        }
    }
    let mut kinds: Vec<_> = by_kind.into_iter().collect();
    kinds.sort();
    let mut files: Vec<_> = by_file.into_iter().collect();
    files.sort_by(|a, b| b.1.cmp(&a.1));
    format!(
        "{}|prune_reads={prune_n}|nodes_prune={}|nodes_rest={}|files={}",
        kinds.iter().map(|(k, n)| format!("{k}={n}")).collect::<Vec<_>>().join(","),
        t.pair_nodes_prune.len(),
        t.pair_nodes_rest.len(),
        files.iter().take(40).map(|(f, n)| format!("{f}={n}")).collect::<Vec<_>>().join(",")
    )
}

/// The member outcome summary.
pub fn render_signs(t: &Tally) -> String {
    let mut v: Vec<_> = t.signs.iter().collect();
    v.sort();
    v.iter()
        .map(|(n, s)| format!("{n}={}", s.map(|x| x.to_string()).join("/")))
        .collect::<Vec<_>>()
        .join(";")
}
