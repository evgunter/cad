//! REVIEW PROBES (j7): `seg`'s answer for two lines beside the plane reader's, which asks
//! the sides first. A reviewer's instruments and no rows of the suite: they print.

#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    dead_code,
    unused
)]

use std::collections::BTreeMap;

use geom::StoresFoot;
use geom_core::{Band, Interval, Point2, Real, Tol};
use test_utils::fuzz;

use crate::Segment;
use crate::meeting::{Lowered, read};
use crate::seg::{Consistency, PairRefusal, SharedEnds, build_seg};
use crate::validate::{Meeting, meeting};

type P = [f64; 2];

/// `seg`'s answer and the reader's for the lines `a`–`b` and `c`–`d`.
fn asked<T: StoresFoot>(
    [a, b, c, d]: [P; 4],
    joined: bool,
    band: Band,
) -> Option<[Result<Meeting, PairRefusal>; 2]> {
    let at = |p: P| Point2::new(T::from_f64(p[0]), T::from_f64(p[1]));
    let one = build_seg(at(a), at(b), Segment::Line, Consistency::Decide, band).ok()?;
    let other = build_seg(at(c), at(d), Segment::Line, Consistency::Decide, band).ok()?;
    let loops = [vec![one, other]];
    let lowered = Lowered::of(&loops);
    let ends: &[SharedEnds] = if joined {
        &[SharedEnds::EndToStart]
    } else {
        &[]
    };
    let pair = [(0, 0), (0, 1)];
    let by_seg = meeting(&lowered, pair, ends, band);
    let by_reader = lowered.spans(pair).and_then(|two| read(two, ends, band));
    Some([by_seg, by_reader])
}

fn short(got: &Result<Meeting, PairRefusal>) -> String {
    match got {
        Ok(m) => format!("{m:?}"),
        Err(PairRefusal::Undecided(_) | PairRefusal::Escalated { .. }) => "undecided".to_owned(),
        Err(_) => "unread".to_owned(),
    }
}

