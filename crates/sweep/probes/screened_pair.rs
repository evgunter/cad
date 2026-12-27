//! Reviewer probe for PR 11247: whole Booleans of revolved and extruded
//! bodies, one number boxed, their records and refusals against their
//! members', with the separating test as a screen and as main has it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use geom_core::k_stats::{Bracket, Role};
use geom_core::sym::with_session_rules;
use geom_core::{
    Bounds, Decide, Interval, ParamSymbol, Point2, RigidMotion, Sym, SymBudget, SymRules, Tol, Vec3,
};
use sweep::test_support::{corners, prism_at, try_revolved_about_y_at};
use topo::screen_probe as probe;
use topo::{AtRestPolicy, FinishedBody, Isometry};

type S = Sym<Interval>;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() % of.len() as u64) as usize]
    }
    fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
}

/// A revolved profile: from the axis at its base height, `(rise, radius,
/// bulge)` by turns, back to the axis.
#[derive(Clone, Debug)]
struct Turned {
    steps: Vec<(f64, f64, f64)>,
}

#[derive(Clone, Debug)]
enum Other {
    /// Turned about the same axis, its base at the first body's vertex
    /// `at`, `up` above it.
    Coaxial { with: Turned, at: usize, up: f64 },
    /// The same, moved by `(x, z)` aside.
    Aside { with: Turned, at: usize, up: f64, by: (f64, f64) },
    /// A prism over `verts`, from `z0`, `h` high.
    Prism { verts: Vec<(f64, f64)>, z0: f64, h: f64, y_at: usize },
}

#[derive(Clone, Debug)]
struct Case {
    a: Turned,
    b: Other,
    /// Which rise of `a` is boxed.
    boxed: usize,
    half: f64,
    op: u8,
    rods: Option<Rods>,
}

/// Two rods along `z`, each of `n` equal arcs, the second's axis `by` from the
/// first's; `boxed` says which of its numbers is: 0 `by.0`, 1 `z0`, 2 `h`.
#[derive(Clone, Debug)]
struct Rods {
    n: [usize; 2],
    first: [f64; 2],
    radius: f64,
    by: (f64, f64),
    z0: f64,
    h: f64,
    boxed: u8,
}

/// [`Case::boxed`] where the second body slides along the axis.
const MOVED: usize = 99;

impl Case {
    fn mid(&self) -> f64 {
        match &self.rods {
            Some(r) => [r.by.0, r.z0, r.h][r.boxed as usize],
            None if self.boxed == MOVED => 0.0,
            None => self.a.steps[self.boxed].0,
        }
    }
    fn of_rods(rods: Rods, half: f64, op: u8) -> Self {
        let none = Turned { steps: vec![] };
        Self { a: none.clone(), b: Other::Coaxial { with: none, at: 0, up: 0.0 }, boxed: 0, half, op, rods: Some(rods) }
    }
}

fn rods<T: Take>(r: &Rods, v: T, tol: Tol) -> Option<(Arc<T::Finished>, Arc<T::Finished>)> {
    let k = T::from_f64;
    let of = |i: u8, x: f64| if r.boxed == i { v } else { k(x) };
    let rod = |n: usize, first: f64, radius: f64, by: (T, T), z0: T, h: T| {
        let turn = core::f64::consts::TAU / n as f64;
        let at = |i: usize| (first + turn * i as f64).sin_cos();
        let verts = (0..n)
            .map(|i| {
                let (s, c) = at(i);
                (Point2::new(by.0 + k(radius * c), by.1 + k(radius * s)), k((turn / 4.0).tan()))
            })
            .collect();
        taken::<T>(prism_at(verts, z0, h, tol), tol)
    };
    let a = rod(r.n[0], r.first[0], 1.0, (k(0.0), k(0.0)), k(0.0), k(1.0))?;
    let b = rod(r.n[1], r.first[1], r.radius, (of(0, r.by.0), k(r.by.1)), of(1, r.z0), of(2, r.h))?;
    Some((a, b))
}

fn turned<T: Take>(
    of: &Turned,
    base: T,
    boxed: Option<(usize, T)>,
    tol: Tol,
) -> Option<(Arc<T::Finished>, Vec<T>)> {
    let k = T::from_f64;
    let mut y = base;
    let mut heights = vec![y];
    let mut verts = Vec::new();
    for (i, &(rise, r, bulge)) in of.steps.iter().enumerate() {
        y = y + match boxed {
            Some((at, v)) if at == i => v,
            _ => k(rise),
        };
        heights.push(y);
        verts.push((Point2::new(k(r), y), k(bulge)));
    }
    let body = try_revolved_about_y_at(verts, sweep::Revolution::Full, tol)
        .map_err(|e| if std::env::var("RSP_WHY").is_ok() {
            println!("  no operand: {}", format!("{e:?}").chars().take(400).collect::<String>());
        })
        .ok()?;
    Some((taken::<T>(body, tol)?, heights))
}

