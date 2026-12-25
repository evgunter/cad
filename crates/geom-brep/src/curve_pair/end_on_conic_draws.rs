//! Review rows for the record of an answer.
#![allow(
// A scratch instrument, never merged. Add `#[cfg(test)] mod end_on_conic_draws;` to
// curve_pair.rs and run
//   RV_N=1500 RV_SEED=23 cargo test -p geom-brep --lib -- --exact --nocapture \\
//     curve_pair::end_on_conic_draws::draws_of_ends_on_a_conic
// Where the tree has no `meet_by_route`, read `meet`. RV_SYM=1 draws symbolic boxes.
    clippy::unwrap_used,
    clippy::panic,
    clippy::pedantic,
    missing_docs,
    dead_code
)]
use std::sync::Arc;

use geom::{Circle, Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};

use super::{Hit, Meeting, MeetingKind, Meetings, Span, SpanEnd, meet};

type Boxed = Sym<Interval>;
const Z: f64 = 1e-9;

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

fn sym_box<R>(lo: f64, hi: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: env("RV_TERMS", 4096.0) as usize,
        max_degree: 128,
    };
    let read = || {
        let all = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), all, lo, hi))
    };
    with_session_rules(budget, SymRules::shipped(), read).0
}

fn iv(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

#[derive(Debug, PartialEq, Clone)]
struct Said {
    answer: Result<String, String>,
    record: Vec<(geom_core::Predicate, Sign)>,
    open: Vec<String>,
}

fn spelled<T: Real>(met: &Meetings<T>) -> String {
    let at = |hit: &Hit<T>| match hit {
        Hit::On { .. } => 'o',
        Hit::End(SpanEnd::Start) => 'S',
        Hit::End(SpanEnd::Stop) => 'T',
    };
    let kind = |kind: &MeetingKind<T>| match kind {
        MeetingKind::Crossing => "X".into(),
        MeetingKind::Touch { parting } => format!("{:?}{:?}", parting.of_first, parting.of_second),
        MeetingKind::AtEnd => "end".into(),
        MeetingKind::Along => "along".into(),
        MeetingKind::Undecided => "?".into(),
    };
    let list = |list: &[Meeting<T>]| {
        let mut all: Vec<_> = list
            .iter()
            .map(|m| format!("{}{} {}", at(&m.on_a), at(&m.on_b), kind(&m.kind)))
            .collect();
        all.sort();
        all
    };
    format!(
        "{:?} {:?} beside {:?} open {}",
        met.shared,
        list(&met.points),
        list(&met.beside),
        met.undecided.is_some()
    )
}

fn said<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>) -> Said {
    let bracket = Bracket::open();
    let met = meet(a, b, band());
    let log = bracket.finish();
    Said {
        answer: match &met {
            Ok(m) => Ok(spelled(m)),
            Err(e) => Err(format!("{:?}", e.fault).chars().take(60).collect()),
        },
        record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.source.predicate))
            .collect(),
    }
}

/// A straight spline of speed 1 from the origin along `x`.
fn rail<T: StoresFoot>() -> Curve3<T> {
    let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
    let net = vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
    let net = NurbsCurve3::new(knots, net, vec![1.0; 2]).unwrap();
    Curve3::Nurbs(Arc::new(net.fixture_at(T::from_f64)))
}

fn bow<T: StoresFoot>() -> Curve3<T> {
    let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap());
    let net = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.5, 0.3, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    ];
    let net = NurbsCurve3::new(knots, net, vec![1.0; 3]).unwrap();
    Curve3::Nurbs(Arc::new(net.fixture_at(T::from_f64)))
}

fn overlap<T: StoresFoot>(p: T, curve: fn() -> Curve3<T>) -> Said {
    let k = T::from_f64;
    let (a, b) = (curve(), curve());
    said(
        &Span::new(&a, (k(0.2), k(0.5))),
        &Span::new(&b, (k(0.5) - p, k(0.8))),
    )
}

#[test]
fn probe_a_short_overlap_of_one_spline() {
    for m in [
        0.5, 1.5, 5.0, 9.0, 10.5, 12.0, 15.0, 19.0, 19.9, 20.1, 21.0, 25.0, 40.0,
    ] {
        eprintln!("rail {m}: {:?}", overlap::<f64>(m * Z, rail));
        eprintln!("bow {m}: {:?}", overlap::<f64>(m * Z, bow));
    }
    for (lo, hi) in [(19.0, 21.0), (15.0, 25.0), (19.9, 20.1), (18.0, 60.0)] {
        eprintln!(
            "box rail {lo} {hi}: {:?}",
            sym_box(lo * Z, hi * Z, |p| overlap(p, rail))
        );
        eprintln!(
            "ibox rail {lo} {hi}: {:?}",
            overlap(iv(lo * Z, hi * Z), rail)
        );
        eprintln!(
            "box bow {lo} {hi}: {:?}",
            sym_box(lo * Z, hi * Z, |p| overlap(p, bow))
        );
        eprintln!("ibox bow {lo} {hi}: {:?}", overlap(iv(lo * Z, hi * Z), bow));
    }
}

/// What a draw is compared by: the answer sorted, the answer in its order,
/// how much is open, whether the record is empty.
#[derive(Clone, Debug, PartialEq)]
struct Full {
    ok: Option<String>,
    ordered: String,
    refused: String,
    open: usize,
    empty: bool,
}

fn full<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> Full {
    let bracket = Bracket::open();
    let met = meet(a, b, band);
    let log = bracket.finish();
    let one = |m: &Meeting<T>| {
        spelled(&Meetings {
            shared: None,
            points: vec![m.clone()],
            beside: Box::default(),
            undecided: None,
        })
    };
    let all = |l: &[Meeting<T>]| l.iter().map(one).collect::<Vec<_>>().join(";");
    let (ok, ordered, refused) = match &met {
        Ok(m) => (Some(spelled(m)), all(&m.points), String::new()),
        Err(e) => {
            let name: String = format!("{:?}", e.fault)
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect();
            let mut found: Vec<_> = e.found.iter().map(one).collect();
            found.sort();
            (
                None,
                String::new(),
                format!("{name} {found:?} {} {:?}", e.unplaced, e.shared),
            )
        }
    };
    Full {
        ok,
        ordered,
        refused,
        open: log.escalations.len(),
        empty: log.verdicts.is_empty() && log.escalations.is_empty(),
    }
}

