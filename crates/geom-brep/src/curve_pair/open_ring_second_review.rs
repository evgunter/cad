//! **The second review's rows and differentials for PR 10022. Never merge.**
//!
//! Five rows are red at 6f38e74fb0, by design: an overlap over a closed
//! span's seam (which survives listing the ends first); an overlap of 10 to 11 ε read as
//! one touch; an open ring decided off that stays on the log (on main too);
//! two ends at one root (the filed P1, on main too); an end across an arc's gap
//! joined to the end before it (on main too).
//!
//! The rest print a `TALLY` and are run by hand:
//! `RW_N=60000 RW_SEED=1 RW_KIND=0 cargo test -p geom-brep --lib rw_spans -- --ignored --nocapture`
//! (`RW_KIND`: 0 line, 1 circle, 2 ellipse, 3 cubic, 4 cubic on another net);
//! `rw_spans` measures an overlap with its pieces joined across a gap under the
//! zero, over a seam too ([`joined_pieces`]);
//! `rw_box_spans` (kinds 0 to 2) and `rw_box_pairs` take `RW_N` and `RW_SEED`.
//!
//! **At b14736f0f0** three rows are red: the two filed P1s, and
//! `rw_joined_vertices_inside_an_overlap`, which judges by the carriers' ends
//! where the decided reading is by the vertices. Added for that head:
//! `rw_box_seam` (`RW_KIND` 1 or 2), `rw_box_record` (`RW_NEAR=1` for ends
//! within 25 ε), `rw_joined_seam` and `rw_periodic_overlaps`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    dead_code
)]
use super::{Hit, MeetFault, MeetRefusal, Meetings, Span, meet};
use geom::curves::NurbsCurve3;
use geom::{Curve3, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}
const E: f64 = 1e-9;
type Boxed = Sym<Interval>;
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() * k as f64) as usize
    }
    fn l(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
    fn s(&mut self) -> f64 {
        if self.u() < 0.5 { 1.0 } else { -1.0 }
    }
}
fn envn(k: &str, d: usize) -> usize {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
fn has_run<T: geom_core::Real>(m: &Meetings<T>) -> bool {
    m.shared.is_some()
        && m.points
            .iter()
            .any(|m| matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })))
}

fn shape<T: StoresFoot>(kind: usize) -> Curve3<T> {
    let k = T::from_f64;
    let o = || Point3::new(k(0.0), k(0.0), k(0.0));
    match kind {
        0 => Curve3::line(o(), UnitVec3::exact_x()),
        1 => Curve3::circle(o(), Vec3::unit_z(), Size::fixture(k(0.5)), Vec3::unit_x()),
        2 => Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(o(), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(k(0.5)),
            Size::fixture(k(0.3)),
        )),
        _ => {
            let c = [
                [0.0, 0.0, 0.0],
                [0.3, 0.4, 0.0],
                [0.8, -0.2, 0.1],
                [1.1, 0.3, 0.0],
            ];
            let p = |i: usize| Point3::new(k(c[i][0]), k(c[i][1]), k(c[i][2]));
            let (kn, net) = if kind == 3 {
                (
                    vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    (0..4).map(p).collect::<Vec<_>>(),
                )
            } else {
                // One knot in at 0.5.
                let half = k(0.5);
                let m = |a: Point3<T>, b: Point3<T>| a + (b - a) * half;
                (
                    vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
                    vec![p(0), m(p(0), p(1)), m(p(1), p(2)), m(p(2), p(3)), p(3)],
                )
            };
            let n = net.len();
            let kn = Knots::from(KnotVector::clamped(kn, 3).unwrap()).fixture_at(T::from_f64);
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(kn, net, vec![k(1.0); n]).unwrap(),
            ))
        }
    }
}

