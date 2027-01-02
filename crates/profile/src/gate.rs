//! **The question a profile gate asks**, closed (D4 ¶1 (ii)): [`Gate`]
//! is this crate's one decision enum ([`geom_core::decision`]), so every
//! decide call in the crate is handed a `Gate`, every escalation it
//! raises comes back carrying it ([`Escalation`]), and each door derives
//! the refusal's subject and ending from that gate, the verdict and the
//! door's site by an exhaustive match. No ending is looked up by a
//! name: the key rides the payload and the K stream, never the routing.

use geom_core::decision::Decision;
use geom_core::{Band, COINCIDENCE_RECOURSE, Decide, EndingKind, Sign};

use crate::fillet_recourse::{
    FILLET_ALONG_TURN_RECOURSE, FILLET_ANCHOR_TURN_RECOURSE, FILLET_ENCLOSING_RECOURSE,
    FILLET_FIT_RECOURSE, FILLET_HALF_TURN_RECOURSE, FILLET_LEG_EXTENT_RECOURSE,
    FILLET_NO_CORNER_RECOURSE, FILLET_STORED_FORM_INBAND_RECOURSE, FILLET_TURN_INBAND_RECOURSE,
    JUNCTION_TURN_LEVER,
};
use crate::validate::{
    ARC_READ_BACK_UNDECIDED_RECOURSE, ARC_SCENE_RESOLUTION_RECOURSE,
    ELLIPSE_SCENE_RESOLUTION_RECOURSE,
};

/// What the fillet construction's gates say they were deciding: the
/// corner the caller asked to round.
const FILLET_CORNER_SUBJECT: &str = "the fillet at this corner";

/// The lever of a directed straight leg whose target is undecided.
pub(crate) const CONTINUATION_TARGET_LEVER: &str = "move the target onto the run's line";

/// The lever of a leg whose heading does not reach the coordinate it runs
/// to, decided or not.
pub(crate) const COORDINATE_HEADING_LEVER: &str = "turn the heading toward the coordinate";

/// The lever of a leg that runs to a coordinate no heading reaches in the
/// session box.
pub(crate) const COORDINATE_PLACE_LEVER: &str =
    "place the geometry nearer the origin, or model it smaller";

/// The lever of a leg that starts on the coordinate it runs to, decided or
/// not.
pub(crate) const COORDINATE_GAP_LEVER: &str =
    "write another coordinate, or the leg's end as a point";

/// The lever of an undecided authored leg extent.
const LEG_LENGTH_LEVER: &str = "author a longer leg";

/// The lever of a stretch factor that is not decided positive.
pub(crate) const STRETCH_SIGN_LEVER: &str = "give the ellipse's size along the stretch \
     direction over its size across it, a positive number (below 1 squeezes)";

/// The lever of an ellipse that its stretch leaves too thin to tell from
/// its own axis.
pub(crate) const STRETCH_FACTOR_LEVER: &str = "give a factor nearer 1, the size of the ellipse \
     along the stretch direction over its size across it";

/// The lever of a replay held to a circle's arc over a range that also
/// holds ellipses.
const ROUND_LEG_LEVER: &str = "build at a value where the ellipse's two sizes differ, or hold them \
     equal over the whole range";

/// The lever of an undecided declared seam arrival: the declaration
/// rides the target, so the geometry is what moves.
const SEAM_ARRIVAL_LEVER: &str =
    geom_core::move_lever!("so the two directions agree (the declaration is the target)");

/// The way out of a leg whose own departure is not the direction bound
/// before it.
pub(crate) const DEPARTURE_RECOURSE: &str =
    "change the leg so that it leaves along that direction, or leave the direction out";