/// kind, then: x, y, turn, size, ratio, t0, t1. `foot` is the parameter at
/// (x, y), where the curve runs along `turn`.
fn curve<T: StoresFoot>(kind: usize, q: &[T], tilt: T) -> (Curve3<T>, (T, T)) {
    let (s, c) = (q[2].sin(), q[2].cos());
    let z = T::zero();
    // The curve's plane turned about its tangent at the foot.
    let (ts, tc) = (tilt.sin(), tilt.cos());
    let along = Vec3::new(c, s, z);
    let side = Vec3::new(z - s * tc, c * tc, ts);
    let up = Vec3::new(s * ts, z - c * ts, tc);
    let foot = Point3::new(q[0], q[1], z);
    let curve = match kind {
        0 => Curve3::line(foot, UnitVec3::squared(along)),
        1 => Curve3::Circle(Circle::new(
            Frame::new(foot + side * q[3], up, along),
            Size::fixture(q[3]),
        )),
        // The foot is the flat vertex of the ellipse, or the tip.
        2 => Curve3::Ellipse(Ellipse::new(
            Frame::new(foot + side * (q[3] * q[4]), up, along),
            Size::fixture(q[3]),
            Size::fixture(q[3] * q[4]),
        )),
        _ => Curve3::Ellipse(Ellipse::new(
            Frame::new(foot + side * q[3], up, side),
            Size::fixture(q[3]),
            Size::fixture(q[3] * q[4]),
        )),
    };
    (curve, (q[5], q[6]))
}

fn foot_of(kind: usize) -> f64 {
    use core::f64::consts::{FRAC_PI_2, PI};
    [0.0, -FRAC_PI_2, -FRAC_PI_2, PI][kind]
}

