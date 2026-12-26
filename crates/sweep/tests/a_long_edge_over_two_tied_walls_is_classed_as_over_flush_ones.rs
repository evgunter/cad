//! **A long edge over two tied faces is classed as over flush ones** where a
//! face's boundary or the face itself is curved, whether the curved edge
//! stands off the vertex or leaves it, and where a face is slit up to it: how
//! far such a face runs is seen square to its tangent plane.
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{extruded, finished, stacked_at};
use topo::{AtRestBody, BooleanResult, SideCode, SplitPart};

const TALL: f64 = 0.5;

/// The corners `(x, y, bulge)` extruded [`TALL`].
fn prism(corners: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let (plane, tol) = (SketchPlane::xy(), Tol::witness());
    let body = extruded(plane, vec![bulge_loop(corners.collect())], TALL, tol);
    finished("a prism", body, tol)
}

fn moved(body: &AtRestBody<f64>, by: RigidMotion<f64>) -> AtRestBody<f64> {
    body.moved_by(&topo::Isometry::Proper(by), Tol::witness())
        .expect("a moved body")
}

fn turn(axis: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation(axis, by).expect("a turn")
}

fn body_of(result: Result<BooleanResult<f64>, topo::BooleanError>) -> topo::BooleanBody<f64> {
    match result {
        Ok(BooleanResult::Body(body)) => body,
        other => panic!("a body: {other:?}"),
    }
}

/// A prism whose edge, 30 long either way, crosses the origin at `bearing`
/// degrees in the plane it stands on.
fn long_edged(bearing: f64) -> AtRestBody<f64> {
    let (s, c) = bearing.to_radians().sin_cos();
    let (s, c) = (30.0 * s, 30.0 * c);
    prism(&[(-c, -s, 0.0), (c, s, 0.0), (-s, c, 0.0)])
}

/// The two solids gathered, the second leaning `lean` rad about `axis`, and
/// met with `tool`: the class of each of its edges at a crossing.
fn classes(
    [first, second]: &[AtRestBody<f64>; 2],
    (axis, lean): (UnitVec3<f64>, f64),
    tool: &AtRestBody<f64>,
) -> Vec<SideCode> {
    let tol = Tol::witness();
    let mut both = topo::Assembled::<f64>::new();
    both.graft_finished(first, None, tol).expect("a solid");
    both.graft_finished(second, Some(turn(axis, lean)), tol)
        .expect("a solid");
    let both = topo::finish_assembled(both, tol).expect("two solids").body;
    let met = body_of(topo::intersect(&both, tool, tol));
    let mut classes: Vec<_> = met
        .naming
        .edge_classes
        .iter()
        .filter(|c| c.operand == topo::Operand::B)
        .map(|c| c.class)
        .collect();
    classes.sort();
    classes
}

/// Two walls drilled through; two whose rounded sides touch along the seam;
/// and a round one in its socket. The second wall leans 0.45 ε into the first
/// at its far end. Red where one curved edge leaves a wall's run unknown (the
/// drilled ones), or a curved face does (the other two): the edge then reads
/// inside past the seam.
#[test]
fn a_long_edge_over_two_tied_walls_is_classed_as_over_flush_ones() {
    let tol = Tol::witness();
    let bulge = (0.5_f64 / 4.0).tan();
    let (far, sunk) = (0.5_f64.sin(), 1.0 - 0.5_f64.cos());
    let left = prism(&[
        (0.0, 0.0, 0.0),
        (0.0, 0.5, 0.0),
        (-0.5, 0.5, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let right = prism(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, 0.5, 0.0),
        (0.0, 0.5, 0.0),
    ]);
    let round = prism(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.5, far, 0.0),
        (sunk, far, bulge),
    ]);
    let back = prism(&[
        (0.0, 0.0, bulge),
        (-sunk, far, 0.0),
        (-0.5, far, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let socket = prism(&[
        (0.0, 0.0, -bulge),
        (sunk, far, 0.0),
        (-0.5, far, 0.0),
        (-0.5, 0.0, 0.0),
    ]);
    let rod = finished(
        "a rod",
        extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.05, 0.0), 1.0),
                (Point2::new(-0.05, 0.0), 1.0),
            ])],
            2.0,
            tol,
        ),
        tol,
    );
    let across = turn(UnitVec3::exact_y(), core::f64::consts::FRAC_PI_2)
        .translated(Vec3::new(-1.0, 0.25, 0.15))
        .expect("a motion");
    let rod = moved(&rod, across);
    let drilled = |wall| body_of(topo::subtract(wall, &rod, tol)).body;
    let lean = 0.45 * tol.eps() / 0.5;
    for (name, walls, bearing) in [
        ("drilled", [drilled(&left), drilled(&right)], 7.0),
        ("back to back", [back, round.clone()], 7.0),
        ("in a socket", [socket, round], 97.0),
    ] {
        let up = RigidMotion::translation(Vec3::new(0.0, 0.0, 0.5 * TALL)).expect("a shift");
        let (z, tool) = (UnitVec3::exact_z(), moved(&long_edged(bearing), up));
        let flush = classes(&walls, (z, 0.0), &tool);
        assert!(flush.contains(&SideCode::Out), "{name}: {flush:?}");
        assert_eq!(classes(&walls, (z, lean), &tool), flush, "{name}");
    }
}

