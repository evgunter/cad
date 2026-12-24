//! **The edge-on-face bound rung at a vertex-on-edge bound** — the
//! interior arm of `ef_bound_backed`.
//!
//! An edge-on-face overlap whose cell bound falls on the edge's
//! INTERIOR carries no vertex of that edge: the bound is a
//! vertex-on-edge event, a boundary vertex of the face resting on the
//! edge. That event is face-backable, so the overlap's bound reads the
//! same rung one incidence step out — the declared face pair holding
//! the vertex on one boundary and naming a face the edge bounds.
//!
//! The seat is the one a user draws: a post whose cap overhangs the
//! shelf's side edge, declared `post_cap ~ shelf_underside`. The
//! shelf's boundary edge dives through the cap's interior between two
//! cap vertices resting on that edge's interior.
//!
//! The rung consults DECLARATIONS only: the bare seat and a seat
//! declared between the wrong faces both stay as loud as before.
//!
//! Straddling crossings (`EdgeEdgeCross`) were fenced OFF from this
//! unit's claims while issue 973 part (b) was open; the fence row is
//! now RE-BLESSED onto the crossing rung's outcome (MATE-9): the
//! declared straddle seat's two crossings are backed at the unified
//! strength and the seat certifies outright. The bare-straddle
//! control beside it pins that the rung reads declarations only.
//!
//! Only ONE of the rows below is a claim about the MATE-4a arm: the
//! declared-seat row. The bare seat and the wrong-pair seat are
//! CONTROLS describing behaviour that unit did not move. A mutation
//! of the ef-bound rung reds the declared-seat row here and the
//! re-blessed lemma probe; a mutation of the crossing rung reds the
//! re-blessed straddle row and `mate9_crossing_rung`'s suite.
//!
//! ε posture: every coincidence is a shared f64 literal (the cap's
//! vertices sit on `y = 0.30` exactly, the two cap faces on `z = 0.5`
//! exactly), so the residuals these rows turn on are exact zeros rather
//! than small numbers. The separations are NOT all large: the shelf
//! slab is 0.04 thick, and the smallest margin any decide reads in this
//! seat is 8.944e-3 (`topo::CensusRead::EdgesParallel`, the near-parallel cap and
//! shelf edges). That is three orders above the loosest GATED band's
//! escalate threshold (1e-5, at the 1e-6 row) — clear, but three orders
//! and not five. The first band that reaches it is 1e-3, outside the
//! gate, where it escalates honestly rather than answering differently
//! (`review_mate4a_r2_probes` carries the measured sweep).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use topo::{Body, CensusContact, ContactRecords, FaceKey, ValidationError};

