//! **What [`edge_piece`] promises**: every parameter of the edge whose point
//! lies in one of the boxes is in the piece it answers. The oracle is the
//! edge's own points, evaluated at `f64`.

use super::*;
use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use test_utils::fuzz;

/// Parameters asked of each edge.
const ASKED: usize = 600;

/// A clamped spline over `span` through `ctrl`, each coordinate a box `wide`
/// either side of it.
fn spline(ctrl: &[[f64; 3]], degree: usize, span: (f64, f64), wide: f64) -> Curve3<Interval> {
    let n = ctrl.len();
    #[allow(clippy::cast_precision_loss)]
    let inner =
        (1..n - degree).map(|i| span.0 + (span.1 - span.0) * (i as f64 / (n - degree) as f64));
    let knots: Vec<f64> = std::iter::repeat_n(span.0, degree + 1)
        .chain(inner)
        .chain(std::iter::repeat_n(span.1, degree + 1))
        .collect();
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, degree).unwrap(),
        ctrl.iter().map(|&[x, y, z]| Point3::new(x, y, z)).collect(),
        vec![1.0; n],
    )
    .unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    let Curve3::Nurbs(net) = &c else {
        unreachable!("a spline lifts to a spline")
    };
    if wide == 0.0 {
        return c;
    }
    let slack = Interval::from_bounds(-wide, wide);
    Curve3::Nurbs(std::sync::Arc::new(
        net.map_points(|p| p.map(|x| x + slack)),
    ))
}

/// The box `r` either side of `p`.
fn about(p: Point3<f64>, r: f64) -> Point3<Interval> {
    p.map(|x| Interval::from_bounds(x - r, x + r))
}

/// Whether `p` lies in `b`, a rounding inside it.
fn inside(p: Point3<f64>, b: Point3<Interval>) -> bool {
    let within = |x: f64, c: Interval| c.lo() + 1e-12 < x && x < c.hi() - 1e-12;
    within(p.x, b.x) && within(p.y, b.y) && within(p.z, b.z)
}

/// **The piece holds every parameter whose point is in a box**, over drawn
/// open and closed splines, some with two legs a hair apart, and drawn boxes
/// on and off them. Each edge is asked as it is and again with every control
/// point a box, where the points asked are a member's.
///
/// Red if a piece is dropped though one of its halves meets a box.
#[test]
fn the_piece_holds_every_parameter_whose_point_is_in_a_box() {
    let mut rng = fuzz::start("edge_piece_holds_its_parameters");
    for _ in 0..fuzz::scaled(60) {
        let span = (rng.range(-2.0, 0.0), rng.range(0.5, 3.0));
        let degree = 2 + rng.below(2);
        let n = degree + 2 + rng.below(6);
        let mut ctrl: Vec<[f64; 3]> = (0..n)
            .map(|_| [0; 3].map(|_| rng.range(-1.0, 1.0)))
            .collect();
        if rng.below(2) == 0 {
            // Up one leg and down the other.
            let gap = 10f64.powf(rng.range(-6.0, -1.0));
            let mut back = ctrl.clone();
            back.reverse();
            ctrl.extend(back.into_iter().map(|[x, y, z]| [x + gap, y, z]));
        }
        let closed = rng.below(2) == 0;
        if closed {
            ctrl.push(ctrl[0]);
        }
        let member = spline(&ctrl, degree, span, 0.0);
        let width = span.1 - span.0;
        #[allow(clippy::cast_precision_loss)]
        let points: Vec<(f64, Point3<f64>)> = (0..=ASKED)
            .map(|i| span.0 + width * (i as f64 / ASKED as f64))
            .map(|t| (t, member.eval(at(t)).map(mid)))
            .collect();
        for wide in [0.0, 10f64.powf(rng.range(-9.0, -2.0))] {
            let c = spline(&ctrl, degree, span, wide);
            let laps = CarrierLaps::of(&c, span, closed);
            for _ in 0..4 {
                let boxes: Vec<Point3<Interval>> = (0..1 + rng.below(2))
                    .map(|_| {
                        let r = 10f64.powf(rng.range(-5.0, -0.3));
                        let (_, p) = points[rng.below(points.len())];
                        let off = [0; 3].map(|_| r * rng.range(-1.5, 1.5));
                        about(p + Vec3::new(off[0], off[1], off[2]), r)
                    })
                    .collect();
                let piece = edge_piece(&laps, &boxes);
                for &(t, p) in &points {
                    if !boxes.iter().any(|&b| inside(p, b)) {
                        continue;
                    }
                    // A parameter of a closed edge may be named a lap on.
                    let held = piece.is_some_and(|(lo, hi)| {
                        (lo <= t && t <= hi)
                            || (closed && lo <= t + width + 1e-12 && t + width - 1e-12 <= hi)
                    });
                    assert!(
                        held,
                        "{t} is in a box and not in {piece:?}: {ctrl:?} over {span:?}, \
                         degree {degree}, closed {closed}, wide {wide:e}, boxes {boxes:?}. {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
}

/// **A cell on one leg of a bend is given that leg's piece alone**, though the
/// other leg stands nearer than a sixty-fourth of the edge bulges, for as long as
/// the cell is short against the gap. As a point and as a box.
///
/// Red if a piece is kept for its own box: the far leg's then puts the whole
/// bend in the hull.
#[test]
fn a_cell_on_one_leg_is_not_given_the_bend() {
    // Two legs that lean in to a waist `gap` apart at height 1.
    let gap = 1e-3;
    let ctrl = |side: f64| {
        [(0.7, 0.0), (-0.2, 1.0), (0.7, 2.0)].map(|(x, z)| [side * (x + gap / 2.0), 0.0, z])
    };
    let down = ctrl(-1.0);
    let bend: Vec<[f64; 3]> = ctrl(1.0)
        .into_iter()
        .chain([[0.0, 0.0, 3.2]])
        .chain([down[2], down[1], down[0]])
        .collect();
    for wide in [0.0, 1e-7] {
        let c = spline(&bend, 2, (0.0, 1.0), wide);
        let laps = CarrierLaps::of(&c, (0.0, 1.0), false);
        // The two legs' nearest points, by the bend's mirror.
        let x = |t: f64| mid(c.eval(at(t)).x);
        #[allow(clippy::cast_precision_loss)]
        let waist = (0..500)
            .map(|i| 0.4 * i as f64 / 500.0)
            .min_by(|&s, &t| x(s).total_cmp(&x(t)))
            .unwrap();
        let p = c.eval(at(waist)).map(mid);
        let (lo, hi) = edge_piece(&laps, &[about(p, p.x.abs() / 2.0)]).unwrap();
        assert!(
            lo <= waist && waist <= hi && hi - lo < 0.1,
            "wide {wide:e}: ({lo}, {hi}) about {waist}, legs {} apart",
            2.0 * p.x
        );
    }
}
