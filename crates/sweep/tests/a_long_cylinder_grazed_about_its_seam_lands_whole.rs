//! **A long cylinder grazed by a plane turned about its seam lands
//! whole.**
//!
//! A cylinder of radius 1 and length 100, split through an end of its
//! seam ruling by a plane that holds the ruling and is turned `0.2ε`
//! about it off the tangent plane there. No point of the wall stands
//! across the plane by more than the square of the turn, so the wall is
//! `AllOnSideOrZero` of its material's side over its region, and the
//! seam, which has no corner, goes there with its neighbours, at every ε.
//!
//! A wall read by its tangent plane at the vertex, at its reach of 100,
//! is `20ε` apart from the plane and turns these rows red
//! (`[topo.split-face]`, `crates/topo/README.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SplitPart, split};

/// The cylinder of radius 1 about `y`, from `y = 0` to `y = 100`, its
/// seam ruling at `x = 1, z = 0`.
fn long_cylinder(tol: Tol) -> topo::AtRestBody<f64> {
    let pts = [(0.0, 0.0), (1.0, 0.0), (1.0, 100.0), (0.0, 100.0)];
    let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let body = sweep::revolve(
        &vp,
        sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        sweep::Revolution::Full,
        tol,
    )
    .unwrap()
    .body;
    sweep::test_support::finished("the cylinder", body, tol)
}

#[test]
fn a_long_cylinder_grazed_about_its_seam_lands_whole() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let cylinder = long_cylinder(tol);
    for end in [0.0, 100.0] {
        for c in [0.2, -0.2] {
            for sense in [1.0, -1.0] {
                let label = format!("seam end y = {end}, turned {c}·ε, normal {sense:+}");
                let normal = (Vec3::new(1.0, 0.0, 0.0) + Vec3::new(0.0, 0.0, 1.0) * (c * eps))
                    .normalize()
                    * sense;
                let plane =
                    topo::test_support::split_plane(Point3::new(1.0, end, 0.0), normal, tol);
                let got =
                    split(&cylinder, &plane, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
                // The normal points off the wall where `sense` is +1.
                let (whole, empty) = if sense > 0.0 {
                    (&got.below, &got.above)
                } else {
                    (&got.above, &got.below)
                };
                assert!(matches!(empty, SplitPart::Empty), "{label}: one piece");
                let SplitPart::Body(whole) = whole else {
                    panic!("{label}: the cylinder is on its material's side")
                };
                let volume = topo::test_support::pinned_volume("the cylinder", whole, tol).volume;
                let want = 100.0 * std::f64::consts::PI;
                assert!(
                    (volume - want).abs() <= 1e-9 * want,
                    "{label}: {volume} against {want}"
                );
            }
        }
    }
}
