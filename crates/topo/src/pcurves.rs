//! **Per-half-edge pcurve caches**: minting, the face-level one-branch
//! walk, and the derive-on-demand accessor (M5 PR 6; C4).
//!
//! The cache *value* and its certification gate live in
//! [`geom_brep::pcurve_cache`]; this module is everything that needs
//! half-edges, loops, and faces — i.e. everything about **where** a
//! pcurve lives and **which branch** it takes.
//!
//! # The files
//!
//! - `pcurves/mint.rs`: [`PcurveMintError`], the chart a row is minted
//!   on and its periods, a row's derivation, and the minting doors
//!   ([`mint_pcurves`], [`mint_pcurves_of`]).
//! - `pcurves/decision.rs`: the walk over a cycle's joints and the one
//!   decision of a joint's element (`decide_joint`).
//! - `pcurves/lift.rs`: a face's stored rows and a loop's [`Lift`].
//! - `pcurves/site.rs`: the doors' limbs, an Euler operator's site mint,
//!   a split's carried rows and a kill's turn.
//! - `pcurves/tier3.rs`: the pass over a body's stored rows
//!   ([`validate_pcurves`]) and [`loop_windings`].
//! - `pcurves_rings.rs`: a face's rings in its outer loop's sheet
//!   ([`FaceLift`]).
//!
//! Every other file under `pcurves/` is a `#[cfg(test)]` module of rows.
//!
//! # The half-edge IS the key (spec §1)
//!
//! A pcurve row belongs to an (edge, face-side) incidence, and the
//! half-edge is exactly that incidence. A row is two things: the
//! edge's IMAGE in the face's chart — its certified chart curve, a
//! function of the edge and the chart alone ([`crate::Body::pcurve`])
//! — and the half-edge's JOINT ELEMENT, the deck transformation that
//! carries its image onto the end of its predecessor's image
//! ([`crate::Body::joint`], [`crate::joint`]). Seam edges are the forcing
//! case and the reason no coarser key works: a full cylinder wall
//! closed by its seam meridian has **both half-edges of one edge in
//! one loop of one face**, on one surface, with one image and two
//! joint elements, which the loop's lift places at `u = α` and
//! `u = α + 2π`. "Per edge" cannot hold the two joints; "per (edge,
//! face)" cannot either. Per half-edge has no special case.
//!
//! # What gets minted, and what deliberately does not
//!
//! - **Planar faces store nothing.** M2's derive-on-demand status
//!   stands (C4 verbatim): a plane chart is affine, so its pcurve is an
//!   exact closed form with no point inversion to re-run, and C4's own
//!   argument for storing (avoiding a hidden iterative inversion per
//!   query) does not apply. An all-planar body therefore carries **zero
//!   stored pcurves** — pinned by test.
//! - **Cylinder charts mint.** They are what the C5 table's
//!   Plane×Cylinder splitting lane produces, and every carrier that
//!   lane mints (rim circle, seam/meridian line, tilted-section conic)
//!   has an exact closed-form cylinder-chart image.
//! - **Cone / sphere / torus charts mint (M6-3, walk row 4).** Their
//!   closed-form classes (cone rims/rulings; sphere polar/meridian
//!   circles; torus parallels/meridians) derive and certify exactly as
//!   the cylinder's; the sphere walk additionally knows the chart's
//!   involution twin and the poles where azimuth names no point (see
//!   `sphere_twin`/[`singular_at`]). A sphere's GENERAL circle (neither
//!   polar nor meridian, or with its class reading in band) and a spline
//!   carrier on any analytic chart have no closed form and store their
//!   projected image ([`geom_brep::Pcurve::Projected`], `ψ(C(t))` in the
//!   chart frame), derived and certified by
//!   [`geom_brep::chart_pcurve_over`] (`analytic_derive`). A cone's
//!   tilted section and a torus's Villarceau circle take their exact
//!   focal-section image ([`geom_brep::Pcurve::FocalSection`]). A carrier
//!   its face's incidence test shows off it
//!   ([`PcurveCertifyError::Incidence`]) is refused. A circle on a
//!   cone or torus whose class reading is in band takes no general lane
//!   (none is written for the pair) and refuses as that reading's
//!   escalation, as does a line or ellipse whose class reading is in
//!   band; on a cone every circle the chart holds is a rim, so a circle
//!   that is none is off the chart or in that band. Each refusal is owed
//!   like any other: the finish refuses, and at rest it is a check-8
//!   finding, never excused ([`not_owed`] excuses only a scalar with no
//!   fitted door refusing a fitted image; `odd_cone_circle` pins the
//!   cone's).
//! - **Described NURBS charts mint** their iso lane (M6-3,
//!   `nurbs_iso_derive`) — RATIONAL ones too since M8-3, whose ARC cap
//!   rims map through the chart's own rational-quadratic parameter
//!   (`Pcurve::IsoArc`). A pending face mints nothing: it has no
//!   surface.
//!
//! # The loop walk: images and joint elements (spec §3)
//!
//! A [`geom_brep::Pcurve`] cannot express a branch jump: its azimuth
//! channel is `α + β·t` with one stored `α`. So a row stores the image
//! on the branch its derivation answers, and the branch a loop's chain
//! takes is integers: each joint's ELEMENT, the whole number of periods
//! per angular channel (and, on a sphere, the involution twin) that
//! carries the half-edge's image onto its predecessor's exit
//! ([`decide_joint`]). The element is decided between two images at
//! the joint's vertex, so it is a function of the two edges and the
//! chart, and **no stored byte depends on which half-edge is a loop's
//! `first`**. Two chart points with one 3-D image differ by a deck
//! element of the chart, so the decision is of integers, with half the
//! step to the next orbit point as room; a joint no representation
//! lifts refuses typed ([`PcurveMintError::LoopDiscontinuity`]). The
//! joint's 3-D coincidence is not decided again in the chart: it
//! follows from the two rows' envelopes and the edge certificate's
//! endpoint pinning. At a joint whose vertex is on the chart's singular
//! set — a pole, an apex, decided as 3-D incidence — the whole
//! latitude is the one point, and the element puts the image's entry
//! the face's turn past its predecessor's exit (`singular_turn`), so
//! the chain runs on through the point as the face's boundary. That
//! element is a function of the two edges, the chart and the face's
//! sense, with one exception stated where it is decided: two distinct
//! edges leaving the point along one direction (a slit's tip) turn by
//! nothing or by a whole turn, and which is read off the winding of the
//! rest of their loop. Every stored element records a decision: a
//! joint that decides none refuses. A spline chart's joint also states
//! its chart-space gap.
//!
//! A loop's **lift** — the chain of chart curves its readers draw — is
//! its images moved by the elements summed along it ([`Lift::read`]),
//! and its **winding** is the elements composed once around
//! ([`Winding`]). The loop must close: its winding a whole period of
//! the first channel at most, of a
//! second channel the chart is closed in (an angle, or a net's `v`
//! knot domain) at most, or — on a sphere — the involution
//! ([`Winding::closes`]), read off conjugation invariants, so the
//! verdict is the same from every member.
//!
//! This is the M2 PR 5 meridian finding generalized:
//! "the junction's meridian column unwrapped nearest prev_u, but past
//! 3π/2 the wrong branch is closer"). The fix there was to anchor the
//! unwrap to a point that is *exact by construction* rather than
//! nearest-previous per sample; here the anchor is the loop's own
//! chain of shared vertices, the per-sample choice does not exist at
//! all, and the anchor's correctness is decided rather than assumed.
//!
//! # The loop windings
//!
//! [`loop_windings`] is the walk's second consumer: it runs the same
//! [`walk_loop`] on a chart the CALLER names and reads off each loop
//! whether its lift closes. It mints nothing and stores nothing.
//!
//! # Persistence
//!
//! Persistence (D6.1) is **recipe-level**: a document stores its edit
//! list, and loading re-evaluates it — so a round-trip **re-mints**
//! pcurves from the same deterministic pipeline rather than reading
//! stored bytes, and no pcurve-shaped field enters the schema.
//! [`crate::mirror_body`] re-derives its rows against the mapped
//! geometry, never mapping a stored cache; [`crate::Body::revert`]
//! carries its rows, and `crate::revert`'s module docs say how each is
//! re-stated. Content-keyed cache transfer stays banked (C4).
//!
//! # Rows under surgery
//!
//! A door in construction state keeps each stored row current or drops
//! it, and the finish completes the rest (`docs/DESIGN.md`,
//! `[one-way.places]`): it drops the rows on dead half-edges, keeps
//! every stored row and derives each missing one, so a row a door left
//! stale is refused there rather than replaced. Read this before storing
//! a cache from a new call site. Each `&mut Body` door declares which of
//! four postures it holds, at its own site, `// pcurve-posture: POSTURE
//! — NOTE`, checked by `scripts/gates/mutation-doors.sh`. What each
//! posture is and why it is safe is stated once, in
//! `pcurves/staleness_posture.rs`'s module docs; what one door does is
//! its note's and its own docs'.
//!
//! **A joint a door bridges takes the sum of the elements it bridges**
//! ([`JointElement::then`]), with no band and exactly: an edge's two
//! halves share one image, so where one ends the other begins, and the
//! sum carries the survivor's image onto the predecessor's exit as the
//! pass's decision there does. A null edge is a point with no image: its
//! halves carry the identity, and the joint out of one keeps the element
//! read across the point, so a kill of it sums the same way. So on a
//! face whose rows are the pass's, a kill leaves the pass's rows, byte
//! for byte.
//!
//! **A row can outlive its half-edge, and never reaches another.** The
//! map is a `SecondaryMap`, which compares the key's version on every
//! read and write: a dead half-edge's row answers to its own dead key
//! and to a walk of the whole map ([`crate::Body::pcurves`]), and to no
//! half-edge minted in the slot since. The finish drops it.
//!
//! **A live half-edge's row can be stale**, where surgery changed what
//! the half-edge means. What bounds that is the tier-3 pcurve pass,
//! which reads every row the finish kept: a stored row that no longer
//! certifies against the current carrier and surface or breaks its
//! loop's branch or winding is a finding. It says nothing about the
//! two shapes outside that — a COMPLETE face whose rows were stated in
//! another chart and certify against this one anyway, and a face on a
//! chart `chart_mints` refuses, which the pass skips entirely.
//!
//! [`JointElement::then`]: crate::joint::JointElement::then
//! [`PcurveCertifyError::Incidence`]: geom_brep::PcurveCertifyError::Incidence
//! [`Winding`]: crate::joint::Winding
//! [`Winding::closes`]: crate::joint::Winding::closes

