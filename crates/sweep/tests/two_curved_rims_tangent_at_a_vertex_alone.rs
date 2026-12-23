//! **Two walls whose curved rims are tangent at a vertex the walls share
//! alone are read apart** (`topo::clearance::embedded`): a boss over a
//! hole beside it, both leaning `0.3` rad about `x` and cut by `z = 0`, so
//! both rims are ellipses in that plane, tangent outside one another at
//! `(0.3, 0, 0)`. The boss's wall stands above the plane and the hole's
//! hangs below it, so the walls meet at the touch alone. Each rim runs on
//! through the touch, so each wall is presented by its rim read past the
//! vertex, and tier 3's tie between the two rims is what parts them
//! (`injective::tied_apart`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

fn tol() -> Tol {
    Tol::witness()
}

/// The circle of radius `r` about `(cx, 0)` as one segment, its vertex at
/// azimuth `az`.
fn rim(cx: f64, r: f64, az: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        Point2::new(cx + r * az.cos(), r * az.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(cx, 0.0),
            radius: r,
            sweep: TAU,
        }),
    )])
}

/// The rod on `rim`, `z ∈ [−3, 3]`, leant `0.3` rad about `x`.
fn leaning(what: &str, rim: ProfileLoop<f64>) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::Distance {
        depth: 6.0,
        side: ExtrudeSide::Along,
    };
    let mut rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    for by in [
        Affine3::translation(Vec3::new(0.0, 0.0, -3.0)),
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.3),
    ] {
        let by = geom_core::test_support::rigid(&by, tol());
        rod = topo::transform_rigid(&rod, &by).unwrap();
    }
    finished(what, rod, tol())
}

/// The plate with the leaning hole, united with the leaning boss.
fn boss_beside_a_hole(hole_az: f64, boss_az: f64) -> AtRestBody<f64> {
    let body = |r: Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>| {
        r.unwrap().body().unwrap().body.clone()
    };
    let slab = |what, x: f64, z| finished(what, brick::<f64>((-x, x), (-x, x), z, tol()), tol());
    let boss = body(topo::intersect(
        &leaning("the tall boss", rim(0.0, 0.3, boss_az)),
        &slab("the slab", 2.0, (0.0, 1.0)),
        tol(),
    ));
    let holed = body(topo::subtract(
        &slab("the plate", 1.0, (-0.5, 0.0)),
        &leaning("the bore", rim(0.4, 0.1, hole_az)),
        tol(),
    ));
    body(topo::union(&boss, &holed, tol()))
}

/// **Each pose of the two rims' vertices is `Embedded`**, as built and
/// turned about a generic axis: a vertex of each rim at the touch, or of one
/// alone, each rim one segment. Red if a pair of walls each read past the
/// vertex is refused before its tie is asked.
///
/// Each rim as two arcs with a vertex at the touch is still refused there:
/// its walls are read by a corner whose straight sides are not the rims
/// (`work/embedgate/fourteen-bodies-refused-where-two-faces-meet-at-one-vertex.md`
/// on `embedgate/gate`, cause 7).
#[test]
fn a_boss_beside_a_hole_with_ellipse_rims_tangent_at_a_vertex_is_embedded() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let mut refused = Vec::new();
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let turn = geom_core::test_support::rigid(&turn, tol());
    for (pose, hole_az, boss_az, turned) in [
        ("a vertex of each there", PI, 0.0, false),
        ("the boss's alone", 0.0, 0.0, false),
        ("the hole's alone", PI, PI, false),
        ("a vertex of each there, turned", PI, 0.0, true),
    ] {
        let built = boss_beside_a_hole(hole_az, boss_az);
        let body = if turned {
            finished(pose, topo::transform_rigid(&built, &turn).unwrap(), tol())
        } else {
            built
        };
        let of = body.geometric();
        for (solid, _) in of.body().solids() {
            let faces = of.body().faces_of_solid(solid).unwrap_or_default();
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            };
            let verdict = embedded(&of, faces, band, budgets).verdict;
            if !matches!(verdict, Embedding::Embedded) {
                refused.push(format!("{pose}: {verdict:?}"));
            }
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
