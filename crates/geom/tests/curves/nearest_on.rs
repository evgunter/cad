//! [`geom::NearestOn`]: a point's distance from a curve, read from both
//! sides, against a dense read of the curve.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/geom/src/curves/nearest_on.rs"];

use core::f64::consts::TAU;

use geom::{Curve3, NearestFound, NearestOn, NurbsCurve3};
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point3, Size, Vec3};
use test_utils::fuzz;

const WITHIN: f64 = 1e-7;

fn spline(degree: usize, knots: Vec<f64>, control: Vec<Point3<f64>>) -> Curve3<f64> {
    let weights = vec![1.0; control.len()];
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, control, weights).unwrap(),
    ))
}

fn nearest(on: &mut NearestOn, p: Point3<f64>, near: Option<f64>) -> NearestFound {
    on.nearest(p.included::<Interval>(), near, WITHIN, usize::MAX)
}

/// The least distance of `p` from `count` stations of `curve` over the
/// window: never below the truth, and above it by no more than the curve
/// runs between two.
fn stations(curve: &Curve3<f64>, (lo, hi): (f64, f64), p: Point3<f64>, count: u32) -> f64 {
    (0..=count)
        .map(|k| lo + (hi - lo) * f64::from(k) / f64::from(count))
        .map(|t| curve.eval(t).distance(p))
        .fold(f64::INFINITY, f64::min)
}

/// The two bounds hold the truth, meet, and the parameter names the upper.
fn holds(what: &str, on: &mut NearestOn, window: (f64, f64), p: Point3<f64>) {
    let found = nearest(on, p, None);
    let dense = stations(on.curve(), window, p, 2000);
    assert!(
        found.lower <= dense,
        "{what}: {p:?}: a lower bound past a point of the curve: {found:?}, {dense:e}"
    );
    assert!(
        found.lower >= found.upper - WITHIN.max(found.upper / 64.0),
        "{what}: {p:?}: the bounds meet: {found:?}"
    );
    let at = on.curve().eval(found.t).distance(p);
    assert!(
        (at - found.upper).abs() <= 1e-12 * (1.0 + at),
        "{what}: {p:?}: the parameter's own distance {at:e}: {found:?}"
    );
}

/// Every kind, whole and over a window, against points near it and far.
#[test]
fn the_two_bounds_hold_and_meet_on_every_kind() {
    let (c, x, z) = (
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let size = Size::fixture;
    let kinds = [
        ("circle", Curve3::circle(c, z, size(1.0), x)),
        (
            "thin ellipse",
            Curve3::ellipse(c, z, size(1.0), size(1e-3), x).unwrap(),
        ),
        (
            "spiric near its own touch",
            Curve3::Spiric {
                frame: geom::Frame::new(c, z, x),
                ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset: 1.9999,
            },
        ),
        (
            "hairpin",
            spline(
                3,
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(3.0, 1e-4, 0.0),
                    Point3::new(3.0, 2e-4, 0.0),
                    Point3::new(0.0, 3e-4, 0.0),
                ],
            ),
        ),
    ];
    for (what, curve) in &kinds {
        let whole = match curve {
            Curve3::Nurbs(n) => n.domain(),
            _ => (0.0, TAU),
        };
        let part = (0.3 * whole.1, 0.7 * whole.1);
        for k in 0..12 {
            let on = curve.eval(whole.1 * f64::from(k) / 12.0);
            for off in [0.0, 1e-5, 0.4] {
                let p = on + Vec3::new(off, -0.5 * off, 0.3 * off);
                holds(what, &mut NearestOn::whole(curve), whole, p);
                holds(what, &mut NearestOn::over(curve, part), part, p);
            }
        }
    }
}

/// A line's window is a segment, and the whole of it has none.
#[test]
fn a_line_is_read_whole_and_over_a_window() {
    let line = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
    let p = Point3::new(5.0, 3.0, 0.0);
    let whole = nearest(&mut NearestOn::whole(&line), p, None);
    assert!((whole.t - 5.0).abs() < 1e-12, "{whole:?}");
    assert!(
        whole.lower <= 3.0 && whole.upper >= 3.0 && whole.lower > 2.99,
        "{whole:?}"
    );
    let part = nearest(&mut NearestOn::over(&line, (0.0, 1.0)), p, None);
    assert!(
        part.t == 1.0 && part.lower <= 5.0 && part.lower > 4.9,
        "{part:?}"
    );
}

/// A guess is kept where nothing is nearer by more than the reading
/// resolves, and left where something is.
#[test]
fn a_guess_is_kept_on_its_own_stretch_unless_another_is_nearer() {
    // Two runs a tenth of `WITHIN` apart, and a point on the first.
    let gap = WITHIN / 10.0;
    let twin = spline(
        1,
        vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0],
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, gap, 0.0),
            Point3::new(0.0, gap, 0.0),
        ],
    );
    let p = Point3::new(0.5, 0.0, 0.0);
    let kept = nearest(&mut NearestOn::whole(&twin), p, Some(2.4));
    assert!((kept.t - 2.5).abs() < 1e-9, "its own stretch: {kept:?}");
    let off = p + Vec3::new(0.0, -1e-3, 0.0);
    let left = NearestOn::whole(&twin).nearest(off.included(), Some(2.4), 1e-12, usize::MAX);
    assert!(left.upper >= 1e-3 && left.lower > 0.99e-3, "{left:?}");
}

/// Random walks and points beside them, near and far: any walk is a
/// counterexample.
#[test]
fn fuzz_the_bounds_hold_the_dense_read() {
    let mut rng = fuzz::start("nearest_on walks");
    for walk in 0..fuzz::scaled(6) {
        let spans = 1 + rng.below(6);
        #[allow(clippy::cast_precision_loss)]
        let end = spans as f64;
        let mut knots = vec![0.0; 4];
        #[allow(clippy::cast_precision_loss)]
        knots.extend((1..spans).map(|k| k as f64));
        knots.extend([end; 4]);
        let mut at = Point3::new(0.0, 0.0, 0.0);
        let mut step = |reach: f64| {
            let mut axis = || rng.range(-reach, reach);
            Vec3::new(axis(), axis(), axis())
        };
        let control = (0..spans + 3)
            .map(|_| {
                at = at + step(0.5);
                at
            })
            .collect();
        let curve = spline(3, knots, control);
        let mut on = NearestOn::whole(&curve);
        for k in 0..8 {
            let p =
                curve.eval(end * f64::from(k) / 8.0) + step(if k % 2 == 0 { 1e-4 } else { 0.5 });
            let what = format!("walk {walk} {}", fuzz::replay());
            holds(&what, &mut on, (0.0, end), p);
        }
    }
}