mod complete;
mod decision;
mod lift;
mod mint;
mod site;
mod tier3;

pub(crate) use complete::{complete_faces, complete_pcurves};
pub use decision::PcurveJointRead;
pub use decision::*;
pub use lift::*;
pub use mint::PcurveMintRead;
pub use mint::*;
pub use site::PcurveSiteRead;
pub use site::*;
pub use tier3::*;

#[path = "pcurves_rings.rs"]
mod rings;
pub use crate::chain_parity::{ChainSideStop, ChainSideUnread};
pub use rings::{FaceLift, PlacedRing, RingPlaceRead, RingPlacementError, SplineTrimGap};
pub(crate) use rings::{
    HALVINGS, PIECE_VISITS, RingMiss, SHIFTS, Shift, WINDOW_SHARE, face_lift, face_lift_as,
    place_ring, placed, recorded, unread,
};

#[cfg(test)]
pub(crate) mod staleness_posture;

/// The chart-stretch meter rows: the arms these loop-continuity
/// margins are metred by, and the direction each claim needs.
#[cfg(test)]
mod stretch_meter;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod recourse_tests;

/// **The fitted refusal raised before any check.** The mint's
/// general-image derivation meets an absent door before an image
/// exists, so the refusal it carries must not claim a check ran.
///
/// Called directly, not through a body: the one arm that reaches it is
/// an `Intersection` seam on a spline chart, which the mint reaches at a
/// certifying scalar's door, so the row is written at `f64`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod derive_without_a_door;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod general_lane_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod fitted_arm_rows;

