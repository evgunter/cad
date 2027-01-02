//! REVIEW PROBES (j7) of `parted_by_sides` and of the plane reader's road by it. They are
//! a reviewer's instruments and no rows of the suite: they print, and most assert nothing.
//! Run one with `--nocapture`.

#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::restriction,
    dead_code,
    unused
)]

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom::{Curve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, SymRules, Tol,
    UnitVec3, Vec3,
};
use test_utils::fuzz;

use super::plane::J7_NO_SIDES;
use super::pose::parted_by_sides;
use super::span::OwnEnd;
use super::{Hit, InOnePlane, MeetRefusal, Meeting, Meetings, SketchSpan, Span, SpanEnd};
use crate::SketchLine;

type P = [f64; 2];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P) -> f64 {
    a[0].hypot(a[1])
}
fn point_seg(q: P, a: P, b: P) -> f64 {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 == 0.0 {
        0.0
    } else {
        (dot(sub(q, a), ab) / l2).clamp(0.0, 1.0)
    };
    len(sub(q, [a[0] + t * ab[0], a[1] + t * ab[1]]))
}
fn crosses(a: P, b: P, c: P, d: P) -> bool {
    let s = |p: P, q: P, r: P| cross(sub(q, p), sub(r, p));
    s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0
}
/// The distance of two segments.
fn seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    if crosses(a, b, c, d) {
        return 0.0;
    }
    point_seg(a, c, d)
        .min(point_seg(b, c, d))
        .min(point_seg(c, a, b))
        .min(point_seg(d, a, b))
}
/// Of two legs `a`–`b` and `b`–`d`: the nearer of a far end to the other leg.
fn far_ends(a: P, b: P, d: P) -> f64 {
    point_seg(a, b, d).min(point_seg(d, a, b))
}

fn bands() -> Vec<(f64, Band)> {
    [1e-6, 1e-9, 1.37e-12]
        .into_iter()
        .map(|eps| (eps, Band::linear_at(Tol::witness(), eps).unwrap()))
        .collect()
}

/// Whether the sides part the two lines `a`–`b` and `c`–`d`, each end said to be its
/// carrier's exactly, asked either way round.
fn parted<T: Decide>(pts: [Point3<T>; 4], joined: bool, band: Band) -> [bool; 2] {
    let [a, b, c, d] = pts;
    let line = |p: Point3<T>, q: Point3<T>| {
        let along = q - p;
        let length = along.norm();
        (
            Curve3::line(p, UnitVec3::along(along / length)),
            (T::zero(), length),
        )
    };
    let (ca, ra) = line(a, b);
    let (cb, rb) = line(c, d);
    let exact = OwnEnd::Within(0);
    let sa = Span::new(&ca, ra)
        .named(SpanEnd::Start, a, exact)
        .named(SpanEnd::Stop, b, exact);
    let sb = Span::new(&cb, rb)
        .named(SpanEnd::Start, c, exact)
        .named(SpanEnd::Stop, d, exact);
    let (fwd, back): (&[(SpanEnd, SpanEnd)], &[(SpanEnd, SpanEnd)]) = if joined {
        (
            &[(SpanEnd::Stop, SpanEnd::Start)],
            &[(SpanEnd::Start, SpanEnd::Stop)],
        )
    } else {
        (&[], &[])
    };
    [
        parted_by_sides([&sa, &sb], fwd, Vec3::unit_z(), band),
        parted_by_sides([&sb, &sa], back, Vec3::unit_z(), band),
    ]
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
    let mut pt = |rng: &mut fuzz::Rng| [rng.range(-1.0, 1.0) * s, rng.range(-1.0, 1.0) * s];
    let (a, b) = (pt(rng), pt(rng));
    let ab = sub(b, a);
    let l = len(ab);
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
            // An end of the second beside an end of the first, diagonally.
            let (dx, dy) = (rng.range(0.0, 2.0) * e, sign(rng) * rng.range(0.0, 2.0) * e);
            (on(l + dx, dy), pt(rng), false)
        }
    };
    if len(sub(d, c)) < 1e-9 * s {
        return None;
    }
    Some(Case {
        pts: [a, b, c, d],
        joined,
        kind,
    })
}

fn p3<T: Real>(p: P) -> Point3<T> {
    Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::zero())
}

