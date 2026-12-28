//! **A flat face whose corner has a rim tangent to a wall is parted from that
//! wall** where the two share the corner alone (`topo::clearance::embedded`,
//! `injective::rim_read_on`), on bodies:
//! - two unit rods, both cut off flat where their axes meet, one less the
//!   other: half of a cap is left, its rim tangent to the other rod;
//! - a rod of radius 2 less one of radius 1 tangent to it inside, each cut off
//!   through the tangent point: the cut's rim is an ellipse where the cut is
//!   slanted.
//!
//! Each body is the operator's result with its finish not asking the question
//! (`topo::test_support::built_unasked`), for the gate refuses each for another
//! pair, and each pair is asked alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};
use std::collections::BTreeSet;

use geom::Surface;
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

type Vertices = Vec<(Point2<f64>, Segment<f64>)>;

/// The outline extruded over `z ∈ [z0, z1]`.
fn prism(outline: Vertices, (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![RawLoop::new(outline)])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::Distance {
        depth: z1 - z0,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, extent, tol()).unwrap().body.into_body();
    let body = finished("a prism", body, tol());
    moved(&body, &Affine3::translation(Vec3::new(0.0, 0.0, z0)))
}

fn moved(body: &AtRestBody<f64>, by: &Affine3<f64>) -> AtRestBody<f64> {
    let by = geom_core::test_support::rigid(by, tol());
    finished("moved", topo::transform_rigid(body, &by).unwrap(), tol())
}

/// The arc about `centre` from `from`, by `sweep`.
fn arc(from: Point2<f64>, centre: Point2<f64>, sweep: f64) -> (Point2<f64>, Segment<f64>) {
    let radius = (from - centre).norm();
    let arc = Arc2 {
        centre,
        radius,
        sweep,
    };
    (from, Segment::Arc(arc))
}

/// The circle about `(cx, 0)` of radius `r`, its vertices at the azimuths `at`,
/// evenly spaced.
fn circle(cx: f64, r: f64, at: &[f64]) -> Vertices {
    let sweep = TAU / f64::from(u8::try_from(at.len()).unwrap());
    at.iter()
        .map(|az| {
            let from = Point2::new(cx + r * az.cos(), r * az.sin());
            arc(from, Point2::new(cx, 0.0), sweep)
        })
        .collect()
}

fn slab(half: f64, z: (f64, f64)) -> AtRestBody<f64> {
    let slab = brick::<f64>((-half, half), (-half, half), z, tol());
    finished("a slab", slab, tol())
}

type Built = Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>;

fn body(r: Built) -> AtRestBody<f64> {
    r.unwrap().body().unwrap().body.clone()
}

/// `op`'s body, its finish not asking the question.
fn unasked(op: impl FnOnce() -> Built) -> Body<f64> {
    let built: Result<_, topo::BooleanError> = topo::test_support::built_unasked(|| Ok(body(op())));
    built.unwrap()
}

/// Two unit rods from the point their axes meet at, `angle` apart: the first
/// less the second, and the second less the first.
fn capped_rods(angle: f64) -> [Body<f64>; 2] {
    let a = prism(circle(0.0, 1.0, &[0.3]), (0.0, 3.0));
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), angle);
    let b = moved(&prism(circle(0.0, 1.0, &[0.7]), (0.0, 3.0)), &turn);
    [
        unasked(|| topo::subtract(&a, &b, tol())),
        unasked(|| topo::subtract(&b, &a, tol())),
    ]
}

/// The rod of radius 2 about the `z` axis above `z = y·tan(outer)`, less the one
/// of radius 1 inside it below `z = y·tan(inner)`, the two tangent along
/// `x = 2, y = 0`.
fn tangent_rods(inner: f64, outer: f64) -> Body<f64> {
    let cut = |r: f64, cx: f64, tilt: f64, z: (f64, f64)| {
        let rod = prism(circle(cx, r, &[FRAC_PI_2, FRAC_PI_2 + PI]), (-3.0, 3.0));
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), tilt);
        let half = moved(&slab(10.0, z), &turn);
        body(topo::intersect(&rod, &half, tol()))
    };
    let a = cut(1.0, 1.0, inner, (-10.0, 0.0));
    let b = cut(2.0, 0.0, outer, (0.0, 10.0));
    unasked(|| topo::subtract(&b, &a, tol()))
}

/// **Every flat face of `body` is parted from every wall**, each pair asked
/// alone within 256 pairs of cells: there are `count`, and `node` of them share a
/// vertex and no edge.
fn caps_are_parted_from_walls(what: &str, body: &Body<f64>, count: usize, node: usize) {
    let of = topo::geometric(body, tol()).unwrap();
    let kind = |f: FaceKey| match body.face_surface(f).unwrap() {
        Surface::Plane { .. } => "flat",
        Surface::Cylinder { .. } => "wall",
        other => panic!("{what}: {other:?}"),
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 256,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    // The vertices and the edges of a face.
    let bounds = |f: FaceKey| {
        let edges: BTreeSet<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| topo::edge_faces(body, e).contains(&f))
            .collect();
        let ends = |&e: &EdgeKey| <[VertexKey; 2]>::from(body.edge_vertices(e).unwrap());
        let vertices: BTreeSet<_> = edges.iter().flat_map(ends).collect();
        (vertices, edges)
    };
    let faces = |of_kind: &str| -> Vec<FaceKey> {
        let all = body.faces().map(|(k, _)| k);
        all.filter(|&f| kind(f) == of_kind).collect()
    };
    let (mut asked, mut alone, mut refused) = (0, 0, Vec::new());
    for cap in faces("flat") {
        for wall in faces("wall") {
            asked += 1;
            let ((vc, ec), (vw, ew)) = (bounds(cap), bounds(wall));
            alone += usize::from(!vc.is_disjoint(&vw) && ec.is_disjoint(&ew));
            let got = embedded(&of, vec![cap, wall], band, budgets).verdict;
            if !matches!(got, Embedding::Embedded) {
                refused.push(format!("{cap:?}, {wall:?}: {got:?}"));
            }
        }
    }
    assert!(refused.is_empty(), "{what}: {}", refused.join("\n"));
    assert_eq!((asked, alone), (count, node), "{what}: pairs");
}

/// **Half a cap is parted from the rod its rim is tangent to**: two rods cut off
/// where their axes meet, square to one another and at 60°, each less the
/// other. Red if the rim is not read on.
#[test]
fn half_a_cap_is_parted_from_the_rod_it_is_cut_by() {
    for angle in [FRAC_PI_2, FRAC_PI_3] {
        for (which, body) in ["A less B", "B less A"].iter().zip(capped_rods(angle)) {
            caps_are_parted_from_walls(&format!("{which} at {angle}"), &body, 6, 2);
        }
    }
}

/// **A cap is parted from a rod it stands inside of and touches at its rim**, the
/// rim flat and slanted, where it is an ellipse. Red as above.
#[test]
fn a_cap_is_parted_from_the_rod_it_touches_inside() {
    for (inner, outer) in [(0.0, 0.3), (0.45, 0.5), (0.3, -0.4), (0.5, 0.2)] {
        let body = tangent_rods(inner, outer);
        caps_are_parted_from_walls(&format!("tilts {inner}, {outer}"), &body, 9, 1);
    }
}
