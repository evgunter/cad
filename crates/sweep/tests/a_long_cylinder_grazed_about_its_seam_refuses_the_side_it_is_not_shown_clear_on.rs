//! **A long cylinder grazed by a plane turned about its seam refuses the
//! side it is not shown clear on** — today's outcome, pinned, not its
//! merit (`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! A cylinder of radius 1 and length 100, split through an end of its
//! seam ruling by a plane that holds the ruling and is turned `c·ε`
//! about it off the tangent plane there. No point of the wall stands
//! more than about `2·c·ε` off the plane's tangent position: the pose is
//! a graze to within the band for `c` under a half.
//!
//! Rule (a) reads the wall's normal apart from the plane's at the wall's
//! reach from the vertex, about 100, and then asks the face's region for
//! a known point clear of the plane: the far side of the cylinder,
//! about 2 off, is clear on the material's side, and nothing is shown
//! clear on the other. Rule (b) needs the wall clear on the side away
//! from its neighbour's material to send the On entry across, so it
//! refuses (`SectorReading::ClearOnItsNeighboursSide`), at every ε.
//! Before it read the side off the claim, it sent the entry across on
//! the bare reading and the join met the tangent section's chord ends
//! coinciding along the ruling (`JoinError::SectionInvariant`).
//!
//! The graze's answer turns these rows red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SectorReading, SplitError, SplitReduceError, split};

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
fn a_long_cylinder_grazed_about_its_seam_refuses_the_side_it_is_not_shown_clear_on() {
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
                        Err(SplitError::Reduce(SplitReduceError::SliverSector {
                            reading: SectorReading::ClearOnItsNeighboursSide,
                            ..
                        }))
                    ),
                    "{label}: {:?}",
                    got.map(|_| ())
                );
            }
        }
    }
}