trait Take: Decide + AtRestPolicy + Bounds {}
impl Take for f64 {}
impl Take for S {}

fn taken<T: Take>(body: topo::Body<T>, tol: Tol) -> Option<Arc<T::Finished>> {
    let why = |e: &dyn core::fmt::Debug| {
        if std::env::var("RSP_WHY").is_ok() {
            println!("  no operand: {}", format!("{e:?}").chars().take(300).collect::<String>());
        }
    };
    let leaf = T::leaf(topo::Built::of(body), tol).map_err(|e| why(&e)).ok()?;
    topo::take::<T>(&Arc::new(leaf), tol).map_err(|e| why(&e)).ok()
}

fn moved<T: Take>(body: &T::Finished, by: Vec3<T>, tol: Tol) -> Option<Arc<T::Finished>> {
    let by = RigidMotion::translation(by).ok()?;
    FinishedBody::moved_by(body, &Isometry::Proper(by), tol).ok().map(Arc::new)
}

#[derive(Clone, Debug, PartialEq)]
struct Record {
    rows: Vec<String>,
    open: BTreeMap<String, usize>,
    /// The first undecided reading, which is the one the drive goes by
    /// (`editor_core::drive`'s `log_read`), and whether it is a sliver.
    first: Option<(String, bool)>,
    outcome: String,
    screens: Vec<probe::Row>,
}

impl Record {
    fn same(&self, o: &Self) -> bool {
        self.rows == o.rows
    }
}

fn run<T: Take>(case: &Case, v: T, main: bool) -> Option<Record> {
    let tol = Tol::witness();
    let k = T::from_f64;
    if let Some(r) = &case.rods {
        let (a, b) = rods(r, v, tol)?;
        return Some(recorded::<T>(&a, &b, case.op, main));
    }
    let (a, heights) = turned(&case.a, k(0.0), Some((case.boxed, v)), tol)?;
    let b = match &case.b {
        Other::Coaxial { with, at, up } => turned(with, heights[*at] + k(*up), None, tol)?.0,
        Other::Aside { with, at, up, by } => {
            let b = turned(with, heights[*at] + k(*up), None, tol)?.0;
            moved::<T>(&b, Vec3::new(k(by.0), k(0.0), k(by.1)), tol)?
        }
        Other::Prism { verts, z0, h, y_at } => {
            let base = heights[*y_at];
            let verts = corners::<T>(verts)
                .into_iter()
                .map(|(p, b)| (Point2::new(p.x, p.y + base), b))
                .collect();
            taken::<T>(prism_at(verts, k(*z0), k(*h), tol), tol)?
        }
    };
    let b = if case.boxed == MOVED { moved::<T>(&b, Vec3::new(k(0.0), v, k(0.0)), tol)? } else { b };
    Some(recorded::<T>(&a, &b, case.op, main))
}

fn recorded<T: Take>(a: &T::Finished, b: &T::Finished, op: u8, main: bool) -> Record {
    let tol = Tol::witness();
    probe::start(main);
    let bracket = Bracket::open();
    let built = match op {
        0 => topo::union(a, b, tol),
        1 => topo::subtract(a, b, tol),
        _ => topo::intersect(a, b, tol),
    };
    let record = bracket.finish();
    let screens = probe::finish();
    let outcome = match &built {
        Ok(topo::BooleanResult::Body(b)) => format!(
            "body {}f {}e {}v",
            b.body.faces().count(),
            b.body.edges().count(),
            b.body.vertices().count()
        ),
        Ok(_) => "no body".into(),
        Err(e) => {
            let text = format!("{e:?}");
            text.chars().take_while(|c| c.is_alphanumeric()).collect()
        }
    };
    let mut open = BTreeMap::new();
    for e in &record.escalations {
        *open.entry(e.predicate().to_string()).or_default() += 1;
    }
    let first = record.escalations.first().map(|e| {
        if std::env::var("RSP_WHY").is_ok() {
            println!("   first open: {:?}", e.source);
        }
        (e.predicate().to_string(), topo::clearance::sliver(&e.source).is_some())
    });
    let mut rows = Vec::new();
    let mut marks = record.marks.iter().filter(|m| m.candidate().is_some()).peekable();
    for (i, v) in record.verdicts.iter().enumerate() {
        while let Some(m) = marks.next_if(|m| m.before <= i) {
            rows.push(format!("{:?} {:?}", m.site, m.item));
        }
        if v.role == Role::Choice {
            rows.push(format!("{} {:?}", v.predicate, v.sign));
        }
    }
    rows.extend(marks.map(|m| format!("{:?} {:?}", m.site, m.item)));
    Record { rows, open, first, outcome, screens }
}

