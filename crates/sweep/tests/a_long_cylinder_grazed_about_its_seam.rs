//! **A long cylinder grazed by a plane turned about its seam.**
//!
//! A cylinder of radius 1 and length 100, split through an end of its
//! seam ruling by a plane that holds the ruling and is turned `c·ε`
//! about it off the tangent plane there. No point of the wall is past the
//! plane by more than the band's zero for `c` under a half, so the
//! cylinder is whole on its one side.
//!
//! **With a collar past the plane at its far end** the body is on both sides,
//! and the split reads the graze. No point of the wall stands across the
//! plane by more than the square of the turn, so the wall is
//! `AllOnSideOrZero` of its material's side over its region, the seam, which
//! has no corner, goes there with its neighbours, and the plane cuts the
//! collar alone.
//!
//! A wall read by its tangent plane at the vertex, at its reach of 100, is
//! `20ε` apart from the plane and turns the collar's row red
//! (`[topo.split-face]`, `crates/topo/README.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SplitError, SplitResult, split};

/// The cylinder of radius 1 about `y`, from `y = 0` to `y = 100`, its
/// seam ruling at `x = 1, z = 0`; `collared`, with a collar of radius 2 on it
/// from there to `y = 101`.
fn long_cylinder(collared: bool, tol: Tol) -> topo::AtRestBody<f64> {
    let mut pts = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 100.0)];
    if collared {
        pts.extend([(2.0, 100.0), (2.0, 101.0), (0.0, 101.0)]);
    } else {
        pts.push((0.0, 100.0));
    }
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

/// Every pose at the seam's `ends`, with what the split answers.
fn poses(
    cylinder: &topo::AtRestBody<f64>,
    ends: &[f64],
    tol: Tol,
) -> Vec<(String, f64, Result<SplitResult<f64>, SplitError>)> {
    let eps = Band::linear(tol).unwrap().zero();
    let mut out = Vec::new();
    for &end in ends {
        for c in [0.2, -0.2] {
            for sense in [1.0, -1.0] {
                let label = format!("seam end y = {end}, turned {c}·ε, normal {sense:+}");
                let normal = (Vec3::new(1.0, 0.0, 0.0) + Vec3::new(0.0, 0.0, 1.0) * (c * eps))
                    .normalize()
                    * sense;
                let at = Point3::new(1.0, end, 0.0);
                let plane = topo::test_support::split_plane(at, normal, tol);
                out.push((label, sense, split(cylinder, &plane, tol)));
            }
        }
    }
    out
}

#[test]
fn a_long_cylinder_grazed_about_its_seam_is_whole() {
    let tol = Tol::witness();
    for (label, sense, got) in poses(&long_cylinder(false, tol), &[0.0, 100.0], tol) {
        let got = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let sides = [got.above.body().is_some(), got.below.body().is_some()];
        assert_eq!(sides, [sense < 0.0, sense > 0.0], "{label}");
    }
}

#[test]
fn a_collared_cylinder_grazed_about_its_seam_loses_its_collars_edge() {
    let tol = Tol::witness();
    let pi = std::f64::consts::PI;
    // The collar's circle of radius 2 past the chord 1 off its centre.
    let past = 4.0 * pi / 3.0 - 3.0_f64.sqrt();
    let whole = 100.0 * pi + 4.0 * pi;
    for (label, sense, got) in poses(&long_cylinder(true, tol), &[0.0], tol) {
        let got = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
        // The normal points off the wall where `sense` is +1.
        let (off, rest) = if sense > 0.0 {
            (&got.above, &got.below)
        } else {
            (&got.below, &got.above)
        };
        for (part, want) in [(off, past), (rest, whole - past)] {
            let part = part.body().unwrap_or_else(|| panic!("{label}: two parts"));
            let volume = topo::test_support::pinned_volume("the cylinder", part, tol).volume;
            // The plane is turned by `0.2ε` and no more.
            assert!(
                (volume - want).abs() <= 1e-9 * whole + 10.0 * tol.eps(),
                "{label}: {volume} against {want}"
            );
        }
    }
}
