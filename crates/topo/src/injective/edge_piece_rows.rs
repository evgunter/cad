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

/// The edges the promise is asked of: a line, a conic, and splines open and
/// closed, some with two legs a hair apart. Each as a member's points and as it
/// is asked, which for a spline may be every control point a box. With whether
/// it is closed.
fn drawn(
    rng: &mut fuzz::Rng,
    kind: usize,
) -> (Curve3<Interval>, Curve3<Interval>, (f64, f64), bool) {
    let triple = |rng: &mut fuzz::Rng| [0; 3].map(|_| rng.range(-1.0, 1.0));
    let vec = |[x, y, z]: [f64; 3]| Vec3::new(at(x), at(y), at(z));
    let point = |[x, y, z]: [f64; 3]| Point3::new(at(x), at(y), at(z));
    match kind {
        0 => {
            let way = geom_core::UnitVec3::along(vec(triple(rng)));
            let c = Curve3::line(point(triple(rng)), way);
            (
                c.clone(),
                c,
                (rng.range(-3.0, 0.0), rng.range(0.1, 2.0)),
                false,
            )
        }
        1 => {
            let (long, short) = (rng.range(0.5, 2.0), rng.range(0.1, 0.5));
            let size = |r: f64| geom_core::Size::fixture(at(r));
            let axes = (vec(triple(rng)), vec(triple(rng)));
            let c = Curve3::ellipse(point(triple(rng)), axes.0, size(long), size(short), axes.1)
                .unwrap();
            let closed = rng.below(2) == 0;
            let from = rng.range(-4.0, 4.0);
            let turn = if closed { TURN } else { rng.range(0.1, 6.0) };
            (c.clone(), c, (from, from + turn), closed)
        }
        _ => {
            let span = (rng.range(-2.0, 0.0), rng.range(0.5, 3.0));
            let degree = 2 + rng.below(2);
            let n = degree + 2 + rng.below(6);
            let mut ctrl: Vec<[f64; 3]> = (0..n).map(|_| triple(rng)).collect();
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
            let wide = [0.0, 10f64.powf(rng.range(-9.0, -2.0))][rng.below(2)];
            let member = spline(&ctrl, degree, span, 0.0);
            (member, spline(&ctrl, degree, span, wide), span, closed)
        }
    }
}

/// **The piece holds every parameter whose point is in a box**, over the edges
/// of [`drawn`] and boxes on and off them. The points asked are spread over the
/// edge, and close about the box's own place on it, which is often where two
/// pieces or two halves of one meet.
///
/// Red if a stretch of a piece is left out, however short, between two halves.
#[test]
fn the_piece_holds_every_parameter_whose_point_is_in_a_box() {
    let mut rng = fuzz::start("edge_piece_holds_its_parameters");
    for case in 0..fuzz::scaled(120) {
        let (member, c, span, closed) = drawn(&mut rng, [0, 1, 2, 2, 2, 2][case % 6]);
        let laps = CarrierLaps::of(&c, span, closed);
        let width = span.1 - span.0;
        #[allow(clippy::cast_precision_loss)]
        let spread = (0..=ASKED).map(|i| span.0 + width * (i as f64 / ASKED as f64));
        let spread: Vec<f64> = spread.collect();
        for _ in 0..4 {
            let mut asked = spread.clone();
            let boxes: Vec<Point3<Interval>> = (0..1 + rng.below(2))
                .map(|_| {
                    // A place where the search cuts, or any other.
                    let (a, b) = cuts_of(span, PIECES)[rng.below(PIECES)];
                    let t = [a, b, geom::mid_param(a, b), rng.range(a, b)][rng.below(4)];
                    for k in 1..12 {
                        for by in [1.0, 3.0] {
                            let step = by * width * 10f64.powi(-k);
                            asked.extend([t - step, t + step]);
                        }
                    }
                    let r = 10f64.powf(rng.range(-8.0, -0.3));
                    let off = [0; 3].map(|_| r * rng.range(-1.2, 1.2));
                    let p = member.eval(at(t)).map(mid);
                    about(p + Vec3::new(off[0], off[1], off[2]), r)
                })
                .collect();
            let piece = edge_piece(&laps, &boxes);
            for &t in asked.iter().filter(|&&t| span.0 <= t && t <= span.1) {
                let p = member.eval(at(t)).map(mid);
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
                    "{t} is in a box and not in {piece:?}: {c:?} over {span:?}, \
                     closed {closed}, boxes {boxes:?}. {}",
                    fuzz::replay()
                );
            }
        }
    }
}

/// **A cell on one leg of a bend is given that leg's piece alone**, though a
/// sixty-fourth of the other leg bulges over it. As a point and as a box.
///
/// The legs are a millimetre apart at their waist, and each bends there by
/// more than that over a sixty-fourth of the edge.
///
/// Red if a piece is kept for its own box: the far leg's then puts the whole
/// bend in the hull.
#[test]
fn a_cell_on_one_leg_is_not_given_the_bend() {
    // Puts the waist 5e-4 either side of the mirror `x = 0`.
    let lean = -0.349_250_110_827_028_95;
    let bend = [
        [0.7, 0.0, 0.0],
        [lean, 0.0, 1.0],
        [0.7, 0.0, 2.0],
        [-0.7, 0.0, 2.0],
        [-lean, 0.0, 1.0],
        [-0.7, 0.0, 0.0],
    ];
    let waist = 0.166_612_5;
    for wide in [0.0, 1e-6] {
        let c = spline(&bend, 2, (0.0, 1.0), wide);
        let laps = CarrierLaps::of(&c, (0.0, 1.0), false);
        let p = c.eval(at(waist)).map(mid);
        assert!((p.x - 5e-4).abs() < 1e-6, "the waist: {p:?}");
        let cell = about(p, 1e-4);
        let over = cuts_of((0.0, 1.0), PIECES)
            .into_iter()
            .filter(|t| t.0 > 0.5)
            .any(|t| laps.enclosure(t).is_some_and(|b| overlap(b, cell)));
        assert!(over, "no piece of the far leg bulges over the cell");
        let (lo, hi) = edge_piece(&laps, &[cell]).unwrap();
        assert!(
            lo <= waist && waist <= hi && hi - lo < 0.1,
            "wide {wide:e}: ({lo}, {hi}) about {waist}"
        );
    }
}