fn sketch<T: StoresFoot>(a: P, b: P) -> Option<SketchSpan<T>> {
    let f = T::from_f64;
    let (a, b) = (Point2::new(f(a[0]), f(a[1])), Point2::new(f(b[0]), f(b[1])));
    Some(SketchSpan::line(&SketchLine::through(a, b).ok()?, b).landing_within([0, 0]))
}

type Got<T> = Result<Meetings<T>, MeetRefusal<T>>;

fn class<T: Decide>(got: &Got<T>, vertices: &[(SpanEnd, SpanEnd)]) -> &'static str {
    let shared = |m: &Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    match got {
        Err(r) if r.unplaced || r.shared.is_some() || !r.found.iter().all(shared) => {
            "refused-having-met"
        }
        Err(_) => "refused",
        Ok(m) if m.shared.is_some() => "run",
        Ok(m)
            if m.took_in.is_empty()
                && m.beside.is_empty()
                && m.undecided.is_none()
                && m.points.iter().all(shared) =>
        {
            "vertices-alone"
        }
        Ok(_) => "meets",
    }
}

/// The reader's answer for two sketch lines with exact ends: as it is, and with the
/// sides not asked.
fn both<T: StoresFoot>(case: &Case, band: Band) -> Option<[Got<T>; 2]> {
    let [a, b, c, d] = case.pts;
    let vertices: &[(SpanEnd, SpanEnd)] = if case.joined {
        &[(SpanEnd::Stop, SpanEnd::Start)]
    } else {
        &[]
    };
    let pair = InOnePlane::in_sketch(sketch::<T>(a, b)?, sketch::<T>(c, d)?);
    let pair = pair.sharing(vertices, band);
    let now = pair.meet(band);
    J7_NO_SIDES.with(|c| c.set(true));
    let before = pair.meet(band);
    J7_NO_SIDES.with(|c| c.set(false));
    Some([now, before])
}

/// PROBE 1. A short leg folded back along a long one, its far end within the zero of the
/// long one, both ends said exact as `profile` says a line's are.
#[test]
fn j7_a_short_leg_folded_back_onto_a_long_one() {
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    for (eps, band) in bands() {
        let z = band.zero();
        println!("eps {eps:e}: zero {z:e} escalate {:e}", band.escalate());
        for long in [1e-3, 1e-2, 0.1, 0.5, 2.0] {
            for off in [0.0, 0.2, -0.5, 0.9, 3.0, 1e3] {
                for swapped in [false, true] {
                    // The existing row's legs, and the same with the short one first.
                    let (a, b, d) = if swapped {
                        ([-long, off * z * f64::max(long, 1.0)], [0.0, 0.0], [-1.0, 0.0])
                    } else {
                        ([-1.0, 0.0], [0.0, 0.0], [-long, off * z * f64::max(long, 1.0)])
                    };
                    let case = Case {
                        pts: [a, b, b, d],
                        joined: true,
                        kind: 99,
                    };
                    let near = far_ends(a, b, d) / z;
                    let [now, before] = both::<f64>(&case, band).unwrap();
                    let [inow, ibefore] = both::<Interval>(&case, band).unwrap();
                    println!(
                        "  long {long} off {off} zeros, short first {swapped}: a far end is {near:.3} zeros off the other leg | f64 now {} before {} | Interval now {} before {}",
                        class(&now, &joint),
                        class(&before, &joint),
                        class(&inow, &joint),
                        class(&ibefore, &joint),
                    );
                    if class(&now, &joint) != class(&before, &joint) && near < 1.0 {
                        println!("      before: {before:?}");
                    }
                }
            }
        }
    }
}