fn over(case: &Case, main: bool) -> Option<Record> {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let mid = case.mid();
    let (lo, hi) = (mid - case.half, mid + case.half);
    with_session_rules(budget, SymRules::shipped(), || {
        let v = Sym::param_over(ParamSymbol::new(0xd1), Interval::from_bounds(lo, hi), lo, hi);
        run::<S>(case, v, main)
    })
    .0
}

fn profile(r: &mut Rng) -> Turned {
    let n = 2 + (r.next() % 2) as usize;
    let mut steps = vec![(0.0, 0.0, 0.0)];
    let mut last = 0.0;
    let level = r.chance(0.35);
    for i in 0..n {
        let radius = if last > 0.0 && r.chance(0.5) { last } else { r.pick(&[1.0, 1.0, 0.8, 0.5]) };
        let rise = if i == 0 && level { 0.0 } else { r.pick(&[0.1, 0.2, 0.4, 0.7, 1.0]) };
        let bulge = if r.chance(0.12) { r.range(-0.2, 0.2) } else { 0.0 };
        steps.push((rise, radius, bulge));
        last = radius;
    }
    let flat = r.chance(0.35);
    steps.push((if flat { 0.0 } else { r.pick(&[0.3, 0.5]) }, 0.0, 0.0));
    Turned { steps }
}

fn case(seed: u64) -> Case {
    let r = &mut Rng(seed);
    let a = profile(r);
    let at = 1 + (r.next() % (a.steps.len() as u64 - 2)) as usize + 1;
    let kind = r.next() % 10;
    let mut with = profile(r);
    let b = if kind < 6 {
        // On the vertex `at`'s rim: the first ring at its radius.
        let rim = a.steps[at - 1].1;
        with.steps[1].1 = if rim > 0.0 { rim } else { 1.0 };
        let sink = -r.pick(&[0.0, 0.3, 0.5]);
        with.steps[1].0 = -sink;
        let up = if r.chance(0.85) { sink } else { sink + r.range(-0.2, 0.2) };
        Other::Coaxial { with, at, up }
    } else if kind < 8 {
        let by = (r.range(0.3, 1.9), if r.chance(0.5) { 0.0 } else { r.range(-0.4, 0.4) });
        let up = if r.chance(0.5) { 0.0 } else { r.range(-0.3, 0.3) };
        Other::Aside { with, at, up, by }
    } else {
        let (x0, y0) = (r.range(-1.3, 0.9), r.pick(&[0.0, -0.3, 0.13]));
        let (w, d) = (r.range(0.3, 2.0), r.range(0.3, 1.2));
        let s = if r.chance(0.5) { 0.0 } else { r.range(-0.3, 0.3) };
        let verts = vec![(x0, y0), (x0 + w, y0 + s), (x0 + w - s, y0 + s + d), (x0 - s, y0 + d)];
        Other::Prism { verts, z0: r.range(-1.5, 0.5), h: r.range(0.4, 2.0), y_at: at }
    };
    // A rise that is not zero.
    let long: Vec<usize> = (0..a.steps.len()).filter(|&i| a.steps[i].0 > 0.0).collect();
    let slides = r.chance(0.5);
    let boxed = if slides { MOVED } else { r.pick(&long) };
    let most = if slides { 0.3 } else { 0.6 * a.steps[boxed].0 };
    let half = most * 10f64.powf(-r.range(0.0, 5.0));
    Case { a, b, boxed, half, op: (r.next() % 3) as u8, rods: None }
}

fn two_rods(r: &mut Rng) -> Case {
    let radius = r.pick(&[1.0, 1.0, 1.0, 0.7]);
    let first = r.range(0.0, 6.28);
    let rods = Rods {
        n: [r.pick(&[2, 3, 3, 4]), r.pick(&[2, 3, 3, 4])],
        first: [first, if r.chance(0.4) { first } else { r.range(0.0, 6.28) }],
        radius,
        by: (r.range(0.1, 1.9), if r.chance(0.5) { 0.0 } else { r.range(-0.5, 0.5) }),
        z0: r.pick(&[0.0, 0.0, 0.3, -0.4]),
        h: r.pick(&[1.0, 1.0, 0.4, 1.7]),
        boxed: r.pick(&[0, 0, 1, 2]),
    };
    let half = 0.3 * 10f64.powf(-r.range(0.0, 5.0));
    Case::of_rods(rods, half, (r.next() % 3) as u8)
}