/// `solids` met with the long-edged prism at `bearing`, tilted by `tilt`: its
/// edges are classed alike with the second leaning by `lean` and flush.
fn classed_as_flush(
    solids: &[AtRestBody<f64>; 2],
    (axis, lean): (UnitVec3<f64>, f64),
    (bearing, tilt): (f64, RigidMotion<f64>),
) {
    let tool = moved(&long_edged(bearing), tilt);
    let flush = classes(solids, (axis, 0.0), &tool);
    assert!(flush.contains(&SideCode::Out), "{flush:?}");
    assert_eq!(classes(solids, (axis, lean), &tool), flush);
}

/// The halves of a rod cut askew, one leaning into the other by under ε as far
/// as they run. Red where the run past the ellipse is not known: the edge then
/// reads inside past the rod.
#[test]
fn a_long_edge_at_an_ellipse_is_classed_as_over_flush_ones() {
    let tol = Tol::witness();
    let rod = extruded(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -1.0)),
        vec![bulge_loop(vec![
            (Point2::new(0.0, 0.0), 1.0),
            (Point2::new(0.9, 0.0), 1.0),
        ])],
        2.0,
        tol,
    );
    let askew = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(-0.3, 0.0, 1.0).normalize(),
        tol,
    );
    let cut = topo::split(&finished("a rod", rod, tol), &askew, tol).expect("two halves");
    let (SplitPart::Body(low), SplitPart::Body(high)) = (cut.below, cut.above) else {
        panic!("a half on either side");
    };

    let lean = (UnitVec3::exact_y(), -0.9 * tol.eps());
    let tilt = turn(UnitVec3::exact_x(), 0.6);
    classed_as_flush(&[high, low], lean, (67.0, tilt));
}

/// Two lofts on a flat side that a parabola bounds at the vertex, one leaning
/// into the other by under ε as far as they run. Red where the run past the
/// spline is not known.
#[test]
fn a_long_edge_at_a_spline_is_classed_as_over_flush_ones() {
    let tol = Tol::witness();
    let lofted = |[low, high]: [f64; 2]| {
        let sections: Vec<_> = [0.1, 0.0, 0.1]
            .map(|m| [(m, low), (0.6, low), (0.6, high), (m, high)])
            .map(|q| vec![ProfileLoop::polygon(q.map(|(x, y)| Point2::new(x, y)))])
            .into();
        let (at, matched) = (stacked_at(&[-0.4, 0.0, 0.4]), sweep::LoftMatch::InOrder);
        let body = sweep::loft_body::<f64>(&sections, &at, &matched, 2, tol).expect("a loft");
        finished("a loft", body.body.into_body(), tol)
    };

    let solids = [lofted([0.0, 0.4]), lofted([-0.4, 0.0])];
    let lean = (UnitVec3::exact_z(), 0.9 * tol.eps());
    let tilt = turn(UnitVec3::exact_x(), 0.6);
    classed_as_flush(&solids, lean, (97.0, tilt));
}

/// Two blocks foot to foot, one leaning into the other by under ε, each foot
/// slit up to the vertex by a trench whose keel lies in it. Red where the run
/// along a whole turn's quarters is not known.
#[test]
fn a_long_edge_at_two_slits_tips_is_classed_as_over_flush_ones() {
    let tol = Tol::witness();
    let half_turn = core::f64::consts::PI;
    let (x, y, z) = (
        UnitVec3::exact_x(),
        UnitVec3::exact_y(),
        UnitVec3::exact_z(),
    );
    let block = prism(&[
        (-0.4, -0.4, 0.0),
        (0.4, -0.4, 0.0),
        (0.4, 0.4, 0.0),
        (-0.4, 0.4, 0.0),
    ]);
    let trench = extruded(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(0.3, 0.6), 0.0),
            (Point2::new(-0.3, 0.6), 0.0),
        ])],
        1.0,
        tol,
    );
    let trench = moved(&finished("a trench", trench, tol), turn(x, 0.5 * half_turn));
    let along = turn(z, 0.5 * half_turn)
        .translated(Vec3::new(-1.0, 0.0, 0.0))
        .expect("a motion");
    let slit = body_of(topo::subtract(&block, &moved(&trench, along), tol)).body;
    let under = moved(&moved(&slit, turn(x, half_turn)), turn(z, half_turn));

    let lean = (y, 0.9 * tol.eps());
    classed_as_flush(&[slit, under], lean, (7.0, turn(y, 1.1)));
}