/// PROBE 2. Drawn pairs at a point: each cleared pair judged by an oracle of its own, and
/// put to the reader with the sides not asked.
#[test]
fn j7_pairs_at_a_point() {
    let mut rng = fuzz::start("j7 pairs at a point");
    let n = fuzz::scaled(4000);
    for (eps, band) in bands() {
        let (z, e) = (band.zero(), band.escalate());
        for s in [1e-4, 1.0, 1e3] {
            let mut cleared = [0usize; KINDS];
            let mut drawn = [0usize; KINDS];
            let mut orders = 0;
            let mut least_apart = f64::INFINITY;
            let mut least_far = f64::INFINITY;
            let mut hard = Vec::new();
            let mut by_old: BTreeMap<(&str, &str), usize> = BTreeMap::new();
            let mut unequal = 0;
            let mut refused_at: Vec<f64> = Vec::new();
            let mut shown = 0;
            for _ in 0..n {
                let Some(case) = draw(&mut rng, s, e) else {
                    continue;
                };
                let [a, b, c, d] = case.pts;
                drawn[case.kind] += 1;
                let said = parted::<f64>(case.pts.map(p3), case.joined, band);
                let boxed = parted::<Interval>(case.pts.map(p3), case.joined, band);
                if said[0] != said[1] || boxed[0] != boxed[1] {
                    orders += 1;
                    println!("ORDER {case:?} {said:?} {boxed:?}");
                }
                if boxed[0] && !said[0] {
                    println!("Interval at a point clears what f64 does not: {case:?}");
                }
                if !(said[0] || said[1] || boxed[0] || boxed[1]) {
                    continue;
                }
                cleared[case.kind] += 1;
                let measure = if case.joined {
                    let far = far_ends(a, b, d);
                    least_far = least_far.min(far / z);
                    far / z
                } else {
                    let apart = seg_seg(a, b, c, d);
                    least_apart = least_apart.min(apart / e);
                    apart / z
                };
                if measure < 1.0 {
                    hard.push((measure, case));
                }
                let vertices: &[(SpanEnd, SpanEnd)] = if case.joined {
                    &[(SpanEnd::Stop, SpanEnd::Start)]
                } else {
                    &[]
                };
                if let Some([now, before]) = both::<f64>(&case, band) {
                    let key = (class(&now, vertices), class(&before, vertices));
                    *by_old.entry(key).or_default() += 1;
                    if key.1 == "vertices-alone" && format!("{now:?}") != format!("{before:?}") {
                        unequal += 1;
                        if shown < 2 {
                            shown += 1;
                            println!("UNEQUAL now {now:?}\n     before {before:?}");
                        }
                    }
                    if key.1 == "refused" && !case.joined {
                        refused_at.push(seg_seg(a, b, c, d) / e);
                    }
                    if key.1 == "meets" || key.1 == "run" || key.1 == "refused-having-met" {
                        println!(
                            "CONFLICT kind {} joined {}: measure {measure:.3} zeros; before: {before:?}\n   {:?}",
                            case.kind, case.joined, case.pts
                        );
                    }
                }
            }
            refused_at.sort_by(f64::total_cmp);
            println!(
                "eps {eps:e} size {s:e}: drawn {drawn:?} cleared {cleared:?}; orders differ {orders}; least apart {least_apart:.6} e (no end shared), least far end {least_far:.4} zeros (joined); under a zero: {}; now/before {by_old:?}; answers unequal {unequal}; carriers refuse at {:?}..{:?} e",
                hard.len(),
                refused_at.first(),
                refused_at.last(),
            );
            for (m, case) in hard.iter().take(3) {
                println!("   HARD {m:.4} zeros: {case:?}");
            }
        }
    }
}

/// One coordinate over a box, at `T`.
trait Boxed: Decide {
    fn over(symbol: u32, lo: f64, hi: f64) -> Self;
}
impl Boxed for Interval {
    fn over(_: u32, lo: f64, hi: f64) -> Self {
        Interval::from_bounds(lo, hi)
    }
}
impl Boxed for Sym<Interval> {
    fn over(symbol: u32, lo: f64, hi: f64) -> Self {
        if lo == hi {
            return <Self as Real>::from_f64(lo);
        }
        Sym::param_over(
            ParamSymbol::new(u64::from(symbol)),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    }
}

/// How the box moves the ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves {
    /// Each coordinate by itself.
    Each,
    /// The second line whole, by one vector.
    Second,
    /// Both lines whole, by one vector.
    All,
}

