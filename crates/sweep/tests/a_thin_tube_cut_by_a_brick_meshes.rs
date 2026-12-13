//! **A tube thinner than a chord's sag, cut by a brick, meshes.** The
//! torus of radii 10 and 0.05, revolved from a two-arc circle about the
//! sketch's `y` axis, less the brick `x ∈ (3.7·0.05 + 0.011, 50)`: its
//! torus faces are cut off their chart's rectangle, so the mesher's chart
//! lane takes them, and at δ 3 and 0.3 a chord sags past the tube. A
//! fold read at the foot of a triangle's flat centroid answers the far
//! side of the tube there and refused this body `FoldedTriangle` at δ 3.
//! Read at each triangle's corners (`mesh::validate`'s fold read) the body
//! meshes closed at both, every curved triangle wound with its face at
//! each corner (`differential::assert_outward`, its own closed form).

#![allow(clippy::expect_used, clippy::panic)]

use crate::common::differential::assert_outward;
use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::Body;

fn tol() -> Tol {
    Tol::witness()
}

/// The two-arc circle of radius `small` at `big` from the axis, revolved
/// a full turn about `y`.
fn torus(big: f64, small: f64) -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(big, -small), 1.0),
        (Point2::new(big, small), 1.0),
    ]);
    let p = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the circle validates");
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&p, axis, Revolution::Full, tol())
        .expect("the circle revolves")
        .body
        .into_body()
}

#[test]
fn a_thin_tube_less_a_brick_meshes_closed_and_wound_with_its_faces() {
    let fin = |what, b: Body<f64>| sweep::test_support::finished(what, b, tol());
    let tube = fin("the tube", torus(10.0, 0.05));
    let brick = fin(
        "the brick",
        sweep::test_support::brick::<f64>(
            (3.7 * 0.05 + 0.011, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            tol(),
        ),
    );
    let body = topo::boolean::subtract(&tube, &brick, tol())
        .expect("the boolean builds")
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body();
    for delta in [3.0, 6.0 * 0.05] {
        let mesh = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            delta,
            tol(),
        )
        .unwrap_or_else(|e| panic!("δ {delta}: the tube less the brick meshes, got {e:?}"));
        mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("δ {delta}: a closed mesh, got {e:?}"));
        assert_outward(&format!("δ {delta}"), &body, &mesh);
    }
}
