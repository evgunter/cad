//! **What a slightly tilted cut leaves of a drum finishes, wherever round the
//! rim it is made.** The cut touches the drum's lower rim at one point and
//! leans off the wall by `ψ`. The wall comes to that tip from both sides,
//! between the rim and the cut's ellipse, and is read there nowhere, nor is
//! the cut's own face at every place round the rim. The pair is signed by the
//! wall's bend off the cut from its arc on (`topo::injective`'s `bows_off`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitResult, split};

use crate::common::oracles::volume_slack;

/// What the cut takes off: at height `z` a segment of the unit disc
/// `z·tan ψ` deep, whose area `θ − sin θ·cos θ`, `cos θ` one less the depth,
/// integrates to `(sin θ − θ·cos θ − sin³ θ/3)/tan ψ`, `θ` the top's.
fn taken_off(psi: f64) -> f64 {
    let depth = psi.tan();
    let c = 1.0 - depth;
    let (theta, s) = (c.acos(), (depth * (2.0 - depth)).sqrt());
    (s - theta * c - s.powi(3) / 3.0) / depth
}

/// The unit drum, `z` from 0 to 1, cut through `(cos φ, sin φ, 0)` leaning
/// `ψ` off the wall.
fn cut(psi: f64, phi: f64) -> Result<SplitResult<f64>, SplitError> {
    let tol = Tol::witness();
    let drum = topo::finish(
        topo::Built::of(sweep::test_support::prism(
            vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
            1.0,
            tol,
        )),
        tol,
    )
    .expect("the drum");
    let (s, c) = phi.sin_cos();
    let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
    let plane = topo::test_support::split_plane(Point3::new(c, s, 0.0), n, tol);
    split(&drum, &plane, tol)
}

/// **The cut finishes both sides, each of its own volume.** Red without the bend's reading at ψ 1e-2,
/// φ 0.86 and 2.2, and at ψ 1e-3, φ 2.2, where the cut's own face is not read at
/// the tip: the bigger side is then refused `Departure`.
#[test]
fn what_a_tilted_cut_leaves_of_a_drum_finishes() {
    for (psi, phi) in [
        (1e-1, 0.0),
        (1e-2, 0.0),
        (1e-2, 0.4),
        (1e-2, 0.86),
        (1e-2, 2.2),
        (1e-3, 0.0),
        (1e-3, 0.4),
        (1e-3, 2.2),
    ] {
        let parts = cut(psi, phi).unwrap_or_else(|e| panic!("ψ {psi:e}, φ {phi}: {e:?}"));
        let off = taken_off(psi);
        for (what, side, want) in [
            ("taken off", &parts.above, off),
            ("left", &parts.below, std::f64::consts::PI - off),
        ] {
            let body = side
                .body()
                .unwrap_or_else(|| panic!("ψ {psi:e}, φ {phi}: nothing {what}"));
            let tol = Tol::witness();
            let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
                .expect("a finished side's volume")
                .enclosure;
            assert!(
                (got.volume - want).abs() <= volume_slack(&got, want),
                "ψ {psi:e}, φ {phi}: what is {what} is {:e} ± {:e}, not {want:e}",
                got.volume,
                got.volume_pad
            );
        }
    }
}