/// The pair over a box of half-width `w`, and the members' offsets that the box holds:
/// one row of eight per member sampled.
fn over_box<T: Boxed>(case: &Case, w: f64, moves: Moves) -> ([Point3<T>; 4], Vec<[f64; 8]>) {
    let [a, b, c, d] = case.pts;
    // Which parameter each of the eight coordinates moves by, or none.
    let free: [Option<u32>; 8] = match moves {
        Moves::Each if case.joined => [1, 2, 3, 4, 3, 4, 7, 8].map(Some),
        Moves::Each => [1, 2, 3, 4, 5, 6, 7, 8].map(Some),
        Moves::Second if case.joined => [None, None, None, None, None, None, Some(1), Some(2)],
        Moves::Second => [None, None, None, None, Some(1), Some(2), Some(1), Some(2)],
        Moves::All => [1, 2, 1, 2, 1, 2, 1, 2].map(Some),
    };
    let flat = [a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]];
    let pts: [Point3<T>; 4] = match moves {
        Moves::Each => {
            let at = |k: usize| match free[k] {
                Some(sym) if w > 0.0 => T::over(sym, flat[k] - w, flat[k] + w),
                _ => T::from_f64(flat[k]),
            };
            let p = |k: usize| Point3::new(at(2 * k), at(2 * k + 1), T::zero());
            let (pa, pb) = (p(0), p(1));
            [pa, pb, if case.joined { pb } else { p(2) }, p(3)]
        }
        Moves::Second | Moves::All => {
            let (x, y) = if w > 0.0 {
                (T::over(1, -w, w), T::over(2, -w, w))
            } else {
                (T::zero(), T::zero())
            };
            let p = |k: usize| {
                let (px, py) = (T::from_f64(flat[2 * k]), T::from_f64(flat[2 * k + 1]));
                if free[2 * k].is_some() {
                    Point3::new(px + x, py + y, T::zero())
                } else {
                    Point3::new(px, py, T::zero())
                }
            };
            let (pa, pb) = (p(0), p(1));
            [pa, pb, if case.joined { pb } else { p(2) }, p(3)]
        }
    };
    // The members: every parameter at its least, its middle and its most.
    let params: Vec<u32> = {
        let mut seen: Vec<u32> = free.iter().flatten().copied().collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    let mut members = Vec::new();
    let count = 3usize.pow(params.len() as u32);
    for m in 0..count {
        let mut row = [0.0; 8];
        for (k, f) in free.iter().enumerate() {
            if let Some(sym) = f {
                let i = params.iter().position(|p| p == sym).unwrap();
                row[k] = w * ([-1.0, 0.0, 1.0][(m / 3usize.pow(i as u32)) % 3]);
            }
        }
        members.push(row);
    }
    (pts, members)
}

fn boxes_of<T: Boxed>(label: &str, per: usize, in_session: bool) {
    let mut rng = fuzz::start(label);
    for (eps, band) in bands() {
        let (z, e) = (band.zero(), band.escalate());
        for s in [1e-4, 1.0, 1e3] {
            for moves in [Moves::Each, Moves::Second, Moves::All] {
                let (mut drawn, mut cleared, mut panicked, mut orders) = (0, 0, 0, 0);
                let mut by_width: BTreeMap<String, (usize, usize)> = BTreeMap::new();
                let (mut least_apart, mut least_far) = (f64::INFINITY, f64::INFINITY);
                let mut crossing = 0;
                let mut hard: Vec<(f64, f64, Case)> = Vec::new();
                for _ in 0..per {
                    let Some(case) = draw(&mut rng, s, e) else {
                        continue;
                    };
                    let w = [0.0, 3.0 * z, 300.0 * z, 1e-3 * s, 0.01 * s, 0.1 * s, 0.5 * s, 2.0 * s]
                        [rng.below(8)];
                    drawn += 1;
                    let run = || {
                        let (pts, members) = over_box::<T>(&case, w, moves);
                        (parted::<T>(pts, case.joined, band), members)
                    };
                    let run = || {
                        if in_session {
                            let budget = SymBudget {
                                max_terms: 4096,
                                max_degree: 128,
                            };
                            with_session_rules(budget, SymRules::shipped(), run).0
                        } else {
                            run()
                        }
                    };
                    let Ok((said, members)) = catch_unwind(AssertUnwindSafe(run)) else {
                        panicked += 1;
                        continue;
                    };
                    let slot = by_width.entry(format!("{:.0e}", w / s)).or_default();
                    slot.0 += 1;
                    if said[0] != said[1] {
                        orders += 1;
                    }
                    if !(said[0] || said[1]) {
                        continue;
                    }
                    cleared += 1;
                    slot.1 += 1;
                    let [a, b, c, d] = case.pts;
                    for row in &members {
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
                        if measure < 1.0 {
                            hard.push((measure, w, case));
                            break;
                        }
                    }
                }
                println!(
                    "{label} eps {eps:e} size {s:e} {moves:?}: drawn {drawn} cleared {cleared} panicked {panicked} orders differ {orders}; least apart {least_apart:.6} e, crossing members {crossing}; least far end {least_far:.4} zeros; pairs with a member under a zero: {}; by width (of the size) drawn/cleared {by_width:?}",
                    hard.len()
                );
                for (m, w, case) in hard.iter().take(2) {
                    println!("   HARD {m:.4} zeros at ±{w:e}: {case:?}");
                }
            }
        }
    }
}

