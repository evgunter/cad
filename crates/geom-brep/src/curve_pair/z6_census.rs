//! Review probe (z6) for PR 11943: the census's door past shared ends
//! ([`super::apart_past_ends`]) over one drawn population, its answers written to the
//! file `Z6_CENSUS_OUT`, to compare the base with the head. Only what both have.

#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]

use std::io::Write;

use geom::{Circle, Curve3, Frame, Line};
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::{Span, SpanEnd, apart_past_ends};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[derive(Clone, Copy, Debug)]
struct Leg {
    /// A circle's radius, or none for a line.
    radius: Option<f64>,
    /// Which side a circle's centre is on.
    side: f64,
    /// The way out of the joint.
    way: f64,
    /// Its own end from the joint, metres.
    own: [f64; 2],
    /// Its length, or its sweep.
    long: f64,
}

/// The carrier and the parameters of `leg`, which stops at the joint or starts there,
/// each coordinate through `at`.
fn carrier<T: Decide>(
    leg: &Leg,
    stops: bool,
    at: &impl Fn(f64) -> T,
    size: &impl Fn(f64) -> T,
) -> (Curve3<T>, (T, T)) {
    let k = T::from_f64;
    let w = [leg.way.cos(), leg.way.sin()];
    let n = [-w[1], w[0]];
    match leg.radius {
        None => {
            let (from, dir) = if stops {
                (
                    [leg.own[0] + leg.long * w[0], leg.own[1] + leg.long * w[1]],
                    [-w[0], -w[1]],
                )
            } else {
                (leg.own, w)
            };
            let origin = Point3::new(at(from[0]), at(from[1]), k(0.0));
            let dir = UnitVec3::along(Vec3::new(k(dir[0]), k(dir[1]), k(0.0)));
            (Curve3::Line(Line { origin, dir }), (k(0.0), k(leg.long)))
        }
        Some(r) => {
            let s = leg.side;
            let centre = [leg.own[0] + r * s * n[0], leg.own[1] + r * s * n[1]];
            let u = Vec3::new(k(-s * n[0]), k(-s * n[1]), k(0.0));
            let axis = Vec3::new(k(0.0), k(0.0), k(if stops { -s } else { s }));
            let origin = Point3::new(at(centre[0]), at(centre[1]), k(0.0));
            let circle = Curve3::Circle(Circle::new(Frame::new(origin, axis, u), Size::new(size(r)).unwrap()));
            let span = if stops {
                (k(-leg.long), k(0.0))
            } else {
                (k(0.0), k(leg.long))
            };
            (circle, span)
        }
    }
}

fn corner<T: geom::StoresFoot>(
    legs: &[Leg; 2],
    joint: [f64; 2],
    at: impl Fn(f64) -> T,
    size: impl Fn(f64) -> T,
    joined: bool,
) -> bool {
    let k = T::from_f64;
    let (ca, pa) = carrier(&legs[0], true, &at, &size);
    let (cb, pb) = carrier(&legs[1], false, &at, &size);
    let vertex = Point3::new(k(joint[0]), k(joint[1]), k(0.0));
    let (mut a, mut b) = (Span::new(&ca, pa), Span::new(&cb, pb));
    if joined {
        a = a.joined(SpanEnd::Stop, vertex, band());
        b = b.joined(SpanEnd::Start, vertex, band());
    }
    let up = Some(Vec3::new(k(0.0), k(0.0), k(1.0)));
    apart_past_ends(&a, &b, &[(SpanEnd::Stop, SpanEnd::Start)], up, band())
}

/// Two parts of one circle that share the cut between them, their ends unnamed, as a
/// loop's edge cut into the parts that run on is read (`topo`'s `loop_crossing`).
fn cut<T: geom::StoresFoot>(r: f64, at: impl Fn(f64) -> T, size: impl Fn(f64) -> T, thetas: [f64; 3]) -> bool {
    let k = T::from_f64;
    let origin = Point3::new(at(0.3), at(-0.2), k(0.0));
    let frame = Frame::new(origin, Vec3::new(k(0.0), k(0.0), k(1.0)), Vec3::new(k(1.0), k(0.0), k(0.0)));
    let circle = Curve3::Circle(Circle::new(frame, Size::new(size(r)).unwrap()));
    let a = Span::new(&circle, (k(thetas[0]), k(thetas[1])));
    let b = Span::new(&circle, (k(thetas[1]), k(thetas[2])));
    let up = Some(Vec3::new(k(0.0), k(0.0), k(1.0)));
    apart_past_ends(&a, &b, &[(SpanEnd::Stop, SpanEnd::Start)], up, band())
}

