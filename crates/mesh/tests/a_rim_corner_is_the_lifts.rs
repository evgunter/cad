//! **A loop's corner is the lift's, not an image's end.** A boolean's
//! rim stores its row exactly (`v = 0`), and the meridians meeting it
//! evaluate at their end parameters to `∓2.2·10⁻¹⁶`. Read off those
//! ends, the face's chart window is a quarter turn and one ulp, and the
//! lattice lays a row the face does not need; read off the lift
//! (`topo::pcurves::Lift::joint_point`), the window is the quarter turn.
//! Each face is pinned at its count. The meridians themselves are stored
//! a quarter turn and one ulp (the boss's seam, the donut's tube arcs),
//! and they chord to the face's one row: two pieces, since a quarter
//! turn is `16/9` of the angular cap however its last bit was read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, brick, finished, revolved_about_y};
use topo::Body;

fn tol() -> Tol {
    Tol::witness()
}

/// Each face of `kind`, with its triangle count at `delta`, in arena
/// order.
fn counts(body: &Body<f64>, kind: SurfaceKind, delta: f64) -> Vec<usize> {
    let mesh = mesh::tessellate(body, delta, tol()).expect("the body meshes");
    mesh.patches
        .iter()
        .filter(|p| body.face_surface(p.face).unwrap().kind() == kind)
        .map(|p| p.triangles.len())
        .collect()
}

/// A 4 × 4 × 1 block with a ball of radius 0.5 centred on its top face.
fn hemisphere_boss() -> Body<f64> {
    let block = finished(
        "block",
        brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol()),
        tol(),
    );
    let ball = finished(
        "ball",
        ball_poled_z(0.5, Vec3::new(2.0, 2.0, 1.0), tol()),
        tol(),
    );
    topo::boolean::union(&block, &ball, tol())
        .expect("the pair unions")
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body()
}

/// A ring torus (tube radius 0.5 about a circle of radius 2) less the
/// slab `y ≥ 0`.
fn donut_less_a_slab() -> Body<f64> {
    let donut = finished(
        "donut",
        revolved_about_y(
            vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let slab = finished(
        "slab",
        brick::<f64>((-3.0, 3.0), (0.0, 4.0), (-3.0, 3.0), tol()),
        tol(),
    );
    topo::boolean::subtract(&donut, &slab, tol())
        .expect("the slab cuts")
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body()
}

#[test]
fn a_rim_corner_is_the_lifts() {
    for (delta, boss, donut) in [(0.3, [24], [44, 44]), (1.0, [24], [32, 32])] {
        assert_eq!(
            counts(&hemisphere_boss(), SurfaceKind::Sphere, delta),
            boss,
            "δ {delta}: the boss's sphere face lays one row over its quarter turn"
        );
        assert_eq!(
            counts(&donut_less_a_slab(), SurfaceKind::Torus, delta),
            donut,
            "δ {delta}: both torus faces of the cut donut, each a quarter turn of its tube"
        );
    }
}