fn point_seg(q: P, a: P, b: P) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = (((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
    (q[0] - a[0] - t * ab[0]).hypot(q[1] - a[1] - t * ab[1])
}

/// PROBE 1. The existing row's legs (`geom-brep`, `a_line_folded_back_along_its_neighbour_
/// is_not_the_joint_alone`), as a profile holds them.
#[test]
fn j7_seg_and_the_reader_on_a_short_leg_folded_back() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    println!("zero {z:e} escalate {:e}", band.escalate());
    for long in [1e-3, 1e-2, 0.1, 0.5, 2.0] {
        for off in [0.0, 0.2, -0.5, 0.9, 3.0, 1e3] {
            for short_first in [false, true] {
                let far = [-long, off * z * f64::max(long, 1.0)];
                let (a, b, d) = if short_first {
                    (far, [0.0, 0.0], [-1.0, 0.0])
                } else {
                    ([-1.0, 0.0], [0.0, 0.0], far)
                };
                let near = point_seg(a, b, d).min(point_seg(d, a, b)) / z;
                let point = asked::<f64>([a, b, b, d], true, band);
                let boxed = asked::<Interval>([a, b, b, d], true, band);
                let say = |got: &Option<[Result<Meeting, PairRefusal>; 2]>| match got {
                    Some([s, r]) => format!("seg {} reader {}", short(s), short(r)),
                    None => "not built".to_owned(),
                };
                println!(
                    "long {long} off {off} zeros, short first {short_first}: a far end {near:.3} zeros off the other leg | f64 {} | Interval {}",
                    say(&point),
                    say(&boxed)
                );
            }
        }
    }
}

/// PROBE 2. Drawn corners and pairs: where the reader says clear, what `seg` says.
#[test]
fn j7_what_seg_says_of_what_the_reader_clears() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (z, e) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("j7 seg beside the reader");
    let mut tally: BTreeMap<(usize, String, String), usize> = BTreeMap::new();
    let mut worst: Vec<(f64, [P; 4])> = Vec::new();
    for _ in 0..fuzz::scaled(6000) {
        let kind = rng.below(6);
        let a = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let b = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let ab = [b[0] - a[0], b[1] - a[1]];
        let l = ab[0].hypot(ab[1]);
        if l < 1e-3 {
            continue;
        }
        let (u, n) = ([ab[0] / l, ab[1] / l], [-ab[1] / l, ab[0] / l]);
        let on = |t: f64, off: f64| [a[0] + t * u[0] + off * n[0], a[1] + t * u[1] + off * n[1]];
        let sign = [-1.0, 1.0][rng.below(2)];
        let (c, d, joined) = match kind {
            0 => (b, [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)], true),
            1 | 2 => {
                let back = rng.log_uniform(1e-4, 1e2) * l;
                (b, on(l - back, sign * rng.log_uniform(0.01, 1e3) * e), true)
            }
            3 => {
                let fwd = rng.log_uniform(1e-4, 1e2) * l;
                (b, on(l + fwd, sign * rng.log_uniform(0.01, 1e3) * e), true)
            }
            4 => (
                on(rng.range(-0.2, 1.2) * l, sign * rng.log_uniform(0.01, 30.0) * e),
                [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
                false,
            ),
            _ => (
                [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
                [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
                false,
            ),
        };
        let Some([by_seg, by_reader]) = asked::<f64>([a, b, c, d], joined, band) else {
            continue;
        };
        *tally
            .entry((kind, short(&by_reader), short(&by_seg)))
            .or_default() += 1;
        if joined && short(&by_reader) == "Clear" && short(&by_seg) != "Clear" {
            worst.push((point_seg(a, b, d).min(point_seg(d, a, b)) / z, [a, b, c, d]));
        }
    }
    for ((kind, reader, seg), n) in &tally {
        println!("kind {kind}: reader {reader}, seg {seg}: {n}");
    }
    worst.sort_by(|x, y| x.0.total_cmp(&y.0));
    println!(
        "corners the reader clears and seg does not: {}; a far end off the other leg, in zeros: least {:?}, median {:?}, most {:?}",
        worst.len(),
        worst.first().map(|w| w.0),
        worst.get(worst.len() / 2).map(|w| w.0),
        worst.last().map(|w| w.0)
    );
    for w in worst.iter().take(3) {
        println!("   {w:?}");
    }
}

/// PROBE 3. A loop that holds a short leg folded back onto a long one: what each of its
/// pairs is read as, by `seg` and by the reader.
#[test]
fn j7_a_loop_with_a_leg_folded_back_pair_by_pair() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let d = [-1e-3, 0.5 * z];
    let loops: [(&str, Vec<P>); 3] = [
        ("a sliver triangle", vec![[-1.0, 0.0], [0.0, 0.0], d]),
        ("a quad that leaves the fold upward", vec![[-1.0, 0.0], [0.0, 0.0], d, [-0.5, 1.0]]),
        ("a quad that leaves the fold downward, across the long leg", vec![[-1.0, 0.0], [0.0, 0.0], d, [-0.5, -1.0]]),
    ];
    for (label, at) in loops {
        let n = at.len();
        println!("{label}:");
        for i in 0..n {
            for j in i + 1..n {
                let joined = j == i + 1;
                let closing = i == 0 && j == n - 1;
                let (a, b, c, e) = (at[i], at[(i + 1) % n], at[j], at[(j + 1) % n]);
                // Only the pair that is next in the loop is put as a corner here; the
                // closing pair is put the other way round, as the corner it is.
                let got = if closing {
                    asked::<f64>([c, e, a, b], true, band)
                } else {
                    asked::<f64>([a, b, c, e], joined, band)
                };
                let said = match &got {
                    Some([s, r]) => format!("seg {} reader {}", short(s), short(r)),
                    None => "not built".to_owned(),
                };
                println!("   sides {i} and {j} (a corner: {}): {said}", joined || closing);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// The probes below put pairs to the reader over boxes and at points, with an oracle of
// the reviewer's own. `CAD_J7_MUTANT=6` is the reader that does not ask the sides.
// ---------------------------------------------------------------------------------------

use geom_brep::SketchLine;
use geom_brep::curve_pair::{
    Hit, InOnePlane, MeetRefusal, Meeting as Met, Meetings, SketchSpan, SpanEnd,
};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn crosses(a: P, b: P, c: P, d: P) -> bool {
    let s = |p: P, q: P, r: P| cross(sub(q, p), sub(r, p));
    s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0
}
fn seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    if crosses(a, b, c, d) {
        return 0.0;
    }
    point_seg(a, c, d)
        .min(point_seg(b, c, d))
        .min(point_seg(c, a, b))
        .min(point_seg(d, a, b))
}
fn far_ends(a: P, b: P, d: P) -> f64 {
    point_seg(a, b, d).min(point_seg(d, a, b))
}

#[derive(Clone, Copy, Debug)]
struct Case {
    pts: [P; 4],
    joined: bool,
    kind: usize,
}

const KINDS: usize = 8;

/// A pair of lines of size `s`, near the band of `e` in most kinds.
fn draw(rng: &mut fuzz::Rng, s: f64, e: f64) -> Option<Case> {
    let kind = rng.below(KINDS);
    let pt = |rng: &mut fuzz::Rng| [rng.range(-1.0, 1.0) * s, rng.range(-1.0, 1.0) * s];
    let (a, b) = (pt(rng), pt(rng));
    let ab = sub(b, a);
    let l = ab[0].hypot(ab[1]);
    if l < 1e-3 * s {
        return None;
    }
    let u = [ab[0] / l, ab[1] / l];
    let n = [-u[1], u[0]];
    let on = |t: f64, off: f64| [a[0] + t * u[0] + off * n[0], a[1] + t * u[1] + off * n[1]];
    let sign = |rng: &mut fuzz::Rng| [-1.0, 1.0][rng.below(2)];
    let (c, d, joined) = match kind {
        0 => (pt(rng), pt(rng), false),
        1 => {
            let off = sign(rng) * rng.log_uniform(0.01, 30.0) * e;
            (on(rng.range(-0.2, 1.2) * l, off), pt(rng), false)
        }
        2 => {
            let k = |rng: &mut fuzz::Rng| [0.0, rng.range(-3.0, 3.0)][rng.below(2)] * e;
            let (k1, k2) = (k(rng), k(rng));
            (
                on(rng.range(-1.5, 2.5) * l, k1),
                on(rng.range(-1.5, 2.5) * l, k2),
                false,
            )
        }
        3 => (b, pt(rng), true),
        4 => {
            let back = rng.log_uniform(1e-4, 1e2) * l;
            let off = sign(rng) * rng.log_uniform(0.01, 1e3) * e;
            (b, on(l - back, off), true)
        }
        5 => {
            let fwd = rng.log_uniform(1e-4, 1e2) * l;
            let off = sign(rng) * rng.log_uniform(0.01, 1e3) * e;
            (b, on(l + fwd, off), true)
        }
        6 => {
            let (k1, k2) = (rng.range(-3.0, 3.0) * e, rng.range(-3.0, 3.0) * e);
            let sh = rng.range(-1.0, 1.0) * l;
            (on(sh, k1), on(sh + l, k2), false)
        }
        _ => {
            let (dx, dy) = (rng.range(0.0, 2.0) * e, sign(rng) * rng.range(0.0, 2.0) * e);
            (on(l + dx, dy), pt(rng), false)
        }
    };
    if sub(d, c)[0].hypot(sub(d, c)[1]) < 1e-9 * s {
        return None;
    }
    Some(Case {
        pts: [a, b, c, d],
        joined,
        kind,
    })
}

/// One coordinate over a box, at `T`.
trait Boxed: StoresFoot {
    const SESSION: bool;
    /// Whether it holds one member only.
    const POINT: bool = false;
    fn over(symbol: u32, lo: f64, hi: f64) -> Self;
}
impl Boxed for f64 {
    const SESSION: bool = false;
    const POINT: bool = true;
    fn over(_: u32, lo: f64, hi: f64) -> Self {
        0.5 * (lo + hi)
    }
}
impl Boxed for Interval {
    const SESSION: bool = false;
    fn over(_: u32, lo: f64, hi: f64) -> Self {
        Interval::from_bounds(lo, hi)
    }
}
impl Boxed for Sym<Interval> {
    const SESSION: bool = true;
    fn over(symbol: u32, lo: f64, hi: f64) -> Self {
        Sym::param_over(
            ParamSymbol::new(u64::from(symbol)),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves {
    /// Each coordinate by itself.
    Each,
    /// The second line whole (its far end, of a corner), by one vector.
    Second,
    /// Both lines whole, by one vector.
    All,
}

/// Which parameter each of the eight coordinates moves by.
fn free(case: &Case, moves: Moves) -> [Option<u32>; 8] {
    match moves {
        Moves::Each if case.joined => [1, 2, 3, 4, 3, 4, 7, 8].map(Some),
        Moves::Each => [1, 2, 3, 4, 5, 6, 7, 8].map(Some),
        Moves::Second if case.joined => [None, None, None, None, None, None, Some(1), Some(2)],
        Moves::Second => [None, None, None, None, Some(1), Some(2), Some(1), Some(2)],
        Moves::All => [1, 2, 1, 2, 1, 2, 1, 2].map(Some),
    }
}

/// `seg`'s answer and the reader's for the pair over a box of half-width `w`.
fn over_box<T: Boxed>(
    case: &Case,
    w: f64,
    moves: Moves,
    band: Band,
) -> Option<[Result<Meeting, PairRefusal>; 2]> {
    let run = || {
        let free = free(case, moves);
        let [a, b, c, d] = case.pts;
        let flat = [a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]];
        let pts: Vec<Point2<T>> = match moves {
            Moves::Each => {
                let at = |k: usize| match free[k] {
                    Some(sym) if w > 0.0 => T::over(sym, flat[k] - w, flat[k] + w),
                    _ => T::from_f64(flat[k]),
                };
                (0..4).map(|k| Point2::new(at(2 * k), at(2 * k + 1))).collect()
            }
            Moves::Second | Moves::All => {
                let (x, y) = if w > 0.0 {
                    (T::over(1, -w, w), T::over(2, -w, w))
                } else {
                    (T::zero(), T::zero())
                };
                (0..4)
                    .map(|k| {
                        let (px, py) = (T::from_f64(flat[2 * k]), T::from_f64(flat[2 * k + 1]));
                        if free[2 * k].is_some() {
                            Point2::new(px + x, py + y)
                        } else {
                            Point2::new(px, py)
                        }
                    })
                    .collect()
            }
        };
        let (pa, pb, pd) = (pts[0], pts[1], pts[3]);
        let pc = if case.joined { pb } else { pts[2] };
        let one = build_seg(pa, pb, Segment::Line, Consistency::Decide, band).ok()?;
        let other = build_seg(pc, pd, Segment::Line, Consistency::Decide, band).ok()?;
        let loops = [vec![one, other]];
        let lowered = Lowered::of(&loops);
        let ends: &[SharedEnds] = if case.joined {
            &[SharedEnds::EndToStart]
        } else {
            &[]
        };
        let pair = [(0, 0), (0, 1)];
        let by_seg = meeting(&lowered, pair, ends, band);
        let by_reader = lowered.spans(pair).and_then(|two| read(two, ends, band));
        Some([by_seg, by_reader])
    };
    if T::SESSION {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        with_session_rules(budget, SymRules::shipped(), run).0
    } else {
        run()
    }
}

/// The members' offsets: every parameter at its least, its middle and its most.
fn members(case: &Case, w: f64, moves: Moves) -> Vec<[f64; 8]> {
    let free = free(case, moves);
    let mut params: Vec<u32> = free.iter().flatten().copied().collect();
    params.sort_unstable();
    params.dedup();
    let count = 3usize.pow(params.len() as u32);
    (0..count)
        .map(|m| {
            let mut row = [0.0; 8];
            for (k, f) in free.iter().enumerate() {
                if let Some(sym) = f {
                    let i = params.iter().position(|p| p == sym).unwrap();
                    row[k] = w * [-1.0, 0.0, 1.0][(m / 3usize.pow(i as u32)) % 3];
                }
            }
            row
        })
        .collect()
}

fn boxes_of<T: Boxed>(label: &str, per: usize) {
    let band = Band::linear(Tol::witness()).unwrap();
    let (z, e) = (band.zero(), band.escalate());
    let mut rng = fuzz::start(label);
    for s in [0.01, 1.0, 100.0] {
        for moves in [Moves::Each, Moves::Second, Moves::All] {
            let (mut drawn, mut built, mut cleared) = (0, 0, 0);
            let mut seg_clear = 0;
            let mut by_width: BTreeMap<String, [usize; 3]> = BTreeMap::new();
            let (mut least_apart, mut least_far) = (f64::INFINITY, f64::INFINITY);
            let (mut crossing, mut in_band) = (0, 0);
            let mut seg_not: BTreeMap<(bool, String), usize> = BTreeMap::new();
            let mut hard: Vec<(f64, f64, Case)> = Vec::new();
            for _ in 0..per {
                let Some(case) = draw(&mut rng, s, e) else {
                    continue;
                };
                let w = [0.0, 3.0 * z, 300.0 * z, 1e-3 * s, 0.01 * s, 0.1 * s, 0.5 * s][rng.below(7)];
                let w = if T::POINT { 0.0 } else { w };
                drawn += 1;
                let Some([by_seg, by_reader]) = over_box::<T>(&case, w, moves, band) else {
                    continue;
                };
                built += 1;
                let slot = by_width.entry(format!("{:.0e}", w / s)).or_default();
                slot[0] += 1;
                slot[1] += usize::from(short(&by_seg) == "Clear");
                slot[2] += usize::from(short(&by_reader) == "Clear");
                seg_clear += usize::from(short(&by_seg) == "Clear");
                if short(&by_reader) != "Clear" {
                    continue;
                }
                cleared += 1;
                if short(&by_seg) != "Clear" {
                    *seg_not.entry((case.joined, short(&by_seg))).or_default() += 1;
                }
                let [a, b, c, d] = case.pts;
                let mut worst = f64::INFINITY;
                for row in members(&case, w, moves) {
                    let at = |p: P, k: usize| [p[0] + row[2 * k], p[1] + row[2 * k + 1]];
                    let (a, b, c, d) = (at(a, 0), at(b, 1), at(c, 2), at(d, 3));
                    let measure = if case.joined {
                        let far = far_ends(a, b, d);
                        least_far = least_far.min(far / z);
                        far / z
                    } else {
                        let apart = seg_seg(a, b, c, d);
                        least_apart = least_apart.min(apart / e);
                        crossing += usize::from(crosses(a, b, c, d));
                        apart / z
                    };
                    worst = worst.min(measure);
                }
                in_band += usize::from(worst < 0.999 * e / z);
                if worst < 1.0 {
                    hard.push((worst, w, case));
                }
            }
            println!(
                "{label} size {s:e} {moves:?}: drawn {drawn} built {built}; seg clears {seg_clear}, the reader {cleared}; of the reader's, seg says {seg_not:?}; no end shared: least apart {least_apart:.6} e, members that cross {crossing}; corners: least far end {least_far:.4} zeros; cleared with a member under the escalation {in_band}, under a zero {}; by width of the size [built, seg clears, reader clears] {by_width:?}",
                hard.len()
            );
            hard.sort_by(|x, y| x.0.total_cmp(&y.0));
            for (m, w, case) in hard.iter().take(2) {
                println!("   UNDER A ZERO {m:.4} zeros at ±{w:e}: {case:?}");
            }
        }
    }
}

/// PROBE 4. Pairs at a point (`f64`), the box's width none.
#[test]
fn j7_pairs_by_the_reader_f64() {
    boxes_of::<f64>("j7 reader f64", fuzz::scaled(3000));
}

/// PROBE 4, over boxes at `Interval`.
#[test]
fn j7_pairs_by_the_reader_interval() {
    boxes_of::<Interval>("j7 reader Interval", fuzz::scaled(1500));
}

/// PROBE 4, over boxes at `Sym<Interval>`.
#[test]
fn j7_pairs_by_the_reader_sym() {
    boxes_of::<Sym<Interval>>("j7 reader Sym", fuzz::scaled(300));
}

fn sketch<T: StoresFoot>(a: P, b: P) -> Option<SketchSpan<T>> {
    let f = T::from_f64;
    let (a, b) = (Point2::new(f(a[0]), f(a[1])), Point2::new(f(b[0]), f(b[1])));
    Some(SketchSpan::line(&SketchLine::through(a, b).ok()?, b).landing_within([0, 0]))
}

type Got<T> = Result<Meetings<T>, MeetRefusal<T>>;

fn class<T: StoresFoot>(got: &Got<T>, vertices: &[(SpanEnd, SpanEnd)]) -> &'static str {
    let shared = |m: &Met<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    match got {
        Err(r) if r.unplaced || !r.found.iter().all(shared) => "refused-having-met",
        Err(_) => "refused",
        Ok(m) if m.shares_a_run() => "run",
        Ok(m) if m.took_in.is_empty() && m.undecided.is_none() && m.every().all(shared) => {
            "vertices-alone"
        }
        Ok(_) => "meets",
    }
}

/// PROBE 5. The whole answer either way round, and a named end off its carrier.
#[test]
fn j7_the_answer_either_way_round_and_a_named_end_off_its_carrier() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (z, e) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("j7 either way round");
    let (mut read_both, mut differ) = (0, 0);
    for _ in 0..fuzz::scaled(3000) {
        let Some(case) = draw(&mut rng, 1.0, e) else {
            continue;
        };
        let [a, b, c, d] = case.pts;
        let (fwd, back): (&[(SpanEnd, SpanEnd)], &[(SpanEnd, SpanEnd)]) = if case.joined {
            (
                &[(SpanEnd::Stop, SpanEnd::Start)],
                &[(SpanEnd::Start, SpanEnd::Stop)],
            )
        } else {
            (&[], &[])
        };
        let (Some(one), Some(two)) = (sketch::<f64>(a, b), sketch::<f64>(c, d)) else {
            continue;
        };
        let ab = InOnePlane::in_sketch(one.clone(), two.clone())
            .sharing(fwd, band)
            .meet(band);
        let ba = InOnePlane::in_sketch(two, one).sharing(back, band).meet(band);
        read_both += 1;
        let said = |got: &Got<f64>, swap: bool| match got {
            Ok(m) => {
                let mut points: Vec<String> = m
                    .every()
                    .map(|m| {
                        let m = if swap { m.swapped() } else { *m };
                        format!("{:?} {:?} {:?} {:?}", m.point, m.on_a, m.on_b, m.kind)
                    })
                    .collect();
                points.sort();
                format!(
                    "run {} took in {} undecided {} {points:?}",
                    m.shares_a_run(),
                    m.took_in.len(),
                    m.undecided.is_some()
                )
            }
            Err(_) => "refused".to_owned(),
        };
        if said(&ab, false) != said(&ba, true) {
            differ += 1;
            if differ <= 3 {
                println!(
                    "ORDER kind {} joined {}:\n   {}\n   {}",
                    case.kind,
                    case.joined,
                    said(&ab, false),
                    said(&ba, true)
                );
            }
        }
    }
    println!("either way round: {read_both} pairs, {differ} differ");
    // A far vertex named off the carrier's own end, by less than the escalation.
    let f = |x: f64, y: f64| Point2::new(x, y);
    for up in [0.0, 0.5, 0.95] {
        let line = SketchLine::through(f(0.0, 0.0), f(1.0, 0.0)).unwrap();
        let one = SketchSpan::line(&line, f(1.0, up * e));
        let (c, d) = ([0.99, (0.99 * up - 1.02) * e], [1.0, (up - 1.02) * e]);
        let other = sketch::<f64>(c, d).unwrap();
        let got = InOnePlane::in_sketch(one, other).meet(band);
        let apart = seg_seg([0.0, 0.0], [1.0, 0.0], c, d);
        println!(
            "far vertex named {up} escalations off its carrier's end; the second line is {:.3} zeros off the carrier's span: {}{}",
            apart / z,
            class(&got, &[]),
            match &got {
                Ok(m) if class(&got, &[]) == "meets" => format!(" {:?}", m.points),
                Err(r) => format!(" {:?}", r.fault),
                _ => String::new(),
            }
        );
    }
}

/// PROBE 6. What the reader's record holds of a pair.
#[test]
fn j7_the_readers_record() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.escalate();
    let cases: [(&str, [P; 4], bool); 5] = [
        ("apart", [[0.0, 0.0], [1.0, 0.0], [0.2, 0.5], [0.8, 0.7]], false),
        ("apart, only by the second line's sides", [[0.0, 0.0], [1.0, 0.0], [2.0, -1.0], [2.0, 1.0]], false),
        ("a corner", [[0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 1.0]], true),
        ("crossing", [[0.0, 0.0], [1.0, 0.0], [0.5, -1.0], [0.5, 1.0]], false),
        ("parallel, three escalations apart", [[0.0, 0.0], [1.0, 0.0], [0.0, 3.0 * e], [1.0, 3.0 * e]], false),
    ];
    fn logged<T: StoresFoot>(pts: [P; 4], joined: bool, band: Band) -> String {
        let [a, b, c, d] = pts;
        let vertices: &[(SpanEnd, SpanEnd)] = if joined {
            &[(SpanEnd::Stop, SpanEnd::Start)]
        } else {
            &[]
        };
        let pair = InOnePlane::in_sketch(sketch::<T>(a, b).unwrap(), sketch::<T>(c, d).unwrap());
        let pair = pair.sharing(vertices, band);
        let bracket = Bracket::open();
        let got = pair.meet(band);
        let log = bracket.finish();
        let verdicts: Vec<String> = log
            .verdicts
            .iter()
            .map(|v| format!("{:?}={:?}", v.predicate, v.sign))
            .collect();
        let open: Vec<String> = log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.predicate()))
            .collect();
        format!(
            "{} | verdicts {verdicts:?} | open {open:?} | marks {}",
            class(&got, vertices),
            log.marks.len()
        )
    }
    for (label, pts, joined) in cases {
        println!("{label}:");
        println!("   f64      {}", logged::<f64>(pts, joined, band));
        println!("   Interval {}", logged::<Interval>(pts, joined, band));
    }
}

/// PROBE 7. What the pairs of a nine-sided star cost the reader: a ratio only, in this
/// build, between a run with `CAD_J7_MUTANT=6` and one without.
#[test]
fn j7_what_a_star_costs() {
    let band = Band::linear(Tol::witness()).unwrap();
    let n = 9;
    let tip = |k: usize| {
        let t = core::f64::consts::TAU * (k as f64) / (n as f64);
        let r = if k % 2 == 0 { 1.0 } else { 0.45 };
        [0.3 + r * t.cos(), -0.2 + r * t.sin()]
    };
    fn timed<T: StoresFoot>(sides: &[(P, P)], band: Band) -> (f64, usize) {
        let spans: Vec<SketchSpan<T>> = sides.iter().map(|&(a, b)| sketch(a, b).unwrap()).collect();
        let n = spans.len();
        let mut least = f64::INFINITY;
        let mut alone = 0;
        for _ in 0..7 {
            alone = 0;
            let from = std::time::Instant::now();
            for i in 0..n {
                for j in i + 1..n {
                    let mut vertices = Vec::new();
                    if j == i + 1 {
                        vertices.push((SpanEnd::Stop, SpanEnd::Start));
                    }
                    if i == 0 && j == n - 1 {
                        vertices.push((SpanEnd::Start, SpanEnd::Stop));
                    }
                    let pair = InOnePlane::in_sketch(spans[i].clone(), spans[j].clone())
                        .sharing(&vertices, band);
                    let got = pair.meet(band);
                    alone += usize::from(class(&got, &vertices) == "vertices-alone");
                }
            }
            least = least.min(from.elapsed().as_secs_f64());
        }
        (least * 1e6, alone)
    }
    let sides: Vec<(P, P)> = (0..n).map(|k| (tip(k), tip((k + 1) % n))).collect();
    println!(
        "a star of nine sides, 36 pairs: f64 {:?} (µs, pairs with no meeting but a vertex), Interval {:?}",
        timed::<f64>(&sides, band),
        timed::<Interval>(&sides, band)
    );
}
