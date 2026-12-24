//! **A cut leant along a short bore by less than ε over the bore's length
//! leaves none of its wall lying on the plane.** Cut through a point of
//! the bore's rim by the plane tangent there, leant along the axis, the
//! plane stands within ε of the ruling through that point along all of it.
//! A half that keeps the ruling as an edge has its section face through
//! that edge's wedge, which [`topo::validate_pseudomanifold`] condemns, so
//! the split refuses it or cuts it into halves that stand
//! (`[topo.split-face]`, `crates/topo/README.md`).
//!
//! `[topo.split-face]` reads the lean along the ruling over the ruling's
//! length, and the lean across it over the run across.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, ValidationError};

/// The solid turned about y from `outline`.
fn turned(what: &str, outline: &[(f64, f64)], tol: Tol) -> AtRestBody<f64> {
    let outline = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    let solid =
        sweep::test_support::revolved_about_y(outline.collect(), sweep::Revolution::Full, tol);
    sweep::test_support::finished(what, solid, tol)
}

/// Cuts `body` through `(r, 0, 0)` by the plane tangent to its bore there,
/// leant along y by `lean`, and asserts that no half has a face through an
/// edge's wedge. A refusal passes.
fn no_face_through_a_wedge(label: &str, body: &AtRestBody<f64>, r: f64, lean: f64, tol: Tol) {
    for s in [1.0, -1.0] {
        let normal = Vec3::new(s, -s * lean, 0.0).normalize();
        let plane = topo::test_support::split_plane(Point3::new(r, 0.0, 0.0), normal, tol);
        let Ok(cut) = topo::split(body, &plane, tol) else {
            continue;
        };
        for half in [&cut.above, &cut.below].map(|half| half.body().expect("two halves")) {
            let read = topo::validate_pseudomanifold(half, half.records(), tol);
            let through =
                read.err().into_iter().flatten().find(|finding| {
                    matches!(finding, ValidationError::FaceThroughEdgeWedge { .. })
                });
            assert!(through.is_none(), "{label}, normal {s}: {through:?}");
        }
    }
}

/// Washers whose bore is as short as a hundredth of its radius or shorter.
/// The lean is past the band over the radius and under ε over the length.
#[test]
fn a_washers_short_bore() {
    let tol = Tol::witness();
    for (r, l) in [(1.0, 0.01), (0.5, 1e-3), (0.1, 1e-3)] {
        let ring = [(r, 0.0), (3.0 * r, 0.0), (3.0 * r, l), (r, l)];
        let washer = turned("the washer", &ring, tol);
        for c in [12.0, 20.0, 50.0, 90.0] {
            let label = format!("bore {r} by {l}, leant {c}·ε over the radius");
            no_face_through_a_wedge(&label, &washer, r, c * tol.eps() / r, tol);
        }
    }
}