fn drawn(seed: u64, n: usize, eps: f64, sym: bool) {
    let mut rng = test_utils::fuzz::Rng::from_seed(seed);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (mut checked, mut open, mut errs, mut none) = (0usize, 0usize, 0usize, 0usize);
    let (mut order, mut bad, mut refuses, mut found, mut empties) = (0, 0, 0, 0, 0);
    let mut kinds = [[0usize; 4]; 4];
    let mut tally = [0usize; 6];
    for draw in 0..n {
        if draw % 500 == 499 {
            eprintln!(
                "seed {seed} eps {eps:e} sym {sym}: checked {checked} open {open} box-errs {errs} none {none} BAD {bad} ORDER {order} REFUSES {refuses} FOUND {found} EMPTY {empties} kinds {kinds:?}"
            );
        }
        let (ka, kb) = (rng.below(4), rng.below(4));
        let near = |r: &mut test_utils::fuzz::Rng| match r.below(4) {
            0 => 0.0,
            1 => r.range(-1.5, 1.5) * eps,
            2 => r.range(-25.0, 25.0) * eps,
            _ => r.range(-1.0, 1.0) * 10f64.powf(r.range(-7.0, -2.0)),
        };
        let mut q = [0.0f64; 15];
        for (at, kind) in [(0, ka), (7, kb)] {
            q[at + 3] = rng.log_uniform(0.02, 20.0);
            q[at + 4] = [rng.log_uniform(1e-3, 1.0), rng.range(0.2, 1.0)][rng.below(2)];
            let foot = foot_of(kind);
            let reach = |r: &mut test_utils::fuzz::Rng| match r.below(3) {
                0 => r.log_uniform(1e-6, 1e-1),
                _ => r.range(0.1, 3.1),
            };
            q[at + 5] = foot - reach(&mut rng);
            q[at + 6] = foot + reach(&mut rng);
            if kind != 0 && rng.below(6) == 0 {
                q[at + 6] = q[at + 5] + core::f64::consts::TAU;
            }
        }
        q[1] = near(&mut rng);
        q[2] = match rng.below(4) {
            0 => 0.0,
            1 => core::f64::consts::PI + near(&mut rng),
            2 => rng.log_uniform(1e-8, 1e-2),
            _ => rng.range(-3.0, 3.0),
        };
        q[14] = match rng.below(5) {
            0 => near(&mut rng),
            1 => rng.range(-1.5, 1.5),
            _ => 0.0,
        };
        if rng.below(8) == 0 {
            // Two of one curve.
            q[10] = q[3];
            q[11] = q[4];
        }
        if ka == 0 && kb == 0 && rng.below(2) == 0 {
            // Two lines nearly one, over an overlap of any length.
            q[2] = rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-9.0, -5.0));
            let (lo, len) = (rng.range(-1.0, 0.0), rng.log_uniform(1e-8, 1.0));
            q[5] = lo;
            q[6] = lo + len;
            q[12] = q[5 + rng.below(2)] + near(&mut rng);
            q[13] = q[12] + rng.log_uniform(1e-8, 1.0);
        }
        let flip = rng.below(2) == 0;
        fn read<T: StoresFoot>(
            p: T,
            which: usize,
            q: &[f64; 15],
            k: (usize, usize),
            flip: bool,
            band: Band,
        ) -> Full {
            read2(p, None, which, q, k, flip, band)
        }
        fn read2<T: StoresFoot>(
            p: T,
            two: Option<(usize, T)>,
            which: usize,
            q: &[f64; 15],
            k: (usize, usize),
            flip: bool,
            band: Band,
        ) -> Full {
            let mut v: Vec<T> = (0..15)
                .map(|i| if i == which { p } else { T::from_f64(q[i]) })
                .collect();
            if let Some((at, x)) = two {
                v[at] = x;
            }
            let (a, sa) = curve(k.0, &v[..7], v[14]);
            let (b, sb) = curve(k.1, &v[7..14], T::zero());
            let (a, b) = (Span::new(&a, sa), Span::new(&b, sb));
            if flip {
                full(&b, &a, band)
            } else {
                full(&a, &b, band)
            }
        }
        // Set some ends beside a place the wide spans meet.
        if rng.below(2) == 0 {
            let v = q;
            let (a, sa) = curve::<f64>(ka, &v[..7], v[14]);
            let (b, sb) = curve::<f64>(kb, &v[7..14], 0.0);
            if let Ok(m) = meet(&Span::new(&a, sa), &Span::new(&b, sb), band) {
                if !m.points.is_empty() {
                    let m = &m.points[rng.below(m.points.len())];
                    for (hit, at) in [(&m.on_a, 0), (&m.on_b, 7)] {
                        if let (Hit::On { t, .. }, true) = (hit, rng.below(3) > 0) {
                            let speed = if [ka, kb][at / 7] == 0 {
                                1.0
                            } else {
                                q[at + 3]
                            };
                            let end = at + 5 + rng.below(2);
                            q[end] = t + near(&mut rng) / speed;
                        }
                    }
                }
            }
        }
        if q[5] + 1e-9 > q[6] || q[12] + 1e-9 > q[13] {
            continue;
        }
        let which = loop {
            let w = rng.below(15);
            let kind = if w < 7 { ka } else { kb };
            let of = w % 7;
            if w == 14 || of < 3 || of > 4 || (of == 3 && kind != 0) || (of == 4 && kind > 1) {
                break w;
            }
        };
        let c = q[which];
        let k = (ka, kb);
        let member = |x: f64| read(x, which, &q, k, flip, band);
        if env("RV_REFUSED", 0.0) > 0.0 && {
            let f = member(c);
            f.ok.is_some() || f.open > 0
        } {
            continue;
        }
        if env("RV_TWO", 0.0) > 0.0 {
            let other = loop {
                let w = rng.below(15);
                if w != which && (w == 14 || w % 7 < 3 || w % 7 > 4) {
                    break w;
                }
            };
            let scale = rng.log_uniform(0.01, 10.0);
            let hash = |x: f64| {
                (x.to_bits().wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 11) as f64 / (1u64 << 52) as f64
                    - 1.0
            };
            let member = |x: f64| {
                let y = q[other] + scale * (x - c).abs() * hash(x).clamp(-1.0, 1.0);
                read2(x, Some((other, y)), which, &q, k, flip, band)
            };
            let big = |x0: f64, x1: f64| {
                let r = scale * (c - x0).max(x1 - c) * (1.0 + 1e-12);
                read2(
                    iv(x0, x1),
                    Some((other, iv(q[other] - r, q[other] + r))),
                    which,
                    &q,
                    k,
                    flip,
                    band,
                )
            };
            if which < 14 && which % 7 > 2 && which % 7 < 5 && c < 1e-2 {
                continue;
            }
            if let Some(tale) = grown(c, eps, (1.0, 1.0), &member, &big, &mut tally) {
                eprintln!(
                    "{tale}\n   two {other} by {scale:e} seed {seed} draw {draw} kinds {k:?} flip {flip} which {which} q {q:?}"
                );
            }
            if draw % 100 == 99 || env("RV_REFUSED", 0.0) > 0.0 {
                eprintln!("GROWN draws {draw} [closed bad order refuses found empty] {tally:?}");
            }
            continue;
        }
        if env("RV_GROW", 1.0) > 0.0 {
            let big = |x0: f64, x1: f64| {
                if sym {
                    sym_box(x0, x1, |p| read(p, which, &q, k, flip, band))
                } else {
                    read(iv(x0, x1), which, &q, k, flip, band)
                }
            };
            if which < 14 && which % 7 > 2 && which % 7 < 5 && c < 1e-2 {
                continue;
            }
            let lop = [(1.0, 1.0), (0.0, 1.0), (1.0, 0.0)][rng.below(3)];
            if let Some(tale) = grown(c, eps, lop, &member, &big, &mut tally) {
                eprintln!(
                    "{tale}\n   seed {seed} draw {draw} kinds {k:?} flip {flip} which {which} q {q:?}"
                );
            }
            if draw % 100 == 99 || env("RV_REFUSED", 0.0) > 0.0 {
                eprintln!("GROWN draws {draw} [closed bad order refuses found empty] {tally:?}");
            }
            continue;
        }
        let first = member(c);
        let same = |x: f64| member(x).ok == first.ok;
        let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let mut step = eps * 1e-2;
        let most = if which < 14 && which % 7 > 2 && which % 7 < 5 {
            0.4 * c
        } else {
            1e-1
        };
        while step < most && same(c + side * step) {
            step *= 1.7;
        }
        if step >= most {
            continue;
        }
        let (mut lo, mut hi) = (step / 1.7, step);
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if same(c + side * mid) {
                lo = mid
            } else {
                hi = mid
            }
        }
        let turn = c + side * hi;
        let tiny = |r: &mut test_utils::fuzz::Rng| match r.below(4) {
            0 => 0.0,
            1 => turn.abs() * f64::EPSILON * r.range(0.0, 5.0),
            2 => eps * r.log_uniform(1e-4, 20.0),
            _ => hi * r.log_uniform(0.01, 2.0),
        };
        let (one, two) = match rng.below(3) {
            // From the pose to the turn, short of it or past it.
            0 => (c, turn + side * tiny(&mut rng)),
            1 => (c - side * tiny(&mut rng), turn - side * tiny(&mut rng)),
            // About the turn.
            _ => (turn - side * tiny(&mut rng), turn + side * tiny(&mut rng)),
        };
        let (x0, x1) = (one.min(two), one.max(two));
        if !(x0 < x1) || (most < 1e-1 && x0 <= 0.0) {
            continue;
        }
        let boxed = if sym {
            sym_box(x0, x1, |p| read(p, which, &q, k, flip, band))
        } else {
            read(iv(x0, x1), which, &q, k, flip, band)
        };
        empties += usize::from(boxed.empty);
        if boxed.open > 0 {
            open += 1;
            continue;
        }
        if boxed.ok.is_none() {
            errs += 1;
        }
        checked += 1;
        kinds[ka][kb] += 1;
        let mut xs: Vec<f64> = (0..=12)
            .map(|j| x0 + (x1 - x0) * f64::from(j) / 12.0)
            .collect();
        xs.extend([x1, turn.clamp(x0, x1), c.clamp(x0, x1)]);
        for x in xs {
            let m = member(x);
            empties += usize::from(m.empty);
            let tell = |what: &str| {
                eprintln!(
                    "{what} seed {seed} draw {draw} kinds {k:?} flip {flip} which {which} in [{x0:e},{x1:e}] at {x:e} q {q:?}\n   box {boxed:?}\n   mem {m:?}"
                );
            };
            match (&boxed.ok, &m.ok) {
                (Some(_), Some(_)) if boxed.ok != m.ok => {
                    bad += 1;
                    if bad < 12 {
                        tell("BAD")
                    }
                    break;
                }
                (Some(_), Some(_)) if boxed.ordered != m.ordered => {
                    order += 1;
                    if order < 5 {
                        tell("ORDER")
                    }
                    break;
                }
                (Some(_), None) => {
                    refuses += 1;
                    if refuses < 6 {
                        tell("REFUSES")
                    }
                    break;
                }
                (None, Some(_)) => none += 1,
                (None, None) if m.open == 0 && m.refused != boxed.refused => {
                    found += 1;
                    if found < 6 {
                        tell("FOUND")
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    eprintln!(
        "seed {seed} eps {eps:e} sym {sym}: checked {checked} open {open} box-errs {errs} none {none} BAD {bad} ORDER {order} REFUSES {refuses} FOUND {found} EMPTY {empties} kinds {kinds:?}"
    );
}

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

#[test]
fn draws_of_closed_forms() {
    let (n, seed) = (env("RV_N", 300.0) as usize, env("RV_SEED", 1.0) as u64);
    drawn(seed, n, env("RV_EPS", Z), env("RV_SYM", 1.0) > 0.0);
}

fn net<T: StoresFoot>(deg: usize, pts: &[[f64; 2]], shift: [T; 2]) -> Curve3<T> {
    let n = pts.len();
    let mut knots = vec![0.0; deg + 1];
    let inner = n - deg - 1;
    knots.extend((1..=inner).map(|i| i as f64 / (inner + 1) as f64));
    knots.extend(vec![1.0; deg + 1]);
    let knots = Knots::from(KnotVector::clamped(knots, deg).unwrap());
    let at = pts.iter().map(|p| Point3::new(p[0], p[1], 0.0)).collect();
    let net = NurbsCurve3::new(knots, at, vec![1.0; n]).unwrap();
    let by = Vec3::new(shift[0], shift[1], T::zero());
    Curve3::Nurbs(Arc::new(net.fixture_at(T::from_f64).map_points(|p| p + by)))
}

/// A spline against a line, a circle, another spline, or itself.
fn spline_drawn(seed: u64, n: usize, eps: f64) {
    let mut rng = test_utils::fuzz::Rng::from_seed(seed);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (mut checked, mut open, mut errs, mut order, mut bad, mut refuses, mut found, mut empties) =
        (0, 0, 0, 0, 0, 0, 0, 0);
    let mut whats = [0usize; 5];
    let mut tally = [0usize; 6];
    for draw in 0..n {
        let what = rng.below(5);
        let deg = 2 + rng.below(2);
        let count = deg + 1 + rng.below(2);
        let near = |r: &mut test_utils::fuzz::Rng| match r.below(3) {
            0 => r.range(-25.0, 25.0) * eps,
            1 => r.range(-1.0, 1.0) * 10f64.powf(r.range(-7.0, -2.0)),
            _ => 0.0,
        };
        // Bunched rows at times: a fast change of a small speed.
        let bunch = [1.0, rng.log_uniform(1e-3, 1.0)][rng.below(2)];
        let flat = [1.0, rng.log_uniform(1e-3, 1.0)][rng.below(2)];
        let draw_net = |r: &mut test_utils::fuzz::Rng| -> Vec<[f64; 2]> {
            (0..count)
                .map(|i| {
                    let x = i as f64 / (count - 1) as f64 - 0.5;
                    let x = if i > 0 && i + 1 < count {
                        x * bunch + r.range(-0.1, 0.1) * bunch
                    } else {
                        x
                    };
                    [x, r.range(-0.4, 0.4) * flat]
                })
                .collect()
        };
        let pa = draw_net(&mut rng);
        let pb = draw_net(&mut rng);
        let ends = |r: &mut test_utils::fuzz::Rng| {
            let lo = [0.0, r.range(0.0, 0.4)][r.below(2)];
            let hi = [1.0, r.range(0.5, 1.0)][r.below(2)];
            (lo, hi)
        };
        let (a0, a1) = ends(&mut rng);
        let (mut b0, mut b1) = ends(&mut rng);
        let turn = rng.range(-1.5, 1.5) * [1.0, rng.log_uniform(1e-3, 1.0)][rng.below(2)];
        let rad = rng.log_uniform(0.05, 5.0);
        if what == 3 {
            // One spline: spans that end near each other's ends.
            match rng.below(3) {
                0 => b0 = a1 + near(&mut rng),
                1 => b0 = a0 + near(&mut rng),
                _ => b1 = a1 + near(&mut rng),
            }
        }
        b0 = b0.clamp(0.0, 0.999);
        b1 = b1.clamp(0.0, 1.0);
        if b0 + 1e-6 > b1 {
            b1 = 1.0;
        }
        // x, y, a0, a1, b0, b1, turn, radius
        let q = [near(&mut rng), near(&mut rng), a0, a1, b0, b1, turn, rad];
        let which = match what {
            3 => 2 + rng.below(4),
            _ => rng.below(8),
        };
        if (which == 7 && what != 1) || (which == 6 && what == 2) {
            continue;
        }
        let flip = rng.below(2) == 0;
        let read_one = |x: Option<f64>, over: (f64, f64)| -> Full {
            fn go<T: StoresFoot>(
                v: &[T],
                what: usize,
                deg: usize,
                pa: &[[f64; 2]],
                pb: &[[f64; 2]],
                flip: bool,
                band: Band,
            ) -> Full {
                let z = T::zero();
                let a = net(deg, pa, [v[0], v[1]]);
                let k = T::from_f64;
                let (b, sb) = match what {
                    0 | 4 => (
                        Curve3::line(
                            Point3::new(z, z, z),
                            UnitVec3::squared(Vec3::new(v[6].cos(), v[6].sin(), z)),
                        ),
                        (v[4] - k(0.5), v[5] - k(0.5)),
                    ),
                    1 => (
                        Curve3::Circle(Circle::new(
                            Frame::new(Point3::new(z, v[7], z), Vec3::unit_z(), Vec3::unit_x()),
                            Size::fixture(v[7]),
                        )),
                        (
                            k(-core::f64::consts::FRAC_PI_2) + (v[4] - k(0.5)) / v[7].min(k(1.0)),
                            k(-core::f64::consts::FRAC_PI_2) + (v[5] - k(0.5)) / v[7].min(k(1.0)),
                        ),
                    ),
                    2 => (net(deg, pb, [z, z]), (v[4], v[5])),
                    _ => (net(deg, pa, [v[0], v[1]]), (v[4], v[5])),
                };
                let (a, b) = (Span::new(&a, (v[2], v[3])), Span::new(&b, sb));
                if flip {
                    full(&b, &a, band)
                } else {
                    full(&a, &b, band)
                }
            }
            match x {
                Some(x) => {
                    let v: Vec<f64> = (0..8).map(|i| if i == which { x } else { q[i] }).collect();
                    go(&v, what, deg, &pa, &pb, flip, band)
                }
                None => {
                    let v: Vec<Interval> = (0..8)
                        .map(|i| {
                            if i == which {
                                iv(over.0, over.1)
                            } else {
                                Interval::from_f64(q[i])
                            }
                        })
                        .collect();
                    go(&v, what, deg, &pa, &pb, flip, band)
                }
            }
        };
        let member = |x: f64| read_one(Some(x), (0.0, 0.0));
        let c = q[which];
        let room = |x: f64| {
            !(2..6).contains(&which)
                || ((0.0..=1.0).contains(&x)
                    && (if which % 2 == 0 {
                        x + 1e-7 < q[which + 1]
                    } else {
                        x > q[which - 1] + 1e-7
                    }))
        };
        if env("RV_GROW", 1.0) > 0.0 {
            let big = |x0: f64, x1: f64| {
                if !room(x0) || !room(x1) || (which == 7 && x0 < 0.01) {
                    return Full {
                        ok: None,
                        ordered: String::new(),
                        refused: String::new(),
                        open: 1,
                        empty: false,
                    };
                }
                read_one(None, (x0, x1))
            };
            let lop = [(1.0, 1.0), (0.0, 1.0), (1.0, 0.0)][rng.below(3)];
            if let Some(tale) = grown(c, eps, lop, &member, &big, &mut tally) {
                eprintln!(
                    "{tale}\n   spline seed {seed} draw {draw} what {what} deg {deg} flip {flip} which {which} q {q:?} pa {pa:?} pb {pb:?}"
                );
            }
            whats[what] += 1;
            if draw % 20 == 19 {
                eprintln!(
                    "GROWN draws {draw} [closed bad order refuses found empty] {tally:?} {whats:?}"
                );
            }
            continue;
        }
        let first = member(c);
        let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let same = |x: f64| member(x).ok == first.ok;
        let mut step = eps * 1e-1;
        while step < 0.3 && room(c + side * step) && same(c + side * step) {
            step *= 2.0;
        }
        if step >= 0.3 || !room(c + side * step) {
            continue;
        }
        let (mut lo, mut hi) = (step / 2.0, step);
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            if same(c + side * mid) {
                lo = mid
            } else {
                hi = mid
            }
        }
        let turn_at = c + side * hi;
        let tiny = eps * rng.log_uniform(1e-4, 20.0);
        let (one, two) = match rng.below(4) {
            0 => (turn_at - side * tiny, turn_at + side * tiny * rng.unit()),
            1 => (c, turn_at + side * tiny),
            2 => (turn_at - side * hi * rng.log_uniform(1e-3, 1.0), turn_at),
            _ => (
                turn_at + side * 1e-15,
                turn_at + side * hi * rng.log_uniform(1e-3, 1.0),
            ),
        };
        let (x0, x1) = (one.min(two), one.max(two));
        if !(x0 < x1) || !room(x0) || !room(x1) || (which == 7 && x0 < 0.01) {
            continue;
        }
        let boxed = read_one(None, (x0, x1));
        empties += usize::from(boxed.empty);
        if boxed.open > 0 {
            open += 1;
            continue;
        }
        errs += usize::from(boxed.ok.is_none());
        checked += 1;
        whats[what] += 1;
        let mut xs: Vec<f64> = (0..=8)
            .map(|j| x0 + (x1 - x0) * f64::from(j) / 8.0)
            .collect();
        xs.extend([x1, turn_at.clamp(x0, x1)]);
        for x in xs {
            let m = member(x);
            empties += usize::from(m.empty);
            let tell = |w: &str| {
                eprintln!(
                    "{w} seed {seed} draw {draw} what {what} deg {deg} flip {flip} which {which} in [{x0:e},{x1:e}] at {x:e} q {q:?} pa {pa:?} pb {pb:?}\n   box {boxed:?}\n   mem {m:?}"
                );
            };
            match (&boxed.ok, &m.ok) {
                (Some(_), Some(_)) if boxed.ok != m.ok => {
                    bad += 1;
                    if bad < 12 {
                        tell("BAD")
                    }
                    break;
                }
                (Some(_), Some(_)) if boxed.ordered != m.ordered => {
                    order += 1;
                    if order < 5 {
                        tell("ORDER")
                    }
                    break;
                }
                (Some(_), None) => {
                    refuses += 1;
                    if refuses < 6 {
                        tell("REFUSES")
                    }
                    break;
                }
                (None, None) if m.open == 0 && m.refused != boxed.refused => {
                    found += 1;
                    if found < 6 {
                        tell("FOUND")
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    eprintln!(
        "spline seed {seed} eps {eps:e}: checked {checked} open {open} box-errs {errs} BAD {bad} ORDER {order} REFUSES {refuses} FOUND {found} EMPTY {empties} whats {whats:?}"
    );
}

#[test]
fn draws_of_splines() {
    spline_drawn(
        env("RV_SEED", 1.0) as u64,
        env("RV_N", 100.0) as usize,
        env("RV_EPS", Z),
    );
}

/// Every bit of an answer at f64, one line a draw: run on two trees and diffed.
#[test]
fn dump_of_f64_answers() {
    use core::f64::consts::{PI, TAU};
    let mut rng = test_utils::fuzz::Rng::from_seed(env("RV_SEED", 1.0) as u64);
    let eps = env("RV_EPS", Z);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    for draw in 0..env("RV_N", 100.0) as usize {
        let (ka, kb) = (rng.below(5), rng.below(5));
        let near = |r: &mut test_utils::fuzz::Rng| match r.below(4) {
            0 => 0.0,
            1 => r.range(-1.5, 1.5) * eps,
            2 => r.range(-25.0, 25.0) * eps,
            _ => r.range(-1.0, 1.0) * 10f64.powf(r.range(-7.0, -2.0)),
        };
        let mut one = |kind: usize, r: &mut test_utils::fuzz::Rng, first: bool| {
            if kind == 4 {
                let pts: Vec<[f64; 2]> = (0..4)
                    .map(|i| {
                        [
                            i as f64 / 3.0 - 0.5 + r.range(-0.1, 0.1),
                            r.range(-0.3, 0.3),
                        ]
                    })
                    .collect();
                return (
                    net::<f64>(3, &pts, [0.0, if first { near(r) } else { 0.0 }]),
                    (0.0, r.range(0.3, 1.0)),
                );
            }
            let foot = foot_of(kind);
            let (lo, hi) = (foot - r.range(0.0, PI), foot + r.range(0.01, PI));
            let hi = if kind != 0 && r.below(5) == 0 {
                lo + TAU
            } else {
                hi
            };
            let turn = [0.0, r.log_uniform(1e-8, 1e-2), r.range(-3.0, 3.0), PI][r.below(4)];
            let (off, turn, tilt) = if first {
                (
                    near(r),
                    turn,
                    [0.0, 0.0, near(r), r.range(-1.5, 1.5)][r.below(4)],
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            let q = [
                0.0,
                off,
                turn,
                r.log_uniform(0.05, 5.0),
                r.log_uniform(1e-2, 1.0),
                lo,
                hi,
            ];
            curve::<f64>(kind, &q, tilt)
        };
        let (a, sa) = one(ka, &mut rng, true);
        let (b, sb) = if rng.below(6) == 0 {
            let lo = sa.0 + rng.range(-0.5, 0.9) * (sa.1 - sa.0);
            let lo = if ka == 4 { lo.max(0.0) } else { lo };
            (
                a.clone(),
                (lo, if ka == 4 { 1.0 } else { sa.1 + near(&mut rng) }),
            )
        } else {
            one(kb, &mut rng, false)
        };
        let (a, b) = (Span::new(&a, sa), Span::new(&b, sb));
        for (x, y) in [(&a, &b), (&b, &a)] {
            let met = meet(x, y, band);
            println!("F64 {draw} {met:?}");
        }
    }
}

/// Boxes about `c` grown until they are left open, each that answers with
/// nothing open held to its members at its edges and between. `None` while no
/// member parts from its box.
fn grown(
    c: f64,
    eps: f64,
    lop: (f64, f64),
    member: &dyn Fn(f64) -> Full,
    boxed: &dyn Fn(f64, f64) -> Full,
    tally: &mut [usize; 6],
) -> Option<String> {
    let mut h = eps * 1e-3;
    let mut opened = 0;
    let mut out = None;
    let mut last = 0.0;
    let mut hold = |h: f64, tally: &mut [usize; 6]| -> bool {
        let (x0, x1) = (c - h * lop.0, c + h * lop.1);
        let b = boxed(x0, x1);
        if b.empty {
            tally[5] += 1;
        }
        if b.open > 0 {
            return false;
        }
        tally[0] += 1;
        for j in 0..=6 {
            let x = (x0 + (x1 - x0) * f64::from(j) / 6.0).min(x1);
            let m = member(x);
            let at = match (&b.ok, &m.ok) {
                (Some(_), Some(_)) if b.ok != m.ok => 1,
                (Some(_), Some(_)) if b.ordered != m.ordered => 2,
                (Some(_), None) => 3,
                (None, None) if m.open == 0 && m.refused != b.refused => 4,
                _ => 0,
            };
            if at > 0 {
                tally[at] += 1;
                let name = ["", "BAD", "ORDER", "REFUSES", "FOUND"][at];
                if out.is_none() && tally[at] < 6 {
                    out = Some(format!(
                        "{name} [{x0:e},{x1:e}] at {x:e}\n   box {b:?}\n   mem {m:?}"
                    ));
                }
                break;
            }
        }
        true
    };
    while h < 0.5 && opened < 3 {
        if hold(h, tally) {
            last = h;
            opened = 0;
        } else {
            opened += 1;
        }
        h *= 2.5;
    }
    // The widest that is closed, to a part in a hundred.
    let (mut lo, mut hi) = (last, 2.5 * last);
    for _ in 0..7 {
        let mid = 0.5 * (lo + hi);
        if last > 0.0 && hold(mid, tally) {
            lo = mid
        } else {
            hi = mid
        }
    }
    out
}

/// A spline that all but stops, crossed by a line at `p` past the stop: the
/// kind over a box against its members'.
#[test]
fn probe_the_kind_beside_a_stop() {
    let eps = env("RV_EPS", Z);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    fn read<T: StoresFoot>(p: T, turn: f64, lift: f64, flip: bool, band: Band) -> Full {
        let k = T::from_f64;
        // 4(t − ½)³ along x, and `lift` of a bow across it.
        let a = net::<T>(
            3,
            &[[-0.5, 0.0], [0.5, lift], [-0.5, lift], [0.5, 0.0]],
            [k(0.0), k(0.0)],
        );
        let b = Curve3::line(
            Point3::new(p, k(0.75 * lift), k(0.0)),
            UnitVec3::squared(Vec3::new(k(turn.cos()), k(turn.sin()), k(0.0))),
        );
        let (a, b) = (
            Span::new(&a, (k(0.0), k(1.0))),
            Span::new(&b, (k(-0.3), k(0.3))),
        );
        if flip {
            full(&b, &a, band)
        } else {
            full(&a, &b, band)
        }
    }
    let (mut closed, mut bad) = (0, 0);
    for turn in [1.5707963, 1.0, 0.3, 0.1, 0.03] {
        for lift in [0.0, 1e-6, 1e-3, 0.1] {
            for flip in [false, true] {
                eprintln!("at turn {turn} lift {lift:e} flip {flip}: closed {closed} bad {bad}");
                for e in (0..28).step_by(env("RV_STEP", 1.0) as usize) {
                    let p0 = eps * 10f64.powf(0.25 * f64::from(e));
                    for lambda in [1.02, 1.1, 1.3, 1.6, 2.0, 3.0, 5.0, 10.0] {
                        let p1 = p0 * lambda;
                        let b = read(iv(p0, p1), turn, lift, flip, band);
                        if b.open > 0 {
                            continue;
                        }
                        closed += 1;
                        for j in 0..=8 {
                            let x = (p0 + (p1 - p0) * f64::from(j) / 8.0).min(p1);
                            let m = read(x, turn, lift, flip, band);
                            if m.ok != b.ok || m.ordered != b.ordered {
                                bad += 1;
                                if bad < 15 {
                                    eprintln!(
                                        "KIND turn {turn} lift {lift:e} flip {flip} [{p0:e},{p1:e}] at {x:e}\n   box {b:?}\n   mem {m:?}"
                                    );
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("closed {closed} bad {bad}");
}

/// The pose of draw 11954 of seed 21, its line's height `p`.
fn thin_pose<T: StoresFoot>(p: T, flip: bool) -> Full {
    let q = [
        0.0,
        1.1192553841311744e-8,
        0.00016478116824724558,
        0.026618770854874293,
        0.0024595491506874748,
        -1.6634207485730723,
        0.2443793851422491,
        0.0,
        0.0,
        0.0,
        0.0280706116639888,
        0.4055709817191345,
        -2.219223239465819,
        -7.07700197422761e-5,
        1.0240404699734924,
    ];
    let v: Vec<T> = (0..15)
        .map(|i| if i == 8 { p } else { T::from_f64(q[i]) })
        .collect();
    let (a, sa) = curve(2, &v[..7], v[14]);
    let (b, sb) = curve(0, &v[7..14], T::zero());
    let (a, b) = (Span::new(&a, sa), Span::new(&b, sb));
    if flip {
        full(&b, &a, band())
    } else {
        full(&a, &b, band())
    }
}

#[test]
fn probe_the_thin_pose() {
    for flip in [false, true] {
        for i in -30..=30 {
            let p = f64::from(i) * 1e-10;
            eprintln!("THIN {flip} {p:e} {:?}", thin_pose(p, flip));
        }
        for (lo, hi) in [
            (-6.103515625000003e-10, 0.0),
            (-6.2e-10, -6.0e-10),
            (-6.103515625000003e-10, -6.1e-10),
            (-1e-9, 0.0),
            (-2e-9, -5e-10),
            (-6.5e-10, -6.4e-10),
        ] {
            eprintln!(
                "THINBOX {flip} [{lo:e},{hi:e}] {:?}",
                thin_pose(iv(lo, hi), flip)
            );
            eprintln!(
                "THINSYM {flip} [{lo:e},{hi:e}] {:?}",
                sym_box(lo, hi, |p| thin_pose(p, flip))
            );
        }
    }
}

#[test]
fn route_of_the_thin_pose() {
    fn route<T: StoresFoot>(p: T) -> String {
        let q = [
            0.0,
            1.1192553841311744e-8,
            0.00016478116824724558,
            0.026618770854874293,
            0.0024595491506874748,
            -1.6634207485730723,
            0.2443793851422491,
            0.0,
            0.0,
            0.0,
            0.0280706116639888,
            0.4055709817191345,
            -2.219223239465819,
            -7.07700197422761e-5,
            1.0240404699734924,
        ];
        let v: Vec<T> = (0..15)
            .map(|i| if i == 8 { p } else { T::from_f64(q[i]) })
            .collect();
        let (a, sa) = curve(2, &v[..7], v[14]);
        let (b, sb) = curve(0, &v[7..14], T::zero());
        let (a, b) = (Span::new(&a, sa), Span::new(&b, sb));
        let bracket = Bracket::open();
        let met = super::meet_by_route(&a, &b, band());
        let log = bracket.finish();
        let v: Vec<_> = log
            .verdicts
            .iter()
            .map(|v| format!("{:?}{:?}", v.predicate, v.sign))
            .collect();
        let e: Vec<_> = log
            .escalations
            .iter()
            .map(|v| format!("{:?}", v.source))
            .collect();
        format!("{}\n   met {met:?}\n   open {}", v.join(" "), e.join(" | "))
    }
    eprintln!("ROUTE member -8e-10 {}", route(-8e-10));
    eprintln!("ROUTE member -5e-10 {}", route(-5e-10));
    eprintln!("ROUTE member 0 {}", route(0.0));
    eprintln!("ROUTE sym {}", sym_box(-1e-9, 0.0, route));
    eprintln!("ROUTE iv {}", route(iv(-6.1e-10, 0.0)));
}

/// v: size, ratio, foot angle, off along y, turn, tilt, line start, line end,
/// arc start, arc end. The line runs through the conic's point at the foot
/// angle, lifted by `off`, its direction the tangent there turned.
fn end_on_conic<T: StoresFoot>(
    v: &[T; 10],
    tangent: [f64; 2],
) -> (Curve3<T>, Curve3<T>, (T, T), (T, T)) {
    let z = T::zero();
    let k = T::from_f64;
    let e = Ellipse::new(
        Frame::new(Point3::new(z, z, z), Vec3::unit_z(), Vec3::unit_x()),
        Size::fixture(v[0]),
        Size::fixture(v[0] * v[1]),
    );
    let at = Point3::new(v[0] * v[2].cos(), v[0] * v[1] * v[2].sin() + v[3], z);
    let (s, c) = (v[4].sin(), v[4].cos());
    let (tx, ty) = (k(tangent[0]), k(tangent[1]));
    let flat = Vec3::new(tx * c - ty * s, tx * s + ty * c, z);
    let dir = UnitVec3::squared(flat * v[5].cos() + Vec3::unit_z() * v[5].sin());
    (
        Curve3::Ellipse(e),
        Curve3::line(at, dir),
        (v[8], v[9]),
        (v[6], v[7]),
    )
}

#[test]
fn draws_of_ends_on_a_conic() {
    let (n, seed, eps) = (
        env("RV_N", 100.0) as usize,
        env("RV_SEED", 1.0) as u64,
        env("RV_EPS", Z),
    );
    let sym = env("RV_SYM", 0.0) > 0.0;
    let mut rng = test_utils::fuzz::Rng::from_seed(seed);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let [mut closed, mut bad, mut refuses, mut newly, mut both] = [0usize; 5];
    for draw in 0..n {
        let sign = |r: &mut test_utils::fuzz::Rng| if r.below(2) == 0 { 1.0 } else { -1.0 };
        let a = rng.log_uniform(0.02, 20.0);
        let ratio = [rng.log_uniform(1e-3, 1.0), rng.log_uniform(0.1, 1.0)][rng.below(2)];
        let foot = [0.0, -core::f64::consts::FRAC_PI_2, rng.range(-3.0, 3.0)][rng.below(3)]
            + sign(&mut rng) * rng.log_uniform(1e-7, 1e-1);
        let (tx, ty) = (-foot.sin(), ratio * foot.cos());
        let l = tx.hypot(ty);
        let tangent = [tx / l, ty / l];
        let mut q = [
            a,
            ratio,
            foot,
            [0.0, rng.range(-1.0, 1.0) * eps][rng.below(2)],
            sign(&mut rng) * rng.log_uniform(1e-7, 1e-1),
            [0.0, rng.range(-1.5, 1.5), rng.log_uniform(1e-8, 1e-2)][rng.below(3)],
            -rng.log_uniform(1e-3, 3.0),
            [0.0, rng.range(-1.0, 1.0) * eps][rng.below(2)],
            foot - rng.range(0.1, 2.0),
            foot + rng.range(0.1, 2.0),
        ];
        if rng.below(2) == 0 {
            (q[6], q[7]) = (-q[7], -q[6]);
        }
        let which = [3, 4, 5, 6, 7, 1, 2, 0][rng.below(8)];
        let flip = rng.below(2) == 0;
        fn read<T: StoresFoot>(
            p: T,
            which: usize,
            q: &[f64; 10],
            tangent: [f64; 2],
            flip: bool,
            band: Band,
        ) -> (Full, Vec<(geom_core::Predicate, Sign)>) {
            let v: [T; 10] =
                core::array::from_fn(|i| if i == which { p } else { T::from_f64(q[i]) });
            let (e, l, se, sl) = end_on_conic(&v, tangent);
            let (a, b) = (Span::new(&e, se), Span::new(&l, sl));
            let (a, b) = if flip { (b, a) } else { (a, b) };
            let got = full(&a, &b, band);
            let bracket = Bracket::open();
            let _ = super::meet_by_route(&a, &b, band);
            (
                got,
                bracket
                    .finish()
                    .verdicts
                    .iter()
                    .map(|v| (v.predicate, v.sign))
                    .collect(),
            )
        }
        let c = q[which];
        let mut h = eps * 1e-2;
        let mut opened = 0;
        while h < 0.2 * [1.0, c.abs()][usize::from(which < 2)] && opened < 3 {
            let (x0, x1) = (c - h, c + h);
            let (b, route) = if sym {
                sym_box(x0, x1, |p| read(p, which, &q, tangent, flip, band))
            } else {
                read(iv(x0, x1), which, &q, tangent, flip, band)
            };
            h *= 2.0;
            if b.open > 0 || b.ok.is_none() {
                opened += 1;
                continue;
            }
            closed += 1;
            let (mid, mid_route) = read(c, which, &q, tangent, flip, band);
            let certified = mid.ok == b.ok && mid.open == 0;
            let parts_on_main = mid_route != route;
            for j in 0..=8 {
                let x = (x0 + (x1 - x0) * f64::from(j) / 8.0).min(x1);
                let (m, _) = read(x, which, &q, tangent, flip, band);
                if m.ok == b.ok {
                    continue;
                }
                let kind = if m.ok.is_some() {
                    bad += 1;
                    "BAD"
                } else {
                    refuses += 1;
                    "REFUSES"
                };
                if certified {
                    if parts_on_main { newly += 1 } else { both += 1 }
                }
                if m.ok.is_some() || (certified && parts_on_main && newly < 6) || refuses < 4 {
                    eprintln!(
                        "{kind} certified {certified} main-parts {parts_on_main} draw {draw} flip {flip} which {which} [{x0:e},{x1:e}] at {x:e} q {q:?} tangent {tangent:?}\n   box {b:?}\n   mem {m:?}"
                    );
                }
                break;
            }
        }
        if draw % 200 == 199 {
            eprintln!(
                "ENDS draws {draw} closed {closed} bad {bad} refuses {refuses} certified-here-parted-on-main {newly} certified-on-both {both}"
            );
        }
    }
}

/// An ellipse of semi-axes 1 and `b` and a line that ends at its lowest
/// point, `p` above it, leaning by `lean`.
fn line_to_the_lowest_point<T: StoresFoot>(
    p: T,
    b: f64,
    lean: f64,
    tilt: f64,
    flip: bool,
) -> (Full, Vec<(geom_core::Predicate, Sign)>) {
    let k = T::from_f64;
    let frame = Frame::new(
        Point3::new(k(0.0), k(0.0), k(0.0)),
        Vec3::unit_z(),
        Vec3::unit_x(),
    );
    let e = Curve3::Ellipse(Ellipse::new(
        frame,
        Size::fixture(k(1.0)),
        Size::fixture(k(b)),
    ));
    let dir = UnitVec3::squared(Vec3::new(k(1.0), k(lean), k(tilt)));
    let l = Curve3::line(Point3::new(k(0.0), k(-b) + p, k(0.0)), dir);
    let (e, l) = (
        Span::new(&e, (k(-2.5), k(-0.5))),
        Span::new(&l, (k(-1.0), k(0.0))),
    );
    let (a, b) = if flip { (l, e) } else { (e, l) };
    let got = full(&a, &b, band());
    let bracket = Bracket::open();
    let _ = super::meet_by_route(&a, &b, band());
    (
        got,
        bracket
            .finish()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect(),
    )
}

#[test]
fn scan_the_lowest_point() {
    for b in [0.3, 0.5, 0.1] {
        for lean in [0.001, 0.003, 0.01, 0.03, 0.1, -0.003, -0.01] {
            for tilt in [0.0, 1e-4] {
                for h in [1e-10, 2e-10, 4e-10, 8e-10] {
                    let read = |p: f64| line_to_the_lowest_point(p, b, lean, tilt, false);
                    let (bx, br) = line_to_the_lowest_point(iv(-h, h), b, lean, tilt, false);
                    let (sx, _) =
                        sym_box(-h, h, |p| line_to_the_lowest_point(p, b, lean, tilt, false));
                    let (mid, mr) = read(0.0);
                    let differ: Vec<f64> = (0..=20)
                        .map(|j| h * (f64::from(j) / 10.0 - 1.0))
                        .filter(|&p| read(p).0.ok != mid.ok)
                        .collect();
                    let sure = |f: &Full| f.open == 0 && f.ok.is_some();
                    if (sure(&bx) || sure(&sx)) && !differ.is_empty() {
                        eprintln!(
                            "LOW b {b} lean {lean} tilt {tilt} h {h:e} iv {} sym {} mid {:?} open {} same route {} differ {} first {:?}",
                            sure(&bx),
                            sure(&sx),
                            mid.ok,
                            mid.open,
                            br == mr,
                            differ.len(),
                            read(differ[0]).0
                        );
                    }
                }
            }
        }
    }
}

/// **The sixth**: a line that ends on an ellipse's lowest point, leaning by
/// a hundredth in the ellipse's plane and a ten-thousandth out of it, its height
/// boxed within the zero. The box and its middle answer one meeting, at the
/// line's end, and leave nothing open. Members of the box read a
/// crossing inside both spans besides, tens of zeros from that end, and
/// leave the stretch between undecided.
#[test]
fn a_box_that_answers_leaves_no_member_undecided() {
    let (b, lean, tilt, h) = (0.5, 0.01, 1e-4, 8.0 * 1e-10);
    for flip in [false, true] {
        let read = |p: f64| line_to_the_lowest_point(p, b, lean, tilt, flip);
        let (boxed, box_route) =
            sym_box(-h, h, |p| line_to_the_lowest_point(p, b, lean, tilt, flip));
        let (middle, route) = read(0.0);
        assert!(
            boxed.open == 0 && boxed.ok.is_some(),
            "the box answers: {boxed:?}"
        );
        assert_eq!(
            (&middle.ok, middle.open),
            (&boxed.ok, 0),
            "as its middle does"
        );
        let mut wrong = Vec::new();
        for j in 0..=20 {
            let p = h * (f64::from(j) / 10.0 - 1.0);
            let member = read(p).0;
            if member.ok != boxed.ok {
                wrong.push(format!("{p:e}: {member:?}"));
            }
        }
        let k = route
            .iter()
            .zip(&box_route)
            .take_while(|(x, y)| x == y)
            .count();
        eprintln!(
            "SIXTH flip {flip} routes equal {} ({} and {}), part at {k}: {:?} against {:?}",
            route == box_route,
            box_route.len(),
            route.len(),
            box_route.get(k),
            route.get(k)
        );
        assert!(
            wrong.is_empty(),
            "flip {flip}: {} of 21 members part: {}",
            wrong.len(),
            wrong.join("\n")
        );
    }
}
