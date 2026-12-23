//! Review probes of the tangents `meet` hands out.

use geom::{Curve3, Frame};
use geom_core::{
    Band, Dual, Interval, Point3, Real, Size, SpanLocate, TangentSlot, Tol, UnitVec3, Vec3,
};

use crate::curve_pair::{Hit, Span, meet};

type Side<T> = (Curve3<T>, (f64, f64));

fn c<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
fn line<T: geom::StoresFoot>(o: Point3<T>, d: Vec3<T>) -> Curve3<T> {
    Curve3::Line(geom::Line {
        origin: o,
        dir: UnitVec3::squared(d),
    })
}
fn parabola<T: geom::StoresFoot>(m: T, h: T) -> Curve3<T> {
    let one: T = c(1.0);
    let vector =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let knots = geom_core::spline::Knots::from(vector).fixture_at(c::<T>);
    let points = [
        Point3::new(m - one, h + one, c(0.0)),
        Point3::new(m, h - one, c(0.0)),
        Point3::new(m + one, h + one, c(0.0)),
    ];
    let net = geom::NurbsCurve3::new(knots, points.to_vec(), vec![one; 3]).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net))
}

/// A curve in `z = 0` through the origin, tangent `x`, bending to `+y`
/// (a circle of radius `r`, or the parabola `y = x²` for `r = 0`), and a
/// line through `(0, gap, 0)` at `angle` out of the plane. `variant`: 0 the
/// curve slides along `x`; 1 the line lifts along `y`; 2 the line turns;
/// 3 the line slides along `z`.
fn passing<T: geom::StoresFoot>(
    v: fn(f64) -> T,
    (r, angle, gap, variant): (f64, f64, f64, u8),
) -> (Side<T>, Side<T>) {
    let on = |k: u8, x: f64| if variant == k { v(x) } else { c(x) };
    let sx = on(0, 0.0);
    let curve = if r == 0.0 {
        (parabola(sx, c(0.0)), (0.0, 1.0))
    } else {
        (
            Curve3::circle(
                Point3::new(sx, c(r), c(0.0)),
                Vec3::new(c(0.0), c(0.0), c(1.0)),
                Size::fixture(c(r)),
                Vec3::new(c(0.0), c(-1.0), c(0.0)),
            ),
            (-0.5, 0.6),
        )
    };
    let al = on(2, angle);
    let o = Point3::new(c(0.0), on(1, gap), on(3, 0.0));
    let l = line(o, Vec3::new(al.cos(), c(0.0), al.sin()));
    (curve, (l, (-0.5, 0.6)))
}

macro_rules! read {
    ($base:ty, $pair:expr, $swap:expr) => {{
        let (mut a, mut b) = $pair;
        if $swap {
            core::mem::swap(&mut a, &mut b);
        }
        let over =
            |(lo, hi): (f64, f64)| (Dual::<$base>::from_f64(lo), Dual::<$base>::from_f64(hi));
        let (sa, sb) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
        let br = |x: $base| x.structure_bracket().unwrap_or((f64::NAN, f64::NAN));
        match meet(&sa, &sb, Band::linear(Tol::witness()).unwrap()) {
            Err(e) => Err(format!("{e:?}").chars().take(60).collect::<String>()),
            Ok(met) => Ok(met
                .points
                .iter()
                .map(|m| {
                    [m.on_a, m.on_b].map(|h| match h {
                        Hit::On { t, .. } => {
                            let (lo, hi) = br(t.value);
                            ((lo + hi) / 2.0, br(t.slot(TangentSlot(0)).unwrap()))
                        }
                        Hit::End(_) => (f64::NAN, (f64::NAN, f64::NAN)),
                    })
                })
                .collect::<Vec<_>>()),
        }
    }};
}

