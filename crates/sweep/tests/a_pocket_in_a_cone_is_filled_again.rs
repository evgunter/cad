//! **A pocket cut in a cone's side and filled again is the cone**, whichever
//! curves its rim runs on (`topo::edge_join`, a corner beside a spline). A
//! plane along the axis cuts a cone in a hyperbola, which no carrier holds
//! but a spline, and one across it in a circle; once both sides of the rim
//! are one cone, each of the rim's corners is asked whether it is one curve
//! run on.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Span = (f64, f64);

/// The frustum of radii 1.3 at height 0 and 0.9 at height 2, about `y`.
fn frustum() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let at = |x, y| (Point2::new(x, y), 0.0);
    let side = vec![at(0.0, 0.0), at(1.3, 0.0), at(0.9, 2.0), at(0.0, 2.0)];
    finished(
        "the frustum",
        revolved_about_y(side, sweep::Revolution::Full, tol),
        tol,
    )
}

/// A frustum's volume, by its radii and its height.
fn frustums() -> f64 {
    let (a, b, h) = (1.3, 0.9, 2.0);
    core::f64::consts::PI * h * (a * a + a * b + b * b) / 3.0
}

fn body(at: &str, result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(built)) => built.body,
        Ok(_) => panic!("{at}: no body"),
        Err(why) => panic!("{at}: {why:?}"),
    }
}

/// The volume of `solid`, and what it may be off by.
fn volume(at: &str, solid: &AtRestBody<f64>) -> Span {
    let tol = Tol::witness();
    let read = topo::mass_properties(solid, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|why| panic!("{at}: {why:?}"))
        .enclosure;
    (read.volume, read.volume_pad)
}

/// How many of `solid`'s edges run on a spline, and on a conic.
fn curved(solid: &AtRestBody<f64>) -> [usize; 2] {
    let count = |of: &[geom::CurveKind]| {
        let held = solid.edges().filter(|(e, _)| {
            let carrier = solid
                .edge(*e)
                .unwrap()
                .certified()
                .unwrap()
                .carrier()
                .kind();
            of.contains(&carrier)
        });
        held.count()
    };
    use geom::CurveKind::{Circle, Ellipse, Nurbs};
    [count(&[Nurbs]), count(&[Circle, Ellipse])]
}

/// `tool`'s pocket in the frustum, and the piece of it, united both ways
/// round: the frustum's volume, with the piece's rim, `on` splines and
/// conics, still drawn on its side.
fn refilled(at: &str, tool: &AtRestBody<f64>, on: [usize; 2]) {
    let tol = Tol::witness();
    let whole = frustum();
    let rest = body(at, topo::subtract(&whole, tool, tol));
    let piece = body(at, topo::intersect(&whole, tool, tol));
    assert_eq!(curved(&piece), on, "{at}: the piece's rim");
    let ((r, off_r), (p, off_p)) = (volume(at, &rest), volume(at, &piece));
    assert!(
        p > 0.05 && (r + p - frustums()).abs() <= off_r + off_p + 1e-9,
        "{at}: {r} + {p}"
    );
    for (order, a, b) in [
        ("rest first", &rest, &piece),
        ("piece first", &piece, &rest),
    ] {
        let at = format!("{at}, {order}");
        let back = body(&at, topo::union(a, b, tol));
        let (v, off) = volume(&at, &back);
        assert!((v - frustums()).abs() <= off + 1e-9, "{at}: {v} ± {off:e}");
        // One more face than the frustum's three, and four edges and corners
        // of the rim (work/sectarms/a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim).
        let cells = [
            back.faces().count(),
            back.edges().count(),
            back.vertices().count(),
        ];
        assert_eq!(cells, [4, 7, 6], "{at}");
        assert_eq!(curved(&back), [on[0], on[1] + 2], "{at}");
    }
}

fn square(x: Span, z: Span) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("the block", brick::<f64>(x, (0.6, 1.4), z, tol), tol)
}

#[test]
fn a_pocket_on_the_far_side_of_a_cone_is_filled_again() {
    refilled("far", &square((-5.0, -0.5), (-0.3, 0.25)), [2, 2]);
}

#[test]
fn a_pocket_beside_a_cones_seam_is_filled_again() {
    refilled("near", &square((0.5, 5.0), (0.1, 0.5)), [2, 2]);
}

#[test]
fn a_pocket_a_quarter_round_a_cone_is_filled_again() {
    refilled("a quarter round", &square((-0.25, 0.3), (0.5, 5.0)), [2, 2]);
}

/// The block turned about a slant axis, so that two of its sides cut
/// ellipses and two hyperbolas.
#[test]
fn a_leaning_pocket_in_a_cone_is_filled_again() {
    let tol = Tol::witness();
    let block = brick::<f64>((-0.6, 0.6), (-0.3, 0.3), (-0.25, 0.25), tol);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, 0.5, 0.8), 0.4);
    let pose = Affine3::translation(Vec3::new(-1.3, 1.0, 0.05)) * turn;
    let block = topo::transform_rigid(&block, &geom_core::test_support::rigid(&pose, tol));
    refilled(
        "leaning",
        &finished("the block", block.unwrap(), tol),
        [2, 2],
    );
}
