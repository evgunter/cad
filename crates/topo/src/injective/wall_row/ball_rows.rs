//! **A ball that a spline wall crosses beside their shared edge is not
//! certified apart from it** ([`super`]).
//!
//! **The pair.** The ball's face is a sphere of radius 1 under `(0, 0, 0)`, its
//! poles along `y`, and the edge `E` is its equator from the top on. The wall
//! `z = y/2·(1 − y/δ) − x²/2` leaves the ball upward across `E`, turns, and is
//! back in the ball from about `y = δ`. Both faces keep `y` above `E`. The wall's
//! image of `E` is a chart line, and stands off `E` by under a fiftieth of ε.
//!
//! **Every length is in ε**: a unit is `10⁵ ε` metres, so the pair is one pair
//! at every ε.

use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Interval, Mat3, Point2, Point3, Vec3};

use super::super::margin_rows::{band, key};
use super::super::quadric::rows::{Height, wall, with};
use super::super::{
    Axis, Boundary, ChartCurve, FaceKey, FacePoses, Iso, Local, Near, Outcome, Piece, Poses, Psi,
    Rim, Surface, Use, at, certify_pair, chart_ball, implicit_of, present, run_edge,
};
use super::departs;

/// ε in units.
const EPS: f64 = 1e-5;

/// How long `E` is, in units: the wall's image stands off it by its cube's sixth.
const LONG: f64 = 0.01;

/// Where `E` lies across the wall's chart.
const MID: f64 = 0.5;

/// The cells' part along `E`, off both its ends.
const ALONG: (f64, f64) = (0.004, 0.006);

/// A unit, in metres.
fn unit() -> f64 {
    band().zero() / EPS
}

fn point(x: f64, y: f64, z: f64) -> Point3<Interval> {
    Point3::new(at(x * unit()), at(y * unit()), at(z * unit()))
}

/// The wall, back in the ball from about `delta` ε off `E`.
fn the_wall(delta: f64) -> Surface<Interval> {
    let d = delta * EPS;
    // `y` is the chart's `v` less `MID`.
    let zero: Height = [[0.0; 4]; 4];
    let c = with(zero, (0, 0), -0.5 * MID - 0.5 * MID * MID / d);
    let c = with(c, (0, 1), 0.5 + MID / d);
    let c = with(with(c, (0, 2), -0.5 / d), (2, 0), -0.5);
    let scale = [0, 1, 2].map(|i| core::array::from_fn(|j| if i == j { unit() } else { 0.0 }));
    let moved = Vec3::new(0.0, -MID * unit(), 0.0);
    wall(
        &c,
        &Affine3::from_parts(Mat3::from_cols_array(scale), moved),
    )
}

fn the_ball() -> Surface<Interval> {
    Surface::Sphere {
        frame: geom::Frame::new(point(0.0, 0.0, -1.0), Vec3::unit_y(), Vec3::unit_z()),
        radius: geom::Radius::fixture(at(unit()), geom_core::Tol::witness()),
    }
}

