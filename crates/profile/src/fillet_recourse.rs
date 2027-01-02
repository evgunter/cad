//! **What the fillet construction's gates tell their caller.**
//!
//! Each sentence is a gate's own lever (D4 ¶1 (i)): [`crate::Gate`]'s
//! table names it beside the gate, and the ending derived from the gate
//! and its verdict ([`crate::Gate::kind`]) adds the conditional
//! tolerance arm where a smaller ε decides the margin for the request.
//! So no sentence here names the tolerance: where it is a lever, its
//! value comes from the margin. At the two exact-order gates
//! (`Gate::FilletLegFit`, `Gate::FilletLegReach`, classified against
//! `Band::least()`) it is none.
//!
//! The definite sibling refusals spell their own recourse
//! ([`crate::PathError::NoCornerOfPair`]), except where a sentence
//! below says it is read by one.
//!
//! A sentence says a step as every door's author can act on it: the act,
//! then the step's name ([`crate::path::words`], "A step in a sentence").

/// The lever of an undecided corner **turn** (`Gate::FilletCornerTurn`).
///
/// The margin is levered, `sin φ · arm` with the shorter leg's arm (a
/// line's extent; an arc's lesser of extent and radius) as the arm
/// (`sugar::arc_fillet_corner`'s gate (2)), so the band admits two
/// situations and the sentence names both: a degenerate angle (the legs
/// run smoothly into each other, or double back into a cusp), and a real
/// angle on a leg whose arm is a few ε.
/// Pinned at both by `profile/tests/fillet_recourse_followability.rs`'s
/// `the_turn_in_band_recourse_names_both_of_its_situations`. The gate's
/// definite arm, `PathNoCornerReason::TurnWithinTolerance` on the shorter
/// leg, ends in it too.
/// Gates: `Gate::FilletCornerTurn`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_TURN_INBAND_RECOURSE: &str = "if the angle is real, lengthen the shorter leg (or \
     grow an arc's radius); if smooth, continue smoothly (`tangent`) instead; if they exactly double back, the cusp is refused; otherwise move the geometry";

/// The lever of a straight pair's corner turn (`Gate::PathCornerTurn`),
/// undecided or zero at tolerance
/// ([`crate::PathNoCornerReason::TurnWithinTolerance`] on the anchors'
/// separation). The margin is levered by the separation of the incoming
/// ray's start from the arrival anchor, and at a real angle it is short
/// only when the corner sits close to BOTH anchors: the corner has to lie
/// definitely ahead of the ray's start and behind the arrival anchor, so
/// moving one anchor alone leaves the other window refusing.
/// Gates: `Gate::PathCornerTurn`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_ANCHOR_TURN_RECOURSE: &str = "if the angle is real, move both anchors away \
     from the corner; if smooth, continue smoothly (`tangent`) instead; if the rays exactly double back, the cusp is refused; otherwise move the \
     geometry";

/// The lever of a straight pair's corner turn where the arrival has no end
/// (`Gate::PathAlongTurn`), undecided or zero at tolerance
/// ([`crate::PathNoCornerReason::TurnWithinTolerance`] on the fillet's
/// radius). The margin is the length of the arc the fillet would draw, so
/// at a real angle it is short only when the radius is. The arrival's
/// point only fixes its line, and moving it changes nothing.
/// Gates: `Gate::PathAlongTurn`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_ALONG_TURN_RECOURSE: &str = "if the angle is real, use a larger radius; if smooth, \
     continue smoothly (`tangent`) instead; if the lines exactly double back, the cusp is refused; \
     otherwise turn one of them";

/// The lever where no corner of the requested radius may exist: the
/// three offset-carrier clearances and the corner-side reach gate
/// (`Gate::FilletOffsetLineCircle`, `Gate::FilletOffsetCirclesExternal`,
/// `Gate::FilletOffsetCirclesInternal`, `Gate::FilletLegReach`). Followed to a
/// build by `the_no_corner_recourse_reduces_to_a_radius_that_builds` and
/// `the_offset_clearance_recourse_reaches_the_caller_and_reduces`.
/// Gates: `Gate::FilletOffsetLineCircle`, `Gate::FilletOffsetCirclesExternal`, `Gate::FilletOffsetCirclesInternal`, `Gate::FilletLegReach`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_NO_CORNER_RECOURSE: &str =
    "use a smaller radius, or move the legs so a circle of that radius can sit in the corner";

/// The lever where a fillet turns so nearly a half turn that its legs
/// do not place it (`Gate::FilletHalfTurn`): the radius whose offset curves
/// touch builds through the decided-tangent arm, and a radius well
/// below it turns the fillet clear of the half turn. Followed to a
/// build by `the_half_turn_refusals_largest_radius_builds` and
/// `the_half_turn_radius_builds_when_followed_on_the_reviews_bodies`.
/// Gates: `Gate::FilletHalfTurn`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_HALF_TURN_RECOURSE: &str =
    "use the largest radius that fits the corner, or one well below it";

