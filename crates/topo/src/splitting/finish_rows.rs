//! Rows for what a cut leaves on each half ([`super::finish`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};

use crate::entity::FaceKey;
use crate::merge_faces::{MergeCoplanarError, SkippedRun};
use crate::test_support_fixtures::prism_z;

/// **Two faces a cut draws on one half are one, though the run they are in
/// stays** (`editor-core`'s names rest on it: `emit_topo`'s
/// `BETWEEN_SECTIONS`). A bar with a groove whose bottom line lies in the
/// cut, beside a step that falls away in two strips: the first within ε of
/// the plane, the second undecided against the first and 12ε off the plane
/// at its far side. The half below the cut has a section face on each side
/// of the groove, one run with both strips, and no plane holds the run. Red
/// where a run that stays keeps its neighbours on one record apart.
#[test]
fn two_faces_a_cut_draws_are_one_in_a_run_that_stays() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let profile: Vec<(f64, f64)> = [
        (-600.0, -300.0),
        (1100.0, -300.0),
        (1100.0, -12.0),
        (100.0, -0.9),
        (0.0, 0.0),
        (0.0, 300.0),
        (-100.0, 300.0),
        (-200.0, 0.0),
        (-300.0, 300.0),
        (-600.0, 300.0),
    ]
    .map(|(x, y)| (x * eps, y * eps))
    .to_vec();
    let mut body = prism_z::<f64>(&profile, 0.0, 1e5 * eps, tol).body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
    let body = crate::test_support::finished("the grooved bar", body, tol);
    let plane = crate::test_support_fixtures::split_plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol,
    );
    let halves = super::split(&body, &plane, tol).expect("the cut");
    let super::SplitPart::Body(below) = &halves.below else {
        panic!("the half below holds the bar's foot");
    };
    let drawn: Vec<FaceKey> = below
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| halves.naming.holds_section(f))
        .collect();
    let mut runs = halves
        .naming
        .merge_skipped
        .iter()
        .filter(|(_, s)| s.run == SkippedRun::Neighbours);
    let (Some((_, run)), None) = (runs.next(), runs.next()) else {
        panic!("one run stays: {:?}", halves.naming.merge_skipped);
    };
    assert!(
        matches!(run.reason, MergeCoplanarError::ClassUnheld { .. }),
        "{:?}",
        run.reason
    );
    assert_eq!(run.faces.len(), 4, "both sections and both strips: {run:?}");
    assert_eq!(drawn.len(), 1, "one face is drawn below: {drawn:?}");
}
