//! **Review rows of PR 11050**: what the polished pair's new question refuses
//! that was answered, and the loss it cures with the walk's own steps.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

fn spline(degree: usize, knots: Vec<f64>, net: &[[f64; 2]], weights: Vec<f64>) -> Curve3<f64> {
    let points = net.iter().map(|&[x, y]| Point3::new(x, y, 0.0)).collect();
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, points, weights).unwrap(),
    ))
}

/// How many meetings each order lists, or why it refuses.
fn counts(a: &Span<'_, f64>, b: &Span<'_, f64>) -> [Result<usize, String>; 2] {
    let band = Band::new(Z, E).unwrap();
    [meet(a, b, band), meet(b, a, band)].map(|met| {
        met.map(|m| m.points.len())
            .map_err(|r| format!("{:?}, {} found", r.fault, r.found.len()))
    })
}

fn along_x(from: [f64; 2]) -> Curve3<f64> {
    Curve3::line(
        Point3::new(from[0], from[1], 0.0),
        UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
    )
}

/// **A line that ends where a spline turns a corner meets it there, once**: a
/// polyline from `(-0.3, -0.4)` through its corner at the origin to
/// `(0.4, -0.3)`, and the `x` axis from the origin on. Nothing is near the
/// band: the corner is square and the line leaves it at `36.9°`. At a crease no
/// window proves a basin and no bend is bounded, so the pair is left to twice
/// the metres run, which pieces of the band's escalation are too long for.
#[test]
fn a_line_ending_at_a_splines_corner_meets_it_there() {
    let line = along_x([0.0, 0.0]);
    let line = Span::new(&line, (0.0, 1.0));
    for knot in [0.3, 0.45, 0.6, 0.77] {
        let bent = spline(
            1,
            vec![0.0, 0.0, knot, 1.0, 1.0],
            &[[-0.3, -0.4], [0.0, 0.0], [0.4, -0.3]],
            vec![1.0; 3],
        );
        let read = counts(&line, &Span::new(&bent, (0.0, 1.0)));
        assert_eq!(read, [Ok(1), Ok(1)], "the corner at {knot}");
    }
}

/// **The same at a quadrant point of the nine-point circle**, which is smooth:
/// its doubled knots read as creases. A spoke that ends on it there meets it
/// once, over spans of the circle cut at no dyadic place.
#[test]
fn a_spoke_ending_at_a_nine_point_circles_quadrant_meets_it_there() {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let net = [
        [0.0, -1.0],
        [1.0, -1.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-1.0, 1.0],
        [-1.0, 0.0],
        [-1.0, -1.0],
        [0.0, -1.0],
    ];
    let weights = vec![1.0, h, 1.0, h, 1.0, h, 1.0, h, 1.0];
    let knots = [
        vec![0.0; 3],
        vec![0.25; 2],
        vec![0.5; 2],
        vec![0.75; 2],
        vec![1.0; 3],
    ]
    .concat();
    let round = spline(2, knots, &net, weights);
    let spoke = along_x([1.0, 0.0]);
    let spoke = Span::new(&spoke, (0.0, 0.5));
    for over in [(0.1, 0.4), (0.03, 0.71), (0.2, 0.95), (0.0, 0.45)] {
        let read = counts(&spoke, &Span::new(&round, over));
        assert_eq!(read, [Ok(1), Ok(1)], "the circle over {over:?}");
    }
}

/// **A crossing on a leg shorter than the stop is not dropped with the walk's
/// own steps**: a polyline that starts on the axis, folds back within a tenth of
/// a micron and crosses the axis `6.4E` on, `7.7E` off it between. No polish is
/// drawn at random. Red on main, which answers with the start's meeting alone.
#[test]
fn a_fold_beside_a_shared_start_loses_no_crossing() {
    let h = 0.5_f64.powi(24);
    let fast = 0.955_631_7 * E / h;
    let mid = 0.375 + 0.219_062_25 * h;
    let (top, x, half) = ([4.369_287_4, 7.678_512_9], 6.417_640_8, 0.473_927_35);
    let dt = half * E / fast;
    let leg = f64::hypot(x - top[0], half - top[1]) * E;
    let run = 0.021_023_936 * (0.525 - dt) / f64::hypot(1.0, 0.070_340_202);
    let start = mid - dt - leg / 0.026_851_149;
    let knots = [0.0, 0.0, start, mid - dt, mid + dt, 0.9, 0.9];
    let net = [
        [0.0, 0.0],
        [top[0] * E, top[1] * E],
        [x * E, half * E],
        [x * E, -half * E],
        [x * E + run, -half * E - 0.070_340_202 * run],
    ];
    let fold = spline(1, knots.to_vec(), &net, vec![1.0; 5]);
    let line = along_x([0.0, 0.0]);
    let (line, fold) = (
        Span::new(&line, (0.0, 1e-2)),
        Span::new(&fold, (0.0, 0.875)),
    );
    for read in counts(&line, &fold) {
        assert!(!matches!(read, Ok(n) if n != 2), "{read:?}");
    }
}

/// **A pair that does not move closes over a box**: the line and the ellipse
/// of `a_ring_is_open_where_a_members_pair_may_leave_it`, still, the line's end
/// within the ellipse's zero and the crossing past it. An `f64` reads one
/// meeting with nothing open, and so does an enclosure of that one pose. Red
/// where a still pair is charged for a member's place: no cut of the box makes
/// it narrower, so no leaf that reads such a pair ever closes.
#[test]
fn a_still_pair_closes_over_a_box_as_it_does_at_its_value() {
    fn read<T: StoresFoot>(p: f64, flip: bool) -> (Option<usize>, usize) {
        let k = T::from_f64;
        let at = Frame::new(
            Point3::new(k(0.0), k(0.0), k(0.0)),
            Vec3::unit_z(),
            Vec3::unit_x(),
        );
        let round = Curve3::Ellipse(Ellipse::new(
            at,
            Size::fixture(k(1.0)),
            Size::fixture(k(0.5)),
        ));
        let lean = UnitVec3::squared(Vec3::new(k(1.0), k(0.01), k(1e-4)));
        let own = Curve3::line(Point3::new(k(0.0), k(-0.5 + p), k(0.0)), lean);
        let round = Span::new(&round, (k(-2.5), k(-0.5)));
        let own = Span::new(&own, (k(-1.0), k(0.0)));
        let band = Band::new(Z, E).unwrap();
        let bracket = Bracket::open();
        let met = if flip {
            meet(&own, &round, band)
        } else {
            meet(&round, &own, band)
        };
        (
            met.ok().map(|m| m.points.len()),
            bracket.finish().escalations.len(),
        )
    }
    for flip in [false, true] {
        for p in [-0.8, -0.4, -0.2, -0.05, 0.0].map(|x| x * Z) {
            assert_eq!(read::<f64>(p, flip), (Some(1), 0), "{p:e} at its value");
            assert_eq!(
                read::<Interval>(p, flip),
                (Some(1), 0),
                "{p:e} as a box, {flip}"
            );
        }
    }
}
