//! **What a slightly tilted cut leaves of a drum finishes, or refuses
//! typed.** The cut touches the drum's lower rim at one point and leans off the
//! wall by `ψ`. The wall comes to that tip from both sides, between the rim and
//! the cut's ellipse, and is read there nowhere. The pair of the wall and the
//! cut is certified where the cut's own face is read at the tip, which it is at
//! some places round the rim and not at others
//! (`work/embedgate/a-tilted-cuts-face-is-read-at-its-tip-on-a-drums-rim-at-some-places-round-the-rim-and-not-others.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::PlaneSide;
use topo::splitting::{SplitError, SplitFinishError, SplitResult, split};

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

/// **Elsewhere the bigger side is refused `Departure`, and by nothing else**, at
/// the tip or an edge that runs into it, whichever its wall and the cut's face
/// are asked at last. The body is valid: this holds the refusal's kind until the
/// tip is read.
#[test]
fn the_bigger_side_of_a_tilted_cut_is_refused_departure_elsewhere() {
    use topo::clearance::{CertificateArm, EngineRefusal, SharedCell};
    for (psi, phi) in [(1e-2, 0.86), (1e-2, 2.2), (1e-3, 2.2)] {
        let got = cut(psi, phi).map(|_| ());
        let Err(SplitError::Finish(SplitFinishError::ResultNotAtRest {
            side: PlaneSide::Below,
            findings,
        })) = &got
        else {
            panic!("ψ {psi:e}, φ {phi}: the bigger side is refused at rest: {got:?}");
        };
        assert!(
            matches!(
                findings.as_slice(),
                [topo::ValidationError::EmbeddingUncertified {
                    refusal: EngineRefusal::Uncertified {
                        shared: SharedCell::Edge(_) | SharedCell::Vertex(_),
                        arm: CertificateArm::Departure,
                        ..
                    },
                    ..
                }]
            ),
            "ψ {psi:e}, φ {phi}: at a cell the wall and the cut share: {findings:?}"
        );
    }
}