/// `E` as one face's boundary, `used` its use there and `extent` its chart's.
fn boundary(sense: geom_brep::FaceSense, used: Use, extent: (f64, f64)) -> Boundary {
    let circle = geom::Curve3::circle(
        point(0.0, 0.0, -1.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(at(unit())),
        Vec3::unit_z(),
    );
    let ends = [(1, 0.0), (2, LONG)].map(|(n, t)| (key(n), circle.eval(at(t))));
    Boundary {
        sense,
        edges: vec![Rim {
            key: key(1),
            arc: Some(run_edge((circle, (at(0.0), at(LONG))))),
            ends: [key(1), key(2)],
            uses: vec![used],
            ..Rim::bare()
        }],
        vertices: ends.into_iter().collect(),
        extent: Some([extent; 2]),
        ..Boundary::default()
    }
    .with_tier_3_read()
}

/// `E` on the wall, a chart line read by its enclosures alone.
fn on_the_wall() -> Boundary {
    let knots = KnotVector::clamped(vec![0.0, 0.0, LONG, LONG], 1).unwrap();
    let line = [0.0, LONG].map(|x| Point2::new(at(x), at(MID)));
    let line = geom::NurbsCurve2::new(
        Knots::from(knots).fixture_at(at),
        line.to_vec(),
        vec![at(1.0); 2],
    )
    .unwrap();
    let row = geom_brep::Pcurve::General(std::sync::Arc::new(line));
    boundary(
        geom_brep::FaceSense::ALONG,
        Use {
            plus: true,
            image: None,
            iso: None,
            curve: ChartCurve::of(row, (0.0, LONG), false),
        },
        (0.0, 1.0),
    )
}

/// `E` on the ball, its equator.
fn on_the_ball() -> Boundary {
    let ends = [0.0, LONG].map(|t| Point2::new(at(t), at(0.0)));
    boundary(
        geom_brep::FaceSense::AGAINST,
        Use {
            plus: false,
            image: Some(ends),
            iso: Some(Iso {
                held: Axis::V,
                at: at(0.0),
                full: false,
            }),
            curve: None,
        },
        (-1.0, 1.0),
    )
}

/// `f` of the piece of face `n` over `u × v`.
fn with_piece<T>(
    (surface, boundary): (&Surface<Interval>, &Boundary),
    n: u64,
    (u, v): ((f64, f64), (f64, f64)),
    f: impl FnOnce(&Piece<'_>) -> T,
) -> T {
    let ball = chart_ball(surface, u, v);
    let local = Local::of(boundary, ball, band());
    let face: FaceKey = key(n);
    f(&Piece {
        toward: None,
        face,
        surface,
        whole: false,
        boundary,
        u,
        v,
        local: &local,
        ball,
    })
}

/// Both cells `reach` ε across from `E`, the wall turning back at `delta` ε:
/// whether the wall is read leaving the ball's carrier, and whether the pair is
/// certified, each way round.
fn asked(delta: f64, reach: f64) -> (bool, [bool; 2]) {
    let (wall, ball) = (the_wall(delta), the_ball());
    let (ours, theirs) = (on_the_wall(), on_the_ball());
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let h = reach * EPS;
    with_piece((&wall, &ours), 1, (ALONG, (MID, MID + h)), |x| {
        with_piece((&ball, &theirs), 2, (ALONG, (0.0, h)), |y| {
            let psi = Psi::Carrier(implicit_of(y, band()).expect("a sphere's carrier"));
            let unposed = FacePoses::default();
            let poses = Poses::none(&unposed);
            let px = present(x, &[0], &[], band(), &poses).expect("the wall is presented");
            let [p] = px.pieces()[..] else {
                panic!("the wall's cell is one piece")
            };
            let read = departs(&psi, p, &ours, band()).is_some();
            let holds =
                |a, b| matches!(certify_pair(a, b, &near, band()), Outcome::Certified { .. });
            (read, [holds(x, y), holds(y, x)])
        })
    })
}

/// How far the wall stands above the ball, in ε, `y` ε off `E` at `x`.
fn above(delta: f64, x: f64, y: f64) -> f64 {
    let y = y * EPS;
    let z = 0.5 * y * (1.0 - y / (delta * EPS)) - 0.5 * x * x;
    ((x * x + y * y + (z + 1.0) * (z + 1.0)).sqrt() - 1.0) / EPS
}

/// **A ball the wall crosses past ε beside their edge is certified by neither
/// order**, and the wall is not read leaving its carrier. Over the part of the
/// same cells short of where the wall turns, both are. Red if the wall's rate
/// across is read at the edge and not over the cell.
#[test]
fn a_ball_the_wall_crosses_beside_their_edge_is_not_certified() {
    for delta in [3.0, 10.0, 100.0, 1000.0] {
        let x = f64::midpoint(ALONG.0, ALONG.1);
        let deep = -above(delta, x, 2.0 * delta);
        assert!(
            above(delta, x, 0.5 * delta) > 0.1 * delta && deep > 0.9 * delta,
            "turning back at {delta} ε, the wall is {deep:.1} ε into the ball"
        );
        assert_eq!(
            asked(delta, 2.0 * delta),
            (false, [false; 2]),
            "crossed {delta} ε off the edge"
        );
        assert_eq!(
            asked(delta, 0.25 * delta),
            (true, [true; 2]),
            "short of the crossing, {delta} ε off the edge"
        );
    }
}
