//! **A flat face and a wall that leave a vertex they share alone by a small
//! angle are parted** (`topo::clearance::embedded`, `injective::leaner_corner`):
//! two rods tangent inside one another, each cut by a slanted plane through one
//! point of the ruling they touch along, united. One rod's cut leaves the point
//! beside the other's wall by the difference of the two slants.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::SurfaceKind;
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
        slide: None,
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

/// The rod of radius 2 about the `z` axis above `z = y·tan(outer)`, less the one
/// of radius 1 inside it below `z = y·tan(inner)`, the two tangent along
/// `x = 2, y = 0`; `turned` off every axis.
fn tangent_rods(inner: f64, outer: f64, turned: bool) -> Body<f64> {
    let cut = |r: f64, cx: f64, tilt: f64, z: (f64, f64)| {
        let rod = prism(circle(cx, r, &[FRAC_PI_2, FRAC_PI_2 + PI]), (-3.0, 3.0));
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), tilt);
        let half = moved(&slab(10.0, z), &turn);
        body(topo::intersect(&rod, &half, tol()))
    };
    let a = cut(1.0, 1.0, inner, (-10.0, 0.0));
    let b = cut(2.0, 0.0, outer, (0.0, 10.0));
    let both = body(topo::union(&a, &b, tol()));
    if !turned {
        return both.into_body();
    }
    let axis = geom_core::UnitVec3::along(Vec3::new(0.48, 0.6, 0.64)).unwrap();
    let turn = Affine3::rotation_about_axis(Point3::new(0.3, -0.7, 0.2), axis, 0.9);
    moved(&both, &turn).into_body()
}

/// **Each flat face and wall that share a vertex and no edge are `Embedded`**,
/// asked alone within 512 pairs of cells, the slants a twentieth of a radian
/// apart either way round and down to two thousandths, and once turned off
/// every axis. Red (refused at the
/// vertex, at the walk's depth floor) if a corner is not read leaning less.
#[test]
fn a_flat_face_a_small_angle_off_a_wall_is_parted_from_it() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 512,
    };
    // At ε 1e-6 the union of the closest two escalates in the boolean.
    let closest = (band.zero() <= 1e-9).then_some((0.498, 0.5));
    let slants = [(0.45, 0.5), (0.5, 0.45), (0.0, 0.01)].into_iter();
    let posed = slants.chain(closest).map(|s| (s, false));
    for ((inner, outer), turned) in posed.chain([((0.0, 0.01), true)]) {
        let body = tangent_rods(inner, outer, turned);
        let of = topo::geometric(&body, tol()).unwrap();
        let edges = |f: FaceKey| -> Vec<EdgeKey> {
            let all = body.edges().map(|(e, _)| e);
            all.filter(|&e| topo::edge_faces(&body, e).contains(&f))
                .collect()
        };
        let ends = |f| -> Vec<VertexKey> {
            let ends = |e| <[VertexKey; 2]>::from(body.edge_vertices(e).unwrap());
            edges(f).into_iter().flat_map(ends).collect()
        };
        let faces = |of_kind: SurfaceKind| -> Vec<FaceKey> {
            let kind = |f| body.face_surface(f).unwrap().kind();
            body.faces()
                .map(|(f, _)| f)
                .filter(|&f| kind(f) == of_kind)
                .collect()
        };
        let mut asked = 0;
        for cap in faces(SurfaceKind::Plane) {
            for wall in faces(SurfaceKind::Cylinder) {
                let meets = ends(cap).iter().any(|v| ends(wall).contains(v));
                if !meets || edges(cap).iter().any(|e| edges(wall).contains(e)) {
                    continue;
                }
                asked += 1;
                let got = embedded(&of, vec![cap, wall], band, budgets).verdict;
                assert!(
                    matches!(got, Embedding::Embedded),
                    "slants {inner}, {outer}, turned {turned}: {cap:?}, {wall:?}: {got:?}"
                );
            }
        }
        assert_eq!(
            asked, 1,
            "slants {inner}, {outer}, turned {turned}: such pairs"
        );
    }
}