/// What a leaf's drive makes of it.
fn verdict(leaf: &Record, witness: &Record) -> &'static str {
    let refused = !leaf.outcome.contains("body");
    if leaf.first.as_ref().is_some_and(|(_, sliver)| *sliver) {
        "REFUSED (sliver)"
    } else if !leaf.open.is_empty() {
        "split"
    } else if refused {
        "split (failed)"
    } else if leaf.rows.iter().any(|r| r.contains("Unread")) {
        "split (unread)"
    } else if leaf.same(witness) {
        "certified"
    } else {
        "REFUSED"
    }
}

#[derive(Default)]
struct Tally(BTreeMap<String, usize>);
impl Tally {
    fn add(&mut self, k: impl Into<String>) {
        *self.0.entry(k.into()).or_default() += 1;
    }
}

fn one(seed: u64, tally: &mut Tally, loud: bool) {
    let rods = std::env::var("RSP_RODS").is_ok();
    if loud { println!("seed {seed}"); }
    let c = if rods { two_rods(&mut Rng(seed)) } else { case(seed) };
    examine(&c, seed, tally, loud);
}

fn examine(c: &Case, seed: u64, tally: &mut Tally, loud: bool) {
    let mid = c.mid();
    let Some(witness) = run::<f64>(c, mid, false) else {
        return tally.add("no operands");
    };
    let was = run::<f64>(c, mid, true).unwrap();
    // Claim 7: at f64 main's record loses its `Apart` rows and no other.
    let less: Vec<_> = was.rows.iter().filter(|r| !r.contains("SeparatingRead::Apart")).collect();
    let now: Vec<_> = witness.rows.iter().filter(|r| !r.contains("SeparatingRead::Apart")).collect();
    let apart = |r: &Record| r.rows.iter().filter(|r| r.contains("SeparatingRead::Apart")).count();
    if less != now || was.outcome != witness.outcome || was.open != witness.open {
        tally.add("F64 MOVED");
        let at = less.iter().zip(&now).position(|(a, b)| a != b).unwrap_or(less.len().min(now.len()));
        let near = |r: &[&String]| format!("{:?}", &r[at.saturating_sub(1)..(at + 3).min(r.len())]);
        println!("seed {seed}: f64 moved {} -> {}; open {:?} -> {:?}; rows {} -> {}, part at {at}: {} -> {}\n   screens {:?}", was.outcome, witness.outcome, was.open, witness.open, less.len(), now.len(), near(&less), near(&now), witness.screens.iter().filter(|s| s.open).collect::<Vec<_>>());
    }
    if apart(&was) > apart(&witness) {
        tally.add("f64 loses Apart rows");
    }
    tally.add(format!("f64 {}", if witness.outcome.contains("body") { "builds" } else { "refuses" }));
    if !witness.outcome.contains("body") {
        return;
    }
    let quiet = |main| std::panic::catch_unwind(|| over(c, main));
    let (head, old) = match (quiet(false), quiet(true)) {
        (Ok(head), Ok(old)) => (head, old),
        (head, old) => {
            println!("seed {seed}: panics, head {} main {}\n  {c:?}", head.is_err(), old.is_err());
            return tally.add(format!("box panics: head {} main {}", head.is_err(), old.is_err()));
        }
    };
    let (Some(head), Some(old)) = (head, old) else {
        return tally.add("no boxed operands");
    };
    let main_witness = Record { rows: was.rows.clone(), ..was.clone() };
    let (h, m) = (verdict(&head, &witness), verdict(&old, &main_witness));
    tally.add(format!("main {m} / head {h}"));
    if head.outcome != old.outcome {
        tally.add("BOX OUTCOME MOVED");
    }
    // The pairs whose undecided test the head dropped.
    let dropped: Vec<_> = head.screens.iter().filter(|s| s.open && !s.kept).collect();
    let members: Vec<(f64, Record)> = [-1.0, -0.62, 0.31, 1.0]
        .iter()
        .filter_map(|u| run::<f64>(c, mid + u * c.half, false).map(|r| (*u, r)))
        .collect();
    for d in &dropped {
        tally.add(format!("dropped: {}{}", d.answer, if d.off_face { " OFF FACE" } else { "" }));
    }
    let mut odd = Vec::new();
    if h == "certified" {
        for (u, r) in &members {
            if !r.same(&witness) || r.outcome != witness.outcome {
                odd.push(format!("CERTIFIED OVER A MEMBER THAT DIFFERS at {u}"));
            }
        }
    }
    if h.starts_with("REFUSED") && m != h {
        odd.push(format!("HEAD REFUSES WHERE MAIN IS {m}"));
    }
    if h == "REFUSED" && members.iter().all(|(_, r)| r.same(&witness)) {
        odd.push("REFUSED THOUGH EVERY MEMBER READS ALIKE".into());
    }
    for o in &odd {
        tally.add(o.clone());
    }
    if loud || !odd.is_empty() {
        println!("seed {seed}: {odd:?} main {m} head {h}\n  {c:?}\n  {} head open {:?}\n  main open {:?}\n  first {:?} / main {:?}\n  dropped {dropped:?}", head.outcome, head.open, old.open, head.first, old.first);
        let differ = head.rows.iter().zip(&witness.rows).position(|(a, b)| a != b);
        let at = differ.unwrap_or(head.rows.len().min(witness.rows.len()));
        let near = |r: &Record| r.rows[at.saturating_sub(1)..(at + 3).min(r.rows.len())].to_vec();
        println!("  rows {} / {} part at {at}: box {:?}\n   witness {:?}", head.rows.len(), witness.rows.len(), near(&head), near(&witness));
    }
}