/// The lever where the fillet radius sits within the band of a leg's
/// own carrier radius (`Gate::FilletEnclosingCarrier`): the sign of ρ, and
/// with it whether the fillet would swallow that carrier, is below the
/// tolerance. Followed to a build by
/// `the_enclosing_recourse_endorses_a_bound_that_builds`.
/// Gates: `Gate::FilletEnclosingCarrier`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_ENCLOSING_RECOURSE: &str = "the fillet radius is too close to the leg's own carrier radius to tell whether the \
     fillet would swallow that carrier: move the radius well below the carrier radius";

/// The lever of the run a fillet leaves on a leg (`Gate::FilletLegFit`),
/// read on the run's linear band: in band the run is neither a segment
/// nor none, on either side of zero, and lengthening it decides both.
/// Lengthening the run is followed by
/// `the_fit_recourse_is_followed_by_a_smaller_radius_and_by_longer_legs`.
/// Gates: `Gate::FilletLegFit`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_FIT_RECOURSE: &str = "the run the fillet leaves on a leg is too short to tell from none: use a smaller radius or \
     longer legs";

/// The lever of a fillet leg with no extent to round against
/// (`Gate::FilletCornerArm`). Followed to a build by
/// `the_leg_extent_recourse_is_followed_by_giving_the_leg_an_extent`.
/// Gates: `Gate::FilletCornerArm`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_LEG_EXTENT_RECOURSE: &str = "give the leg a real extent (a non-degenerate chord, or an arc carrier with a positive \
     radius and a non-zero sweep) — a leg with no extent has no direction to be tangent to";

/// **The recourse for a fillet arc too shallow to be STORED as an arc**
/// ([`crate::PathError::FilletArcFlattenedInStorage`]).
///
/// Validation reads a stored arc through `Gate::SegmentStraightness`, whose
/// margin is the sagitta `r(1 − cos(θ/2)) ≈ r·θ²/8`; below the run's ε
/// the arc reads as a line. A larger turn or a larger radius moves the
/// sagitta; the radius has the ceiling
/// [`FILLET_SCENE_RESOLUTION_RECOURSE`] names, and at a tight ε and a
/// tiny turn the two bounds cross, so the radius is offered
/// conditionally and dropping the fillet always. Followed by
/// `the_flattened_recourse_is_followed_by_a_larger_turn_and_a_larger_radius`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_FLATTENED_RECOURSE: &str = "turn the corner further, or use a LARGER radius while the scene still resolves \
     one; if the corner is too shallow for both, drop the fillet and leave the corner sharp";

/// **The recourse for a fillet whose carrier the scene cannot resolve**
/// ([`crate::PathError::FilletCarrierBelowSceneResolution`]).
///
/// A joint's turn is read off its legs' headings, each a difference of
/// coordinates at the scene's magnitude `M` over the length it is taken
/// across, so levered by the joint's arm it is read to no better than the
/// rounding of `M`; when that is coarser than ε the joint cannot be classified
/// whatever the turn is. The lever is the magnitude. Followed by
/// `the_scene_resolution_recourse_is_followed_by_a_smaller_radius_and_a_nearer_scene`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_SCENE_RESOLUTION_RECOURSE: &str = "move the geometry nearer the origin, keep the radius no larger than its distance from the \
     origin, or leave the corner sharp";

/// **The lever when the stored form's own read is undecided** — the
/// undecided twin of the two above, read at the door's stored-form
/// site ([`crate::EscalatedAt::StoredForm`]) whatever gate escalated
/// there. The run has not said which way the stored form reads, so the
/// sentence names both things that can be true of it and the lever that
/// works for either. Followed by
/// `the_stored_form_inband_recourse_is_followed_by_dropping_the_fillet`.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "re-exported by the crate root only under \
     `test-support`; interior in every other build"
    )
)]
pub const FILLET_STORED_FORM_INBAND_RECOURSE: &str = "drop the fillet; or, if the arc is too shallow to store, turn the corner further or \
     enlarge the radius; or, if it is too fine for the scene, move nearer the origin";

/// The lever at a path junction whose turn, levered by the shorter leg's
/// arm (a line's length; an arc's lesser of radius and chord), is
/// undecided ([`crate::Gate::PathJunctionTurn`] at the door, and at
/// validation's joint pass), and at one where it is zero at tolerance
/// ([`crate::PathError::JunctionTurnWithinTolerance`]). Either reading is
/// a smooth joint or a real angle over a short arm, so it names both.
///
/// A leg that aims itself is offered by its length or its end, and not as
/// it was written: a target checked against the ray again can escalate on
/// the same margin. An arc's end serves the sharp leg and a fused verb's
/// incoming arc alike.
pub(crate) const JUNCTION_TURN_LEVER: &str = "if the angle is real, lengthen the shorter leg (or \
     grow an arc's radius); if smooth, continue smoothly (`tangent`) instead of a direction, \
     into a line of length (`line`) or arc by its end (`End`); otherwise move the geometry";

/// The same reading at the SEAM, undecided
/// ([`crate::EscalatedAt::Seam`]) or zero at tolerance
/// ([`crate::PathError::SeamTurnWithinTolerance`]): a real angle over a
/// short arm, or a smooth seam to declare on the target.
pub(crate) const SEAM_TURN_RECOURSE: &str = "if the angle is real, lengthen the shorter leg (or grow \
     an arc's radius); if the seam is smooth, declare it by ending the last step at Start, \
     arriving tangent (`arrives_tangent`); otherwise cut the loop at a corner";
