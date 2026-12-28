//! **R2 review probes for MATE-4a** (PR 1432, frozen head 72140467).
//!
//! Adversarial probes against the unit's claims. These are review
//! artifacts, not a proposed contract: each one records a MEASURED
//! answer at the frozen head, and the assertions pin what was measured
//! so a later reader can see whether it moved.
//!
//! 1. `r2_an_unrelated_declared_pair_backs_no_ef_bound` — two patches
//!    between the POST's vertical side faces and the SHELF's vertical
//!    side face, neither of which is the resting pair and which are not
//!    even coplanar with each other, are incident to both bounds of the
//!    shelf edge's overlap with the cap. The rung answers only for a
//!    pair's verified interface, and these pairs have none, so they
//!    back neither bound and the hard `EdgeFaceOverlap` stands.
//! 2. `r2_the_touching_boundary_residue_is_not_the_new_arms_doing` —
//!    the `CensusUnsupported`/`TouchingBoundary` refusal was a property
//!    of the DECLARED PAIR's region relationship and of
//!    `chart_region::interior_witness`'s candidate schedule, not of the
//!    new arm: a notched cap that never reaches the interior arm at all
//!    landed the same refusal, and now certifies alongside the seat for
//!    the same reason. Measured at the frozen head by instrumenting
//!    `interior_witness`: on the PR's seat Door 1 is `Definite`, the
//!    rung RUNS, and it declined because the schedule of the day (each
//!    outer trim's vertex centroid + ear midpoints) never landed a
//!    point in the H-A-B overlap triangle — an overlap of ~7.5e-3 m2,
//!    not an undecidable area. That schedule now searches the trims'
//!    own arrangement and lands it.
//! 3. `r2_the_new_rows_hold_at_the_default_band` — the seat's two
//!    answers restated so the review's band sweep has a row: the
//!    binary was run at `CAD_TOLERANCE_EPS` = unset (1e-9), 1e-12 and
//!    1e-6 (the three gated rows) with the same answers at all three,
//!    and at 1e-3 (outside the gate) where the answers survive but
//!    four honest `CensusEscalated`s from `topo::CensusRead::EdgesParallel`
//!    (margin 8.94e-3 in band [1e-3, 1e-2]) join the list. Re-measured
//!    at all four after the schedule completion: the declared seat's
//!    answer lost its one `CensusUnsupported` at every band, leaving an
//!    empty list at the three gated ones and those four escalations
//!    alone at 1e-3, and the bare seat's census is unmoved throughout.
//!    The row below asserts the GATED answer, as it did before — it was
//!    red at 1e-3 then too, for the same reason: 1e-3 is not a band the
//!    matrix runs, and the escalations are honest there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use topo::{Body, CensusContact, ContactRecords, FaceKey, ValidationError};

/// The PR's overhang seat, plus the side-face keys its own suite does
/// not expose: `post.side_faces[7]` is H→A, `[0]` is A→B (the two cap
/// side faces incident to the bound vertices H and B), and the shelf's
/// `side_faces[2]` is its `y = 0.30` face — the second face of the very
/// edge that dives through the cap.
fn overhang_seat_full() -> (Body<f64>, FaceKey, FaceKey, FaceKey, FaceKey, FaceKey) {
    let post: common::Prism<f64> = common::prism_z(
        &[
            (0.20, 0.20), // A
            (0.40, 0.30), // B
            (0.60, 0.42), // C1
            (0.70, 0.30), // T
            (0.80, 0.42), // C2
            (0.85, 0.50), // G2
            (0.15, 0.50), // G
            (0.25, 0.30), // H
        ],
        0.0,
        0.5,
        Tol::witness(),
    );
    let shelf: common::Prism<f64> = common::prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        Tol::witness(),
    );
    let post_side_ha = post.side_faces[7];
    let post_side_ab = post.side_faces[0];
    let mut body = post.body;
    let keys = topo::graft_disjoint_all_keyed(&mut body, &shelf.body).unwrap();
    let shelf_bottom = keys.face(shelf.bottom_face).unwrap();
    let shelf_side_y030 = keys.face(shelf.side_faces[2]).unwrap();
    (
        body,
        post.top_face,
        shelf_bottom,
        post_side_ha,
        post_side_ab,
        shelf_side_y030,
    )
}