/// Declares [`Gate`] from one table, so each gate's ending and subject
/// are written once, beside it.
macro_rules! gates {
    ($($(#[$doc:meta])* $variant:ident => $kind:ident($lever:expr), $subject:expr;)*) => {
        geom_core::decisions! {
            /// **Every decision this crate makes**, with how its
            /// undecided refusal ends ([`Gate::kind`]) and what it
            /// decides in words ([`Gate::subject`]).
            pub enum Gate {
                $($(#[$doc])* $variant,)*
            }
        }

        impl Gate {
            /// How its undecided refusal ends, with its own lever.
            #[must_use]
            pub const fn kind(self) -> EndingKind {
                match self {
                    $(Self::$variant => EndingKind::$kind($lever),)*
                }
            }

            /// What it decides, as a clause that stands alone, for the
            /// door to follow with the undecided verdict.
            #[must_use]
            pub const fn subject(self) -> &'static str {
                match self {
                    $(Self::$variant => $subject,)*
                }
            }
        }
    };
}

gates! {
    /// Two arc apexes told apart by their separation.
    ArcApexIdentity => Sized(COINCIDENCE_RECOURSE), "whether two arc apexes are one point";
    /// The magnitude an arc's consistency difference was read at, against the one where its f64 rounding reaches the band.
    ArcCarrierResolution => Lever(ARC_SCENE_RESOLUTION_RECOURSE), "whether the scene can read an arc's difference from its vertices at its magnitude";
    /// How far an arc stops short of a full circle.
    ArcDiameterClearance => Sized(COINCIDENCE_RECOURSE), "whether an arc stops short of a full circle";
    /// How far a table arc's start, turned by its sweep, lands from its end.
    ArcLanding => Sized(COINCIDENCE_RECOURSE), "whether an arc's sweep carries its start onto its end";
    /// A table arc's stored radius, against zero.
    ArcRadius => Sized(COINCIDENCE_RECOURSE), "whether a table arc's radius is positive";
    /// An arc's span, as the clearance between its chord's reach and its apex.
    ArcSpan => Sized(COINCIDENCE_RECOURSE), "whether a point falls inside an arc's span";
    /// How far a table arc's start lies off its carrier circle.
    ArcStartOnCarrier => Sized(COINCIDENCE_RECOURSE), "whether an arc's start lies on its carrier circle";
    /// A table arc's arc length at its radius, against zero.
    ArcSweepLength => Lever(COINCIDENCE_RECOURSE), "whether an arc sweeps any length";
    /// A table arc's gap to a full turn, at its radius.
    ArcSweepRange => Lever(COINCIDENCE_RECOURSE), "whether an arc's sweep stops short of a full turn, or makes one";
    /// Two points ordered by their x difference, at the exact-order band.
    CanonicalOrderX => Lever(COINCIDENCE_RECOURSE), "which of two points comes first along x";
    /// Two points ordered by their y difference, at the exact-order band.
    CanonicalOrderY => Lever(COINCIDENCE_RECOURSE), "which of two points comes first along y";
    /// The depth of the chord two nearly internally tangent circles cut, at its midpoint.
    CarrierCirclesChord => Sized(COINCIDENCE_RECOURSE), "whether two circles touching from inside cut a chord";
    /// Two circles' centre separation less the sum of their radii.
    CarrierCirclesExternal => Sized(COINCIDENCE_RECOURSE), "whether two circles touch from outside";
    /// Two circles told apart by their centre separation plus their radius difference.
    CarrierCirclesIdentity => Sized(COINCIDENCE_RECOURSE), "whether two circles are one circle";
    /// Two circles' centre separation less the difference of their radii.
    CarrierCirclesInternal => Sized(COINCIDENCE_RECOURSE), "whether two circles touch from inside";
    /// How far two ellipses are from one curve.
    CarrierEllipsesIdentity => Sized(COINCIDENCE_RECOURSE), "whether two ellipses are one ellipse";
    /// A line's clearance from a circle: the radius against the line's distance from the centre.
    CarrierLineCircle => Sized(COINCIDENCE_RECOURSE), "whether a line and a circle cross, touch or miss";
    /// A point's lateral distance from a chord's line.
    ChordSide => Sized(COINCIDENCE_RECOURSE), "which side of a chord a point lies on";
    /// A segment end's distance from a circle's centre less its radius.
    CircleEndClear => Sized(COINCIDENCE_RECOURSE), "whether a segment's end lies definitely off a circle";
    /// How far along its circle an arc's end stands past the point nearest or farthest from another carrier.
    CircleExtremePastArc => Sized(COINCIDENCE_RECOURSE), "whether the point of an arc's circle nearest or farthest from another carrier lies off the arc";
    /// How far a circle centre's foot lies off a segment's span.
    CircleFootPastSegment => Sized(COINCIDENCE_RECOURSE), "whether a circle's centre's foot on a line lies off the line's segment";
    /// Which side of an arc's carrier circle a point lies on, as its distance from the centre less the radius.
    CircleSide => Sized(COINCIDENCE_RECOURSE), "which side of an arc's circle a point lies on";
    /// The overlap of two collinear segments along their shared carrier.
    CollinearOverlap => Sized(COINCIDENCE_RECOURSE), "whether two segments on one line overlap";
    /// A contact point told apart from a loop vertex by their separation.
    ContactAtSharedVertex => Sized(COINCIDENCE_RECOURSE), "whether a contact point is a loop vertex";
    /// The magnitude an ellipse arc's consistency difference was read at, against the one where its f64 rounding reaches the band.
    EllipseCarrierResolution => Lever(ELLIPSE_SCENE_RESOLUTION_RECOURSE), "whether the scene can read an ellipse arc's difference from its vertices at its magnitude";
    /// How far a table ellipse arc's vertices lie off its carrier ellipse, the farther of the two.
    EllipseEndsOnCarrier => Sized(COINCIDENCE_RECOURSE), "whether an ellipse arc's vertices lie on its carrier ellipse";
    /// That distance, nothing read from below and something from above.
    EllipseEndsStraddle => Lever(COINCIDENCE_RECOURSE), "whether an ellipse arc's vertices lie on its carrier ellipse";
    /// How far a table ellipse arc's vertex, carried through its sweep, lands from the other.
    EllipseLanding => Sized(COINCIDENCE_RECOURSE), "whether an ellipse arc's sweep carries one vertex onto the other";
    /// Twice the difference of an ellipse arc's semi-axes: whether it is a circle's to within ε (`round_leg::circle_for`). A choice of form: undecided, the ellipse arc is stored.
    EllipseRound => Lever(ROUND_LEG_LEVER), "whether an ellipse arc is a circle's";
    /// What a corner beside a nearly round ellipse arc keeps of its turn once a circle's arc stands in for it.
    EllipseRoundCorner => Lever(ROUND_LEG_LEVER), "whether a corner beside an ellipse arc stays one with a circle's arc in its place";
    /// How far a nearly round ellipse arc's circle misses its ends, and its smooth joints over the levers their readers take.
    EllipseRoundEnds => Lever(ROUND_LEG_LEVER), "whether a circle's arc stands in for an ellipse arc at its ends";
    /// How far a sweep along a path strays from the path as drawn, with circles' arcs in the place of its nearly round ellipse arcs (`PlanarChain::legs_in_form`).
    EllipseRoundPath => Lever(ROUND_LEG_LEVER), "whether a path is swept where it was drawn with circles' arcs in place of its ellipse arcs";
    /// A table ellipse arc's stored semi-axis, against zero.
    EllipseSemiAxis => Sized(COINCIDENCE_RECOURSE), "whether a table ellipse arc's semi-axis is positive";
    /// A table ellipse arc's sweep at its lesser semi-axis, against zero.
    EllipseSweepLength => Lever(COINCIDENCE_RECOURSE), "whether an ellipse arc sweeps any length";
    /// A table ellipse arc's gap to a full turn, at its least speed or its greatest.
    EllipseSweepRange => Lever(COINCIDENCE_RECOURSE), "whether an ellipse arc's sweep stops short of a full turn, or makes one";
    /// That gap, zero at the least speed and not at the greatest.
    EllipseSweepStraddle => Lever(COINCIDENCE_RECOURSE), "whether an ellipse arc's sweep stops short of a full turn, or makes one";
    /// A fillet leg's extent, metered against zero.
    FilletCornerArm => Sized(FILLET_LEG_EXTENT_RECOURSE), FILLET_CORNER_SUBJECT;
    /// The turn between a fillet corner's two legs, levered by the shorter leg's extent.
    FilletCornerTurn => Sized(FILLET_TURN_INBAND_RECOURSE), FILLET_CORNER_SUBJECT;
    /// The offset radius rho = R - sigma tau r of a leg's carrier, whose sign says whether the fillet swallows it.
    FilletEnclosingCarrier => Sized(FILLET_ENCLOSING_RECOURSE), FILLET_CORNER_SUBJECT;
    /// A crossing fillet's chord from the half turn, `|u₁ + u₂|`, times the run's rounding reach, against both legs' arms over the session box (`least_turn`'s conditioning).
    FilletHalfTurn => Lever(FILLET_HALF_TURN_RECOURSE), FILLET_CORNER_SUBJECT;
    /// A leg's length less the fillet's setback on it — the run the fillet leaves on that leg — at the run's linear band.
    FilletLegFit => Sized(FILLET_FIT_RECOURSE), FILLET_CORNER_SUBJECT;
    /// A tangent point's setback along its leg's carrier, at the exact-order band.
    FilletLegReach => Lever(FILLET_NO_CORNER_RECOURSE), FILLET_CORNER_SUBJECT;
    /// Whether two offset circles meet from outside.
    FilletOffsetCirclesExternal => Sized(FILLET_NO_CORNER_RECOURSE), FILLET_CORNER_SUBJECT;
    /// Whether two offset circles meet from inside.
    FilletOffsetCirclesInternal => Sized(FILLET_NO_CORNER_RECOURSE), FILLET_CORNER_SUBJECT;
    /// Whether an offset line meets an offset circle.
    FilletOffsetLineCircle => Sized(FILLET_NO_CORNER_RECOURSE), FILLET_CORNER_SUBJECT;
    /// How far a full turn reaches from its vertex, levered by its diameter.
    FullTurnReach => Sized(COINCIDENCE_RECOURSE), "whether a full turn reaches round its carrier";
    /// A full turn's signed reach from its vertex, whose sign is its turn.
    FullTurnSense => Lever(COINCIDENCE_RECOURSE), "which way a full turn runs";
    /// How far inside a segment a point falls, from whichever end is nearer.
    LineSpan => Sized(COINCIDENCE_RECOURSE), "whether a point falls inside a segment";
    /// Twice a loop's signed area, read for its sign alone.
    LoopOrientation => Lever(COINCIDENCE_RECOURSE), "which way round a loop runs";
    /// Which end of a segment a point projects nearer, as its offset along the chord from the chord's bisector.
    NearerEnd => Sized(COINCIDENCE_RECOURSE), "which end of a segment a point lies nearer";
    /// How much nearer a segment end lies to the candidate contact it settles than to the carriers' other candidate.
    OwnCandidate => Sized(COINCIDENCE_RECOURSE), "which of two candidate contacts a segment end lies nearer";
    /// A constructed arc's length, signed by the turn sense it was authored to: negative is the other arc between its ends, read back at a point scalar.
    PathArcBranch => Lever(ARC_READ_BACK_UNDECIDED_RECOURSE), "whether an arc the path built turns the way it was authored to";
    /// The lesser of the authored data's headroom below the magnitude whose rounding reaches the band and the miss's clearance of the read's own rounding: a read-back miss's defect gate.
    PathArcBranchResolution => Lever(ARC_SCENE_RESOLUTION_RECOURSE), "whether an arc's wrong branch is a defect the scene resolves";
    /// An authored bulge told apart from zero, and the way it turns.
    PathArcBulge => Lever(COINCIDENCE_RECOURSE), "which way an authored bulge turns, or whether it is zero";
    /// An authored centre's two radii told apart.
    PathArcCenterEquidistant => Sized(COINCIDENCE_RECOURSE), "whether an authored centre is as far from one end of its arc as from the other";
    /// An authored radius metered against zero.
    PathArcCenterRadius => Sized(COINCIDENCE_RECOURSE), "whether an authored radius is zero";
    /// An authored chord metered against zero.
    PathArcChord => Sized(COINCIDENCE_RECOURSE), "whether an authored chord has any length";
    /// How far a constructed arc's start, turned by its sweep, lands from its end vertex (for an arc decided inline, from that vertex moved onto its circle), read back at a point scalar.
    PathArcLanding => Lever(ARC_READ_BACK_UNDECIDED_RECOURSE), "whether an arc the path built lands on its end vertex";
    /// The lesser of the authored data's headroom below the magnitude whose rounding reaches the band and the miss's clearance of the read's own rounding: a read-back miss's defect gate.
    PathArcLandingResolution => Lever(ARC_SCENE_RESOLUTION_RECOURSE), "whether an arc's miss of its end vertex is a defect the scene resolves";
    /// How far a constructed arc's start vertex lies off its stored carrier, read back at a point scalar.
    PathArcStartOnCarrier => Lever(ARC_READ_BACK_UNDECIDED_RECOURSE), "whether an arc the path built starts on its own carrier";
    /// The lesser of the authored data's headroom below the magnitude whose rounding reaches the band and the miss's clearance of the read's own rounding: a read-back miss's defect gate.
    PathArcStartOnCarrierResolution => Lever(ARC_SCENE_RESOLUTION_RECOURSE), "whether an arc's start off its carrier is a defect the scene resolves";
    /// An authored sweep's arc length at its radius, against zero.
    PathArcSweep => Lever(COINCIDENCE_RECOURSE), "whether an authored sweep's arc length is zero";
    /// An authored sweep's arc length short of a full turn.
    PathArcSweepFull => Lever(COINCIDENCE_RECOURSE), "whether an authored sweep is short of a full turn";
    /// How far a constructed Via arc's carrier lies off the through-point it was authored by, read back at a point scalar.
    PathArcThroughPoint => Lever(ARC_READ_BACK_UNDECIDED_RECOURSE), "whether an arc the path built passes through the point it was authored through";
    /// The lesser of the authored data's headroom below the magnitude whose rounding reaches the band and the miss's clearance of the read's own rounding: a read-back miss's defect gate.
    PathArcThroughPointResolution => Lever(ARC_SCENE_RESOLUTION_RECOURSE), "whether an arc's miss of its through-point is a defect the scene resolves";
    /// A via point's lateral offset from the chord it bulges.
    PathArcViaOffset => Sized(COINCIDENCE_RECOURSE), "whether a via point lies off the chord it bulges";
    /// Whether a ray and a circle meet at all: the circle's radius against the ray's perpendicular distance from its centre.
    PathCarrierMeet => Sized(COINCIDENCE_RECOURSE), "whether a ray meets a circle";
    /// A circle's radius metered against zero.
    PathCircleRadius => Sized(COINCIDENCE_RECOURSE), "whether a circle's radius is zero";
    /// How far along its heading a leg meets the coordinate it runs to.
    PathCoordinateAhead => Sized(COORDINATE_HEADING_LEVER), "whether a leg's heading meets the coordinate it runs to ahead of the leg";
    /// How far a leg's departure stands from the coordinate it runs to.
    PathCoordinateGap => Sized(COORDINATE_GAP_LEVER), "whether a leg starts on the coordinate it runs to";
    /// How far past the box a leg's heading meets the coordinate it runs to: the gap across, over what the heading covers of it in the box's diagonal.
    PathCoordinatePastTheBox => Sized(COORDINATE_HEADING_LEVER), "whether a leg's heading meets the coordinate it runs to inside the session box";
    /// A declared target's lateral miss from the tip's direction.
    PathCollinearTarget => Sized(COINCIDENCE_RECOURSE), "whether a declared target lies on the tip's line";
    /// A directed straight leg's target's lateral miss from its run's line.
    PathContinuationTargetOffset => Sized(CONTINUATION_TARGET_LEVER), "whether a straight leg's target lies on its run's line";
    /// Where the corner sits along a STRAIGHT side's carrier — forward of the incoming anchor, or back from the arrival's.
    PathCornerAdvance => Sized(COINCIDENCE_RECOURSE), "whether the corner lies ahead of its anchor on a straight side";
    /// The same window on a CIRCULAR carrier: the swept extent from the anchor forward to the corner, levered to metres.
    PathCornerAdvanceArc => Sized(COINCIDENCE_RECOURSE), "whether the corner lies ahead of its anchor on an arc side";
    /// The swept extent from the corner forward to a circular arrival's anchor, levered to metres.
    PathCornerReachArc => Sized(COINCIDENCE_RECOURSE), "whether the corner lies short of an arc arrival's anchor";
    /// The turn between two straight sides at the corner, where the arrival has no end, levered by the fillet's radius: the length of the arc it draws.
    PathAlongTurn => Sized(FILLET_ALONG_TURN_RECOURSE), "whether the path turns from the incoming line onto the arrival's";
    /// The turn BETWEEN the two carriers at the corner, levered by the anchor separation.
    PathCornerTurn => Sized(FILLET_ANCHOR_TURN_RECOURSE), "whether the two carriers turn at the corner";
    /// The sine of the angle from the direction bound at a tip to the start tangent of a leg whose own data fix it, levered by that leg's arm. Decided at the path door alone.
    PathDepartureTurn => Lever(DEPARTURE_RECOURSE), "whether a leg leaves along the direction bound before it";
    /// A director's length metered against zero.
    PathDirectorNorm => Sized(COINCIDENCE_RECOURSE), geom_core::DIRECTION_LENGTH_SUBJECT;
    /// The same turn read off a fillet's STORED joints by the door's stored-form re-read (`seg::joint_tangency` under this name): its levers are the stored form's, not `.tangent()`.
    PathFilletJointTurn => Lever(FILLET_STORED_FORM_INBAND_RECOURSE), "whether a fillet's stored joint turns";
    /// A whole ellipse's authored semi-axis metered against zero.
    PathEllipseSemiAxis => Sized(COINCIDENCE_RECOURSE), "whether an ellipse's semi-axis is zero or negative";
    /// An authored fillet radius metered against zero.
    PathFilletRadius => Sized(COINCIDENCE_RECOURSE), "whether an authored fillet radius is zero";
    /// The cosine of a junction's turn, levered by the arriving arm; one question at both doors (`seg::junction_reverses`), asked of a junction already tangent, so neither outcome is something `.tangent()` would change, and a raw-authored loop has no path verbs.
    PathJunctionSide => Lever(COINCIDENCE_RECOURSE), "whether the path carries straight on at this junction or doubles back into a cusp";
    /// The sine of a junction's turn at the shorter leg's arm: the path door's, and validation's joint pass's (`seg::joint_tangency`).
    PathJunctionTurn => Lever(JUNCTION_TURN_LEVER), "whether the path turns at this junction";
    /// An authored leg's extent metered against zero.
    PathLegLength => Sized(LEG_LENGTH_LEVER), "whether an authored leg has any length";
    /// A stored line's miss of its own segment's end, `‖a + length·director − b‖`, read back outside the log by the door that built it (`seg::read_back_line`).
    PathLineReach => Sized(COINCIDENCE_RECOURSE), "whether a stored line's stride reaches its segment's end";
    /// How far short of a full turn a fillet's trimmed run is on an arc side with a point of its own, in metres of arc.
    PathFilletRunFull => Sized(COINCIDENCE_RECOURSE), "whether an arc side's trimmed run is short of a full turn";
    /// A rectangle's width or height metered against zero.
    PathRectangleSide => Sized(COINCIDENCE_RECOURSE), "whether a rectangle's side is zero or negative";
    /// The lever arm the seam arrival's own turn and side gates are metered through.
    PathSeamArrivalLever => Sized(COINCIDENCE_RECOURSE), "whether the seam arrival has a leg long enough to measure";
    /// The cosine of the seam arrival's turn, levered by its arm. Decided at the path door alone:
    /// the declaration rides the target, so this row and the next name the geometry's lever.
    PathSeamArrivalSide => Lever(SEAM_ARRIVAL_LEVER), "whether the seam arrival carries straight on or doubles back into a cusp";
    /// The sine of the seam arrival's turn, levered by its arm.
    PathSeamArrivalTurn => Lever(SEAM_ARRIVAL_LEVER), "whether the seam arrival turns";
    /// How far an ellipse leg's authored end lies off the ellipse through its tip.
    PathStretchEnd => Sized(COINCIDENCE_RECOURSE), "whether an ellipse leg's end lies on the ellipse through its tip";
    /// That distance, nothing read from below and something from above.
    PathStretchEndStraddle => Lever(COINCIDENCE_RECOURSE), "whether an ellipse leg's end lies on the ellipse through its tip";
    /// A stretch factor's sign, a ratio read exactly.
    PathStretchFactor => Lever(STRETCH_SIGN_LEVER), "whether a stretch factor is positive";
    /// Each semi-axis an ellipse leg's stretch gives it, against zero.
    PathStretchSemiAxis => Sized(STRETCH_FACTOR_LEVER), "whether an ellipse leg's semi-axis is positive";
    /// Whether a point lies inside a loop: the question the containment rays are tried in turn for ([`geom_core::k_stats::read_in_turn_with`]), a yes `Positive`; it has no margin of its own, and an escalation under it carries the first undecided ray's.
    PointInLoop => Lever(COINCIDENCE_RECOURSE), "whether a point lies inside a loop";
    /// How far along a containment ray a crossing falls.
    RayAdvance => Sized(COINCIDENCE_RECOURSE), "whether a crossing lies ahead on a containment ray";
    /// Which side of a containment ray a point falls on.
    RaySide => Sized(COINCIDENCE_RECOURSE), "which side of a containment ray a point lies on";
    /// The sign of the component a minted direction's axis points along, read at the least band and outside the log (audit row F43) where the other component's expression is proved zero: a sign signs the axis, Zero leaves the quotient, and an escalation is the refusal of the verb or validation that minted it.
    SegmentDirectionAxis => Lever(COINCIDENCE_RECOURSE), "which way a direction along an axis points";
    /// How far apart two straight segments' projections lie along the first one's line.
    SegmentGap => Sized(COINCIDENCE_RECOURSE), "whether two straight segments lie apart along one of them";
    /// The question a pair of segments is asked: Negative clear of each other but at a corner they share, Positive meeting at a point, Zero along a length. An answer over a box rests only on readings that are shown over the whole box. One that is not shown, and that no answer rests on, is not kept.
    SegmentsMeet => Lever(COINCIDENCE_RECOURSE), "whether two segments meet anywhere but at a corner they share";
    /// How two segments that meet at a point meet there: Positive crossing, Zero tangent, Negative at an end of one.
    SegmentsMeetHow => Lever(COINCIDENCE_RECOURSE), "whether two segments cross, touch along a tangent, or meet at an end";
    /// A segment's bow: its quarter-angle tangent, levered by its length.
    SegmentStraightness => Lever(COINCIDENCE_RECOURSE), "whether a segment is straight or an arc";
    /// A segment's length.
    VertexSeparation => Sized(COINCIDENCE_RECOURSE), "whether a segment has any length";
}

impl Gate {
    /// Whether it is a junction's gate (`path::junction_check`'s).
    pub(crate) const fn of_junction(self) -> bool {
        matches!(self, Self::PathJunctionTurn | Self::PathJunctionSide)
    }
}

/// What an escalated decision of this crate was deciding, by its key:
/// the words a report that holds only the key (a flip report,
/// `editor-core`'s one lookup over every owner's words) states. No door
/// of this crate reads it; each derives its subject from the [`Gate`]
/// its escalation carries.
#[must_use]
pub fn decision_subject(predicate: geom_core::Predicate) -> Option<&'static str> {
    Gate::of(predicate).map(Gate::subject)
}

/// An escalation, with the gate that raised it.
pub(crate) type Escalation = geom_core::decision::Escalation<Gate>;

/// [`geom_core::k_stats::check_unlogged`] under a gate.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the crate's unlogged door under a gate; each caller names its ledger row"
)]
pub(crate) fn check_unlogged<T: Decide>(
    gate: Gate,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, Escalation> {
    geom_core::k_stats::check_unlogged(gate, margin, band, ledger_row)
}
