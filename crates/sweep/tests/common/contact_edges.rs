//! **How many of a carved body's edges store the intrinsic tangency**
//! ([`intrinsic_edges`]) — the description the must-carry rule stores
//! on a jet-determinate smooth join — and how many state the row their
//! walls share and are marked as a class ([`rows_marked`]), which is what
//! a sweep stores there. What a suite CHECKS of a body it
//! built, so it routes here beside [`super::cap_rims`] ([`super`]'s
//! routing rule). Shared because a counter that drifts between suites
//! is two instruments reporting one number.
//!
//! **Deliberately not absorbed**, and the whole of it: nothing. The
//! reads of the same description that are not this count — a
//! collection of the edges' keys, a station-by-station walk of each
//! described edge through the rule — are different reads and stay with
//! their rows.

use geom_brep::{CurveSelector, EdgeDescription};
use geom_core::{Real, Tol};
use topo::{Body, ContactMark};

/// How many edges of a body store the intrinsic tangency
/// (`EdgeDescription::TangentIntersection`), at any scalar.
pub fn intrinsic_edges<T: Real>(body: &Body<T>) -> usize {
    body.edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.description()),
                Some(EdgeDescription::TangentIntersection { .. })
            )
        })
        .count()
}

/// How many edges of a body at rest state the row their two walls share
/// and are marked `mark` by tier 3 (`ContactMark::Unmarked`: the walls run
/// on and their class is undecided).
pub fn rows_marked(body: &Body<f64>, mark: ContactMark) -> usize {
    let marks = topo::contact_marks(body, Tol::witness()).expect("the body is at rest");
    body.edges()
        .filter(|(k, e)| {
            let description = body
                .get_curve_geom(e.curve)
                .and_then(|g| g.certified())
                .map(|c| c.description());
            matches!(
                description,
                Some(EdgeDescription::Intersection {
                    selector: CurveSelector::Structural(_),
                    ..
                })
            ) && marks.get(*k) == Some(&mark)
        })
        .count()
}