fn records(body: &Body<f64>, pairs: &[(FaceKey, FaceKey)]) -> ContactRecords {
    topo::test_support::records(
        body,
        pairs
            .iter()
            .map(|&(a, b)| (topo::Cell::Face(a), topo::Cell::Face(b))),
    )
}

fn errors(body: &Body<f64>, recs: &ContactRecords, tol: Tol) -> Vec<ValidationError> {
    match topo::validate_pseudomanifold(body, recs, tol) {
        Ok(()) => Vec::new(),
        Err(e) => e,
    }
}

/// [`errors`] where no face pair can be confirmed (the structural twin,
/// which holds no region door): the sweeps read every meeting on the
/// seat's boundary, which the certified census lets the seat's confirmed
/// pair answer for inside its overlap's closure, so the rows about the
/// edge-on-face bound
/// read them here.
fn structural(body: &Body<f64>, recs: &ContactRecords, tol: Tol) -> Vec<ValidationError> {
    match topo::validate_pseudomanifold_structural(body, recs, tol) {
        Ok(()) => Vec::new(),
        Err(e) => e,
    }
}

fn undeclared(errors: &[ValidationError]) -> Vec<CensusContact> {
    errors
        .iter()
        .filter_map(|e| match e {
            ValidationError::UnrecordedContact { contact, .. } => Some(*contact),
            _ => None,
        })
        .collect()
}

fn count_ef(cs: &[CensusContact]) -> usize {
    cs.iter()
        .filter(|c| matches!(c, CensusContact::EdgeFaceOverlap { .. }))
        .count()
}

/// **Probe 1 — an unrelated pair backs no bound.** The declaration
/// names the post's two vertical side faces against the shelf's
/// vertical side face. It does NOT name `post_top` (the face the
/// edge-on-face overlap is ON) and it does NOT name `shelf_bottom`.
/// Nothing in it asserts a coplanar rest.
///
/// Each pair is incident to the overlap's bounds — H and B lie on both
/// faces of each — and the region-confined rung asks more than
/// incidence: that the bound lie in both faces' closed regions on their
/// carriers and the pair's own overlap verify through the confirm
/// pass's two doors. Two perpendicular planes have no such overlap (the
/// confirm pass refuses the records themselves), so, read where the
/// seat's own pair is not confirmed (the structural twin), the unrelated pair
/// backs neither bound and the overlap on `post_top` stands exactly as
/// it does with no declaration at all, witnesses included.
#[test]
fn r2_an_unrelated_declared_pair_backs_no_ef_bound() {
    let (body, post_top, _shelf_bottom, side_ha, side_ab, shelf_side) = overhang_seat_full();
    let on_post_top = |errors: &[ValidationError]| -> Vec<String> {
        errors
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeFaceOverlap { face, .. },
                        ..
                    } if *face == post_top
                )
            })
            .map(|e| format!("{e:?}"))
            .collect()
    };
    let bare = structural(&body, &ContactRecords::default(), Tol::witness());
    assert_eq!(
        count_ef(&undeclared(&bare)),
        3,
        "the bare baseline: {bare:?}"
    );
    let unrelated = structural(
        &body,
        &records(&body, &[(side_ha, shelf_side), (side_ab, shelf_side)]),
        Tol::witness(),
    );
    assert_eq!(
        on_post_top(&unrelated).len(),
        1,
        "the shelf edge's one cell in the cap: {unrelated:?}"
    );
    assert_eq!(
        on_post_top(&unrelated),
        on_post_top(&bare),
        "a declaration that never names post_top backs none of its \
         edge-on-face overlap: {unrelated:?}"
    );
}