/// A block slid by `v` along a rod with cone ends: its near edge stands in band
/// outside the rod's wall, from `y = 2.55 + v` on, and the wall ends at 2.5.
fn beside_a_rod<T: Take>(v: T, main: bool, below: bool) -> Record {
    let tol = Tol::witness();
    let k = T::from_f64;
    let rod = Turned { steps: vec![(0.0, 0.0, 0.0), (0.5, 1.0, 0.0), (2.0, 1.0, 0.0), (0.5, 0.0, 0.0)] };
    let rod = turned(&rod, k(0.0), None, tol).expect("the rod").0;
    let band = geom_core::Band::linear(tol).unwrap();
    let off = 1.0 + 0.5 * (band.zero() + band.escalate());
    let near = off * core::f64::consts::FRAC_1_SQRT_2;
    let (lo, hi) = if below { (-0.7, 0.45) } else { (2.55, 3.5) };
    let verts = [(near, lo), (near + 1.0, lo), (near + 1.0, hi), (near, hi)];
    let block = prism_at(corners::<T>(&verts), k(near), k(1.0), tol);
    let block = taken::<T>(block, tol).expect("the block");
    let block = moved::<T>(&block, Vec3::new(k(0.0), v, k(0.0)), tol).expect("it moves");
    recorded::<T>(&block, &rod, 0, main)
}

/// **What a leaf's drive goes by is the first undecided reading**: over
/// lengths most of which part the two, the test's own, which a smaller box
/// decides. Red where the pair's own sliver is put ahead of it: the leaf is
/// refused whole, and the lengths that certify with it.
#[test]
fn a_kept_test_speaks_before_the_pair_it_stands_in_front_of() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    // The drive's loop: a leaf is certified, refused, or cut in two.
    fn drive(lo: f64, hi: f64, deep: u32, leaf: &dyn Fn(f64, f64) -> &'static str, at: &mut Vec<(f64, f64, &'static str)>) {
        let v = leaf(lo, hi);
        if v.starts_with("split") && deep > 0 {
            let mid = 0.5 * (lo + hi);
            drive(lo, mid, deep - 1, leaf, at);
            drive(mid, hi, deep - 1, leaf, at);
        } else {
            at.push((lo, hi, v));
        }
    }
    let certified = [true, false].map(|main| {
        let witness = beside_a_rod::<f64>(0.0, main, true);
        assert!(witness.outcome.contains("body") && witness.open.is_empty(), "{witness:?}");
        let leaf = |lo: f64, hi: f64| {
            let leaf = with_session_rules(budget, SymRules::shipped(), || {
                let v = Sym::param_over(ParamSymbol::new(0xd1), Interval::from_bounds(lo, hi), lo, hi);
                beside_a_rod::<S>(v, main, true)
            }).0;
            println!("  main {main} [{lo}, {hi}]: first {:?} -> {}", leaf.first, verdict(&leaf, &witness));
            verdict(&leaf, &witness)
        };
        let mut leaves = Vec::new();
        drive(-0.08, 0.08, 6, &leaf, &mut leaves);
        let of = |v: &str| leaves.iter().filter(|l| l.2 == v).map(|l| (l.1 - l.0) / 0.16).sum::<f64>();
        println!("main {main}: certified {} refused as sliver {} parted/flipped {} left {}", of("certified"), of("REFUSED (sliver)"), of("REFUSED"), of("split"));
        of("certified")
    });
    assert!(certified[1] >= certified[0], "certified of the box, main and head: {certified:?}");
}

