//! **What a slightly tilted cut leaves of a drum finishes, or refuses
//! typed.** The cut touches the drum's lower rim at one point and leans off the
//! wall by `ψ`. The wall comes to that tip from both sides, between the rim and
//! the cut's ellipse, and is read there nowhere. The pair of the wall and the
//! cut is certified where the cut's own face is read at the tip, which it is at
//! some places round the rim and not at others
//! (`work/embedgate/a-tilted-cuts-face-is-read-at-its-tip-on-a-drums-rim-at-some-places-round-the-rim-and-not-others.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitResult, split};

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

/// **The cut finishes both sides where its face is read at the tip.**
#[test]
fn what_a_tilted_cut_leaves_of_a_drum_finishes() {
    for (psi, phi) in [
        (1e-1, 0.0),
        (1e-2, 0.0),
        (1e-2, 0.4),
        (1e-3, 0.0),
        (1e-3, 0.4),
    ] {
        let parts = cut(psi, phi).unwrap_or_else(|e| panic!("ψ {psi:e}, φ {phi}: {e:?}"));
        assert!(
            parts.below.body().is_some() && parts.above.body().is_some(),
            "ψ {psi:e}, φ {phi}: two sides"
        );
    }
}

/// **Where its face is not read at the tip, the bigger side is refused
/// typed.** The body is valid: this holds the refusal's kind until it is read.
#[test]
fn a_tilted_cut_whose_tip_is_read_from_neither_face_refuses_typed() {
    for (psi, phi) in [(1e-2, 0.86), (1e-2, 2.2), (1e-3, 2.2)] {
        let why = cut(psi, phi).expect_err("the tip is read from neither face");
        let said = format!("{why:?}");
        assert!(
            said.contains("side: Below")
                && said.contains("EmbeddingUncertified")
                && said.contains("arm: Departure"),
            "ψ {psi:e}, φ {phi}: {said}"
        );
    }
}