#[test]
fn z6_census_dump() {
    let Ok(path) = std::env::var("Z6_CENSUS_OUT") else {
        return;
    };
    let draws: usize = std::env::var("Z6_DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let seed: u64 = std::env::var("Z6_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let zero = band().zero();
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xce75);
    let mut out = std::fs::File::create(path).unwrap();
    for n in 0..draws {
        let mut leg = |rng: &mut Rng, way: f64| {
            let radius = (rng.below(2) == 0).then(|| {
                if rng.below(3) == 0 {
                    rng.log_uniform(15.0, 3000.0) * zero
                } else {
                    rng.range(0.2, 2.0)
                }
            });
            let off = [0.0, 0.5, 0.9, 0.99, 1.5, 3.0][rng.below(6)] * zero;
            let to = rng.range(0.0, core::f64::consts::TAU);
            Leg {
                radius,
                side: if rng.below(2) == 0 { 1.0 } else { -1.0 },
                way,
                own: [off * to.cos(), off * to.sin()],
                long: match radius {
                    None => rng.range(0.3, 2.0),
                    Some(_) => rng.range(0.2, 3.0),
                },
            }
        };
        let first = rng.range(0.0, core::f64::consts::TAU);
        let turn = match rng.below(4) {
            0 => rng.log_uniform(1e-4, 0.5) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
            1 => core::f64::consts::PI + rng.range(-0.3, 0.3),
            _ => rng.range(-core::f64::consts::PI, core::f64::consts::PI),
        };
        let legs = [leg(&mut rng, first), leg(&mut rng, first + turn)];
        let wide = [0.0, 3.0 * zero, 100.0 * zero, 1e-3, 0.1][rng.below(5)];
        let wide_r = [0.0, 3.0 * zero, 1e-3][rng.below(3)];
        let joined = rng.below(4) != 0;
        let point = corner::<f64>(&legs, [0.0, 0.0], |x| x, |r| r, joined);
        let boxed = corner::<Interval>(
            &legs,
            [0.0, 0.0],
            |x| Interval::from_bounds(x - wide, x + wide),
            |r| Interval::from_bounds(r - wide_r.min(r / 4.0), r + wide_r.min(r / 4.0)),
            joined,
        );
        writeln!(out, "{n} corner joined={joined} wide={wide:e} f64={point} iv={boxed}").unwrap();
    }
    for n in 0..draws / 10 {
        let r = if rng.below(2) == 0 { rng.range(0.2, 2.0) } else { rng.log_uniform(100.0, 1e5) * zero };
        let t0 = rng.range(0.0, 1.0);
        let thetas = [t0, t0 + rng.range(0.2, 1.4), t0 + rng.range(1.5, 2.8)];
        let wide = [0.0, 3.0 * zero, 100.0 * zero, 1e-3, 0.1][rng.below(5)];
        let wide_r = [0.0, 3.0 * zero, 1e-3][rng.below(3)].min(r / 4.0);
        let point = cut::<f64>(r, |x| x, |r| r, thetas);
        let boxed = cut::<Interval>(
            r,
            |x| Interval::from_bounds(x - wide, x + wide),
            |r| Interval::from_bounds(r - wide_r, r + wide_r),
            thetas,
        );
        writeln!(out, "{n} cut wide={wide:e} wide_r={wide_r:e} f64={point} iv={boxed}").unwrap();
    }
}

/// A wavy clamped cubic at `f64`.
fn wavy(spans: usize, wave: f64, turn: f64) -> geom::NurbsCurve3<f64> {
    use geom_core::spline::KnotVector;
    let mut knots = vec![0.0; 3];
    knots.extend((0..=spans).map(|k| k as f64));
    knots.extend([spans as f64; 3]);
    let count = spans + 3;
    let control = (0..count)
        .map(|k| {
            let s = k as f64 / (count - 1) as f64;
            let a = turn * s;
            let r = 1.0 + wave * (5.0 * a).sin();
            Point3::new(r * a.cos(), r * a.sin(), 0.0)
        })
        .collect();
    geom::NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), control, vec![1.0; count]).unwrap()
}

/// The parts of a spline that run on, each against the next past the cut they share, as
/// `topo`'s `loop_crossing` reads an edge against itself: how many pairs, and how many
/// are shown apart.
fn spline_cuts<T: geom::StoresFoot>(c: &Curve3<T>, spans: usize) -> Option<(usize, usize, usize)> {
    let k = T::from_f64;
    let whole = Span::new(c, (k(0.0), k(spans as f64)));
    let parts = super::parts_that_run_on(&whole, band()).ok()?;
    let up = Some(Vec3::new(k(0.0), k(0.0), k(1.0)));
    let mut apart = 0;
    for pair in parts.windows(2) {
        let (a, b) = (Span::new(c, pair[0]), Span::new(c, pair[1]));
        apart += usize::from(apart_past_ends(&a, &b, &[(SpanEnd::Stop, SpanEnd::Start)], up, band()));
    }
    Some((parts.len(), parts.len().saturating_sub(1), apart))
}

#[test]
fn z6_spline_cuts_dump() {
    let Ok(path) = std::env::var("Z6_CENSUS_OUT") else {
        return;
    };
    let draws: usize = std::env::var("Z6_DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let zero = band().zero();
    let mut rng = Rng::from_seed(0x5911_e5);
    let mut out = std::fs::File::create(path).unwrap();
    for n in 0..draws {
        let spans = 4 + rng.below(8);
        let wave = rng.range(0.0, 0.05);
        let turn = rng.range(2.0, 6.0);
        let curve = wavy(spans, wave, turn);
        let point = spline_cuts::<f64>(&Curve3::Nurbs(std::sync::Arc::new(curve.clone())), spans);
        for wide in [0.0, 3.0 * zero, 100.0 * zero, 1e-5, 1e-3] {
            let by = Interval::from_bounds(-wide, wide);
            let boxed = curve
                .fixture_at(Interval::from_f64)
                .map_points(|p| Point3::new(p.x + by, p.y + by, p.z));
            let boxed = spline_cuts::<Interval>(&Curve3::Nurbs(std::sync::Arc::new(boxed)), spans);
            writeln!(out, "{n} spline wide={wide:e} f64={point:?} iv={boxed:?}").unwrap();
        }
    }
}