/// Prints every shallow gap-apart pose `meet` answers, for the independent
/// high-precision solve.
#[test]
fn review_probe_shallow_crossings() {
    for r in [1.0, 0.1, 10.0, 0.0] {
        for angle in [0.5, 1e-1, 1e-2, 1e-3, 3e-4, 1e-4, 6e-5, 4e-5, 2e-5] {
            for gap in [0.0, 5e-10, -5e-10, 9.5e-10, -9.5e-10] {
                for variant in 0..4u8 {
                    let cfg = (r, angle, gap, variant);
                    let f = read!(f64, passing(|x| Dual::<f64>::variable(x), cfg), false);
                    let i = read!(
                        Interval,
                        passing(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                        false
                    );
                    let s = read!(f64, passing(|x| Dual::<f64>::variable(x), cfg), true);
                    println!("POSE {r:e} {angle:e} {gap:e} {variant} F {f:?} I {i:?} S {s:?}");
                }
            }
        }
    }
}

/// Contacts with each curve reversed and the two swapped.
/// `kind`: 0 unit circle with a circle of radius `r` rolling outside;
/// 1 the same inside; 2 the unit circle sliding on the line `y = 1`;
/// 3 a tangent line turning round the unit circle; 4 the ellipse (2,1)
/// sliding under the line `y = 1`; 5 the ellipse and its mirror image in
/// its own tangent at `0.9 + p`; 6 a circle rolling on the ellipse.
fn touching<T: geom::StoresFoot>(
    v: fn(f64) -> T,
    (kind, r, ra, rb): (u8, f64, bool, bool),
) -> (Side<T>, Side<T>) {
    let z = |rev: bool| Vec3::new(c(0.0), c(0.0), c(if rev { -1.0 } else { 1.0 }));
    let x = || Vec3::new(c::<T>(1.0), c(0.0), c(0.0));
    let circle = |cx: T, cy: T, r: f64, rev: bool| {
        Curve3::circle(
            Point3::new(cx, cy, c(0.0)),
            z(rev),
            Size::fixture(c(r)),
            x(),
        )
    };
    let ellipse = |cx: T, cy: T, xd: Vec3<T>, rev: bool| {
        Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(Point3::new(cx, cy, c(0.0)), z(rev), xd),
            Size::fixture(c(2.0)),
            Size::fixture(c(1.0)),
        ))
    };
    let sg = |rev: bool, t: f64| if rev { -t } else { t };
    let around = |rev: bool, t: f64, w: f64| (sg(rev, t) - w, sg(rev, t) + w);
    let pi = core::f64::consts::PI;
    match kind {
        0 | 1 => {
            let f = v(0.4);
            let far = if kind == 0 { 1.0 + r } else { 1.0 - r };
            let own = if kind == 0 { 0.4 + pi } else { 0.4 };
            (
                (circle(c(0.0), c(0.0), 1.0, ra), around(ra, 0.4, 1.0)),
                (
                    circle(f.cos() * c(far), f.sin() * c(far), r, rb),
                    around(rb, own, 1.0),
                ),
            )
        }
        2 => (
            (circle(v(0.0), c(0.0), 1.0, ra), around(ra, pi / 2.0, 0.9)),
            (
                line(
                    Point3::new(c(0.0), c(1.0), c(0.0)),
                    Vec3::new(c(if rb { -1.0 } else { 1.0 }), c(0.0), c(0.0)),
                ),
                (-1.0, 1.0),
            ),
        ),
        3 => {
            let f = v(0.4);
            let s: T = c(if rb { -1.0 } else { 1.0 });
            (
                (circle(c(0.0), c(0.0), 1.0, ra), around(ra, 0.4, 1.0)),
                (
                    line(
                        Point3::new(
                            f.cos() + f.sin() * c(0.3),
                            f.sin() - f.cos() * c(0.3),
                            c(0.0),
                        ),
                        Vec3::new(T::zero() - f.sin() * s, f.cos() * s, c(0.0)),
                    ),
                    (-1.0, 1.0),
                ),
            )
        }
        4 => (
            (ellipse(v(0.0), c(0.0), x(), ra), around(ra, pi / 2.0, 0.9)),
            (
                line(
                    Point3::new(c(0.0), c(1.0), c(0.0)),
                    Vec3::new(c(if rb { -1.0 } else { 1.0 }), c(0.0), c(0.0)),
                ),
                (-1.0, 1.0),
            ),
        ),
        5 => {
            // The mirror of the ellipse in its tangent at `th`.
            let th = v(0.9);
            let (px, py) = (th.cos() * c(2.0), th.sin());
            let n = Vec3::new(th.cos(), th.sin() * c(2.0), c(0.0)).normalize();
            let two: T = c(2.0);
            let d = n.x * px + n.y * py;
            let centre = (n.x * d * two, n.y * d * two);
            let xd = Vec3::new(
                c::<T>(1.0) - n.x * n.x * two,
                T::zero() - n.x * n.y * two,
                c(0.0),
            );
            // The image runs the other way round, so with the same normal
            // its parameter is the negative.
            (
                (ellipse(c(0.0), c(0.0), x(), ra), around(ra, 0.9, 0.6)),
                (ellipse(centre.0, centre.1, xd, rb), around(rb, -0.9, 0.6)),
            )
        }
        _ => {
            let th = v(0.9);
            let (px, py) = (th.cos() * c(2.0), th.sin());
            let n = Vec3::new(th.cos(), th.sin() * c(2.0), c(0.0)).normalize();
            let half: T = c(r);
            let ang = (2.0 * 0.9_f64.sin()).atan2(0.9_f64.cos()) + pi;
            (
                (ellipse(c(0.0), c(0.0), x(), ra), around(ra, 0.9, 0.6)),
                (
                    circle(px + n.x * half, py + n.y * half, r, rb),
                    around(rb, ang, 1.0),
                ),
            )
        }
    }
}

