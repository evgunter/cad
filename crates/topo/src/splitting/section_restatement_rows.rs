//! **A section's restatement of a stored arc past a full turn is the
//! kernel's own bug** (`[failure]`): the split's three call sites, beside the
//! other doors' in [`crate::tier3_tests`].
// census-origin: crates/topo/src/tier3_tests.rs (three rows, moved whole)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use super::finish::{describe_section_boundary, rechart_section, section_plane_restatements};
use crate::policy_lane::KernelSite;
use crate::tier3_tests::{
    ArcChart, other_face, panics_as_a_kernel_bug_at, pillow_with_an_arc_past_a_turn,
    pillow_with_an_arc_past_a_turn_in, tilted_pillow_with_an_arc_past_a_turn,
};

/// **A split's section boundary description restates a stored curved
/// carrier** (`[failure]`): it panics at the description's call site.
#[test]
fn a_section_boundary_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = tilted_pillow_with_an_arc_past_a_turn(tol);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SectionIntersection, || {
        let _ = describe_section_boundary(&mut body, split.face, band, tol);
    });
}

/// **A split's section re-chart restates the edges it strands**
/// (`[failure]`): a stored arc past a full turn among them panics at the
/// re-chart's call site.
#[test]
fn a_section_rechart_of_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let other = other_face(&body, &split);
    let onto = body.get_face(other).unwrap().surface;
    let charts = vec![crate::attach::Rechart::shared(
        onto,
        split.face,
        geom_brep::FaceSense::ALONG,
    )];
    let stranded = body.stranded_by(&charts).unwrap();
    let restated = section_plane_restatements(&body, split.face, &stranded);
    assert!(
        restated.iter().any(|(e, _)| *e == split.edge),
        "the re-chart strands the planted arc: {restated:?}"
    );
    panics_as_a_kernel_bug_at(KernelSite::SectionRechart, || {
        let _ = rechart_section(&mut body, charts, &restated, tol);
    });
}

/// **A smooth section boundary edge restates its stored carrier**
/// (`[failure]`): the pillow's flush faces under-determine the arc,
/// described in a chart neither wears, so the must-carry rule's
/// conventional description is written on the stored arc, and panics at
/// that arm's call site.
#[test]
fn a_smooth_section_boundary_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) =
        pillow_with_an_arc_past_a_turn_in(tol, 10.0 * tol.k() * tol.eps(), ArcChart::Unworn);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SectionSmooth, || {
        let _ = describe_section_boundary(&mut body, split.face, band, tol);
    });
}