/// The overhang seat (issue 973's section (a), the review probe's
/// fixture): the cap crosses the shelf's `y = 0.30` side edge at the
/// vertices H and B and touches it tangentially at T, so the shelf's
/// boundary edge lies in the cap's plane and dives through the cap's
/// interior over the cell `H..B`. Both bounds of that cell are on the
/// shelf edge's interior — no vertex of the edge is there.
fn overhang_seat() -> (Body<f64>, FaceKey, FaceKey, FaceKey) {
    let post: common::Prism<f64> = common::prism_z(
        &[
            (0.20, 0.20), // A (below the line)
            (0.40, 0.30), // B (crossing vertex, on the shelf edge)
            (0.60, 0.42), // C1 (above)
            (0.70, 0.30), // T (tangent vertex, on the shelf edge)
            (0.80, 0.42), // C2 (above)
            (0.85, 0.50), // G2 (above, clears the spikes)
            (0.15, 0.50), // G (above)
            (0.25, 0.30), // H (crossing vertex, on the shelf edge)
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
    let shelf_top = keys.face(shelf.top_face).unwrap();
    (body, post.top_face, shelf_bottom, shelf_top)
}

/// Issue 973's section (b) configuration — [`common::straddle_seat`],
/// the ONE builder this file shares with `mate9_crossing_rung` (the
/// two suites assert complementary things about the same seat). Its
/// two cap side edges cross the shelf's `y = 0.30` boundary edge
/// properly; nothing here reaches the bound rung.
fn straddle_seat() -> (Body<f64>, FaceKey, FaceKey) {
    let seat = common::straddle_seat(Tol::witness());
    (seat.body, seat.post_top, seat.shelf_bottom)
}

fn declared(body: &Body<f64>, a: FaceKey, b: FaceKey) -> ContactRecords {
    topo::ContactRecords::from_iter(vec![topo::Cited::new(
        topo::Contact::new(body, topo::Cell::Face(a), topo::Cell::Face(b)).unwrap(),
        topo::Cites::decided(0),
    )])
}

fn errors(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
    match topo::validate_pseudomanifold(body, records, Tol::witness()) {
        Ok(()) => Vec::new(),
        Err(e) => e,
    }
}

/// [`errors`] where no face pair can be confirmed: the structural twin
/// holds no region door, so the sweeps read every meeting on a seat's
/// boundary, which the certified census lets the seat's confirmed pair
/// answer for inside its overlap's closure. The rows about those lanes
/// read them here.
fn structural(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
    match topo::validate_pseudomanifold_structural(body, records, Tol::witness()) {
        Ok(()) => Vec::new(),
        Err(e) => e,
    }
}

/// Whether `found` is exactly one unrecorded face pair.
fn one_face_pair(found: &[ValidationError]) -> bool {
    matches!(
        found,
        [ValidationError::UnrecordedContact {
            contact: CensusContact::ConformalPatch { .. },
            ..
        }]
    )
}

/// Whether `found` is exactly the tangent T resting on the shelf edge
/// at (0.70, 0.30, 0.5): the two faces' closures meet there, outside
/// the closure of their overlap, so the touch is a pair of its own
/// (`[assertions]`) and, unrecorded, a finding.
fn only_the_tangent(found: &[ValidationError]) -> bool {
    matches!(
        found,
        [ValidationError::UnrecordedContact {
            contact: CensusContact::VertexOnEdge { .. },
            witness,
            ..
        }] if witness == "(0.7, 0.3, 0.5)"
    )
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

fn count(cs: &[CensusContact], f: impl Fn(&CensusContact) -> bool) -> usize {
    cs.iter().filter(|c| f(c)).count()
}

/// The unit's claim: the edge-on-face overlap's two bounds (H and B,
/// on the shelf edge's interior) are vertex-on-edge events the declared
/// pair holds in the closure of its overlap, so the overlap is backed
/// like any other. The one finding left is the tangent T, a touch of
/// the pair's boundaries outside that closure.
///
/// The seat also has nothing left at door 2. The declared patch's
/// region-overlap confirm reaches `interior_witness`'s rescue rung with
/// a `Definite` door-1 verdict, and the rung's schedule now searches the
/// two trims' own arrangement rather than a fixed handful of landmarks,
/// so it lands the H-A-B overlap (~7.5e-3 m², seven orders above ε) and
/// certifies `PositiveArea`. This row asserted the opposite residue
/// while that schedule was a handful — a `CensusUnsupported` that a
/// geometrically equivalent seat did not raise, which is the
/// bifurcation `mate8_witness_schedule` now pins away.
#[test]
fn the_declared_overhang_seat_keeps_no_hard_finding() {
    let (body, post_top, shelf_bottom, _) = overhang_seat();
    let found = errors(&body, &declared(&body, post_top, shelf_bottom));
    assert!(
        only_the_tangent(&found),
        "every finding inside the declared overlap is answered, and door 2 \
         certifies it: {found:?}"
    );
}

/// The rung reads declarations, never the geometry's own agreement
/// with itself: undeclared, the seat refuses as one face pair, and read
/// where no pair is confirmed its boundary events are as loud as they
/// were.
#[test]
fn the_bare_overhang_seat_still_refuses() {
    let (body, _, _, _) = overhang_seat();
    let certified = errors(&body, &ContactRecords::default());
    let (pair, tangent): (Vec<_>, Vec<_>) = certified
        .iter()
        .cloned()
        .partition(|e| one_face_pair(core::slice::from_ref(e)));
    assert!(
        one_face_pair(&pair) && only_the_tangent(&tangent),
        "one face pair, and T: {certified:?}"
    );
    let found = undeclared(&structural(&body, &ContactRecords::default()));
    assert_eq!(
        count(&found, |c| matches!(c, CensusContact::VertexOnEdge { .. })),
        3,
        "H, B crossing and T tangent, on the shelf edge's interior: {found:?}"
    );
    assert_eq!(
        count(&found, |c| matches!(
            c,
            CensusContact::EdgeFaceOverlap { .. }
        )),
        3,
        "the shelf edge's dive through the cap interior, plus the two \
         edges of the cap's TOP face (A→B and H→A) resting inside the \
         shelf's underside face: {found:?}"
    );
}

/// A declaration naming the shelf's TOP face holds neither bound: the
/// overlap stays a hard finding, and the census is exactly as loud as
/// with no declaration at all.
///
/// The rung is region-confined: a declared pair backs a bound only
/// where the bound lies in both faces' closed regions on their carriers
/// and the pair's own overlap verifies, so a pair with no relation to
/// the resting interface backs nothing —
/// `review_mate4a_r2_probes::r2_an_unrelated_declared_pair_backs_no_ef_bound`
/// is that row for a pair incident to the bound's entities.
#[test]
fn a_wrong_pair_backs_no_ef_bound() {
    let (body, post_top, _, shelf_top) = overhang_seat();
    assert_eq!(
        undeclared(&errors(&body, &ContactRecords::default())),
        undeclared(&errors(&body, &declared(&body, post_top, shelf_top))),
        "the certified census: one face pair, declared or not"
    );
    let bare = undeclared(&structural(&body, &ContactRecords::default()));
    let wrong = undeclared(&structural(&body, &declared(&body, post_top, shelf_top)));
    assert_eq!(
        count(&wrong, |c| matches!(
            c,
            CensusContact::EdgeFaceOverlap { .. }
        )),
        3,
        "{wrong:?}"
    );
    assert_eq!(
        format!("{bare:?}"),
        format!("{wrong:?}"),
        "a wrong pair changes nothing"
    );
}

/// **The fence, RE-BLESSED onto the crossing rung's outcome** (issue
/// 973 part (b), stage 1). While (b) was open this row pinned the
/// declared straddle seat's two `EdgeEdgeCross` findings character
/// for character; the crossing rung answers them now — each crossing
/// point lies in the declared pair's verified overlap region (a
/// corner of the `[0.30,0.60] × [0.20,0.30]` interface) and the
/// material lies on opposite sides of the shared `z = 0.5` carrier
/// (cap below, shelf above: the legal overhang). The shelf edge's dive
/// through the cap's face is cut at those two crossings, so each bound
/// of its one cell is a crossing the same rung backs; the cap's side
/// edges resting under the shelf are cut there too. NOTHING of the
/// declared seat is left: the seat a user draws by dragging a part
/// until it overhangs certifies outright.
#[test]
fn the_declared_straddle_seat_certifies() {
    let (body, post_top, shelf_bottom) = straddle_seat();
    let found = errors(&body, &declared(&body, post_top, shelf_bottom));
    assert!(
        found.is_empty(),
        "the declared straddle seat's crossings are backed at the \
         unified strength and the seat certifies: {found:?}"
    );
}

/// The rungs read DECLARATIONS only: bare, the straddle seat is one face
/// pair, and read where no pair is confirmed its WHOLE error list is
/// pinned character for character, witnesses included.
/// The two `EdgeEdgeCross` witnesses are PLAIN — no verdict is named
/// where no declared pair answered. Each cap side edge rests under the
/// shelf from its lower corner up to where it crosses the shelf's
/// `y = 0.30` edge, and that stretch is its own edge-on-face overlap
/// (witness `y = 0.25`, the cell's midpoint); the shelf edge's overlap
/// with the cap is the cell between the two crossings. A crossing's
/// margin is the Zero that made the lines meet, read off its rounding
/// charge's upper bound: it is held to `[0, ε]`, and pinned as `None`.
#[test]
fn the_bare_straddle_seat_is_untouched() {
    let (body, _, _) = straddle_seat();
    let certified = errors(&body, &ContactRecords::default());
    assert!(one_face_pair(&certified), "{certified:?}");
    let eps = Tol::witness().eps();
    let found: Vec<ValidationError> = structural(&body, &ContactRecords::default())
        .into_iter()
        .map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: contact @ CensusContact::EdgeEdgeCross { .. },
                witness,
                margin,
            } => {
                let read = margin.map(geom_core::MarginDiag::diagnostic_f64_for_error_text);
                assert!(
                    matches!(read, Some(geom_core::ErrorTextReading::Value(m)) if (0.0..=eps).contains(&m)),
                    "{contact:?}'s margin is a Zero reading in [0, ε]: {read:?}"
                );
                ValidationError::UnrecordedContact {
                    contact,
                    witness,
                    margin: None,
                }
            }
            e => e,
        })
        .collect();
    assert_eq!(
        format!("{found:?}"),
        "[UnrecordedContact { contact: VertexOnFace { vertex: VertexKey(5v1), \
         face: FaceKey(8v1) }, witness: \"(0.3, 0.2, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: VertexOnFace { vertex: VertexKey(6v1), \
         face: FaceKey(8v1) }, witness: \"(0.6, 0.2, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: EdgeFaceOverlap { edge: EdgeKey(9v1), \
         face: FaceKey(8v1) }, witness: \"(0.44999999999999996, 0.2, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: EdgeFaceOverlap { edge: EdgeKey(10v1), \
         face: FaceKey(8v1) }, witness: \"(0.6, 0.25, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: EdgeFaceOverlap { edge: EdgeKey(12v1), \
         face: FaceKey(8v1) }, witness: \"(0.3, 0.25, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: EdgeFaceOverlap { edge: EdgeKey(15v1), \
         face: FaceKey(1v1) }, witness: \"(0.44999999999999996, 0.3, 0.5)\", \
         margin: Some(MarginDiag(Value(0.0, None, ZeroWord(0)))) }, \
         UnrecordedContact { contact: EdgeEdgeCross { a: EdgeKey(10v1), \
         b: EdgeKey(15v1), side: None }, witness: \"(0.6, 0.3, 0.5)\", \
         margin: None }, \
         UnrecordedContact { contact: EdgeEdgeCross { a: EdgeKey(12v1), \
         b: EdgeKey(15v1), side: None }, witness: \"(0.3, 0.3, 0.5)\", \
         margin: None }]",
        "the bare straddle seat's whole census"
    );
}