/// **A fit, for a reader's row**: the lane's admitted row of the
/// `general_lane_rows` lamina's diagonal (`u = v` on the bilinear identity
/// chart), at `f64`, a `Pcurve::Fitted` over its edge's span.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
pub(crate) fn fitted_row_for_tests() -> geom_brep::PcurveCache<f64> {
    let (body, [_, diagonal]) = general_lane_rows::lamina::<f64>(0.0);
    let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band");
    match derived_pcurve_of(&body, diagonal, band) {
        Ok(geom_brep::ChartImage::Certified(row)) => row,
        other => panic!("the diagonal derives admitted: {other:?}"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod odd_cone_circle;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp, clippy::panic)]
mod v_shift_tests;

#[cfg(test)]
pub(crate) mod pole_slit_tests;

#[cfg(test)]
mod lift_agreement_rows;

#[cfg(test)]
mod lift_tests;

#[cfg(test)]
mod kept_joint_tests;

#[cfg(test)]
mod lift_rows;

#[cfg(test)]
mod joint_point_rows;

#[cfg(test)]
mod sheet_apex_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod room_fence_tests;

/// A closed Villarceau edge's joint with itself, at the unit level, over
/// every pose and branch: the end-to-end row, a whole circle closing one
/// edge on a torus face through `mvfs` and `mef`, is
/// `tests/a_whole_villarceau_circle_bounds_a_torus_face.rs`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod villarceau_joint_tests;

#[cfg(test)]
mod row_space_tests;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod measured_line_rows;

#[cfg(test)]
mod from_computed_rows;

/// **A net's own periods at its joints** (PCERT unit C's review rows):
/// the gates that read a net's periods, on a degree-1 triangular prism
/// net, `u` its height and `v` around it. The fixture and the first rows
/// are the reviewers' probes (PR 5444, review C r1 and r2), kept as rows.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod net_period_rows;

#[cfg(test)]
mod collapsed_side_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod joint_past_a_seam_rows;
#[cfg(test)]
mod singular_set_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod slow_side_joint_rows;
