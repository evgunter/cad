//! **An edge that is a row of both its faces' charts is stored as that row**
//! (`crates/topo/README.md`, tier 3; DESIGN `[edges]`), at the split's
//! section and at the Boolean's seam, as at a sweep's join. Which curve it
//! is is known in advance, so nothing about how the two faces meet is asked
//! of it, and a cut or a glue a few ε off a wall's tangent builds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::test_support::split_plane;
use topo::{AtRestBody, Body, SplitPart};

/// A wall round the unit cylinder about the origin, `arc` far from the joint
/// at `(1, 0)`, with `below` under the joint and everything `depth` deep.
#[derive(Clone, Copy, Debug)]
struct Size {
    below: f64,
    arc: f64,
    depth: f64,
}

/// Short every way: the joint's faces reach `0.05`, well inside the wall's
/// radius.
const SMALL: Size = Size {
    below: 0.05,
    arc: 0.05,
    depth: 0.05,
};
/// As narrow, and long along the joint.
const LONG: Size = Size {
    depth: 1.0,
    ..SMALL
};
/// As wide as the wall bends.
const WIDE: Size = Size {
    below: 0.5,
    arc: 0.5,
    depth: 1.0,
};

/// How far off tangent the partner is turned, in ε, either way.
const TURNS: [f64; 5] = [2.0, 5.0, 9.0, 14.0, 19.0];

fn prism(corners: Vec<(Point2<f64>, Segment<f64>)>, depth: f64, tol: Tol) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![ProfileLoop::new(corners)])
        .validate(tol)
        .expect("the profile stands");
    extrude(
        &profile,
        Extrusion::straight(depth, ExtrudeSide::Along),
        tol,
    )
    .expect("the prism extrudes")
    .body
}

impl Size {
    /// The far end of the wall, and a line `x` clear of it on the inside.
    fn far(self) -> (Point2<f64>, f64) {
        let far = Point2::new(self.arc.cos(), self.arc.sin());
        (far, far.x - 0.02 - 0.1 * self.arc)
    }

    /// The wall from the joint to its far end.
    fn wall(self) -> (Point2<f64>, Segment<f64>) {
        let arc = Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: self.arc,
        };
        (Point2::new(1.0, 0.0), Segment::Arc(arc))
    }

    /// A prism with the wall over the joint and a step out from it below, so
    /// that the plane through the joint beside the wall cuts the step off.
    fn step(self, tol: Tol) -> AtRestBody<f64> {
        let (far, inside) = self.far();
        let out = 1.0 + self.below;
        let corners = vec![
            (Point2::new(inside, -self.below), Segment::Line),
            (Point2::new(out, -self.below), Segment::Line),
            (Point2::new(out, 0.0), Segment::Line),
            self.wall(),
            (far, Segment::Line),
            (Point2::new(inside, far.y), Segment::Line),
        ];
        prism(corners, self.depth, tol)
    }

    /// The part over the joint, and a part to glue under it whose own wall
    /// leaves the joint `turn` off the cylinder's tangent.
    fn halves(self, turn: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
        let (far, inside) = self.far();
        let over = vec![
            (Point2::new(inside, 0.0), Segment::Line),
            self.wall(),
            (far, Segment::Line),
            (Point2::new(inside, far.y), Segment::Line),
        ];
        let under = vec![
            (Point2::new(inside, 0.0), Segment::Line),
            (Point2::new(inside, -self.below), Segment::Line),
            (
                Point2::new(1.0 + self.below * turn, -self.below),
                Segment::Line,
            ),
            (Point2::new(1.0, 0.0), Segment::Line),
        ];
        [over, under].map(|corners| prism(corners, self.depth, tol))
    }
}

/// `body` stands at rest, and its one edge along the joint states the row
/// that both its walls share.
fn joint_is_the_row(body: &Body<f64>, what: &str, tol: Tol) {
    topo::validate_geometric(body, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let at_joint = |v| {
        let p = topo::readback::vertex_point(body, v).unwrap();
        (p.x - 1.0).abs() < 1e-3 && p.y.abs() < 1e-3
    };
    let rows: Vec<bool> = body
        .edges()
        .filter(|&(edge, _)| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            at_joint(a) && at_joint(b)
        })
        .map(|(_, edge)| {
            let curve = body.get_curve_geom(edge.curve).unwrap();
            let stated = curve.certified().expect("a described edge").description();
            stated.shared_row().is_some()
        })
        .collect();
    assert_eq!(rows, [true], "{what}: one edge, stating its walls' row");
}

/// The step cut off along a plane through the joint, `turn` ε off the
/// wall's tangent.
fn cut_off_the_step(size: Size, turn: f64, tol: Tol) {
    let what = format!("{size:?} cut {turn} ε off tangent");
    let (sin, cos) = (turn * tol.eps()).sin_cos();
    let plane = split_plane(Point3::new(1.0, 0.0, 0.0), Vec3::new(cos, sin, 0.0), tol);
    let cut = topo::split(&size.step(tol), &plane, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let (SplitPart::Body(step), SplitPart::Body(rest)) = (&cut.above, &cut.below) else {
        panic!("{what}: both sides hold material");
    };
    topo::validate_geometric(step, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    joint_is_the_row(rest, &what, tol);
}

/// The two halves glued, in both orders.
fn glue(size: Size, turn: f64, tol: Tol) {
    let [over, under] = size.halves(turn * tol.eps(), tol);
    for (order, a, b) in [
        ("over ∪ under", &over, &under),
        ("under ∪ over", &under, &over),
    ] {
        let what = format!("{size:?} {order}, {turn} ε off tangent");
        let glued = topo::union(a, b, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        joint_is_the_row(&glued.body().expect("a solid").body, &what, tol);
    }
}

/// Its faces reach too short a way for the angle to be past the band there,
/// and the angle is past it over the wall's radius. Red if the split's
/// section states a smooth edge as a tangency where it is a row.
#[test]
fn a_short_step_is_cut_off_past_the_band_off_its_walls_tangent() {
    cut_off_the_step(SMALL, 14.0, Tol::witness());
}

/// The angle is undecided over the faces' reach. Red if the split's section
/// asks whether the edge is a corner before it states the row.
#[test]
fn a_step_is_cut_off_in_the_band_off_its_walls_tangent() {
    cut_off_the_step(LONG, 5.0, Tol::witness());
}

/// Red if the Boolean states a smooth seam as a tangency where it is a row.
#[test]
fn two_short_halves_glue_past_the_band_off_tangent_in_either_order() {
    glue(SMALL, 14.0, Tol::witness());
}

/// Every size and turn at which the section's edge is smooth or undecided.
#[test]
fn every_step_is_cut_off_beside_its_walls_tangent() {
    let tol = Tol::witness();
    for (size, turns) in [(SMALL, &TURNS[..]), (LONG, &TURNS), (WIDE, &TURNS[..1])] {
        for &turn in turns {
            cut_off_the_step(size, turn, tol);
            cut_off_the_step(size, -turn, tol);
        }
    }
}