/// **A contact's tangents with each curve reversed and the two swapped**,
/// at both duals, against the closed form: a rolling contact runs at the
/// rate of the angle it is at on each curve, with the curve's own sense,
/// and a sliding one stays put on the curve that slides. Red where the
/// contact's equations take a sign from the order or the sense of the
/// curves.
#[test]
fn review_a_contact_keeps_its_tangents_reversed_and_swapped() {
    let (s9, c9) = 0.9_f64.sin_cos();
    let turn = 2.0 / (c9 * c9 + 4.0 * s9 * s9);
    let cases: &[(u8, f64)] = &[
        (0, 3.0),
        (0, 1.0),
        (0, 1e-3),
        (1, 0.5),
        (1, 0.999),
        (1, 0.999_999),
        (1, 1.001),
        (1, 3.0),
        (2, 0.0),
        (3, 0.0),
        (4, 0.0),
        (5, 0.0),
        (6, 0.5),
    ];
    for &(kind, r) in cases {
        for (ra, rb) in [(false, false), (true, false), (false, true), (true, true)] {
            for swap in [false, true] {
                let cfg = (kind, r, ra, rb);
                let (sa, sb) = (if ra { -1.0 } else { 1.0 }, if rb { -1.0 } else { 1.0 });
                let mut want = match kind {
                    0 | 1 => [sa, sb],
                    2 | 4 => [0.0, sb],
                    3 => [sa, 0.0],
                    5 => [sa, -sb],
                    _ => [sa, sb * turn],
                };
                if swap {
                    want.reverse();
                }
                let f = read!(f64, touching(|x| Dual::<f64>::variable(x), cfg), swap);
                let i = read!(
                    Interval,
                    touching(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                    swap
                );
                for (scalar, met) in [("Dual<f64>", f), ("Dual<Interval>", i)] {
                    let met = met.unwrap_or_else(|e| panic!("{scalar} {cfg:?} {swap}: {e}"));
                    assert_eq!(met.len(), 1, "{scalar} {cfg:?} {swap}: {met:?}");
                    for ((_, (lo, hi)), want) in met[0].iter().zip(want) {
                        assert!(
                            lo - 1e-6 <= want && want <= hi + 1e-6 && hi - lo < 1e-4,
                            "{scalar} {cfg:?} swapped {swap}: {lo}..{hi}, not {want}"
                        );
                    }
                }
            }
        }
    }
}

/// **A shallow crossing a gap apart has its closest pair's tangent**, at
/// the shallowest poses `meet` answers: each number is the central
/// difference of the closest pair solved at sixty digits, which is not the
/// step's formula. Red where the step leaves out the second derivatives
/// (the first pose moves by 1 %), and where either slope is given to the
/// other curve.
#[test]
fn review_a_shallow_crossing_a_gap_apart_matches_an_independent_solve() {
    let truths: [((f64, f64, f64, u8), [f64; 2]); 3] = [
        (
            (10.0, 1e-4, -9.5e-10, 3),
            [-9.905_893_973_603_744e2, -9.905_894_024_074_274e3],
        ),
        (
            (0.0, 6e-5, 0.0, 3),
            [-8.333_333_323_333_334e3, -1.666_666_667_666_667e4],
        ),
        (
            (1.0, 1e-3, 5e-10, 0),
            [-1.000_500_250_291_896, -5.002_500_417_708_980e-4],
        ),
    ];
    for (cfg, want) in truths {
        for swap in [false, true] {
            let mut want = want;
            if swap {
                want.reverse();
            }
            let f = read!(f64, passing(|x| Dual::<f64>::variable(x), cfg), swap);
            let i = read!(
                Interval,
                passing(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                swap
            );
            for (scalar, met) in [("Dual<f64>", f), ("Dual<Interval>", i)] {
                let met = met.unwrap_or_else(|e| panic!("{scalar} {cfg:?}: {e}"));
                assert_eq!(met.len(), 1, "{scalar} {cfg:?}: {met:?}");
                for ((_, (lo, hi)), want) in met[0].iter().zip(want) {
                    let slack = 1e-9 * want.abs();
                    assert!(
                        lo - slack <= want && want <= hi + slack,
                        "{scalar} {cfg:?} swapped {swap}: {lo}..{hi}, not {want}"
                    );
                    assert!(hi - lo < 1e-4 * want.abs(), "{scalar} {cfg:?}: {lo}..{hi}");
                }
            }
        }
    }
}

/// A circle of radius `r` about the origin and a line `depth` under its
/// top, `h` over its plane and tilted by `tilt` out of it. `variant`: 0
/// the circle slides along `x`; 1 the line lifts; 2 the line turns in the
/// plane; 3 the line slides along `z`.
fn grazing<T: geom::StoresFoot>(
    v: fn(f64) -> T,
    (r, depth, h, tilt, variant): (f64, f64, f64, f64, u8),
) -> (Side<T>, Side<T>) {
    let on = |k: u8, x: f64| if variant == k { v(x) } else { c(x) };
    let circle = Curve3::circle(
        Point3::new(on(0, 0.0), c(0.0), c(0.0)),
        Vec3::new(c(0.0), c(0.0), c(1.0)),
        Size::fixture(c(r)),
        Vec3::new(c(1.0), c(0.0), c(0.0)),
    );
    let turn = on(2, 0.0);
    let o = Point3::new(c(0.0), on(1, r - depth), on(3, h));
    let l = line(o, Vec3::new(turn.cos(), turn.sin(), c(tilt)));
    let half = core::f64::consts::FRAC_PI_2;
    ((circle, (half - 0.5, half + 0.5)), (l, (-1.0, 1.0)))
}

/// The ellipse (2, 1) and a circle of radius `1 + depth` about its centre.
/// `variant`: 0 the circle slides along `x`; 1 along `y`.
fn grazing_ellipse<T: geom::StoresFoot>(
    v: fn(f64) -> T,
    (depth, variant): (f64, u8),
) -> (Side<T>, Side<T>) {
    let on = |k: u8, x: f64| if variant == k { v(x) } else { c(x) };
    let z = || Vec3::new(c::<T>(0.0), c(0.0), c(1.0));
    let x = || Vec3::new(c::<T>(1.0), c(0.0), c(0.0));
    let e = Curve3::Ellipse(geom::Ellipse::new(
        Frame::new(Point3::new(c(0.0), c(0.0), c(0.0)), z(), x()),
        Size::fixture(c(2.0)),
        Size::fixture(c(1.0)),
    ));
    let k = Curve3::circle(
        Point3::new(on(0, 0.0), on(1, 0.0), c(0.0)),
        z(),
        Size::fixture(c(1.0 + depth)),
        x(),
    );
    let half = core::f64::consts::FRAC_PI_2;
    ((e, (half - 0.5, half + 0.5)), (k, (half - 0.5, half + 0.5)))
}

#[test]
fn review_probe_grazing() {
    for r in [1.0, 1e3, 1e5] {
        for depth in [1.2e-9, 2e-9, 5e-9, 1e-8, 1e-7, 1e-6, 1e-4] {
            for (h, tilt) in [
                (0.0, 0.0),
                (5e-10, 0.0),
                (9e-10, 0.0),
                (0.0, 1e-9),
                (5e-10, 1e-8),
            ] {
                for variant in 0..4u8 {
                    let cfg = (r, depth, h, tilt, variant);
                    let f = read!(f64, grazing(|x| Dual::<f64>::variable(x), cfg), false);
                    let i = read!(
                        Interval,
                        grazing(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                        false
                    );
                    let s = read!(f64, grazing(|x| Dual::<f64>::variable(x), cfg), true);
                    println!(
                        "GRAZE {r:e} {depth:e} {h:e} {tilt:e} {variant} F {f:?} I {i:?} S {s:?}"
                    );
                }
            }
        }
    }
    for depth in [1e-9, 3e-9, 1e-8, 1e-7, 1e-6, 1e-4, 1e-2] {
        for variant in 0..2u8 {
            let cfg = (depth, variant);
            let f = read!(
                f64,
                grazing_ellipse(|x| Dual::<f64>::variable(x), cfg),
                false
            );
            let i = read!(
                Interval,
                grazing_ellipse(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                false
            );
            let s = read!(
                f64,
                grazing_ellipse(|x| Dual::<f64>::variable(x), cfg),
                true
            );
            println!("GRELL {depth:e} {variant} F {f:?} I {i:?} S {s:?}");
        }
    }
}

/// A line beside the unit circle's top within the band, slanted over its
/// plane: the roots no reading decided at an angle.
#[test]
fn review_probe_slanted_touch() {
    for depth in [-5e-10, 0.0, 3e-10, 9e-10, 3e-9] {
        for tilt in [0.0, 3e-9, 1e-8, 1e-7] {
            for h in [0.0, 5e-10, 2e-9] {
                for variant in [1u8, 0] {
                    let cfg = (1.0, depth, h, tilt, variant);
                    let f = read!(f64, grazing(|x| Dual::<f64>::variable(x), cfg), false);
                    let i = read!(
                        Interval,
                        grazing(|x| Dual::<Interval>::variable(Interval::from_f64(x)), cfg),
                        false
                    );
                    println!("SLANT {depth:e} {tilt:e} {h:e} {variant} F {f:?} I {i:?}");
                }
            }
        }
    }
}

/// What the trim side's door (`curve_face::stored_beside`) reads at the
/// meeting `meet` hands out, beside `meet`'s own tangent: the pose of the
/// first truth above, where the closest pair's slope on the circle is
/// −990.589….
#[test]
fn review_probe_the_trim_door_beside_meets_tangent() {
    use crate::curve_face::{TrimMember, stored_beside};
    for cfg in [(10.0, 1e-4, -9.5e-10, 3u8), (1.0, 1e-3, 5e-10, 0)] {
        let (a, b) = passing(|x| Dual::<f64>::variable(x), cfg);
        let over = |(lo, hi): (f64, f64)| (Dual::<f64>::from_f64(lo), Dual::<f64>::from_f64(hi));
        let (sa, sb) = (Span::new(&a.0, over(a.1)), Span::new(&b.0, over(b.1)));
        let met = meet(&sa, &sb, Band::linear(Tol::witness()).unwrap()).unwrap();
        let m = met.points[0];
        let (Hit::On { t: s, .. }, Hit::On { t, .. }) = (m.on_a, m.on_b) else {
            panic!("inside both")
        };
        let door = stored_beside(s, &sa, TrimMember::Edge(&sb, t)).unwrap();
        println!(
            "DOOR {cfg:?} meet {:?} door {:?}",
            s.slot(TangentSlot(0)),
            door.slot(TangentSlot(0))
        );
    }
}