/// A round with a notch `g` radians wide, so two walls on one
/// cylinder, and a wedge standing on its top, one edge going up from the
/// notch's far corner: on the near wall's carrier, and off that wall at every
/// member, since the two are turned together. The union.
fn past_a_notch<T: Take>(turn: T, fine: bool, main: bool) -> Record {
    let tol = Tol::witness();
    let k = T::from_f64;
    let r = k(1.0);
    // Points on one circle at every `r`, exactly: whole numbers over a power of
    // two.
    let (unit, radius, [first, near, far, last]) = if fine {
        (32768.0, 32045.0, [(24124.0, -21093.0), (24205.0, 21000.0), (24124.0, 21093.0), (-11475.0, 29920.0)])
    } else {
        (1024.0, 1105.0, [(943.0, -576.0), (952.0, 561.0), (943.0, 576.0), (-425.0, 1020.0)])
    };
    let on = |(x, y): (f64, f64), by: f64| Point2::new(r * k(by * x / unit), r * k(by * y / unit));
    let az = |(x, y): (f64, f64)| y.atan2(x);
    let line = profile::Segment::Line;
    let arc = |a, b| {
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(k(0.0), k(0.0)),
            radius: r * k(radius / unit),
            sweep: k(az(b) - az(a)),
        })
    };
    let round = profile::RawLoop::new([
        (on(first, 1.0), arc(first, near)),
        (on(near, 1.0), line),
        (on(near, 0.75), line),
        (on(far, 0.75), line),
        (on(far, 1.0), arc(far, last)),
        (on(last, 1.0), line),
        (on((-300.0, -100.0), 1.0 / 32.0), line),
    ]);
    let wedge = vec![(on(far, 1.0), k(0.0)), (on(last, 0.75), k(0.0)), (on(last, 0.25), k(0.0))];
    let round = sweep::test_support::extruded(profile::SketchPlane::<T>::xy(), vec![round], k(1.0), tol);
    let round = taken::<T>(round, tol).expect("the round");
    let wedge = taken::<T>(prism_at(wedge, k(1.0), k(1.0), tol), tol).expect("the wedge");
    // Both turned alike, so nothing between them moves.
    let turn = RigidMotion::rotation(geom_core::UnitVec3::exact_z(), turn).expect("a turn");
    let turned = |body: &T::Finished| {
        FinishedBody::moved_by(body, &Isometry::Proper(turn), tol).ok().expect("it turns")
    };
    recorded::<T>(&turned(&round), &turned(&wedge), 0, main)
}

/// The same with every side of the round curved, so that no normal parts the
/// wedge's edge from the near wall and the axis between the two anchors is
/// asked, and `deep` how far down the round runs.
fn past_a_curved_notch<T: Take>(deep: T, g: f64, op: u8, main: bool) -> Record {
    let tol = Tol::witness();
    let k = T::from_f64;
    let deg = core::f64::consts::PI / 180.0;
    let at = |r: f64, az: f64| (r * az.cos(), r * az.sin());
    let (first, near, far, last) = (-40.0 * deg, 36.0 * deg, 36.0 * deg + g, 120.0 * deg);
    let v = |(x, y): (f64, f64), bulge: f64| (Point2::new(k(x), k(y)), k(bulge));
    let turn = |a: f64, b: f64| ((b - a) / 4.0).tan();
    let round = vec![
        v(at(1.0, first), turn(first, near)),
        v(at(1.0, near), 0.05),
        v(at(0.7, 50.0 * deg), -0.05),
        v(at(1.0, far), turn(far, last)),
        v(at(1.0, last), -0.1),
    ];
    let corner = at(1.0, far);
    let from = |az: f64| (corner.0 + 0.4 * (az * deg).cos(), corner.1 + 0.4 * (az * deg).sin());
    let wedge = vec![v(corner, 0.0), v(from(255.0), 0.1), v(from(300.0), 0.0)];
    let round = taken::<T>(prism_at(round, k(1.0) - deep, deep, tol), tol).expect("the round");
    let wedge = taken::<T>(prism_at(wedge, k(1.0), k(1.0), tol), tol).expect("the wedge");
    recorded::<T>(&round, &wedge, op, main)
}

#[test]
fn an_edge_past_a_curved_notch() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let mut bad = Vec::new();
    probe::read_behind(true);
    let leaf = |g: f64, half: f64, main: bool| {
        std::panic::catch_unwind(|| with_session_rules(budget, SymRules::shipped(), || {
            let (lo, hi) = (1.0 - half, 1.0 + half);
            let v = Sym::param_over(ParamSymbol::new(0xd1), Interval::from_bounds(lo, hi), lo, hi);
            past_a_curved_notch::<S>(v, g, 0, main)
        }).0).ok()
    };
    let cases: Vec<(f64, f64)> = [0.003, 1e-3, 1e-4].iter().flat_map(|&g| [0.2, 0.1, 0.03, 0.01].map(|h| (g, h))).collect();
    let next = AtomicU64::new(0);
    let found = std::sync::Mutex::new(&mut bad);
    std::thread::scope(|s| for _ in 0..4 {
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || while let Some(&(g, half)) = cases.get(next.fetch_add(1, Ordering::Relaxed) as usize) {
            let Some(head) = leaf(g, half, false) else { println!("notch {g} half {half}: panics"); continue };
            let off: Vec<_> = head.screens.iter().filter(|s| s.off_face).collect();
            println!("notch {g} half {half}: {} open {:?} off {off:?}", head.outcome, head.open);
            if off.iter().any(|s| s.open && !s.kept) {
                let witness = past_a_curved_notch::<f64>(1.0, g, 0, false);
                let members = [-1.0, -0.5, 0.5, 1.0].map(|u| past_a_curved_notch::<f64>(1.0 + u * half, g, 0, false));
                let named = |r: &Record| r.rows.iter().filter(|r| r.contains("edge_faces") && r.contains("Named")).cloned().collect::<Vec<_>>();
                let (here, there) = (named(&head), named(&witness));
                let more: Vec<_> = here.iter().filter(|r| !there.contains(r)).collect();
                println!("  the box names {} pairs, its witness {}; only the box: {more:?}; members as the witness {}", here.len(), there.len(), members.iter().all(|m| named(m) == there));
                found.lock().unwrap().push((g, half, verdict(&head, &witness)));
            }
        }).unwrap();
    });
    assert!(bad.is_empty(), "{bad:?}");
}

