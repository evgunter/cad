//! **A long cylinder grazed by a plane turned about its seam ends on the
//! join's invariant arm** — today's outcome, pinned, not its merit
//! (`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! A cylinder of radius 1 and length 100, split through an end of its
//! seam ruling by a plane that holds the ruling and is turned `c·ε`
//! about it off the tangent plane there. No point of the wall stands
//! more than about `2·c·ε` off the plane's tangent position: the pose is
//! a graze to within the band for `c` under a half.
//!
//! Rule (a) levers the turn at the wall's reach from the vertex, about
//! 100, where `c·ε·100` is past the band: it reads the wall's normal
//! apart from the plane's, a definite sign at a lever that is no arm of
//! a turn about the ruling. Rule (b) acts on that reading (it sends the
//! On entry across), the null edge is minted, and the join finds the
//! tangent section's chord ends coinciding along the ruling
//! (`JoinError::SectionInvariant`): an invariant arm reached by a valid
//! pose, where a typed refusal or the graze's answer is owed.
//!
//! A repair of the definite sign's lever turns these rows red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::JoinError;
use topo::splitting::{SplitError, split};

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
fn a_long_cylinder_grazed_about_its_seam_ends_on_the_joins_invariant() {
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
                let got = split(&cylinder, &plane, tol);
                assert!(
                    matches!(
                        got,
                        Err(SplitError::Join(JoinError::SectionInvariant { .. }))
                    ),
                    "{label}: {:?}",
                    got.map(|_| ())
                );
            }
        }
    }
}