/// PROBE 3. Pairs over a box at `Interval`: each cleared pair judged at 3^k members.
#[test]
fn j7_pairs_over_a_box_interval() {
    boxes_of::<Interval>("j7 boxes Interval", fuzz::scaled(1500), false);
}

/// PROBE 3, at `Sym<Interval>`.
#[test]
fn j7_pairs_over_a_box_sym() {
    boxes_of::<Sym<Interval>>("j7 boxes Sym", fuzz::scaled(400), true);
}

/// PROBE 4. A sketch line whose far vertex is named most of an escalation off its
/// carrier's own end, which the reader admits (`MeetRead::EndOff` refuses one proved past
/// it), beside a short line that shares no end with it.
#[test]
fn j7_a_named_end_off_its_carrier() {
    for (eps, band) in bands() {
        let (z, e) = (band.zero(), band.escalate());
        let f = |x: f64, y: f64| Point2::new(x, y);
        for up in [0.0, 0.5, 0.95] {
            // The carrier runs along the x axis to (1, 0); its far vertex is named above.
            let line = SketchLine::through(f(0.0, 0.0), f(1.0, 0.0)).unwrap();
            let one = SketchSpan::line(&line, f(1.0, up * e));
            // Just under the carrier, and more than an escalation under the chord to
            // the named vertex.
            let (c, d) = ([0.99, (0.99 * up - 1.02) * e], [1.0, (up - 1.02) * e]);
            let other = sketch::<f64>(c, d).unwrap();
            let pair = InOnePlane::in_sketch(one, other);
            let now = pair.meet(band);
            J7_NO_SIDES.with(|c| c.set(true));
            let before = pair.meet(band);
            J7_NO_SIDES.with(|c| c.set(false));
            let apart = seg_seg([0.0, 0.0], [1.0, 0.0], c, d);
            println!(
                "eps {eps:e}: far vertex named {up} e off; the second line is {:.3} zeros off the carrier's span: now {}, before {}",
                apart / z,
                class(&now, &[]),
                class(&before, &[]),
            );
            if class(&now, &[]) != class(&before, &[]) {
                println!("     before: {before:?}");
            }
        }
    }
}

/// PROBE 5. What the sides leave on the record.
#[test]
fn j7_what_the_sides_leave_on_the_record() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let cases: [(&str, [P; 4], bool, f64); 6] = [
        ("apart, the first question shows it", [[0.0, 0.0], [1.0, 0.0], [0.2, 0.5], [0.8, 0.7]], false, 0.0),
        ("apart, below: the second question", [[0.0, 0.0], [1.0, 0.0], [0.2, -0.5], [0.8, -0.7]], false, 0.0),
        ("a T's stem past the bar's end: only the other way round", [[0.0, 0.0], [1.0, 0.0], [2.0, -1.0], [2.0, 1.0]], false, 0.0),
        ("crossing: none", [[0.0, 0.0], [1.0, 0.0], [0.5, -1.0], [0.5, 1.0]], false, 0.0),
        ("a corner", [[0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 1.0]], true, 0.0),
        ("apart over a box that shows it the other way only", [[0.0, 0.0], [1.0, 0.0], [0.5, 0.3], [0.5, 1.3]], false, 0.25),
    ];
    for (label, pts, joined, w) in cases {
        let case = Case { pts, joined, kind: 99 };
        let point = {
            let bracket = Bracket::open();
            let said = parted::<f64>(pts.map(p3), joined, band);
            (said, bracket.finish())
        };
        let boxed = {
            let bracket = Bracket::open();
            let (over, _) = over_box::<Interval>(&case, w, Moves::Each);
            let said = parted::<Interval>(over, joined, band);
            (said, bracket.finish())
        };
        for (lane, (said, log)) in [("f64", point), ("Interval", boxed)] {
            println!(
                "{label} [{lane} ±{w}]: parted {said:?}; verdicts {}, escalations {}, marks {}",
                log.verdicts.len(),
                log.escalations.len(),
                log.marks.len()
            );
            for v in &log.verdicts {
                println!("     verdict {v:?}");
            }
            for v in &log.escalations {
                println!("     escalation {v:?}");
            }
        }
    }
}