/// An overlap past the escalation is a run or a refusal, also where the
/// other span's middle lies within the zero of its end.
#[test]
fn rw_witness_at_an_overlaps_end() {
    let mut wrong = Vec::new();
    for kind in [0, 1, 2] {
        let c = shape::<f64>(kind);
        let speed = [1.0, 0.5, 0.3][kind];
        for l in [10.2, 10.5, 10.8, 11.5] {
            for off in [0.0, 0.5, 0.9] {
                let a = Span::new(&c, (-1.0, 1.0));
                let b = Span::new(&c, (-off * E / speed, (l - off) * E / speed));
                for (o, m) in [meet(&a, &b, band()), meet(&b, &a, band())]
                    .iter()
                    .enumerate()
                {
                    if m.as_ref().is_ok_and(|m| !has_run(m)) {
                        wrong.push(format!(
                            "kind {kind}, {l} long, {off} before the middle, order {o}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The components of the overlap of two parameter spans, as parameters.
fn comps(a: (f64, f64), b: (f64, f64), p: Option<f64>) -> Vec<(f64, f64)> {
    let ks: Vec<f64> = p.map_or(vec![0.0], |p| (-3..=3).map(|k| k as f64 * p).collect());
    ks.iter()
        .map(|k| (a.0.max(b.0 + k), a.1.min(b.1 + k)))
        .collect()
}

/// The overlap's pieces joined where less than the zero parts them along the
/// curve, over a seam too: each piece's length in metres, a long one `1e12`.
/// `metres` measures a short parameter interval.
fn joined_pieces(
    pieces: &[(f64, f64)],
    p: Option<f64>,
    metres: impl Fn(f64, f64) -> f64,
) -> Vec<f64> {
    let long = |x: f64, y: f64| if y - x > 1e-3 { 1e12 } else { metres(x, y) };
    let mut ps: Vec<(f64, f64)> = pieces.iter().copied().filter(|(x, y)| y > x).collect();
    ps.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    // (first start, last end, length so far)
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    for (x, y) in ps {
        match out.last_mut() {
            Some(l) if long(l.1, x.max(l.1)) < 0.98 => {
                l.2 += long(l.1, x.max(l.1)) + long(x, y);
                l.1 = y;
            }
            _ => out.push((x, y, long(x, y))),
        }
    }
    if let (Some(p), true) = (p, out.len() > 1) {
        let (first, last) = (out[0], out[out.len() - 1]);
        let over = first.0 + p;
        if long(last.1.min(over), over) < 0.98 {
            let gap = long(last.1.min(over), over);
            out[0].2 += gap + last.2;
            out.pop();
        }
    }
    out.into_iter().map(|l| l.2).collect()
}

/// The measure itself: two pieces either side of a seam are one.
#[test]
fn rw_pieces_join_over_a_seam() {
    let m = |x: f64, y: f64| (y - x) / E;
    let near = |got: Vec<f64>, want: &[f64]| {
        assert!(
            got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-3),
            "{got:?} for {want:?}"
        );
    };
    let (seam, gap) = ([(0.0, 9.9 * E), (TAU - 0.9 * E, TAU)], 0.4 * E);
    near(joined_pieces(&seam, Some(TAU), m), &[10.8]);
    near(
        joined_pieces(&[(0.0, 9.0 * E), (TAU - gap - E, TAU - gap)], Some(TAU), m),
        &[10.4],
    );
    near(
        joined_pieces(
            &[(0.0, 9.0 * E), (TAU - 4.0 * E, TAU - 3.0 * E)],
            Some(TAU),
            m,
        ),
        &[9.0, 1.0],
    );
    near(joined_pieces(&seam, None, m), &[9.9, 0.9]);
}

/// Two spans of one curve, their ends about each other's ends, middles and
/// quarters, against the overlaps they are drawn from.
#[test]
#[ignore = "a differential, run by hand"]
fn rw_spans() {
    let (n, kind) = (envn("RW_N", 60000), envn("RW_KIND", 0));
    let mut rng = R(envn("RW_SEED", 1) as u64 * 1000 + kind as u64);
    let all = std::env::var("RW_ALL").is_ok();
    let ca = shape::<f64>(if kind == 4 { 3 } else { kind });
    let cb = shape::<f64>(kind);
    let closed = kind == 1 || kind == 2;
    let p = closed.then_some(TAU);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    let (dom0, dom1) = match kind {
        0 => (-2.0, 2.0),
        1 | 2 => (-PI, PI),
        _ => (0.0, 1.0),
    };
    let clip = |x: f64| {
        if closed || kind == 0 {
            x
        } else {
            x.clamp(dom0, dom1)
        }
    };
    let speed = |t: f64| ca.deriv(clip(t)).norm();
    for i in 0..n {
        let a0 = rng.r(dom0, dom1);
        let a1 = match rng.n(6) {
            0 if closed => a0 + TAU,
            1 if closed => a0 + TAU - rng.l(0.3 * E, 60.0 * E) / speed(a0),
            2 => a0 + rng.l(1.0 * E, 100.0 * E) / speed(a0),
            _ => a0 + rng.r(0.05, 0.95) * if closed { TAU } else { dom1 - a0 },
        };
        let (a0, a1) = (clip(a0), clip(a1));
        let m = 0.5 * (a0 + a1);
        // b's first end about a landmark, its second about another or near the first.
        let marks = [
            a0,
            a1,
            m,
            0.5 * (a0 + m),
            0.5 * (m + a1),
            m + PI,
            a0 + TAU,
            a1 - TAU,
        ];
        let near = |rng: &mut R, t: f64| {
            let d = match rng.n(4) {
                0 => rng.r(-1.0, 1.0),
                1 => rng.r(-12.0, 12.0),
                2 => rng.r(-25.0, 25.0),
                _ => rng.s() * rng.l(1.0, 1e4),
            };
            t + d * E / speed(t)
        };
        let k = if closed { 8 } else { 5 };
        let i0 = rng.n(k);
        let b0 = clip(near(&mut rng, marks[i0]));
        let b1 = match rng.n(4) {
            0 => rng.r(dom0, dom1),
            1 => b0 + rng.s() * rng.l(8.0 * E, 45.0 * E) / speed(b0),
            _ => {
                let j = rng.n(k);
                near(&mut rng, marks[j])
            }
        };
        let (mut b0, mut b1) = (b0, clip(b1));
        if b1 < b0 {
            std::mem::swap(&mut b0, &mut b1);
        }
        if closed && b1 - b0 > TAU {
            b1 -= TAU;
            if b1 < b0 {
                std::mem::swap(&mut b0, &mut b1);
            }
        }
        // One draw in eight: a closed span, or one short of it by less than
        // the zero, and a short span over its seam.
        let (mut a0, mut a1) = (a0, a1);
        if closed && rng.n(8) == 0 {
            let v = speed(a0);
            a1 = a0 + TAU
                - if rng.u() < 0.5 {
                    0.0
                } else {
                    rng.r(0.0, 0.95) * E / v
                };
            let l = rng.r(8.0, 24.0);
            let into = if rng.u() < 0.5 {
                rng.r(0.0, 1.5)
            } else {
                rng.r(0.0, l)
            };
            let (x, y) = if rng.u() < 0.5 {
                (into, l - into)
            } else {
                (l - into, into)
            };
            (b0, b1) = (a0 - x * E / v, a0 + y * E / v);
            if rng.u() < 0.3 {
                // The closed one second in the pair, too.
                std::mem::swap(&mut a0, &mut b0);
                std::mem::swap(&mut a1, &mut b1);
            }
        }
        // No span is longer than a turn.
        if closed && (a1 - a0).max(b1 - b0) > TAU + 1e-15 {
            continue;
        }
        if (b1 - b0) * speed(b0) < 0.5 * E {
            continue;
        }
        let q = |t: f64| ca.eval(t);
        let len = |(s, t): (f64, f64)| {
            let c = (q(clip(s)) - q(clip(t))).norm() / E;
            if t < s {
                -c
            } else if t - s > 1e-3 {
                1e12
            } else {
                c
            }
        };
        let pieces = comps((a0, a1), (b0, b1), p);
        let mut ls = joined_pieces(&pieces, p, |x, y| (q(clip(x)) - q(clip(y))).norm() / E);
        if ls.is_empty() {
            // Apart or touching: the least gap, negative.
            ls.extend(pieces.into_iter().map(len).filter(|l| *l > -30.0));
        }
        ls.sort_by(|x, y| y.partial_cmp(x).unwrap());
        // The same component twice where the spans' namings meet at a seam.
        let big = ls.first().copied().unwrap_or(-1e12);
        let past = ls.iter().filter(|l| **l > 10.02).count();
        let ends = [a0, a1, b0, b1].map(q);
        let (mut gap, mut twenty) = (false, false);
        for x in 0..4 {
            for y in 0..x {
                let d = (ends[x] - ends[y]).norm() / E;
                gap |= d > 0.98 && d < 10.03;
                twenty |= (10.03..20.1).contains(&d);
            }
        }
        let own = [
            (ends[0] - ends[1]).norm() / E,
            (ends[2] - ends[3]).norm() / E,
        ];
        let (a, b) = (Span::new(&ca, (a0, a1)), Span::new(&cb, (b0, b1)));
        let mut keys = Vec::new();
        for (o, (s, t)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
            let met = meet(s, t, band());
            let key = match &met {
                Err(r) => format!(
                    "refused gap={gap} twenty={twenty}{}",
                    match r.fault {
                        MeetFault::Escalated(_) => "",
                        _ => " OTHER",
                    }
                ),
                Ok(m) => {
                    let run = has_run(m);
                    // Runs of On/On witnesses in distinct components.
                    let far = m.points.iter().any(|x| {
                        m.points
                            .iter()
                            .any(|y| (x.point - y.point).norm() > 20.0 * E)
                    });
                    if run && big < 0.98 {
                        "PHANTOM".into()
                    } else if !run && big > 11.05 {
                        "SILENT past 11".into()
                    } else if !run && big > 10.02 {
                        "SILENT 10..11".into()
                    } else if run && past > 1 && ls[1] < 20.1 {
                        format!(
                            "SECOND 10..20 unsaid, own ends 8..22: {}",
                            own.iter().any(|d| (7.9..22.1).contains(d))
                        )
                    } else if !run && big > -0.98 && m.points.is_empty() {
                        "LOST TOUCH".into()
                    } else if !run && big < -1.02 && !m.points.is_empty() && !far {
                        "touch over a gap".into()
                    } else {
                        format!("right run={run}")
                    }
                }
            };
            if all {
                println!(
                    "OV {kind} {i} {o} {key} {}",
                    if met.is_ok() { "Ok" } else { "Err" }
                );
            }
            keys.push(met.is_ok());
            *tally.entry(key.clone()).or_default() += 1;
            let c = shown.entry(key.clone()).or_default();
            *c += 1;
            if *c <= 3 && !key.starts_with("right") && !key.starts_with("refused gap=true") {
                println!(
                    "  {key}: i={i}.{o} comps {ls:.3?} own {own:.3?} a=({a0:?},{a1:?}) b=({b0:?},{b1:?}) {}",
                    match &met {
                        Ok(m) => format!("n={}", m.points.len()),
                        Err(r) => format!("{:?}", r.fault).chars().take(150).collect(),
                    }
                );
            }
        }
        if keys[0] != keys[1] {
            let key = format!(
                "ORDER gap={gap} twenty={twenty} big={}",
                if big > 1e6 {
                    "long"
                } else if big > 20.0 {
                    ">20"
                } else if big > 10.0 {
                    "10..20"
                } else {
                    "<10"
                }
            );
            *tally.entry(key.clone()).or_default() += 1;
            let c = shown.entry(key.clone()).or_default();
            *c += 1;
            if *c <= 3 {
                println!(
                    "  {key}: i={i} Ok first {} comps {ls:.3?} own {own:.3?} a=({a0:?},{a1:?}) b=({b0:?},{b1:?})",
                    keys[0]
                );
            }
        }
    }
    for (k, v) in &tally {
        println!("TALLY {kind} {k}: {v}");
    }
}

fn shipped<X>(f: impl FnOnce() -> X) -> X {
    with_session_rules(
        SymBudget {
            max_terms: envn("RW_TERMS", 48),
            max_degree: 12,
        },
        SymRules::shipped(),
        f,
    )
    .0
}

/// Two spans of one curve with a boxed overlap: a box that answers has every
/// member's answer.
#[test]
#[ignore = "a differential, run by hand"]
fn rw_box_spans() {
    let (n, kind) = (envn("RW_N", 300), envn("RW_KIND", 0));
    let mut rng = R(envn("RW_SEED", 1) as u64 * 77 + kind as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let closed = kind == 1 || kind == 2;
    let sp = [1.0, 0.5, 0.3][kind];
    for i in 0..n {
        let (a0, a1) = match rng.n(4) {
            0 if closed => (0.0, TAU - rng.r(0.0, 25.0) * E / sp),
            1 if closed => (0.0, 5.0),
            _ => (-1.0, 1.0),
        };
        // b's ends: about a's end (or middle) `at`, moving by `t`.
        let at = [a0, a1, 0.5 * (a0 + a1)][rng.n(3)];
        let (d0, d1) = (rng.r(-25.0, 25.0) * E / sp, rng.r(-25.0, 25.0) * E / sp);
        let shape_b = rng.n(4);
        let (lo, hi) = (rng.r(-20.0, 20.0) * E / sp, 0.0);
        let top = if rng.u() < 0.3 { 1e6 } else { 20.0 };
        let hi = hi + lo + rng.l(0.05, top) * E / sp;
        fn ends<T: StoresFoot>(s: usize, at: f64, d0: f64, d1: f64, t: T) -> (T, T) {
            let k = T::from_f64;
            match s {
                0 => (k(at) + t, k(at + 0.83)),
                1 => (k(at - 0.83), k(at) + t),
                2 => (k(at + d0.min(d1)), k(at + d0.max(d1)) + t),
                _ => (k(at + d0) + t, k(at + d0) + t + k((d1 - d0).abs() + 1e-10)),
            }
        }
        for o in 0..2 {
            fn read<T: StoresFoot>(kind: usize, a: (f64, f64), b: (T, T), o: usize) -> Met<T> {
                let c = shape::<T>(kind);
                let a = Span::new(&c, (T::from_f64(a.0), T::from_f64(a.1)));
                let b = Span::new(&c, b);
                if o == 0 {
                    meet(&a, &b, band())
                } else {
                    meet(&b, &a, band())
                }
            }
            let boxed = shipped(|| {
                let t = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
                read::<Boxed>(kind, (a0, a1), ends(shape_b, at, d0, d1, t), o)
                    .map(|m| (has_run(&m), m.points.len()))
                    .ok()
            });
            let mut key = match boxed {
                None => "box refused".to_string(),
                Some(b) => format!("box ok run={}", b.0),
            };
            if let Some((run, _)) = boxed {
                for s in 0..=16 {
                    let t = lo + (hi - lo) * s as f64 / 16.0;
                    let b = ends::<f64>(shape_b, at, d0, d1, t);
                    if b.1 <= b.0 {
                        key = "falls".into();
                        break;
                    }
                    let big = comps((a0, a1), b, closed.then_some(TAU))
                        .into_iter()
                        .map(|(x, y)| (y - x) * sp / E)
                        .fold(f64::MIN, f64::max);
                    if !run && big > 10.1 || run && big < 0.9 {
                        key = format!(
                            "WRONG run={run} over {}",
                            if big > 11.1 {
                                "past 11"
                            } else {
                                "10..11 or none"
                            }
                        );
                        println!(
                            "  {key} i={i}.{o} a=({a0},{a1}) shape {shape_b} at {at} d {d0:e} {d1:e} box [{lo:e},{hi:e}] t={t:e} big={big}"
                        );
                        break;
                    }
                    match read::<f64>(kind, (a0, a1), b, o) {
                        Err(_) => key = format!("box ok run={run}, a member refuses"),
                        Ok(m) if has_run(&m) != run => {
                            key = "MEMBER DIFFERS".into();
                            println!("  {key} i={i}.{o} t={t:e}");
                            break;
                        }
                        Ok(_) => {}
                    }
                }
            }
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("TALLY box {kind} {k}: {v}");
    }
}

/// Line or circle against a circle in one plane, boxed, against the closed
/// form's own points at members: none unsaid where the box answers.
#[test]
#[ignore = "a differential, run by hand"]
fn rw_box_pairs() {
    let n = envn("RW_N", 200);
    let mut rng = R(envn("RW_SEED", 1) as u64 * 31 + 5);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    #[derive(Clone, Copy, Debug)]
    struct P {
        line: bool,
        r: f64,
        q: f64,
        way: f64,
        motion: usize,
        th: f64,
        sa: (f64, f64),
        sb: (f64, f64),
        off: f64,
    }
    // The fixed circle about 0 of radius r, the mover through J = r(cos th, sin th).
    fn pair<T: StoresFoot>(p: P, t: T) -> (Curve3<T>, Curve3<T>, (T, T), (T, T)) {
        let k = T::from_f64;
        let z = k(0.0);
        let (turn, shift) = match p.motion {
            0 => (t, k(p.off)),
            1 => (k(p.off), t),
            _ => (k(p.off), z),
        };
        let n = Vec3::new(k(p.th.cos()), k(p.th.sin()), z);
        let tan = Vec3::new(k(-p.th.sin()), k(p.th.cos()), z);
        let j = Point3::origin() + n * (k(p.r) + shift);
        let (s, c) = (turn.sin(), turn.cos());
        let (d, m) = (tan * c - n * s, n * c + tan * s);
        let a = Curve3::circle(
            Point3::origin(),
            Vec3::new(z, z, k(1.0)),
            Size::fixture(k(p.r)),
            Vec3::new(k(1.0), z, z),
        );
        let b = if p.line {
            Curve3::line(j, UnitVec3::squared(d))
        } else {
            // way +1: outside, its centre past J; -1 inside or around.
            Curve3::circle(
                j + m * k(p.way * p.q),
                Vec3::new(z, z, k(1.0)),
                Size::fixture(k(p.q)),
                m * k(-p.way),
            )
        };
        let mut sa = (k(p.th + p.sa.0), k(p.th + p.sa.1));
        if p.motion == 2 {
            sa = (k(p.th), k(p.th + TAU) - t * k(1.0 / p.r));
        }
        (a, b, sa, (k(p.sb.0), k(p.sb.1)))
    }
    fn truth(p: P, t: f64) -> Vec<Point3<f64>> {
        let (a, b, sa, sb) = pair::<f64>(p, t);
        let o = a.eval(0.0) + (a.eval(PI) - a.eval(0.0)) * 0.5;
        // sign changes of the distance along b, dense near its zero parameter
        let f = |u: f64| (b.eval(u) - o).norm() - p.r;
        let mut us: Vec<f64> = (0..=4000)
            .map(|i| sb.0 + (sb.1 - sb.0) * i as f64 / 4000.0)
            .collect();
        for e in 0..240 {
            let x = 1e-10 * 10f64.powf(e as f64 / 24.0);
            us.push(x);
            us.push(-x);
        }
        us.retain(|u| *u >= sb.0 && *u <= sb.1);
        us.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let mut out = Vec::new();
        for w in us.windows(2) {
            let (mut x, mut y) = (w[0], w[1]);
            if (f(x) > 0.0) == (f(y) > 0.0) {
                continue;
            }
            let up = f(y) > 0.0;
            for _ in 0..80 {
                let m = 0.5 * (x + y);
                if (f(m) > 0.0) == up { y = m } else { x = m }
            }
            let q = b.eval(0.5 * (x + y));
            let ang = (q - o).y.atan2((q - o).x);
            let ang = sa.0 + (ang - sa.0).rem_euclid(TAU);
            let clear = 15.0 * E;
            let ends = [a.eval(sa.0), a.eval(sa.1), b.eval(sb.0), b.eval(sb.1)];
            if ang < sa.1 && ends.iter().all(|e| (*e - q).norm() > clear) {
                out.push(q);
            }
        }
        out
    }
    for i in 0..n {
        let line = rng.u() < 0.4;
        let r = (1 + rng.n(8)) as f64 / 8.0;
        let way = rng.s();
        let q = loop {
            let q = (1 + rng.n(16)) as f64 / 8.0;
            if way > 0.0 || q != r {
                break q;
            }
        };
        let half = |rng: &mut R| match rng.n(3) {
            0 => (0.0, rng.r(0.3, 3.0)),
            1 => (-rng.r(0.3, 3.0), 0.0),
            _ => (-rng.r(0.3, 3.0), rng.r(0.3, 3.0)),
        };
        let motion = rng.n(3);
        let off = if rng.u() < 0.5 {
            0.0
        } else {
            rng.s() * rng.l(1e-9, 1e-2)
        };
        let p = P {
            line,
            r,
            q,
            way,
            motion,
            th: if rng.u() < 0.5 { 0.0 } else { rng.r(-3.0, 3.0) },
            sa: half(&mut rng),
            sb: half(&mut rng),
            off,
        };
        let lo = match rng.n(3) {
            0 => 0.0,
            1 => rng.l(1e-9, 1e-2),
            _ => {
                if motion == 2 {
                    0.0
                } else {
                    -rng.l(1e-9, 1e-2)
                }
            }
        };
        let hi = lo + rng.l(1e-9, 1e-2);
        for o in 0..2 {
            fn read<T: StoresFoot>(p: P, t: T, o: usize) -> Met<T> {
                let (a, b, sa, sb) = pair(p, t);
                let (a, b) = (Span::new(&a, sa), Span::new(&b, sb));
                if o == 0 {
                    meet(&a, &b, band())
                } else {
                    meet(&b, &a, band())
                }
            }
            let (boxed, left) = shipped(|| {
                let t = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
                let bracket = geom_core::k_stats::Bracket::open();
                let m = read::<Boxed>(p, t, o).map(|m| m.points.len()).ok();
                let esc = bracket.finish().escalations;
                if m.is_some() && !esc.is_empty() {
                    println!(
                        "  LOGGED i={i}.{o} box [{lo:e},{hi:e}] {p:?} n={m:?} {:?}",
                        esc.iter()
                            .map(|e| format!(
                                "{} open={}",
                                e.source.predicate.unwrap_or("?"),
                                e.source.edge_reach().above
                            ))
                            .collect::<Vec<_>>()
                    );
                }
                (m, esc.len())
            });
            let mut key = match boxed {
                None => "box refused".to_string(),
                Some(b) => format!("box ok n={b} logged={}", left > 0),
            };
            for s in 0..=14 {
                let t = match s {
                    0 => lo,
                    14 => hi,
                    s if s % 2 == 0 => lo + (hi - lo) * s as f64 / 14.0,
                    s => lo + (hi - lo) * 10f64.powf(-(s as f64) * 0.5),
                };
                let want = truth(p, t);
                let m = read::<f64>(p, t, o);
                if let Ok(m) = &m {
                    // One stretch with a listed meeting: nowhere past the escalation between.
                    let (_, bc, _, _) = pair::<f64>(p, t);
                    let oc = Point3::new(0.0, 0.0, 0.0);
                    let near = |x: Point3<f64>| bc.param_near(x, 0.5 * (p.sb.0 + p.sb.1)).unwrap();
                    let one = |x: Point3<f64>, y: Point3<f64>| {
                        let (u, v) = (near(x), near(y));
                        (0..=40).all(|i| {
                            ((bc.eval(u + (v - u) * i as f64 / 40.0) - oc).norm() - p.r).abs()
                                < 1.05e-8
                        })
                    };
                    if want
                        .iter()
                        .any(|q| !m.points.iter().any(|m| one(m.point, *q)))
                    {
                        *tally
                            .entry(format!("F64 UNSAID motion={motion} line={line}"))
                            .or_default() += 1;
                        println!(
                            "  F64 UNSAID i={i}.{o} t={t:e} {p:?} want {want:?} got {}",
                            m.points.len()
                        );
                    }
                }
                if let Some(nb) = boxed {
                    let bad = m.as_ref().is_ok_and(|m| m.points.len() != nb);
                    if bad {
                        key = "BOX DIFFERS".into();
                        println!(
                            "  {key} i={i}.{o} t={t:e} box [{lo:e},{hi:e}] n={nb} member {:?} truth {} {p:?}",
                            m.as_ref().map(|m| m.points.len()).ok(),
                            want.len()
                        );
                        break;
                    }
                }
            }
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("TALLY pairs {k}: {v}");
    }
}

/// **A candidate in an open ring and off a span leaves the ring's distance on
/// the log**, by either door, though the later reading decides it. Red at
/// 6f38e74fb0.
#[test]
fn rw_an_open_ring_decided_off_leaves_no_escalation() {
    use super::{Candidate, Found, Meeting, posed};
    let left = shipped(|| {
        let k = Boxed::from_f64;
        let p = Sym::param_over(
            ParamSymbol::new(1),
            Interval::from_bounds(0.0, 1e-3),
            0.0,
            1e-3,
        );
        let x = Curve3::line(Point3::new(k(0.0), k(0.0), k(0.0)), UnitVec3::exact_x());
        let y = Curve3::line(
            Point3::new(p, k(0.0), k(1.0)),
            UnitVec3::squared(Vec3::new(k(0.0), k(1.0), k(0.0))),
        );
        let (a, b) = (
            Span::new(&x, (k(-1.0), k(1.0))),
            Span::new(&y, (k(-1.0), k(1.0))),
        );
        let on = Hit::On {
            t: k(0.0),
            margin: geom_core::MarginDiag::value(0.0),
        };
        let mut found = Found::default();
        found.points.push(Meeting {
            point: Point3::new(k(0.0), k(0.0), k(0.0)),
            on_a: on,
            on_b: on,
        });
        let c = Candidate {
            point: Point3::new(p, k(0.0), k(0.0)),
            ta: p,
            tb: k(0.0),
            bound: None,
        };
        let bracket = geom_core::k_stats::Bracket::open();
        posed(&mut found, &a, &b, c, band());
        assert!(found.held.is_empty(), "read off");
        bracket.finish().escalations.len()
    });
    assert_eq!(
        left, 0,
        "the answer rests on the Off, and the open distance is still on the log"
    );
}

/// **Two ends at one root of two circles**: the P1 row's arc, against a
/// circle as well as a line, at gaps well past 40 ε. Red at 6f38e74fb0 and on
/// main: the other crossing goes unsaid.
#[test]
fn rw_two_ends_at_one_root_leave_the_other_crossing_unsaid() {
    let r = 0.375;
    let a = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(r),
        Vec3::unit_x(),
    );
    let mut wrong = Vec::new();
    for turn in [7e-4_f64, 1e-2] {
        for gap in [25.0, 40.0, 100.0, 1000.0] {
            for q in [None, Some(1.5), Some(-0.5)] {
                let j = Point3::new(r, 0.0, 0.0);
                let m = Vec3::new(turn.cos(), turn.sin(), 0.0);
                let b = match q {
                    None => Curve3::line(
                        j,
                        UnitVec3::squared(Vec3::new(-turn.sin(), turn.cos(), 0.0)),
                    ),
                    Some(q) => Curve3::circle(
                        j - m * q,
                        Vec3::unit_z(),
                        Size::fixture(f64::abs(q)),
                        m * q.signum(),
                    ),
                };
                let sa = (0.5 * gap * E / r, TAU - 0.5 * gap * E / r);
                let sb = (-0.2, 0.2);
                let sb = if q.is_some_and(|q| q < 0.0) {
                    (PI - 0.2, PI + 0.2)
                } else {
                    sb
                };
                let sb = if q == Some(-0.5) { (-0.2, 0.2) } else { sb };
                // The other crossing, by the sign of the distance along b past the joint.
                let f = |u: f64| (b.eval(u) - Point3::origin()).norm() - r;
                let other = (1..4000_i32)
                    .flat_map(|i| [i, -i])
                    .map(|i| (i as f64 * 5e-5, (i + i.signum()) as f64 * 5e-5))
                    .find(|&(u, v)| f(u) * f(v) < 0.0 && u.abs() > 1.5e-4);
                let Some((u, v)) = other else { continue };
                for (o, met) in [
                    meet(&Span::new(&a, sa), &Span::new(&b, sb), band()),
                    meet(&Span::new(&b, sb), &Span::new(&a, sa), band()),
                ]
                .iter()
                .enumerate()
                {
                    if let Ok(met) = met {
                        let mid = b.eval(0.5 * (u + v));
                        if !met.points.iter().any(|m| (m.point - mid).norm() < 1e-4) {
                            wrong.push(format!("turn {turn} gap {gap} circle {q:?} order {o}: {} listed, unsaid near {:.2e} m", met.points.len(), u));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The falling-span row's claim, and its rising twin.
#[test]
#[ignore = "prints"]
fn rw_falling() {
    let l = shape::<f64>(0);
    let a = Span::new(&l, (0.0, 1.0));
    for b in [(0.3, 1.5), (1.5, 0.3)] {
        let b = Span::new(&l, b);
        for m in [meet(&a, &b, band()), meet(&b, &a, band())] {
            println!(
                "FALL {:?}",
                m.map(|m| (m.shared, has_run(&m), m.points.len()))
                    .map_err(|_| ())
            );
        }
    }
}

/// **An arc's far end past its gap is no part of its near end's meeting**: a
/// line that ends at the arc's start and runs back over the gap past the arc's
/// stop, on the circle all the way and off the arc over the gap. Red at
/// 6f38e74fb0 and on main, where `joined_to_ends` reads the run on the other
/// span's carrier and drops the second meeting, 92 ε from the first.
#[test]
fn rw_an_end_across_a_gap_is_a_second_meeting() {
    let r = 0.875;
    let a = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(r),
        Vec3::unit_x(),
    );
    let mut wrong = Vec::new();
    for gap in [30.0, 92.0, 300.0] {
        for turn in [0.0, 1e-3, 6e-3] {
            let b = Curve3::line(
                Point3::new(r, 0.0, 0.0),
                UnitVec3::squared(Vec3::new(f64::sin(turn), f64::cos(turn), 0.0)),
            );
            let (a, b) = (
                Span::new(&a, (0.0, TAU - gap * E / r)),
                Span::new(&b, (-0.5, 0.0)),
            );
            let stop = a.carrier().eval(TAU - gap * E / r);
            let off = (b.carrier().eval(-gap * E) - stop).norm();
            if off > 0.9 * E {
                continue;
            }
            for (o, met) in [meet(&a, &b, band()), meet(&b, &a, band())]
                .iter()
                .enumerate()
            {
                let what = met.as_ref().map(|m| m.points.len()).ok();
                println!("GAP {gap} {turn} {o} {what:?}");
                if what == Some(1) {
                    wrong.push((gap, turn, o));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// **A span lying wholly on a closed one, over its seam, past the escalation**
/// is a run or a refusal: the seam's vertex stands inside the overlap.
#[test]
fn rw_an_overlap_over_a_seam_is_a_run_or_a_refusal() {
    let mut wrong = Vec::new();
    for kind in [1, 2] {
        let c = shape::<f64>(kind);
        let sp = [0.0, 0.5, 0.3][kind];
        for gap in [0.0, 0.4] {
            for (before, after) in [
                (0.9, 9.9),
                (0.5, 9.8),
                (9.9, 0.9 + gap),
                (0.9, 9.3),
                (5.0, 9.9),
            ] {
                let a = Span::new(&c, (0.0, TAU - gap * E / sp));
                let b = Span::new(&c, (-before * E / sp, after * E / sp));
                for (o, m) in [meet(&a, &b, band()), meet(&b, &a, band())]
                    .iter()
                    .enumerate()
                {
                    let ok = m.as_ref().map(|m| (m.points.len(), has_run(m))).ok();
                    println!("SEAM {kind} gap {gap} ({before}, {after}) {o} {ok:?}");
                    if before + after > 10.05 && ok.is_some_and(|m| !m.1) {
                        wrong.push((kind, gap, before, after, o));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Joined ends whose vertices stand inside the overlap. Green at 6f38e74fb0,
/// red with the ends listed first, by the carriers' ends and not the vertices'.
#[test]
fn rw_joined_vertices_inside_an_overlap() {
    use super::SpanEnd::{Start, Stop};
    let l = shape::<f64>(0);
    let at = |x: f64| Point3::new(x, 0.0, 0.0);
    let mut wrong = Vec::new();
    for len in [10.5, 11.0, 11.5, 11.9, 12.5] {
        for (p, q) in [(0.9, 0.9), (0.9, 0.0), (0.0, 0.9)] {
            let nested = (
                Span::new(&l, (-1.0, 1.3)),
                Span::new(&l, (0.0, len * E))
                    .joined(Start, at(p * E), band())
                    .joined(Stop, at((len - q) * E), band()),
            );
            let over = (
                Span::new(&l, (-1.0, len * E)).joined(Stop, at((len - q) * E), band()),
                Span::new(&l, (0.0, 1.3)).joined(Start, at(p * E), band()),
            );
            for (what, (a, b)) in [("nested", nested), ("over", over)] {
                for (o, m) in [meet(&a, &b, band()), meet(&b, &a, band())]
                    .iter()
                    .enumerate()
                {
                    if m.as_ref().is_ok_and(|m| !has_run(m)) {
                        wrong.push(format!("{what} {len} vertices in by {p}, {q}, order {o}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whole or nearly whole turns and a short span over the seam, one end or the
/// gap or the whole span moving over a box. An answer stands only where no
/// member has an overlap past the escalation, its pieces joined.
#[test]
#[ignore = "a differential, run by hand"]
fn rw_box_seam() {
    let (n, kind) = (envn("RW_N", 200), envn("RW_KIND", 1));
    let sp = [0.0, 0.5, 0.3][kind];
    let mut rng = R(envn("RW_SEED", 1) as u64 * 91 + kind as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let u = |x: f64| x * E / sp;
        // Metres in ε: a = (0, turn - short), b = (-before, after).
        let l = rng.r(1.0, 24.0);
        let into = [rng.r(0.0, 1.5), rng.r(0.0, l), l - rng.r(0.0, 1.5)][rng.n(3)];
        let short = [0.0, rng.r(0.0, 0.95), rng.r(0.0, 25.0)][rng.n(3)];
        let what = rng.n(4);
        let wide = if rng.u() < 0.2 { 1e5 } else { 12.0 };
        let w = rng.l(0.02, wide);
        let fixed = [short, into, l - into];
        fn read<T: StoresFoot>(
            kind: usize,
            sp: f64,
            f: [f64; 3],
            what: usize,
            t: T,
            o: usize,
        ) -> Met<T> {
            let k = |x: f64| T::from_f64(x * E / sp);
            let c = shape::<T>(kind);
            let zero = T::from_f64(0.0);
            let short = if what == 0 { k(f[0]) + t } else { k(f[0]) };
            let lo = zero - k(f[1]) - if what == 1 || what == 3 { t } else { zero };
            let hi = k(f[2]) + if what == 2 { t } else { zero } - if what == 3 { t } else { zero };
            let a = Span::new(&c, (zero, T::from_f64(TAU) - short));
            let b = Span::new(&c, (lo, hi));
            if o == 0 {
                meet(&a, &b, band())
            } else {
                meet(&b, &a, band())
            }
        }
        for o in 0..2 {
            let hi = u(w);
            let boxed = shipped(|| {
                let t =
                    Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(0.0, hi), 0.0, hi);
                read::<Boxed>(kind, sp, fixed, what, t, o)
                    .map(|m| (has_run(&m), m.points.len()))
                    .ok()
            });
            let mut key =
                boxed.map_or("box refused".to_string(), |b| format!("box ok run={}", b.0));
            if let Some((run, _)) = boxed {
                for s in 0..=20 {
                    let d = w * s as f64 / 20.0;
                    let (mut sh, mut x, mut y) = (fixed[0], fixed[1], fixed[2]);
                    match what {
                        0 => sh += d,
                        1 => x += d,
                        2 => y += d,
                        _ => {
                            x += d;
                            y -= d
                        }
                    }
                    if y <= -x {
                        key = "falls".into();
                        break;
                    }
                    let ps = comps((0.0, TAU - u(sh)), (-u(x), u(y)), Some(TAU));
                    let big = joined_pieces(&ps, Some(TAU), |p, q| (q - p) * sp / E)
                        .into_iter()
                        .fold(-1.0, f64::max);
                    if (!run && big > 10.03) || (run && big < 0.97) {
                        key = format!("WRONG run={run}");
                        println!(
                            "  {key} i={i}.{o} short, before, after {fixed:?} moving {what} by {w} at {d}: overlap {big}"
                        );
                        break;
                    }
                    if let Ok(m) = read::<f64>(kind, sp, fixed, what, u(d), o) {
                        if has_run(&m) != run {
                            key = "MEMBER DIFFERS".into();
                            println!("  {key} i={i}.{o}");
                            break;
                        }
                    }
                }
            }
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("TALLY seam {kind} {k}: {v}");
    }
}

type Rec = (Vec<(&'static str, geom_core::Sign)>, Vec<&'static str>);
fn recorded<X>(f: impl FnOnce() -> X) -> (X, Rec) {
    let bracket = geom_core::k_stats::Bracket::open();
    let x = f();
    let r = bracket.finish();
    let v = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
    (
        x,
        (
            v,
            r.escalations
                .iter()
                .map(|e| e.source.predicate.unwrap_or("?"))
                .collect(),
        ),
    )
}

/// The record of a box against its members', on spans of one curve as bodies
/// have them (`RW_NEAR` unset) and with ends set within 25 ε (`RW_NEAR=1`).
#[test]
#[ignore = "a differential, run by hand"]
fn rw_box_record() {
    let (n, near) = (envn("RW_N", 200), envn("RW_NEAR", 0) == 1);
    let mut rng = R(envn("RW_SEED", 1) as u64 * 17 + 3);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    #[derive(Clone, Copy, Debug)]
    struct P {
        pose: usize,
        line: bool,
        r: f64,
        x: f64,
        y: f64,
        d: f64,
        moves: usize,
        turned: f64,
    }
    fn read<T: StoresFoot>(p: P, t: T, o: usize) -> Met<T> {
        let k = T::from_f64;
        let z = k(0.0);
        let m = |i: usize| if p.moves == i { t } else { z };
        let r = k(p.r) + m(0);
        let (x, y) = (k(p.x) + m(1), k(p.y) + m(2));
        let (ca, cb) = if p.line {
            let at = |s: T| Point3::new(s, k(0.25), z);
            (
                Curve3::line(at(m(3)), UnitVec3::exact_x()),
                Curve3::line(at(m(3) + k(p.turned)), UnitVec3::exact_x()),
            )
        } else {
            let c = Point3::new(m(3), k(0.25), z);
            let u = Vec3::new(k(p.turned.cos()), k(p.turned.sin()), z);
            (
                Curve3::circle(c, Vec3::unit_z(), Size::fixture(r), Vec3::unit_x()),
                Curve3::circle(c, Vec3::unit_z(), Size::fixture(r), u),
            )
        };
        let full = if p.line { k(4.0) } else { k(TAU) };
        // a and b in one curve's parameter; b's is named from `turned`.
        let e = k(p.d);
        let (a, b) = match p.pose {
            // the rest of the rim, or the next edge along
            0 => ((z, x), (x + e, full)),
            // apart
            1 => ((z, x), (x + k(0.3), x + k(0.3) + y * k(0.2))),
            // a full rim and an arc from its seam
            2 => ((z, full), (e, y)),
            // a full rim and an arc elsewhere in it
            3 => ((z, full), (x * k(0.5), x * k(0.5) + y * k(0.3))),
            // one the first part of the other
            4 => ((z, full), (e, x)),
            // laid over an end
            _ => ((z, x), (x * k(0.5), x + y * k(0.1))),
        };
        let off = k(p.turned);
        let (a, b) = (Span::new(&ca, a), Span::new(&cb, (b.0 - off, b.1 - off)));
        if o == 0 {
            meet(&a, &b, band())
        } else {
            meet(&b, &a, band())
        }
    }
    for i in 0..n {
        let line = rng.u() < 0.4;
        let p = P {
            pose: rng.n(6),
            line,
            r: (1 + rng.n(12)) as f64 / 8.0,
            x: rng.r(0.4, 2.0),
            y: rng.r(0.4, 3.0),
            d: if near { rng.r(-25.0, 25.0) * E } else { 0.0 },
            moves: rng.n(4),
            turned: if rng.u() < 0.5 { 0.0 } else { rng.r(-0.5, 0.5) },
        };
        let w = rng.l(1e-7, 1e-1);
        let lo = if rng.u() < 0.5 { 0.0 } else { -0.5 * w };
        for o in 0..2 {
            let (boxed, rec) = shipped(|| {
                let t = Sym::param_over(
                    ParamSymbol::new(1),
                    Interval::from_bounds(lo, lo + w),
                    lo,
                    lo + w,
                );
                recorded(|| {
                    read::<Boxed>(p, t, o)
                        .map(|m| (m.shared.is_some(), has_run(&m), m.points.len()))
                        .ok()
                })
            });
            let kind = if p.line { "line" } else { "arc" };
            let mut key = match boxed {
                None => format!("{kind} pose {} refused", p.pose),
                Some(_) if !rec.1.is_empty() => {
                    format!("{kind} pose {} ok, escalation left {}", p.pose, rec.1[0])
                }
                Some(_) => format!("{kind} pose {} ok, one record", p.pose),
            };
            if boxed.is_some() && rec.1.is_empty() {
                for s in 0..=8 {
                    let t = lo + w * s as f64 / 8.0;
                    let (m, r) = recorded(|| read::<f64>(p, t, o));
                    if m.is_err() {
                        continue;
                    }
                    if r.0 != rec.0 {
                        let same = |v: &[(&'static str, geom_core::Sign)]| {
                            v.iter().filter(|v| v.0 == "curve_pair_meet_same").count()
                        };
                        let by =
                            r.0.iter()
                                .zip(&rec.0)
                                .find(|(a, b)| a != b)
                                .map_or("length".into(), |(a, b)| format!("{a:?}/{b:?}"));
                        key = format!(
                            "{kind} pose {} PARTED meet_same {} by {by}",
                            p.pose,
                            if same(&r.0) == same(&rec.0) {
                                "alike"
                            } else {
                                "DIFFERS"
                            }
                        );
                        shown += 1;
                        if shown < 12 {
                            println!(
                                "  {key} i={i}.{o} t={t:e} box [{lo:e}, {:e}] {p:?} {} against {}",
                                lo + w,
                                r.0.len(),
                                rec.0.len()
                            );
                        }
                        break;
                    }
                }
            }
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("TALLY rec {k}: {v}");
    }
}

/// A whole or nearly whole turn and a short span over its seam, every end
/// joined to a vertex up to the zero off it: silent past the escalation,
/// between the short span's vertices.
#[test]
#[ignore = "a differential, run by hand"]
fn rw_joined_seam() {
    use super::SpanEnd::{Start, Stop};
    let mut rng = R(envn("RW_SEED", 1) as u64 * 13 + 1);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..envn("RW_N", 20000) {
        let kind = 1 + rng.n(2);
        let sp = [0.0, 0.5, 0.3][kind];
        let c = shape::<f64>(kind);
        let u = |x: f64| x * E / sp;
        let short = if rng.u() < 0.3 { 0.0 } else { rng.r(0.0, 1.9) };
        let l = rng.r(7.0, 16.0);
        let x = if rng.u() < 0.6 {
            rng.r(0.0, 2.0)
        } else {
            rng.r(0.0, l)
        };
        let (x, y) = if rng.u() < 0.5 {
            (x, l - x)
        } else {
            (l - x, x)
        };
        // A vertex between a's two ends, within the zero of both.
        let v = c.eval(u(-short
            + rng
                .r(
                    short - 0.95_f64.min(short).max(short - 0.95),
                    0.95_f64.min(short),
                )
                .clamp(0.0, short)));
        let (p, q) = (rng.r(-0.95, 0.95), rng.r(-0.95, 0.95));
        let (vb, wb) = (c.eval(u(-x + p)), c.eval(u(y + q)));
        let whole = (0.0, TAU - u(short));
        let fits = whole_ends(&c, whole)
            .iter()
            .all(|e| (*e - v).norm() < 0.97 * E);
        if !fits {
            continue;
        }
        let a = Span::new(&c, whole)
            .joined(Start, v, band())
            .joined(Stop, v, band());
        let b = Span::new(&c, (u(-x), u(y)))
            .joined(Start, vb, band())
            .joined(Stop, wb, band());
        let long = (vb - wb).norm() / E;
        for (o, m) in [meet(&a, &b, band()), meet(&b, &a, band())]
            .iter()
            .enumerate()
        {
            let key = match m {
                Err(_) => "refused".into(),
                Ok(m) if !has_run(m) && long > 10.03 => {
                    println!(
                        "  SILENT i={i}.{o} kind {kind} short {short} x {x} y {y} p {p} q {q}: {long}"
                    );
                    "SILENT".to_string()
                }
                Ok(m) => format!("ok run={}", has_run(m)),
            };
            *tally.entry(key).or_default() += 1;
        }
    }
    println!("TALLY joined seam {tally:?}");
}
fn whole_ends(c: &Curve3<f64>, w: (f64, f64)) -> [Point3<f64>; 2] {
    [c.eval(w.0), c.eval(w.1)]
}

/// Overlaps of 11 to 30 ε on a closed spline, over its seam, inside it and
/// at a joint of two spans: a run or a refusal.
#[test]
fn rw_periodic_overlaps() {
    use geom::curves::PeriodicNurbs3;
    let control = (0..5).map(|i| Point3::new(f64::from(i * i % 5), f64::from(i % 3), 0.1));
    let net = PeriodicNurbs3::new((0..5).map(f64::from).collect(), control.collect(), 5.0);
    let c = Curve3::Periodic(std::sync::Arc::new(net.unwrap()));
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (l, x) in [
        (10.8, 0.9),
        (10.8, 9.9),
        (15.0, 0.0),
        (15.0, 5.0),
        (30.0, 15.0),
    ] {
        for at in [0.0, 2.3, 2.5] {
            let v = c.deriv(at).norm();
            let b = Span::new(&c, (at - x * E / v, at + (l - x) * E / v));
            for a in [
                Span::new(&c, (0.0, 5.0)),
                Span::new(&c, (0.0, 5.0 - 0.4 * E / v)),
                Span::new(&c, (0.0, 5.0)).endless(),
            ] {
                for (o, m) in [meet(&a, &b, band()), meet(&b, &a, band())]
                    .iter()
                    .enumerate()
                {
                    *tally
                        .entry(match m {
                            Ok(m) => format!(
                                "Ok shared={} run={} n={}",
                                m.shared.is_some(),
                                has_run(m),
                                m.points.len()
                            ),
                            Err(r) => format!("refused {:?}", r.fault).chars().take(26).collect(),
                        })
                        .or_default() += 1;
                    if m.as_ref().is_ok_and(|m| !has_run(m)) {
                        wrong.push(format!("{l} long, {x} before {at}, order {o}"));
                    }
                }
            }
        }
    }
    println!("TALLY periodic {tally:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Where the ends' rule passes an open ring, the box's record parts from a
/// member's that decided it**: an edge 10 to 30 ε long, or longer, end to end
/// with another 0.9 ε off. Prints both.
#[test]
#[ignore = "prints"]
fn rw_a_passed_end_parts_the_record() {
    fn read<T: StoresFoot>(len: T, gap: f64, o: usize) -> Met<T> {
        let k = T::from_f64;
        let l = shape::<T>(0);
        let a = Span::new(&l, (k(0.0) - k(gap * E) - len, k(0.0) - k(gap * E)));
        let b = Span::new(&l, (k(0.0), k(1.0)));
        if o == 0 {
            meet(&a, &b, band())
        } else {
            meet(&b, &a, band())
        }
    }
    for gap in [0.0, 0.9] {
        for (lo, hi) in [
            (9.3, 30.0),
            (9.3, 1e6),
            (10.05, 30.0),
            (12.0, 1e6),
            (1e3, 1e6),
        ] {
            for o in 0..2 {
                let (n, rec) = shipped(|| {
                    let t = Sym::param_over(
                        ParamSymbol::new(1),
                        Interval::from_bounds(lo * E, hi * E),
                        lo * E,
                        hi * E,
                    );
                    recorded(|| read::<Boxed>(t, gap, o).map(|m| m.points.len()).ok())
                });
                let (m, mrec) =
                    recorded(|| read::<f64>(hi * E, gap, o).map(|m| m.points.len()).ok());
                println!(
                    "PASS gap {gap} [{lo}, {hi}] {o}: box {n:?} left {:?}, member {m:?}, one record {}, verdicts {} / {}",
                    rec.1,
                    rec.0 == mrec.0,
                    rec.0.len(),
                    mrec.0.len()
                );
            }
        }
    }
}