/// **Probe 2 — the `TouchingBoundary` residue is the declared pair's,
/// not the new arm's.** The PR body reads the seat's surviving
/// `CensusUnsupported` as the state the new arm parks this class in.
/// Measured here: the notched cap below, which touches the shelf's
/// `y = 0.30` edge at two vertices but never dives along it — so it has
/// no edge-on-face overlap on that edge and never reaches the interior
/// arm — moved in LOCKSTEP with the seat. At the frozen head both
/// raised `CensusUnsupported`; both are now certified outright, by
/// `interior_witness`'s completed schedule finding the sub-shelf
/// triangle (~6e-3 m² here) that its fixed landmarks used to miss. The
/// probe's claim is unchanged and is if anything better evidenced: a
/// cap that never reaches the interior arm answers whatever the seat
/// answers, so the residue was door 2's the whole time.
#[test]
fn r2_the_touching_boundary_residue_is_not_the_new_arms_doing() {
    // A cap that only TOUCHES the shelf's y = 0.30 edge at two vertices
    // and never dives along it: the segment H..B is replaced by a
    // notch that stays strictly below the edge between them.
    let post: common::Prism<f64> = common::prism_z(
        &[
            (0.25, 0.30),  // on the shelf edge
            (0.325, 0.22), // dips below — no collinear dive
            (0.40, 0.30),  // on the shelf edge
            (0.60, 0.50),
            (0.15, 0.50),
        ],
        0.0,
        0.5,
        Tol::witness(),
    );
    let shelf: common::Prism<f64> = common::prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        Tol::witness(),
    );
    let mut body = post.body;
    let keys = topo::graft_disjoint_all_keyed(&mut body, &shelf.body).unwrap();
    let shelf_bottom = keys.face(shelf.bottom_face).unwrap();
    let found = errors(
        &body,
        &records(&body, &[(post.top_face, shelf_bottom)]),
        Tol::witness(),
    );
    assert!(
        undeclared(&found).is_empty(),
        "the notched cap has no hard finding: {found:?}"
    );
    assert!(
        found.is_empty(),
        "and it answers door 2 exactly as the seat does, with no \
         interior arm in sight: {found:?}"
    );
}

/// **Probe 3 — the seat's answers as a band-sweep row.** ε is a process
/// global read from `CAD_TOLERANCE_EPS`, so a row cannot pick its own
/// band; this one restates the seat's two answers and the binary was
/// run at `CAD_TOLERANCE_EPS` = default (1e-9), 1e-12, 1e-6 and 1e-3,
/// getting the same answers at all four — before the schedule
/// completion and, re-measured, after it. The declared seat's answer is
/// the one that moved, and it moved at every band together: the witness
/// the completed schedule lands sits ~1.9e-2 m from the nearest trim
/// boundary, three orders clear of the widest band swept. What this row
/// asserts is the answer at the three GATED bands; at 1e-3 the four
/// `topo::CensusRead::EdgesParallel` escalations above are all that is left of
/// the list, and this row was red there before this change as well.
#[test]
fn r2_the_new_rows_hold_at_the_default_band() {
    let (body, post_top, shelf_bottom, _, _, _) = overhang_seat_full();
    let declared_seat = errors(
        &body,
        &records(&body, &[(post_top, shelf_bottom)]),
        Tol::witness(),
    );
    assert!(
        matches!(
            &declared_seat[..],
            [ValidationError::UnrecordedContact {
                contact: CensusContact::VertexOnEdge { .. },
                witness,
                ..
            }] if witness == "(0.7, 0.3, 0.5)"
        ),
        "declared seat at the default band: the tangent T, outside the \
         overlap's closure, is all: {declared_seat:?}"
    );

    let bare = undeclared(&structural(
        &body,
        &ContactRecords::default(),
        Tol::witness(),
    ));
    assert_eq!(
        count_ef(&bare),
        3,
        "bare seat at the default band: {bare:?}"
    );
    assert_eq!(
        bare.iter()
            .filter(|c| matches!(c, CensusContact::VertexOnEdge { .. }))
            .count(),
        3,
        "bare seat at the default band: {bare:?}"
    );
}