/// **An edge whose end is a vertex of the next wall is no answer about this
/// one.** Red where the box, which cannot show the two apart, reads the pair as
/// standing and leaves nothing open: no member's does.
#[test]
fn an_edge_that_ends_past_a_notch_leaves_the_near_walls_gap_open() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let mut bad = Vec::new();
    for (g, fine) in [(0.0158, false), (0.00385, true)] {
        let witness = [true, false].map(|main| past_a_notch::<f64>(0.0, fine, main));
        println!("== notch {g}: witness {} open {:?} screens {:?}", witness[1].outcome, witness[1].open, witness[1].screens);
        for wide in [0.1, 0.5, 2.0] {
            let half = g * wide;
            for (i, main) in [true, false].into_iter().enumerate() {
                let (lo, hi) = (-half, half);
                let leaf = with_session_rules(budget, SymRules::shipped(), || {
                    let v = Sym::param_over(ParamSymbol::new(0xd1), Interval::from_bounds(lo, hi), lo, hi);
                    past_a_notch::<S>(v, fine, main)
                }).0;
                let v = verdict(&leaf, &witness[i]);
                let at = leaf.rows.iter().zip(&witness[i].rows).position(|(a, b)| a != b);
                println!("  half {half} main {main}: {} open {:?} first {:?} -> {v}; parts at {:?}\n     {:?}", leaf.outcome, leaf.open, leaf.first,
                    at.map(|at| (&leaf.rows[at], &witness[i].rows[at])), leaf.screens.iter().filter(|s| s.open || s.off_face).collect::<Vec<_>>());
                if leaf.screens.iter().any(|s| s.open && !s.kept && s.off_face) {
                    bad.push((g, half, v));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// A rod with cone ends and a groove, so two walls on one cylinder and no
/// planar face, and a second one whose wall goes on from the upper wall's rim:
/// its seam's end is a vertex of the upper wall and lies on the lower one's
/// carrier, `gap` off that wall at every member.
#[test]
fn a_seam_that_ends_on_the_next_wall_up() {
    for g in [1e-1, 1e-2, 1e-3] {
        for wide in [0.1, 1.0, 5.0, 30.0] {
            let half = g * wide;
            if half > 0.5 { continue; }
            let a = vec![(0.0, 0.0, 0.0), (0.5, 1.0, 0.0), (1.0, 1.0, 0.0), (g / 2.0, 1.0 - g, 0.0), (g / 2.0, 1.0, 0.0), (g, 1.0, 0.0), (0.5, 0.0, 0.0)];
            let with = Turned { steps: vec![(0.0, 0.0, 0.0), (0.3, 1.0, 0.0), (1.0, 1.0, 0.0), (0.5, 0.0, 0.0)] };
            let c = Case { a: Turned { steps: a }, b: Other::Coaxial { with, at: 6, up: -0.3 }, boxed: 2, half, op: 0, rods: None };
            let mut t = Tally::default();
            println!("== groove {g} half {half}");
            let at = std::time::Instant::now();
            examine(&c, 0, &mut t, true);
            println!("{:?} {:?}", t.0, at.elapsed());
        }
    }
}

/// Two three-arc rods, the second 0.3 aside: each pierces the other's wall at a
/// rim, and a pierced arc's pieces end on vertices of walls they are clear of.
#[test]
fn two_rods_aside() {
    for op in 0..3 {
        for half in [1e-3, 1e-2, 0.03, 0.1, 0.2] {
            for (z0, h) in [(0.0, 1.0), (0.3, 1.0)] {
                let r = Rods { n: [3, 3], first: [0.0, 0.0], radius: 1.0, by: (0.3, 0.0), z0, h, boxed: 0 };
                let mut t = Tally::default();
                println!("== op {op} half {half} z0 {z0}");
                examine(&Case::of_rods(r, half, op), 0, &mut t, true);
                println!("{:?}", t.0);
            }
        }
    }
}

/// **What the reading behind the test says of a pair that the test parts**, at
/// `f64`: clear, or nothing. Red where it says that the two share a point, which
/// `Screen` takes for every member's answer.
#[test]
fn a_parted_pair_never_reads_as_sharing_a_point() {
    let var = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    probe::read_behind(true);
    let shares = |s: &probe::Row| {
        s.parted && (s.answer.contains("recorded: true") || s.answer.contains("Recorded") || s.answer.contains("Pierce") || s.answer.contains("refuse Loop"))
    };
    let notch = past_a_notch::<f64>(0.0, false, false);
    println!("the notch: {:#?}", notch.screens);
    let mut found: Vec<String> = notch.screens.iter().filter(|s| shares(s)).map(|s| format!("the notch: {s:?}")).collect();
    let next = AtomicU64::new(var("RSP_FROM", 1));
    let start = Instant::now();
    let all = std::sync::Mutex::new((Tally::default(), Vec::<String>::new()));
    std::thread::scope(|s| {
        for _ in 0..4 {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || {
                probe::read_behind(true);
                let (mut t, mut odd) = (Tally::default(), Vec::new());
                while start.elapsed() < Duration::from_secs(var("RSP_SECS", 40)) {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    let c = if seed % 2 == 0 { two_rods(&mut Rng(seed)) } else { case(seed) };
                    let Ok(Some(r)) = std::panic::catch_unwind(|| run::<f64>(&c, c.mid(), false)) else { t.add("no body"); continue };
                    t.add("cases");
                    for s in r.screens.iter().filter(|s| !s.parted && s.answer.starts_with("edge")) {
                        t.add(format!("read: {}", s.answer.chars().take(30).collect::<String>()));
                        if s.answer.contains("Recorded") || s.answer.contains("Pierce") {
                            t.add(format!("control, a shared point: found {}", s.met.is_some()));
                            continue;
                        }
                        if let Some(at) = s.met { t.add("MET"); println!("seed {seed}: MET at {at} {s:?}"); }
                    }
                    for s in r.screens.iter().filter(|s| s.parted) {
                        let of: String = s.answer.chars().take_while(|c| !c.is_ascii_digit()).take(44).collect();
                        t.add(format!("parted: {of}{}", if s.off_face { " OFF FACE" } else { "" }));
                        if shares(s) { odd.push(format!("seed {seed}: {s:?}")); }
                    }
                }
                let mut all = all.lock().unwrap();
                for (k, n) in t.0 { *all.0.0.entry(k).or_default() += n; }
                all.1.extend(odd);
            }).unwrap();
        }
    });
    let (t, odd) = all.into_inner().unwrap();
    println!("{:#?}", t.0);
    let on_face = odd.iter().filter(|o| o.contains("off_face: false")).count();
    println!("sharing: {}, of them {on_face} with no end off the face", odd.len());
    found.extend(odd);
    for f in found.iter().take(12) { println!("{f}"); }
    for f in found.iter().filter(|o| o.contains("off_face: false")).take(12) { println!("ON FACE {f}"); }
    assert!(found.is_empty());
}

#[test]
fn hunt() {
    let var = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    if let Ok(seed) = std::env::var("RSP_SEED") {
        let mut t = Tally::default();
        one(seed.parse().unwrap(), &mut t, true);
        println!("{:#?}", t.0);
        return;
    }
    let (from, secs) = (var("RSP_FROM", 1), var("RSP_SECS", 50));
    let next = AtomicU64::new(from);
    let start = Instant::now();
    let all = std::sync::Mutex::new(Tally::default());
    std::thread::scope(|s| {
        for _ in 0..4 {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || {
                let mut t = Tally::default();
                while start.elapsed() < Duration::from_secs(secs) {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    let (began, mut own) = (Instant::now(), Tally::default());
                    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(seed, &mut own, false)));
                    for (k, n) in own.0 { *t.0.entry(k).or_default() += n; }
                    if run.is_err() { t.add("PANIC"); println!("seed {seed} panics"); }
                    if began.elapsed() > Duration::from_secs(15) { println!("seed {seed} took {:?}", began.elapsed()); }
                    t.add("cases");
                }
                let mut all = all.lock().unwrap();
                for (k, n) in t.0 { *all.0.entry(k).or_default() += n; }
            }).unwrap();
        }
    });
    println!("seeds {from}..{} in {:?}\n{:#?}", next.load(Ordering::Relaxed), start.elapsed(), all.lock().unwrap().0);
}