/// PROBE 6. What the pairs of a nine-pointed star's sides cost the reader, with the sides
/// asked and not: a ratio only, in this build.
#[test]
fn j7_what_a_star_costs() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let n = 9;
    let tip = |k: usize| {
        let t = core::f64::consts::TAU * (k as f64) / (n as f64);
        let r = if k % 2 == 0 { 1.0 } else { 0.45 };
        [0.3 + r * t.cos(), -0.2 + r * t.sin()]
    };
    fn timed<T: StoresFoot>(sides: &[(P, P)], band: Band, asked: bool) -> (f64, usize) {
        let spans: Vec<SketchSpan<T>> = sides.iter().map(|&(a, b)| sketch(a, b).unwrap()).collect();
        let n = spans.len();
        J7_NO_SIDES.with(|c| c.set(!asked));
        let mut least = f64::INFINITY;
        let mut alone = 0;
        for _ in 0..5 {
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
        J7_NO_SIDES.with(|c| c.set(false));
        (least * 1e6, alone)
    }
    let sides: Vec<(P, P)> = (0..n).map(|k| (tip(k), tip((k + 1) % n))).collect();
    for asked in [true, false] {
        println!(
            "sides asked {asked}: f64 {:?} (µs, pairs cleared of 36), Interval {:?}",
            timed::<f64>(&sides, band, asked),
            timed::<Interval>(&sides, band, asked)
        );
    }
}

/// PROBE 7. What the reader's record holds of a pair, with the sides asked and not.
#[test]
fn j7_the_readers_record_either_road() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let cases: [(&str, [P; 4], bool); 4] = [
        ("apart", [[0.0, 0.0], [1.0, 0.0], [0.2, 0.5], [0.8, 0.7]], false),
        ("a corner", [[0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [1.0, 1.0]], true),
        ("crossing", [[0.0, 0.0], [1.0, 0.0], [0.5, -1.0], [0.5, 1.0]], false),
        ("parallel, three escalations apart", [[0.0, 0.0], [1.0, 0.0], [0.0, 3e-8], [1.0, 3e-8]], false),
    ];
    for (label, pts, joined) in cases {
        let case = Case { pts, joined, kind: 99 };
        fn logged<T: StoresFoot>(case: &Case, band: Band) -> Vec<String> {
            let [a, b, c, d] = case.pts;
            let vertices: &[(SpanEnd, SpanEnd)] = if case.joined {
                &[(SpanEnd::Stop, SpanEnd::Start)]
            } else {
                &[]
            };
            let pair = InOnePlane::in_sketch(sketch::<T>(a, b).unwrap(), sketch::<T>(c, d).unwrap());
            let pair = pair.sharing(vertices, band);
            let mut out = Vec::new();
            for asked in [true, false] {
                J7_NO_SIDES.with(|c| c.set(!asked));
                let bracket = Bracket::open();
                let got = pair.meet(band);
                let log = bracket.finish();
                J7_NO_SIDES.with(|c| c.set(false));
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
                out.push(format!(
                    "sides asked {asked}: {} | verdicts {verdicts:?} | open {open:?} | marks {}",
                    class(&got, vertices),
                    log.marks.len()
                ));
            }
            out
        }
        println!("{label}:");
        for line in logged::<f64>(&case, band) {
            println!("   f64      {line}");
        }
        for line in logged::<Interval>(&case, band) {
            println!("   Interval {line}");
        }
    }
}
