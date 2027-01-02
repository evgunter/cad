//! Segment geometry and the named trilean predicates of validation.
//!
//! Everything here follows one rule, inherited from geom-core's Q1
//! machinery: **every margin is a length in meters**, classified against
//! the run's linear band through the [`geom_core::k_stats::decide`] funnel.
//! Angular and dimensionless questions are converted to displacements by
//! multiplying through their lever arm *in `T`* (D4 ¶1: d = r·θ — the
//! displacement an angle induces at the arm the decision turns on), so
//! no second band and no f64 extraction from `T` is ever needed. Each
//! predicate's margin and lever arm are documented at its definition.
//!
//! The pair-contact classification ([`closed_contacts`]) is the closed-form
//! simplicity core: line/line, line/arc, arc/arc, all exact. Each is read
//! behind a [`Screen`], the readings that may show it clear at once. Its
//! outcome vocabulary: a **crossing** (transversal interior contact), a
//! **touch** (isolated contact at a segment endpoint, found by reading
//! the endpoint against the other segment), a **shared vertex** (an
//! adjacent line pair's stored common vertex, a contact by
//! construction and read by nothing), a **tangency**
//! (isolated interior contact without crossing — semantically
//! indeterminate for simplicity, escalated by the caller), an
//! **overlap** (shared sub-locus of positive length on a common
//! carrier), or nothing. Ray casting ([`ray_crossings`]) reuses the same
//! carrier closed forms for the containment forest's parity test.
//!
//! A pair with an ellipse arc in it is the planar reader's
//! ([`crate::meeting`]). *Not yet*: a ray against an ellipse arc is read by
//! nothing, and answers that it is unbuilt
//! ([`RayRefusal::EllipseUnbuilt`]).

use crate::gate::{Escalation, Gate, check_unlogged};
use geom_core::k_stats::{AttemptEnd, Wanting, decide, decide_reported, straddle};
use geom_core::ladder::{Answering, Climb, Refusal, Rung, climb};
use geom_core::one_line::{OnOneLine, on_one_line_2d};
use geom_core::period::{Bounded, Exact, Extent, Period, TurnRate, TurnRows};
use geom_core::{
    Arc2, ArcSweep, Band, Circles2, Decide, Decided, Ellipse2, Expression, InfSpeed, Line2, Margin,
    MarginDiag, Point2, Real, Sign, SupSpeed, UnitVec2, Vec2,
};

use geom_brep::session_box::{Kept, PastReach, kept_past_reach};

use crate::meeting::PairUnread;
use crate::validate::{ArcCheck, EllipseCheck, SegmentKind};
use crate::{Segment, StoredSegment, Stride};

/// The left normal: `v` rotated +90° counterclockwise, (−y, x).
pub(crate) fn perp<T: Real>(v: Vec2<T>) -> Vec2<T> {
    Vec2::new(-v.y, v.x)
}

/// A classified segment of a loop: the chord data plus the carrier
/// geometry of its canonical segment.
pub(crate) struct Seg<T: Real> {
    /// Start point.
    pub a: Point2<T>,
    /// End point.
    pub b: Point2<T>,
    /// The chord vector `b − a`: zero for a full turn, whose `b` is
    /// its `a`.
    pub chord: Vec2<T>,
    /// The chord length |b − a|: definitely positive between two
    /// vertices (degeneracy is rejected before a `Seg` is built), and
    /// zero for a full turn, whose reach `Gate::VertexSeparation` decides
    /// instead.
    pub len: T,
    /// The unit chord direction `chord / len`; a full turn, which has
    /// no chord, stores its traversal heading at its vertex
    /// ([`Seg::heading_at`]). Finite and unit either way.
    pub unit: Vec2<T>,
    /// Line or arc (circular or elliptic), decided by the
    /// `Gate::SegmentStraightness` predicate.
    pub kind: SegKind<T>,
    /// How far the segment's own ends stand from `a` and `b`, where a check has said.
    pub landed: Option<Landed>,
}

/// **That a segment's own ends stand at its vertices**: its start and its stop, as its
/// carrier and its sweep place them, each within so many of the band's zeros of the
/// vertex stored there, at every member of a box.
///
/// Only the checks that show it make one, so a segment that holds one has passed them:
/// an arc's ([`check_carrier`], [`check_ellipse_ends`], [`crate::round_leg::circle_for`]),
/// and the construction's own ([`Consistency::ByConstruction`]). The pair pass hands it
/// to the reader of two spans in one plane (`crate::meeting`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Landed([u8; 2]);

impl Landed {
    /// A line runs from the one vertex to the other, and has no other ends.
    const LINE: Self = Self([0, 0]);

    /// **An arc's whose start is on its carrier and which lands on its end, each to one
    /// zero.** Its own start is its start vertex's foot, one zero from it at most. It
    /// lands as far from its own stop as it starts from its own start, so that stop is
    /// two from its end vertex: the start's miss and the landing's.
    const ARC: Self = Self([1, 2]);

    /// The start's and the stop's.
    pub(crate) fn zeros(self) -> [u8; 2] {
        self.0
    }

    /// **What the construction of an arc shows of it**: [`Self::ARC`] at an exact
    /// witness, where each end is on the carrier by an identity or by the construction's
    /// own decision at every member. At a point scalar the door's read-back leaves out
    /// what that decision admitted ([`read_back_arc`]), and there is no box whose width
    /// this would answer, so nothing is said.
    fn constructed<T: Decide>() -> Option<Self> {
        (T::WITNESS == geom_core::Witness::Exact).then_some(Self::ARC)
    }

    /// The circle's arc that [`crate::round_leg::circle_for`] has found within ε of both
    /// of its leg's vertices, and its landing within ε of its end, either way round.
    pub(crate) fn round() -> Self {
        Self::ARC
    }
}

/// A segment's classified carrier kind.
pub(crate) enum SegKind<T: Real> {
    /// A straight segment on the chord.
    Line,
    /// A circular arc.
    Arc(ArcGeom<T>),
    /// An ellipse arc.
    Ellipse(EllipseGeom<T>),
}

/// Ellipse-arc geometry: the stored carrier and sweep, and its turn.
pub(crate) struct EllipseGeom<T: Real> {
    /// The stored carrier and signed sweep.
    pub ellipse: Ellipse2<T>,
    /// Which way the arc winds about its centre, read per scalar as
    /// [`SegmentKind::Ellipse`]'s `turn` is.
    pub turn: ArcSweep,
    /// Whether it is the full turn at one vertex.
    pub full_turn: bool,
}

/// Arc geometry: the canonical segment's carrier and sweep, plus the
/// span its membership margin is written on.
pub(crate) struct ArcGeom<T: Real> {
    /// The canonical segment's carrier and signed sweep.
    pub arc: Arc2<T>,
    /// Which carrier points the arc holds.
    pub span: ArcSpan<T>,
    /// Which way the arc winds about its centre, read per scalar as
    /// [`SegmentKind::Arc`]'s `turn` is.
    pub turn: ArcSweep,
}

/// Which carrier points an arc holds ([`arc_span`]).
pub(crate) enum ArcSpan<T: Real> {
    /// An arc between two vertices, 0 < |Δθ| < 2π.
    Chord {
        /// The arc's apex (its midpoint — the point farthest from the
        /// chord).
        apex: Point2<T>,
        /// |a − apex|: the chordal span threshold for membership (a
        /// carrier point q lies on the arc iff |q − apex| ≤ this —
        /// chord length is monotone in angular distance up to π, and
        /// the apex splits the arc into two halves of angle |θ|/2 ≤ π).
        span_chord: T,
    },
    /// D1's full turn, one segment at one vertex: every carrier point,
    /// and its vertex is not an endpoint — it joins the carrier to
    /// itself, so a contact there is interior like any other.
    FullTurn,
}

/// Why a segment's shape could not be read, each arm carrying the
/// margin the predicate that refused it classified — what a caller's
/// sentence names when it reports the refusal. Everything a constructed
/// arc can be refused for ([`build_constructed_seg`]).
pub(crate) enum ShapeIssue<T: Real> {
    /// The chord is degenerate: consecutive vertices coincident at
    /// tolerance (`Gate::VertexSeparation` classified Zero — or Negative,
    /// unreachable for a true distance but mapped here defensively).
    Degenerate {
        /// The chord length |b − a|, meters.
        margin: T,
    },
    /// A full turn reaches nowhere: its carrier is below the band or
    /// its sweep is nothing (`Gate::FullTurnReach` classified Zero, or
    /// `Gate::FullTurnSense` did after it).
    DegenerateTurn {
        /// The turn's signed reach 2r·Δθ/2π, meters.
        margin: T,
    },
    /// The arc is within tolerance of a full circle
    /// (`Gate::ArcDiameterClearance` classified Zero — or Negative, only
    /// reachable through rounding at the boundary).
    NearFull {
        /// The diameter clearance 2r − |a − apex|, meters.
        margin: T,
    },
    /// The arc's radius, or an ellipse arc's longer semi-axis, is past what
    /// the kernel reads at this tolerance ([`length_within_reach`]).
    PastRoundingReach(PastReach),
    /// A classification landed in the ambiguity band or was poisoned.
    Escalated(Escalation),
}

#[cfg(test)]
impl<T: Real> ShapeIssue<T> {
    /// The decision that refused the segment, as the run's own funnel
    /// recorded it.
    pub(crate) fn decision(&self) -> geom_core::Predicate {
        match self {
            Self::Degenerate { .. } => Gate::VertexSeparation.erased(),
            Self::DegenerateTurn { .. } => Gate::FullTurnReach.erased(),
            Self::NearFull { .. } => Gate::ArcDiameterClearance.erased(),
            Self::PastRoundingReach(_) => geom_brep::SessionBoxRead::StoredReach.erased(),
            Self::Escalated(e) => e.decision().erased(),
        }
    }
}

/// Why a table's segment could not be built: its shape, or its stored
/// arc against its vertices ([`build_seg`] under [`Consistency::Decide`]).
pub(crate) enum SegIssue<T: Real> {
    /// The segment's shape ([`ShapeIssue`]).
    Shape(ShapeIssue<T>),
    /// The stored arc disagrees with its vertices: one of validation's
    /// three consistency checks classified the stored carrier or sweep
    /// definitely off (`Gate::ArcStartOnCarrier`, `Gate::ArcLanding`,
    /// `Gate::ArcSweepRange`).
    Inconsistent {
        /// Which check refused it.
        check: ArcCheck,
    },
    /// A difference check (`Gate::ArcStartOnCarrier`, `Gate::ArcLanding`)
    /// classified the stored arc off its vertices, at a magnitude whose
    /// `f64` rounding is itself past the band: the scene cannot read
    /// that difference, so the reading is not a statement about the
    /// input (`Gate::ArcCarrierResolution` classified the headroom Zero or
    /// Negative).
    BelowSceneResolution {
        /// Which check read the difference.
        check: ArcCheck,
        /// What that check classified.
        margin: MarginDiag,
        /// What `Gate::ArcCarrierResolution` classified
        /// ([`resolves`]'s margin).
        headroom: MarginDiag,
    },
    /// The stored ellipse arc disagrees with its vertices, or has no
    /// carrier: [`SegIssue::Inconsistent`]'s reading of an ellipse.
    InconsistentEllipse {
        /// Which check refused it.
        check: EllipseCheck,
    },
    /// [`SegIssue::BelowSceneResolution`]'s reading of an ellipse
    /// (`Gate::EllipseCarrierResolution`).
    EllipseBelowSceneResolution {
        /// Which check read the difference.
        check: EllipseCheck,
        /// What that check classified.
        margin: MarginDiag,
        /// What `Gate::EllipseCarrierResolution` classified.
        headroom: MarginDiag,
    },
}

impl<T: Real> From<ShapeIssue<T>> for SegIssue<T> {
    fn from(issue: ShapeIssue<T>) -> Self {
        Self::Shape(issue)
    }
}

impl<T: Real> SegIssue<T> {
    /// An escalation, as a table segment's refusal.
    fn escalated(source: Escalation) -> Self {
        Self::Shape(ShapeIssue::Escalated(source))
    }

    /// The decision that refused the segment ([`ShapeIssue::decision`]).
    #[cfg(test)]
    pub(crate) fn decision(&self) -> geom_core::Predicate {
        match self {
            Self::Shape(issue) => issue.decision(),
            Self::Inconsistent { check } => check.gate().erased(),
            Self::BelowSceneResolution { .. } => Gate::ArcCarrierResolution.erased(),
            Self::InconsistentEllipse { check } => check.gate().erased(),
            Self::EllipseBelowSceneResolution { .. } => Gate::EllipseCarrierResolution.erased(),
        }
    }
}

/// The chord frame of the segment a → b: its length, chord vector and
/// unit direction — computed ONCE, in one spelling, for every
/// expression the segment's own predicates ([`build_seg`]) write on it.
pub(crate) struct ChordFrame<T: Real> {
    /// |b − a|.
    pub len: T,
    /// b − a.
    pub chord: Vec2<T>,
    /// (b − a) / |b − a|.
    pub unit: Vec2<T>,
}

impl<T: Real> ChordFrame<T> {
    /// The frame of a → b. Total: a zero-length chord yields a poisoned
    /// unit, which the `Gate::VertexSeparation` gate in
    /// [`build_seg`] refuses before anything reads them.
    pub(crate) fn of(a: Point2<T>, b: Point2<T>) -> Self {
        let len = a.distance(b);
        let chord = b - a;
        let unit = chord / len;
        Self { len, chord, unit }
    }

    /// The segment a → b of this frame, of kind `kind`.
    fn seg(
        self,
        a: Point2<T>,
        b: Point2<T>,
        (kind, landed): (SegKind<T>, Option<Landed>),
    ) -> Seg<T> {
        Seg {
            a,
            b,
            chord: self.chord,
            len: self.len,
            unit: self.unit,
            kind,
            landed,
        }
    }
}

/// Whether [`build_seg`] decides an arc's three consistency checks
/// (D1): a table's arcs are checked here, and an arc a construction
/// built was checked by the door that built it, at its scalar, so the
/// checks are not decided again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Consistency {
    /// Decide the three checks (a table: data no construction produced
    /// — the fixture door, a hand-built loop, a walk, a pinned
    /// lift).
    Decide,
    /// The arc is the construction's own output, proved over the reals
    /// by its construction (its own predicate, such as a `Center` arc's
    /// `Gate::PathArcCenterEquidistant`, or the identities its lowering
    /// registers) and checked at its scalar: at an exact witness by
    /// those registered identities, at a point scalar by the door's
    /// read-back ([`read_back_arc`]).
    /// Passed by every validation of a constructed loop
    /// ([`crate::ConstructedProfile`]) and by the path door's re-read of
    /// the fillet arcs it has just lowered.
    ByConstruction,
}

/// Builds and classifies a segment from its endpoints and its stored
/// canonical segment. An arc's carrier and sweep are the stored ones,
/// verified against the endpoints here and never re-derived from them.
///
/// Predicates fired, in order:
///
/// - **`Gate::VertexSeparation`** — margin: the chord length |b − a|
///   (meters, a direct displacement; no lever arm). Zero ⇒ degenerate
///   segment (the Q1 sliver semantics: within band ⇒ escalation).
/// - **`Gate::ArcSweepRange`** (arcs only, and only under
///   [`Consistency::Decide`], refused typed as the consistency checks
///   below are) — two margins, in meters at the radius: the arc length
///   r·Δθ, definitely nonzero (`Gate::ArcSweepLength`; its sign is the turn
///   sense), then the gap r·(2π − |Δθ|) to a full turn (the turn rule),
///   which must be definitely short: 0 < |Δθ| < 2π. A full turn
///   is refused here: between two vertices it is a zero chord,
///   and D1's full turn is one segment at one vertex
///   ([`build_loop_seg`]'s other arm). Asked before the straightness
///   read because that read's tan(Δθ/4) is 4π-periodic: a sweep of
///   4π + δ bows like δ, and would read as δ's chord.
/// - **`Gate::SegmentStraightness`** — margin: the signed sagitta
///   s = (L/2)·tan(Δθ/4) (meters): the apex's offset from the chord,
///   zero for a stored line. This is the dimensionless quarter-sweep
///   tangent acting through its lever arm, the half-chord L/2. Zero ⇒
///   line (the arc is chord-coincident at tolerance, and its carrier is
///   not carried); a definite sign ⇒ arc with that turn sense, which is
///   the sweep's own sign over the range just asked; in-band ⇒ a sliver
///   arc, escalated.
/// - **The rounding reach** (arcs read as arcs, [`length_within_reach`]):
///   the radius against the longest that the kernel reads at this tolerance,
///   refused typed ([`ShapeIssue::PastRoundingReach`]) ahead of every check
///   that reads the circle, whoever builds the segment.
/// - **The difference checks** (arcs read as arcs, and only under
///   [`Consistency::Decide`]; with `Gate::ArcSweepRange`, D1's table arcs
///   "verified at validate as ε-decisions"), each refused typed
///   ([`SegIssue::Inconsistent`]) on a definite answer it does not
///   accept:
///   - **`Gate::ArcStartOnCarrier`** — margin: ‖a − c‖ − r (meters,
///     direct; [`Arc2::rim`]). Zero ⇒ the start lies on the carrier.
///   - **`Gate::ArcLanding`** — margin: ‖point_from(a, 1) − b‖ (meters,
///     direct; [`Arc2::landing`]). Zero ⇒ the start, turned by the
///     sweep about the centre, lands on the end.
/// - **`Gate::ArcDiameterClearance`** (arcs only) — margin:
///   2r − |a − apex| = 2r·cos²(|Δθ|/4)/(1 + sin(|Δθ|/4)) (meters,
///   computed in the second form, which does not cancel near a full
///   turn as `1 − sin(|Δθ|/4)` does): how far the arc's half-span chord sits below the
///   carrier diameter, ≈ L²/(16r) for a near-full arc of
///   endpoint chord L. Zero ⇒ the arc is within tolerance of a full
///   circle — rejected as [`ShapeIssue::NearFull`] (the angular gap g
///   satisfies r·g²/16 ≤ ε, so the complement is a sliver and
///   `arc_span`'s chordal-defect margins would compress arc-length
///   distances by cos(θ/4) ≤ √(ε/r) — false-coincidence territory;
///   review finding, M2 PR 2 fix pass); in-band ⇒ escalated. This gate
///   keeps `arc_span`'s Zero an honest positive claim — see its docs
///   for the residual √(2rε/K) endpoint-zone bound that survives the
///   gate.
///
/// An ellipse arc is read by [`classify_ellipse`], under the same
/// `Gate::VertexSeparation` and `Gate::SegmentStraightness` and its own
/// consistency gates.
pub(crate) fn build_seg<T: Decide>(
    a: Point2<T>,
    b: Point2<T>,
    segment: Segment<T>,
    consistency: Consistency,
    band: Band,
) -> Result<Seg<T>, SegIssue<T>> {
    match consistency {
        Consistency::Decide => classify(
            a,
            b,
            segment,
            band,
            ArcChecks {
                range: |arc| sweep_range(arc, Range::Chord, band),
                carrier: |arc| check_carrier(arc, a, b, band),
            },
            |ellipse| check_ellipse(ellipse, a, b, Range::Chord, band),
        ),
        Consistency::ByConstruction => {
            build_constructed_seg(a, b, segment, band).map_err(SegIssue::Shape)
        }
    }
}

/// **A classified segment with the segment it was read off**, as the
/// loop stores it (a table's [`Segment`], or a [`crate::ConstructedSegment`]
/// with the directions its construction recorded): the one value
/// [`validated_kind`] reads, so a classification is never read beside
/// another segment's record.
pub(crate) struct Classified<T: Real, S> {
    /// The classification.
    pub seg: Seg<T>,
    /// The segment as stored.
    pub stored: S,
}

/// Builds and classifies segment `k` of the loop `vertices` /
/// `segments` ([`build_seg`] with the loop's arity in hand): a loop of
/// one vertex holding an arc is D1's full turn ([`crate::validate::is_full_turn`]),
/// read by [`full_turn`]; every other segment runs from vertex `k` to
/// vertex `k + 1 (mod n)` through [`build_seg`] — a one-vertex LINE
/// included, whose zero chord `Gate::VertexSeparation` refuses.
pub(crate) fn build_loop_seg<T: Decide, S: StoredSegment<T>>(
    vertices: &[Point2<T>],
    segments: &[S],
    k: usize,
    consistency: Consistency,
    band: Band,
) -> Result<Classified<T, S>, SegIssue<T>> {
    let stored = segments[k];
    Ok(Classified {
        seg: classify_loop_seg(vertices, segments, k, consistency, band)?,
        stored,
    })
}

/// [`build_loop_seg`]'s classification.
fn classify_loop_seg<T: Decide, S: StoredSegment<T>>(
    vertices: &[Point2<T>],
    segments: &[S],
    k: usize,
    consistency: Consistency,
    band: Band,
) -> Result<Seg<T>, SegIssue<T>> {
    let a = vertices[k];
    match segments[k].segment() {
        Segment::Arc(arc) if crate::validate::is_full_turn(segments) => match consistency {
            Consistency::Decide => full_turn(a, arc, band, |arc| {
                check_carrier(arc, a, a, band)?;
                sweep_range(arc, Range::FullTurn, band)
            }),
            // No door constructs a full turn yet, so nothing has yet
            // shown a construction that writes one exactly (its start
            // on its carrier, |Δθ| = 2π): this arm decides the turn's
            // reach and sense and trusts the rest, like every
            // constructed arc. `circle-lowers-to-one-segment` owns that
            // construction and its proof.
            Consistency::ByConstruction => full_turn(a, arc, band, |_| Ok(())),
        },
        Segment::Ellipse(ellipse) if crate::validate::is_full_turn(segments) => match consistency {
            Consistency::Decide => {
                check_ellipse(ellipse, a, a, Range::FullTurn, band)
                    .map_err(|refusal| past_reach_or(refusal, ellipse, &[], band))?;
                full_turn_ellipse(a, ellipse, band).map_err(SegIssue::Shape)
            }
            // `ellipse` writes one from an axis end of its own ellipse
            // through ΔE = 2π, and reads that end back
            // (`path::ellipse::whole`): this arm trusts it.
            Consistency::ByConstruction => {
                full_turn_ellipse(a, ellipse, band).map_err(SegIssue::Shape)
            }
        },
        segment => build_seg(
            a,
            vertices[(k + 1) % vertices.len()],
            segment,
            consistency,
            band,
        ),
    }
}

/// **A full turn at one vertex** (D1: the loop's one segment, from its
/// vertex `a` back to it through |Δθ| = 2π) — [`build_seg`]'s
/// questions where a full turn has no chord to write them on, under
/// predicate names of their own:
///
/// - **`Gate::FullTurnReach`** — margin: the turn's reach from its vertex,
///   |m| with m = 2r·Δθ/2π (meters: the sweep as a fraction of a turn,
///   metered at a diameter per turn, which no fraction's reach falls
///   short of — the diameter at |Δθ| = 2π). Zero ⇒
///   degenerate (a carrier below the band, or a sweep of nothing).
/// - **`Gate::FullTurnSense`** — margin: m itself, the antipode's signed
///   offset from the tangent at the vertex (the sagitta, whose limit a
///   chord arc's (L/2)·tan(Δθ/4) is). Its sign is the turn; its
///   magnitude was just decided Positive, so Zero is unreachable and
///   is refused as degenerate rather than read as a line.
/// - **The rounding reach**, as [`build_seg`] states it.
/// - **The consistency checks** (under [`Consistency::Decide`]), as
///   [`build_seg`] states them with `b = a`, except that
///   **`Gate::ArcSweepLength`** and **`Gate::ArcSweepRange`** read the same
///   two margins, the second ACCEPTING a whole turn — |Δθ| = 2π — refusing short of it or past it (a
///   landing two turns round is Zero at `Gate::ArcLanding`).
///
/// No `Gate::ArcDiameterClearance`: a full turn is the circle that gate
/// keeps chord arcs short of. Its span is [`ArcSpan::FullTurn`]: every
/// carrier point, the vertex included, so a contact at or near the
/// vertex is interior. Its chord frame is the finite one [`Seg`]
/// documents (zero chord, zero length, the heading at the vertex).
pub(crate) fn full_turn<T: Decide, E: From<ShapeIssue<T>>>(
    a: Point2<T>,
    arc: Arc2<T>,
    band: Band,
    check: impl FnOnce(Arc2<T>) -> Result<(), E>,
) -> Result<Seg<T>, E> {
    let turn = full_turn_sense(arc.sweep, arc.radius, band)?;
    length_within_reach(Kept::Radius, arc.radius, &[], band)?;
    check(arc)?;
    // A table's radius is known positive only past its check, and the turn is
    // the sweep's sign only over a positive one.
    arc.debug_assert_turn(turn);
    Ok(full_turn_seg(
        a,
        SegKind::Arc(ArcGeom {
            arc,
            span: ArcSpan::FullTurn,
            turn,
        }),
    ))
}

/// [`full_turn`] of an ellipse: the same two gates, metered at twice the
/// lesser semi-axis, which no full turn of the ellipse reaches less
/// than. A table's facts are its caller's to have checked first
/// ([`check_ellipse`]).
fn full_turn_ellipse<T: Decide>(
    a: Point2<T>,
    ellipse: Ellipse2<T>,
    band: Band,
) -> Result<Seg<T>, ShapeIssue<T>> {
    let turn = full_turn_sense(ellipse.sweep, ellipse.semi_min(), band)?;
    ellipse.debug_assert_turn(turn);
    length_within_reach(Kept::SemiAxis, ellipse.semi_max(), &[], band)?;
    Ok(full_turn_seg(
        a,
        SegKind::Ellipse(EllipseGeom {
            ellipse,
            turn,
            full_turn: true,
        }),
    ))
}

/// A full turn's reach and sense ([`full_turn`]), at `radius` metres a
/// radian of the sweep.
fn full_turn_sense<T: Decide, E: From<ShapeIssue<T>>>(
    sweep: T,
    radius: T,
    band: Band,
) -> Result<ArcSweep, E> {
    let escalated = |source| E::from(ShapeIssue::Escalated(source));
    let reach = Margin::metered(sweep / T::tau(), InfSpeed::new(radius + radius));
    let m = reach.value();
    match decide(Gate::FullTurnReach, Margin::of(m.abs()), band).map_err(escalated)? {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(ShapeIssue::DegenerateTurn { margin: m }.into()),
    }
    let sense = decide(Gate::FullTurnSense, reach, band).map_err(escalated)?;
    crate::sugar::turn_sense(sense).ok_or_else(|| ShapeIssue::DegenerateTurn { margin: m }.into())
}

/// The segment at the one vertex `a` of the full turn `kind`.
fn full_turn_seg<T: Real>(a: Point2<T>, kind: SegKind<T>) -> Seg<T> {
    let heading = heading_on(&kind, a, Vec2::zero());
    Seg {
        a,
        b: a,
        chord: Vec2::zero(),
        len: T::zero(),
        unit: heading,
        kind,
        // A full turn has no ends.
        landed: None,
    }
}

/// Which sweeps [`sweep_range`] accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Range {
    /// 0 < |Δθ| < 2π: an arc between two vertices.
    Chord,
    /// |Δθ| = 2π: the full turn at one vertex.
    FullTurn,
}

/// [`build_seg`] of a constructed arc's segment
/// ([`Consistency::ByConstruction`]), its shape alone: no consistency check
/// is decided, so the error type has no arm for one.
pub(crate) fn build_constructed_seg<T: Decide>(
    a: Point2<T>,
    b: Point2<T>,
    segment: Segment<T>,
    band: Band,
) -> Result<Seg<T>, ShapeIssue<T>> {
    classify(
        a,
        b,
        segment,
        band,
        ArcChecks {
            range: |_| Ok(()),
            carrier: |_| Ok(Landed::constructed::<T>()),
        },
        |_| Ok(Landed::constructed::<T>()),
    )
}

/// An arc's consistency checks, as [`classify`] asks them: `range` on
/// its stored sweep before the straightness read, which a sweep outside
/// the range would fool, and `carrier` once it is read as an arc.
struct ArcChecks<R, C> {
    range: R,
    carrier: C,
}

/// [`build_seg`]'s body, with the consistency checks of each kind: an
/// ellipse arc's all at once, ahead of every reading of its shape
/// ([`check_ellipse`]).
fn classify<T: Decide, E: From<ShapeIssue<T>>>(
    a: Point2<T>,
    b: Point2<T>,
    segment: Segment<T>,
    band: Band,
    checks: ArcChecks<
        impl FnOnce(Arc2<T>) -> Result<(), E>,
        impl FnOnce(Arc2<T>) -> Result<Option<Landed>, E>,
    >,
    ellipse_check: impl FnOnce(Ellipse2<T>) -> Result<Option<Landed>, E>,
) -> Result<Seg<T>, E> {
    let escalated = |source| E::from(ShapeIssue::Escalated(source));
    let frame = ChordFrame::of(a, b);
    let len = frame.len;
    match decide(Gate::VertexSeparation, Margin::of(len), band).map_err(escalated)? {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => {
            return Err(ShapeIssue::Degenerate { margin: len }.into());
        }
    }
    // The decision is fired for every segment, since the K stream
    // records it for every segment, but only an arc's is read: a stored
    // line has no turn for its margin to report.
    let (arc, bow) = match segment {
        Segment::Line => (None, T::zero()),
        Segment::Arc(arc) => {
            (checks.range)(arc)?;
            (Some(arc), arc.quarter_tan())
        }
        Segment::Ellipse(ellipse) => {
            let landed = ellipse_check(ellipse).map_err(|refusal| {
                let shape = [
                    (Gate::VertexSeparation, len),
                    (Gate::SegmentStraightness, off_chord(a, ellipse)),
                ];
                past_reach_or(refusal, ellipse, &shape, band)
            })?;
            let landed = match classify_ellipse(a, len, ellipse, band)? {
                SegKind::Line => (SegKind::Line, Some(Landed::LINE)),
                kind => (kind, landed),
            };
            return Ok(frame.seg(a, b, landed));
        }
    };
    let bow = sagitta(bow, len);
    let straightness = decide(Gate::SegmentStraightness, bow, band).map_err(escalated)?;
    // A stored arc whose straightness reads Zero is a line.
    let turn = crate::sugar::turn_sense(straightness);
    let landed = match (arc, turn) {
        (None, _) | (Some(_), None) => (SegKind::Line, Some(Landed::LINE)),
        (Some(arc), Some(turn)) => {
            let span = arc.angle_swept(turn);
            // 2r − |a − apex| with |a − apex| = 2r·sin(|Δθ|/4), spelled
            // on the carrier as 2r·cos²(|Δθ|/4)/(1 + sin(|Δθ|/4)): the
            // chord-scale apex carries tan(|Δθ|/4), whose relative error
            // grows as 1/(2π − |Δθ|) near a full turn, and
            // 1 − sin(|Δθ|/4) cancels there.
            let quarter = span * T::from_f64(0.25);
            let clearance =
                (arc.radius + arc.radius) * quarter.cos().powi(2) / (T::one() + quarter.sin());
            let shape = [
                (Gate::VertexSeparation, len),
                (Gate::SegmentStraightness, bow.value()),
                (Gate::ArcDiameterClearance, clearance),
            ];
            length_within_reach(Kept::Radius, arc.radius, &shape, band)?;
            let landed = (checks.carrier)(arc)?;
            let apex = arc.apex(a, b);
            let span_chord = a.distance(apex);
            match decide(Gate::ArcDiameterClearance, Margin::of(clearance), band)
                .map_err(escalated)?
            {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => {
                    return Err(ShapeIssue::NearFull { margin: clearance }.into());
                }
            }
            let kind = SegKind::Arc(ArcGeom {
                arc,
                span: ArcSpan::Chord { apex, span_chord },
                turn,
            });
            (kind, landed)
        }
    };
    Ok(frame.seg(a, b, landed))
}

/// **An ellipse arc between two vertices, classified**: a line where its
/// `Gate::SegmentStraightness` reads Zero, and otherwise an ellipse arc
/// with that sign's turn.
///
/// The margin is the signed deviation of the arc from its chord,
/// `±‖m‖·2·sin²(ΔE/4)`, with `m` the centre-to-apex vector (the apex the
/// arc's midpoint in the anomaly) and the sign the sweep's: the distance
/// from the chord's midpoint to the apex. **It bounds the arc's distance
/// from its chord as point sets**: the arc's point at `t` from the apex
/// is `centre + m·cos t + d·sin t`, `d` conjugate to `m`, and the chord
/// holds `centre + m·cos(ΔE/2) + d·sin t`, `‖m‖·(cos t − cos(ΔE/2))` from
/// it. The apex's *perpendicular* offset, which a circular arc's sagitta
/// is, bounds nothing here: a slender ellipse's arc round its sharp end
/// runs past its chord's end by far more than it stands off the chord's
/// line. On a circle the two are one number. A sweep past a half turn
/// never reads Zero, its deviation being at least the lesser semi-axis.
///
/// **It reads the carrier and the sweep, and nothing of the stored
/// end**, so it says what the segment is only once the end is known to be
/// the arc's: a table's facts are decided ahead of it ([`check_ellipse`]),
/// which puts each vertex within the band of the arc's own end. An arc's
/// sagitta is read off the stored chord, which a far end lengthens.
///
/// No `Gate::ArcDiameterClearance`: that keeps honest a reading of a
/// circle's span off its chord. The planar reader places a point on an
/// ellipse arc by its own parameter and against the arc's two ends, so an
/// arc a sliver short of a turn needs no refusal of its own: its closing
/// segment is read against it like any other.
fn classify_ellipse<T: Decide>(
    a: Point2<T>,
    len: T,
    ellipse: Ellipse2<T>,
    band: Band,
) -> Result<SegKind<T>, ShapeIssue<T>> {
    let deviation = off_chord(a, ellipse);
    let straightness = decide(Gate::SegmentStraightness, Margin::of(deviation), band)
        .map_err(ShapeIssue::Escalated)?;
    let Some(turn) = crate::sugar::turn_sense(straightness) else {
        return Ok(SegKind::Line);
    };
    ellipse.debug_assert_turn(turn);
    let shape = [
        (Gate::VertexSeparation, len),
        (Gate::SegmentStraightness, deviation),
    ];
    length_within_reach(Kept::SemiAxis, ellipse.semi_max(), &shape, band)?;
    Ok(SegKind::Ellipse(EllipseGeom {
        ellipse,
        turn,
        full_turn: false,
    }))
}

/// [`classify_ellipse`]'s signed deviation, of an arc that starts at `a`.
fn off_chord<T: Decide>(a: Point2<T>, ellipse: Ellipse2<T>) -> T {
    let half = T::from_f64(0.5);
    let apex = ellipse.phase_from(ellipse.phase_at(a), half);
    let quarter = (ellipse.sweep * T::from_f64(0.25)).sin();
    (ellipse.on_phase(apex) - ellipse.centre).norm() * (quarter * quarter.abs()) * T::from_f64(2.0)
}

/// **A table ellipse arc's `refusal`, or that its longer semi-axis is past
/// what is read** ([`length_within_reach`], with its `shape`): past it the
/// arc's facts are read no better than its rounding, so what they say is no
/// cause to name. It is asked of a refusal and not ahead of the facts, since
/// they decide whether the arc is a line, which no length refuses.
fn past_reach_or<T: Decide, E: From<ShapeIssue<T>>>(
    refusal: E,
    ellipse: Ellipse2<T>,
    shape: &[(Gate, T)],
    band: Band,
) -> E {
    length_within_reach(Kept::SemiAxis, ellipse.semi_max(), shape, band)
        .map_or_else(E::from, |()| refusal)
}

/// **An arc's radius, or an ellipse arc's longer semi-axis, is one that the
/// kernel reads at this tolerance** (`geom_brep::SessionBoxRead::StoredReach`,
/// the geom-core README, "Stored lengths"): the length alone against the
/// half-extent that a stored carrier may reach.
///
/// A swept wall or a cap's edge keeps the arc's carrier, and the certification
/// of either refuses one that reaches past this wherever it is placed. So the
/// profile says it, before any reading of the arc against another. Within the
/// bound a carrier read from its stored centre rounds inside the band's
/// headroom, and nothing that reads one here asks how large it is.
///
/// **It is asked where a segment is made an arc** ([`classify`],
/// [`full_turn`] and their ellipses), so there is no other way to hold one.
///
/// `shape` holds the lengths that made it one, each by its gate, for the
/// refusal alone: the tolerance at which the length would be read is named
/// only where they would all still be definite.
fn length_within_reach<T: Decide>(
    what: Kept,
    length: T,
    shape: &[(Gate, T)],
    band: Band,
) -> Result<(), ShapeIssue<T>> {
    let Some(past) = kept_past_reach(what, length, band) else {
        return Ok(());
    };
    let read: Result<Vec<MarginDiag>, Escalation> = (shape.iter())
        .map(|&(gate, m)| decide_reported(gate, Margin::of(m), band).map(|read| read.margin))
        .collect();
    Err(ShapeIssue::PastRoundingReach(match read {
        Ok(margins) => past.beside(margins, band.k()),
        // Not a segment here, nor at any wider band.
        Err(_) => PastReach {
            admitted_from: None,
            ..past
        },
    }))
}

/// **`Gate::ArcCarrierResolution`** — whether a difference a consistency
/// check read at magnitude `scale` is one the scene can read at all.
/// Margin: the run's rounding reach less `scale` (meters,
/// [`reach_headroom`]). Positive ⇒ the check's definite answer stands; Zero
/// or Negative ⇒ the answer may be the representation's rounding, and
/// the refusal is [`SegIssue::BelowSceneResolution`], not an
/// inconsistency. It names a refusal: nothing is admitted or refused by it.
fn resolves<T: Decide>(
    check: ArcCheck,
    margin: MarginDiag,
    scale: T,
    band: Band,
) -> Result<(), SegIssue<T>> {
    match unresolved(Gate::ArcCarrierResolution, scale, band)? {
        None => Ok(()),
        Some(headroom) => Err(SegIssue::BelowSceneResolution {
            check,
            margin,
            headroom,
        }),
    }
}

/// The headroom `gate` read, where the scene cannot read a difference
/// taken at `scale` ([`resolves`]'s question, of either kind of carrier).
fn unresolved<T: Decide>(
    gate: Gate,
    scale: T,
    band: Band,
) -> Result<Option<MarginDiag>, SegIssue<T>> {
    let read = decide_reported(gate, Margin::of(reach_headroom(scale, band)), band)
        .map_err(SegIssue::escalated)?;
    Ok(match read.sign {
        Sign::Positive => None,
        Sign::Zero | Sign::Negative => Some(read.margin),
    })
}

/// **A table ellipse's semi-axes, each positive** (`Gate::EllipseSemiAxis`),
/// decided ahead of every reading that divides by one or is metered by
/// the lesser. They may be as near each other as they like: which form a
/// nearly round arc is stored as is asked once its joints are known
/// ([`crate::round_leg`]).
fn check_semi_axes<T: Decide>(ellipse: Ellipse2<T>, band: Band) -> Result<(), SegIssue<T>> {
    let positive = |semi: T| match decide(Gate::EllipseSemiAxis, Margin::of(semi), band)
        .map_err(SegIssue::escalated)?
    {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(SegIssue::InconsistentEllipse {
            check: EllipseCheck::SemiAxis,
        }),
    };
    positive(ellipse.semi_u)?;
    positive(ellipse.semi_v)
}

/// **A table ellipse arc's facts**, all of them, ahead of every reading
/// that takes one for granted: its semi-axes ([`check_semi_axes`]), its
/// sweep's range ([`ellipse_sweep_range`]) and its two vertices
/// ([`check_ellipse_ends`]).
fn check_ellipse<T: Decide>(
    ellipse: Ellipse2<T>,
    a: Point2<T>,
    b: Point2<T>,
    range: Range,
    band: Band,
) -> Result<Option<Landed>, SegIssue<T>> {
    check_semi_axes(ellipse, band)?;
    ellipse_sweep_range(ellipse, range, band)?;
    check_ellipse_ends(ellipse, a, b, band)
}

/// **A table ellipse arc's two difference checks against its ends `a`
/// and `b`**, each in metres and each one reading of both ends, so an arc
/// and its reverse get one verdict:
///
/// - `Gate::EllipseEndsOnCarrier`: how far the farther of the two is off
///   the carrier, read from below ([`Ellipse2::off_carrier_at_least`]) and
///   from above ([`Ellipse2::off_carrier`]). It is off where the lower
///   reading is past the band, on where the upper one is within ε, and
///   undecided where they part (`Gate::EllipseEndsStraddle`), at a tip as
///   sharp as the offset is long. An arc of a circle asks its start alone,
///   since a circle's landing holds the end to it. An ellipse asks both
///   under their own check, which names the fact that fails.
/// - `Gate::EllipseLanding`: the greater of how far the arc from `a`
///   lands from `b` and how far the reversed arc from `b` lands from `a`.
///   One shift of the anomaly is as many times longer at one end than at
///   the other as the ellipse is faster there, so the two differ, and a
///   reader starts from either.
///
/// A definite difference is refused as unreadable where the greatest
/// coordinate passes the rounding reach ([`reach_headroom`]). The first
/// check refuses on its lower reading, which is never over the distance, so
/// it carries the coordinate as it is. The second carries it from the slower
/// end to the faster by the ratio of their speeds, which the scale counts.
fn check_ellipse_ends<T: Decide>(
    ellipse: Ellipse2<T>,
    a: Point2<T>,
    b: Point2<T>,
    band: Band,
) -> Result<Option<Landed>, SegIssue<T>> {
    let scale = (ellipse.semi_max())
        .max(reach(ellipse.centre))
        .max(reach(a))
        .max(reach(b));
    let speed = |p| ellipse.conjugate(ellipse.phase_at(p)).norm();
    let (at_a, at_b) = (speed(a), speed(b));
    let there = ellipse.landing(a).distance(b);
    let back = ellipse.reversed().landing(b).distance(a);
    let carrier = EllipseCheck::OnCarrier;
    let read = |difference: T, check: EllipseCheck| {
        decide_reported(check.gate(), Margin::of(difference), band).map_err(SegIssue::escalated)
    };
    let least = (ellipse.off_carrier_at_least(a)).max(ellipse.off_carrier_at_least(b));
    let below = read(least, carrier)?;
    if below.sign != Sign::Zero {
        return Err(refused_ellipse(carrier, below.margin, scale, band));
    }
    let above = read(ellipse.off_carrier(a).max(ellipse.off_carrier(b)), carrier)?;
    if above.sign != Sign::Zero {
        let source = straddle(Gate::EllipseEndsStraddle, below, above, band);
        return Err(SegIssue::escalated(source));
    }
    let landed = read(there.max(back), EllipseCheck::Landing)?;
    if landed.sign != Sign::Zero {
        let scale = scale * (at_a.max(at_b) / at_a.min(at_b));
        let check = EllipseCheck::Landing;
        return Err(refused_ellipse(check, landed.margin, scale, band));
    }
    Ok(Some(Landed::ARC))
}

/// The refusal of an ellipse arc's definite difference `margin`, read at
/// `scale`: that its data disagree, or that the scene cannot read it.
fn refused_ellipse<T: Decide>(
    check: EllipseCheck,
    margin: MarginDiag,
    scale: T,
    band: Band,
) -> SegIssue<T> {
    match unresolved(Gate::EllipseCarrierResolution, scale, band) {
        Err(escalated) => escalated,
        Ok(None) => SegIssue::InconsistentEllipse { check },
        Ok(Some(headroom)) => SegIssue::EllipseBelowSceneResolution {
            check,
            margin,
            headroom,
        },
    }
}

/// [`resolves`]'s margin: how far `scale` stands inside the run's rounding
/// reach ([`Band::rounding_reach`]), meters.
fn reach_headroom<T: Real>(scale: T, band: Band) -> T {
    band.rounding_reach().at::<T>() - scale
}

/// **A table arc's radius is positive, decided** (`Gate::ArcRadius`, margin
/// the stored radius, meters), ahead of every reading of a point
/// against it ([`check_carrier`]): a table is the one door a radius
/// enters by that no gate decided, and one that is not definitely
/// positive is no carrier for the start to lie on, refused under its
/// own check ([`ArcCheck::Radius`]). Every gap past it holds
/// [`Arc2::radius`]'s "positive in value" as a decided fact, so its
/// `‖w‖ + radius` is not zero at a point of the carrier. The shape
/// readings ahead of it (the arc's length and straightness) take the
/// radius as a factor and no gap.
///
/// A sweep that mints a wall's radius from a validated arc's on the same
/// band stands on this decision.
fn radius_positive<T: Decide>(arc: Arc2<T>, band: Band) -> Result<(), SegIssue<T>> {
    let radius = decide_reported(Gate::ArcRadius, Margin::of(arc.radius), band)
        .map_err(SegIssue::escalated)?;
    match radius.sign {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(SegIssue::Inconsistent {
            check: ArcCheck::Radius,
        }),
    }
}

/// Validation's two difference checks of a stored arc against its
/// endpoints `a → b`, `Gate::ArcStartOnCarrier` then `Gate::ArcLanding`,
/// decided at the run's band ([`build_seg`] states each margin).
fn check_carrier<T: Decide>(
    arc: Arc2<T>,
    a: Point2<T>,
    b: Point2<T>,
    band: Band,
) -> Result<Option<Landed>, SegIssue<T>> {
    let refuse = |check: ArcCheck| Err(SegIssue::Inconsistent { check });
    // A difference check's definite answer is a statement about the
    // input only where the scene's `f64` can read a difference that
    // small at the magnitude it was taken at ([`resolves`]).
    radius_positive(arc, band)?;
    let scale = arc.radius.max(reach(arc.centre));
    let on_carrier = arc.off_carrier(a);
    let read = decide_reported(Gate::ArcStartOnCarrier, Margin::of(on_carrier), band)
        .map_err(SegIssue::escalated)?;
    match read.sign {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            resolves(ArcCheck::OnCarrier, read.margin, scale.max(reach(a)), band)?;
            return refuse(ArcCheck::OnCarrier);
        }
    }
    let landing = arc.landing(a).distance(b);
    let read = decide_reported(Gate::ArcLanding, Margin::of(landing), band)
        .map_err(SegIssue::escalated)?;
    match read.sign {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            resolves(
                ArcCheck::Landing,
                read.margin,
                scale.max(reach(a)).max(reach(b)),
                band,
            )?;
            return refuse(ArcCheck::Landing);
        }
    }
    Ok(Some(Landed::ARC))
}

/// **The direction of `w`, no zero vector, and its length**: the axis it lies along
/// where that is proved and which way is decided ([`axis_of`]), and otherwise `w` over
/// its length.
pub(crate) fn direction_of<T: Decide>(w: Vec2<T>) -> (UnitVec2<T>, T) {
    match axis_of(w) {
        Ok(Some(along)) => along,
        // No axis to take. Which way along it is undecided only where the length's sign is
        // too, and the quotient is then the same direction, read as wide as `w` is: what is
        // left open by it is for its reader to say.
        Ok(None) | Err(AxisUnsigned { .. }) => UnitVec2::chord(w),
    }
}

/// **The axis the vector `w` lies along, with `w`'s length along it**,
/// where one component's expression is proved zero
/// ([`geom_core::Expression::proves_zero`], ERROR-DESIGN E12's
/// structural question): the axis signed by one reading of the other
/// component as a literal ±1, and that component signed by the same
/// sense, so `axis·length` is `w` as a formula; `None` otherwise, where
/// the caller takes `w` over its length. The two
/// are spellings of one real direction, and the axis carries no width
/// the geometry lacks, which a quotient of two values that share a
/// parameter does (`W − W` over a box).
///
/// Which spelling is taken is a function of the expression graph, for
/// a document built inside its session: the question reads no value. A
/// numeric scalar carries no expression, so there the axis arms cannot
/// be reached and the sign is never read.
///
/// **The sign reading** (`Gate::SegmentDirectionAxis`, outside the log,
/// audit row F43) is a decision, taken at the least band: which way a
/// chord points is its sign, and how long a chord must be is the
/// question of the gates that own its length. Where it reads Zero the
/// answer is `None`.
///
/// **A chord with no length** (both components proved zero, or one
/// proved and the other reading Zero) is given no axis: its caller takes
/// the quotient, which is no direction there, and the verb's junction gate
/// or validation's `Gate::VertexSeparation` refuses it on that.
///
/// # Errors
///
/// [`AxisUnsigned`] where the sign reading escalates: the direction is
/// along an axis and which way is undecided over the box.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F43): a direction component read at the least band only where the other component proves zero"
)]
fn axis_of<T: Decide>(w: Vec2<T>) -> Result<Option<(UnitVec2<T>, T)>, AxisUnsigned<T>> {
    let proved = |c: T| {
        let of = c.expression()?;
        Some((of, of.proves_zero()?))
    };
    let sense = |zero: T::Expression, other: T| {
        let read = geom_core::k_stats::unlogged("F43", || axis_sign(other, Band::least()));
        match read {
            Ok(Sign::Positive) => Ok(Some(geom_core::ArcSweep::Ccw)),
            Ok(Sign::Negative) => Ok(Some(geom_core::ArcSweep::Cw)),
            Ok(Sign::Zero) => Ok(None),
            Err(source) => Err(AxisUnsigned { zero, source }),
        }
    };
    let signed = |s: geom_core::ArcSweep, other: T| match s {
        geom_core::ArcSweep::Ccw => other,
        geom_core::ArcSweep::Cw => -other,
    };
    // The proof is given up where the axis is chosen on it: the zero
    // component is the axis's literal.
    Ok(match (proved(w.x), proved(w.y)) {
        (Some((of, zero)), None) => {
            drop(zero);
            sense(of, w.y)?.map(|s| (UnitVec2::exact_y_sensed(s), signed(s, w.y)))
        }
        (None, Some((of, zero))) => {
            drop(zero);
            sense(of, w.x)?.map(|s| (UnitVec2::exact_x_sensed(s), signed(s, w.x)))
        }
        (None, None) | (Some(_), Some(_)) => None,
    })
}

/// The sign of the component an axis points along
/// (`Gate::SegmentDirectionAxis`), read against `band`: the least band
/// [`axis_of`] hands it.
fn axis_sign<T: Decide>(other: T, band: Band) -> Result<Sign, Escalation> {
    decide(Gate::SegmentDirectionAxis, Margin::of(other), band)
}

/// **A minted direction lies along an axis and its sign is undecided**
/// ([`axis_of`]). It names the expression proved zero, so at a numeric
/// scalar, which carries none, this error has no values and the mint's
/// result is read with no arm for it (`validate.rs`'s `f64` witness).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AxisUnsigned<T: Real> {
    /// The component proved zero.
    #[expect(dead_code, reason = "its type is what a numeric scalar's caller reads")]
    pub(crate) zero: T::Expression,
    /// The sign reading's escalation.
    pub(crate) source: Escalation,
}

/// **The way an authored bulge turns**, its sign read exactly and on the
/// log (`Gate::PathArcBulge`, [`geom_core::k_stats::prove`]: a bulge is a
/// ratio, and its sign is what is asked, not its size against a length):
/// `None` where it reads as zero, which turns neither way.
///
/// A sense ([`geom_core::ArcSweep`], whose sign is a literal ±1) rather
/// than a `copysign`, so the symbolic tier reads a constant where the
/// sign is known, not an opaque atom.
///
/// # Errors
///
/// The escalation of a bulge that straddles zero, whose members turn both
/// ways.
pub(crate) fn turn_of_bulge<T: Decide>(
    bulge: T,
) -> Result<Option<geom_core::ArcSweep>, Escalation> {
    Ok(
        match geom_core::k_stats::prove(Gate::PathArcBulge, Margin::of(bulge))? {
            Sign::Positive => Some(geom_core::ArcSweep::Ccw),
            Sign::Negative => Some(geom_core::ArcSweep::Cw),
            Sign::Zero => None,
        },
    )
}

/// **A validated segment's kind, with the directions it records**: the
/// ones the segment `c` was read off recorded for the kind it reads
/// as, where it recorded them; otherwise (a table records none) decided here, once, from
/// what the segment holds: a line's chord over its length (under the
/// `Gate::VertexSeparation` decision already taken), an arc's
/// centre-to-vertex offsets over their own lengths. An arc that reads
/// as a line keeps no carrier, and its recorded radials go with it.
pub(crate) fn validated_kind<T: Decide, S: StoredSegment<T>>(
    c: &Classified<T, S>,
) -> Result<SegmentKind<T>, AxisUnsigned<T>> {
    let (s, stored) = (&c.seg, c.stored);
    let arc = |g: &ArcGeom<T>, radials| SegmentKind::Arc {
        arc: g.arc,
        turn: g.turn,
        radials,
    };
    Ok(match &s.kind {
        SegKind::Line => SegmentKind::Line {
            stride: match stored.stride() {
                Some(stride) => stride,
                None => mint_stride(s.chord)?,
            },
        },
        SegKind::Arc(g) => arc(
            g,
            match stored.radials() {
                Some(radials) => radials,
                None => [mint_radial(g.arc, s.a)?, mint_radial(g.arc, s.b)?],
            },
        ),
        SegKind::Ellipse(g) => SegmentKind::Ellipse {
            ellipse: g.ellipse,
            turn: g.turn,
            phases: [mint_phase(g.ellipse, s.a)?, mint_phase(g.ellipse, s.b)?],
        },
    })
}

/// **The chord's stride, minted**: the one mint of a line's director
/// and length from its points. Along an axis proved as an expression
/// ([`axis_of`]), the sensed axis and the other component signed by
/// the same literal sense; otherwise the chord's unit and norm from one
/// read ([`UnitVec2::chord`]). Either way `a + length·director` is `b`
/// over the reals, and as a form along an axis.
///
/// # Errors
///
/// [`AxisUnsigned`], as [`axis_of`] answers it.
pub(crate) fn mint_stride<T: Decide>(chord: Vec2<T>) -> Result<Stride<T>, AxisUnsigned<T>> {
    mint_stride_with(chord, || {
        let (unit, length) = UnitVec2::chord(chord);
        Stride::new(unit, length)
    })
}

/// [`mint_stride`] with `quotient` making the stride where no axis is
/// proved, read only there: for a verb whose chord may name no
/// direction and that hands its own stand-in for one.
///
/// # Errors
///
/// [`AxisUnsigned`], as [`axis_of`] answers it.
pub(crate) fn mint_stride_with<T: Decide>(
    chord: Vec2<T>,
    quotient: impl FnOnce() -> Stride<T>,
) -> Result<Stride<T>, AxisUnsigned<T>> {
    Ok(axis_of(chord)?.map_or_else(quotient, |(axis, length)| Stride::new(axis, length)))
}

/// **The radial at `p`, minted**: the axis `p − centre` lies along, or
/// that vector over its own length ([`UnitVec2::normalized`], [`axis_of`]). The
/// one mint of an arc's direction from its points. The divisor is the
/// offset's own measured length, so a minted radial is a unit by
/// construction: a vertex that holds only its points is on the carrier
/// to validation's decision, so its offset over the stored radius is a
/// unit only to that band. Dividing by the stored radius is red on
/// `sweep`'s `a_cusp_whose_walls_part_definitely_builds_legal` (the
/// wall's frame defect reaches its envelope) and on its
/// `an_arc_wall_whose_radial_turns_with_a_boxed_bulge_stores_every_members_direction`
/// (the wall's `u_ref` over the box is nine times wider).
///
/// # Errors
///
/// [`AxisUnsigned`], as [`axis_of`] answers it.
pub(crate) fn mint_radial<T: Decide>(
    arc: Arc2<T>,
    p: Point2<T>,
) -> Result<UnitVec2<T>, AxisUnsigned<T>> {
    mint_unit(p - arc.centre)
}

/// **The phase at `p`, minted** ([`Ellipse2::phase_at`]): the unit of
/// its phase vector, as [`mint_radial`] takes the unit of an
/// arc's offset, so a vertex along a principal axis as a form has that
/// axis's literal phase.
///
/// # Errors
///
/// [`AxisUnsigned`], as [`axis_of`] answers it.
pub(crate) fn mint_phase<T: Decide>(
    ellipse: Ellipse2<T>,
    p: Point2<T>,
) -> Result<UnitVec2<T>, AxisUnsigned<T>> {
    mint_unit(ellipse.phase_vector(p))
}

/// The axis `w` lies along, or `w` over its own length.
fn mint_unit<T: Decide>(w: Vec2<T>) -> Result<UnitVec2<T>, AxisUnsigned<T>> {
    Ok(axis_of(w)?.map_or_else(|| UnitVec2::normalized(w), |(axis, _)| axis))
}

/// **A stored line's stride read back against its own segment**, by
/// the door that built it (`path::Core::checked`): the miss
/// `‖a + length·director − b‖`, read against the band outside the log,
/// at a point scalar. A stride is its segment's by how it reaches the
/// chain (`path::held::HeadStride`), so a miss is that construction's
/// defect. An exact scalar's stride is its mint's form, which reaches
/// its end over the reals, so nothing is read there, as for an arc; nor
/// is a miss that leaves the format, a chord validation refuses typed.
///
/// # Errors
///
/// `None` where the miss reads past the band, `Some` with the
/// escalation where the reading is undecided.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal (ledger row F24): a stored line's stride read back once off the log; an undecided miss hands its escalation to the door that built the line, which refuses on it"
)]
pub(crate) fn read_back_line<T: Decide>(
    stride: Stride<T>,
    a: Point2<T>,
    b: Point2<T>,
    band: Band,
) -> Result<(), Option<Escalation>> {
    if T::WITNESS == geom_core::Witness::Exact {
        return Ok(());
    }
    let miss = (stride.end_from(a) - b).norm();
    // A miss that leaves the format is a chord past it, which validation
    // refuses typed (`Gate::VertexSeparation`, a length out of format): not
    // this read's to refuse.
    if !miss.is_bounded() {
        return Ok(());
    }
    match check_unlogged(Gate::PathLineReach, miss, band, "F24") {
        Ok(Sign::Zero) => Ok(()),
        Ok(Sign::Positive | Sign::Negative) => Err(None),
        Err(source) => Err(Some(source)),
    }
}

/// One read-back of a constructed arc against what was authored, past
/// the band ([`read_back`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcMiss<T: Real> {
    /// Which read missed.
    pub(crate) read: ArcRead,
    /// How far the stored arc is off what was authored, meters.
    pub(crate) miss: T,
    /// The magnitude the read was taken at, meters.
    pub(crate) scale: T,
}

/// How a constructed arc's read-back refuses ([`read_back`]).
pub(crate) enum ReadBackIssue<T: Real> {
    /// Off past the band at a magnitude inside the rounding reach: the
    /// construction's arithmetic lost the digits its proof is about.
    Defect(ArcMiss<T>),
    /// Off past the band at a magnitude past the rounding reach: the
    /// input's conditioning or the construction's, which a point scalar
    /// cannot tell apart.
    BelowSceneResolution(ArcMiss<T>),
    /// A read, or its resolution gate, in the band or poisoned.
    Escalated(Escalation),
}

/// **Which read of a constructed arc's read-back** (`seg::read_back_arc`),
/// closed: each read's own gate and its resolution gate's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArcRead {
    /// The start on the carrier: ‖a − centre‖ − r.
    Start,
    /// The landing: ‖landing(a) − b‖, less the radial part an inline
    /// decision admitted.
    Landing,
    /// A `Via` arc's carrier through its authored point: ‖q − centre‖ − r.
    ThroughPoint,
    /// The branch: the stored arc's length, signed by the authored turn
    /// sense.
    Branch,
}

impl ArcRead {
    /// The read's own gate.
    #[must_use]
    pub const fn gate(self) -> Gate {
        match self {
            Self::Start => Gate::PathArcStartOnCarrier,
            Self::Landing => Gate::PathArcLanding,
            Self::ThroughPoint => Gate::PathArcThroughPoint,
            Self::Branch => Gate::PathArcBranch,
        }
    }

    /// The gate that decides whether a miss of this read is a defect the
    /// scene resolves.
    #[must_use]
    pub const fn resolution_gate(self) -> Gate {
        match self {
            Self::Start => Gate::PathArcStartOnCarrierResolution,
            Self::Landing => Gate::PathArcLandingResolution,
            Self::ThroughPoint => Gate::PathArcThroughPointResolution,
            Self::Branch => Gate::PathArcBranchResolution,
        }
    }
}

/// **A segment's signed sagitta**, `(|b − a|/2)·tan(Δθ/4)` meters: the
/// apex's offset from the chord, `bow` (tan(Δθ/4), zero for a line)
/// acting through the half-chord. The one spelling of
/// `Gate::SegmentStraightness`'s margin, read by [`build_seg`] and by the
/// door's read-back ([`read_back_arc`]).
fn sagitta<T: Real>(bow: T, len: T) -> Margin<T> {
    // Unsourced lever: the chord `|b − a|`, a length of the consumed segment, but `profile`
    // has no 2D point door (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
    Margin::levered(bow * T::from_f64(0.5), geom_core::Lever::unsourced(len))
}

/// **The path door's read-back of a constructed arc** from `a` to `b`
/// (audit row F24), on the witness lane (`Witness::Inexact`) only: the
/// stored arc against what its construction authored, each read through
/// [`read_back`].
///
/// - **Start on the carrier** ([`ArcRead::Start`], ‖a − centre‖ − r
///   as [`Arc2::off_carrier`] spells it): the
///   stored radius against the vertex the arc leaves.
/// - **Landing** ([`ArcRead::Landing`]): ‖landing(a) − b‖.
///   For an arc whose end is on its carrier only to an inline
///   ε-decision the door made ([`crate::Facts::Decided`]), the landing
///   against `b` moved along its ray from the centre onto the landing's
///   own circle: 2r·sin of half the sweep's own error, with `b`'s
///   distance from the centre, which that decision admitted, left out.
///   An in-band sweep error escalates there exactly as on a registered
///   arc.
/// - **Through-point** ([`ArcRead::ThroughPoint`]):
///   a `Via` arc's carrier against its authored `q`.
/// - **Branch** ([`ArcRead::Branch`]): the stored arc's
///   length `r·Δθ`, signed by the turn sense the construction states
///   ([`crate::BuiltArc::sense`]). Positive passes; Negative is the
///   other arc on the same carrier between the same ends, which lands
///   exactly. Both span the chord, so neither reads shorter than it.
///   The sense is a decision the construction made on its inputs (the
///   side of the chord `q` lies on, the side of the departure a target
///   lies on, a winding, a corner's turn), and for a `Via`, `Center`,
///   side-run, tangent or fillet arc it is the same primitive that fixes
///   the sign of the arc's quarter-tangent X. So the read catches a
///   defect after that sign (an X spelled −1/X, the other arc on the
///   carrier), not one in the primitive itself. A `Bulge` leg states no
///   sense apart from its bulge, which is the authored data.
///
/// An arc whose bulge is the authored data itself
/// ([`crate::BuiltArc::bulge_authored`]) and whose sagitta reads as a
/// line is not read: validation reads it as a line that keeps no
/// carrier, as authored. Every other arc is read whatever its stored
/// form looks like, so a construction that flattened an arc it
/// authored is read and refused. An exact scalar's stored arc encloses
/// the arc its construction proved, and its registered identities are
/// its check, so nothing is read there.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F24): read on the witness lane alone, so no box has a record to part from; a poisoned straightness reading is refused by the carrier's checks after it"
)]
pub(crate) fn read_back_arc<T: Decide>(
    built: &crate::BuiltArc<T>,
    a: Point2<T>,
    b: Point2<T>,
    band: Band,
) -> Result<(), ReadBackIssue<T>> {
    if T::WITNESS == geom_core::Witness::Exact {
        return Ok(());
    }
    let arc = built.arc;
    let len = a.distance(b);
    let bow = sagitta(arc.quarter_tan(), len).value();
    if built.bulge_authored {
        match check_unlogged(Gate::SegmentStraightness, bow, band, "F24") {
            Ok(Sign::Positive | Sign::Negative) => {}
            Ok(Sign::Zero) => return Ok(()),
            Err(_) if !bow.is_poison() => return Ok(()),
            // discard: not-a-search — a poisoned straightness reading falls through to the
            // carrier's checks after it, which read the same segment.
            Err(_) => {}
        }
    }
    let carrier = || arc.radius.max(reach(arc.centre));
    read_back(
        ArcRead::Start,
        Reading::Difference(arc.off_carrier(a)),
        || carrier().max(reach(a)),
        band,
    )?;
    let landing = if matches!(built.facts, crate::Facts::Decided) {
        // The landing against `b` moved along its ray from the centre
        // onto the landing's own circle: 2r·sin of half the sweep's own
        // error, whatever `b`'s distance from the centre, which is the
        // decision's.
        let towards = b - arc.centre;
        let onto = arc.centre + towards * (arc.rim(a) / towards.norm());
        arc.landing(a).distance(onto)
    } else {
        arc.landing(a).distance(b)
    };
    read_back(
        ArcRead::Landing,
        Reading::Difference(landing),
        || carrier().max(reach(a)).max(reach(b)),
        band,
    )?;
    if let Some(q) = built.through {
        read_back(
            ArcRead::ThroughPoint,
            Reading::Difference(arc.off_carrier(q)),
            || carrier().max(reach(a)).max(reach(b)).max(reach(q)),
            band,
        )?;
    }
    if let Some(sense) = built.sense {
        read_back(
            ArcRead::Branch,
            branch_reading(arc.sweep, sense, arc.radius, band)?,
            || carrier().max(reach(a)).max(reach(b)),
            band,
        )?;
    }
    Ok(())
}

/// **The path door's read-back of a constructed ellipse arc** from `a`
/// to `b`, on the witness lane, as [`read_back_arc`] reads a `Center`
/// arc: the start on its carrier ([`Ellipse2::off_carrier`]), the
/// landing on `b`, and the branch against the authored winding.
///
/// `b` is on the carrier only to the door's own decision, so the landing
/// is read against `b`'s foot on it, which is where the door ends the
/// arc.
///
/// The branch's length is the sweep at the greater semi-axis, which no
/// arc between the two ends exceeds: both arcs on the carrier span the
/// chord, so neither reads shorter than it. Every read rounds in the
/// unstretched frame, and the stretch turns that back into metres at no
/// more than the greater semi-axis, which stands where an arc's radius
/// does.
pub(crate) fn read_back_ellipse<T: Decide>(
    built: &crate::BuiltEllipse<T>,
    a: Point2<T>,
    b: Point2<T>,
    band: Band,
) -> Result<(), ReadBackIssue<T>> {
    if T::WITNESS == geom_core::Witness::Exact {
        return Ok(());
    }
    let ellipse = built.ellipse;
    let carrier = || ellipse.semi_max().max(reach(ellipse.centre));
    let ends = || reach(a).max(reach(b));
    read_back(
        ArcRead::Start,
        Reading::Difference(ellipse.off_carrier(a)),
        || carrier().max(reach(a)),
        band,
    )?;
    let onto = ellipse.on_phase(ellipse.phase_at(b));
    read_back(
        ArcRead::Landing,
        Reading::Difference(ellipse.landing(a).distance(onto)),
        || carrier().max(ends()),
        band,
    )?;
    let reading = branch_reading(ellipse.sweep, built.turn, ellipse.semi_max(), band)?;
    read_back(ArcRead::Branch, reading, || carrier().max(ends()), band)
}

/// **The branch read** ([`ArcRead::Branch`]): the stored arc's length,
/// `sweep` at `speed` metres a radian, signed by the authored `sense`.
/// Both the authored arc and the other one on the carrier span the
/// chord, so each reads at least the chord's length: the authored one
/// Positive, the other Negative.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal (ledger row F24): a stored arc's branch read back once off the log; an undecided read hands its escalation to the door that built the arc, which refuses on it"
)]
fn branch_reading<T: Decide>(
    sweep: T,
    sense: ArcSweep,
    speed: T,
    band: Band,
) -> Result<Reading<T>, ReadBackIssue<T>> {
    let signed = Margin::metered(sweep * sense.sign::<T>(), InfSpeed::new(speed)).value();
    match check_unlogged(ArcRead::Branch.gate(), signed, band, "F24") {
        Ok(Sign::Positive) => Ok(Reading::Passed),
        Ok(Sign::Zero | Sign::Negative) => Ok(Reading::Off(signed)),
        Err(source) => Err(ReadBackIssue::Escalated(source)),
    }
}

/// One read of the door's read-back, as [`read_back`] takes it.
enum Reading<T> {
    /// A difference the authored data makes zero: Zero passes, a
    /// definite sign is off.
    Difference(T),
    /// A read its caller classified as off, by this much.
    Off(T),
    /// A read its caller classified as passing.
    Passed,
}

/// **One read of the door's read-back** ([`read_back_arc`]), and where
/// it reads off, whether the miss is a kernel defect: whether the magnitude
/// it was read at, the authored data's or the stored carrier's, is inside
/// the run's rounding reach ([`reach_headroom`], as validation's
/// [`resolves`] reads a table's). Inside it a sound construction holds what
/// was authored, and the miss is [`ReadBackIssue::Defect`]. Past it the miss
/// may be the scene's rounding, and is
/// [`ReadBackIssue::BelowSceneResolution`]. It names a refusal: nothing is
/// admitted or refused by it.
///
/// A miss that is not finite (a landing past the range) is the scene's,
/// never a defect. A difference in the band, or poisoned (a rim past
/// 1.3e154 m, whose square overflows the gap), escalates. Not a verdict
/// (`k_stats::check_unlogged`): a box leaf has no row for it.
///
/// It shares [`resolves`]'s headroom and not its door: validation's
/// difference checks are logged verdicts whose refusal reports each
/// classification's [`MarginDiag`] (`decide_reported`), and these are
/// unlogged cross-checks at the witness lane, whose door reports a
/// sign.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F24): read on the witness lane alone, so no box has a record to part from; a poisoned straightness reading is refused by the carrier's checks after it"
)]
fn read_back<T: Decide>(
    read: ArcRead,
    reading: Reading<T>,
    scale: impl FnOnce() -> T,
    band: Band,
) -> Result<(), ReadBackIssue<T>> {
    let miss = match reading {
        Reading::Passed => return Ok(()),
        Reading::Off(miss) => miss,
        Reading::Difference(miss) => match check_unlogged(read.gate(), miss, band, "F24") {
            Ok(Sign::Zero) => return Ok(()),
            Ok(Sign::Positive | Sign::Negative) => miss,
            Err(source) => return Err(ReadBackIssue::Escalated(source)),
        },
    };
    let found = ArcMiss {
        read,
        miss: miss.abs(),
        scale: scale(),
    };
    if !found.miss.is_bounded() {
        return Err(ReadBackIssue::BelowSceneResolution(found));
    }
    let margin = reach_headroom(found.scale, band);
    match check_unlogged(read.resolution_gate(), margin, band, "F24") {
        Ok(Sign::Positive) => Err(ReadBackIssue::Defect(found)),
        Ok(Sign::Zero | Sign::Negative) => Err(ReadBackIssue::BelowSceneResolution(found)),
        Err(source) => Err(ReadBackIssue::Escalated(source)),
    }
}

/// Validation's third consistency check, `Gate::ArcSweepRange`, of a stored
/// arc's sweep against the sweeps `range` accepts ([`build_seg`] states
/// the margins, [`full_turn`] the full turn's): its arc length at the
/// radius, decided definitely nonzero (`Gate::ArcSweepLength`), and that
/// magnitude against one turn (`Gate::ArcSweepRange`, the turn rule), a
/// chord arc's strictly partial ([`Period::strictly_partial`]) and a full
/// turn's whole ([`Period::whole_turn`]).
pub(crate) fn sweep_range<T: Decide>(
    arc: Arc2<T>,
    range: Range,
    band: Band,
) -> Result<(), SegIssue<T>> {
    sweep_in_range(
        arc.sweep,
        Gate::ArcSweepLength,
        TurnRows::exact(Gate::ArcSweepRange),
        Exact::new(arc.radius),
        InfSpeed::new(arc.radius),
        range,
        band,
        || SegIssue::Inconsistent {
            check: ArcCheck::SweepRange,
        },
    )
}

/// [`sweep_range`] of an ellipse arc's anomaly, whose speed runs between
/// the two semi-axes: nonzero at the lesser (`Gate::EllipseSweepLength`),
/// and against one turn under the turn rule's bounded rate
/// (`Gate::EllipseSweepRange`). A gap that is nothing at the least speed
/// and something at the greatest is undecided
/// (`Gate::EllipseSweepStraddle`), so neither a full turn nor an arc short
/// of one is claimed where the ellipse's slow end would hide the other.
fn ellipse_sweep_range<T: Decide>(
    ellipse: Ellipse2<T>,
    range: Range,
    band: Band,
) -> Result<(), SegIssue<T>> {
    let least = InfSpeed::new(ellipse.semi_min());
    sweep_in_range(
        ellipse.sweep,
        Gate::EllipseSweepLength,
        TurnRows::straddling(Gate::EllipseSweepRange, Gate::EllipseSweepStraddle),
        Bounded::new(least, SupSpeed::new(ellipse.semi_max())),
        least,
        range,
        band,
        || SegIssue::InconsistentEllipse {
            check: EllipseCheck::SweepRange,
        },
    )
}

/// The two readings [`sweep_range`] states, of any arc's `sweep`: its
/// length at `least` under `length`, then its gap to one turn at `rate`
/// under `rows`.
#[allow(clippy::too_many_arguments)] // two call sites, each naming its
// own gates, rate and refusal.
fn sweep_in_range<T: Decide, R: TurnRate<T>>(
    sweep: T,
    length: Gate,
    rows: TurnRows<R::Straddle<Gate>, Gate>,
    rate: R,
    least: InfSpeed<T>,
    range: Range,
    band: Band,
    inconsistent: impl Fn() -> SegIssue<T>,
) -> Result<(), SegIssue<T>> {
    let (_, sweep) = Extent::decide_signed(length, sweep, least, band).map_err(|e| {
        match e.source().margin.rejected_sign() {
            Some(Sign::Zero) => inconsistent(),
            _ => SegIssue::escalated(e),
        }
    })?;
    let one_turn = Period::angle();
    let accepted = match range {
        Range::Chord => one_turn.strictly_partial(rows, sweep, rate, band),
        Range::FullTurn => one_turn.whole_turn(rows, sweep, rate, band),
    }
    .map_err(|undecided| SegIssue::escalated(undecided.diag))?;
    if accepted {
        Ok(())
    } else {
        Err(inconsistent())
    }
}

/// **`chord_side`** — which side of a segment's (infinite) chord line a
/// point lies on. Margin: the signed perpendicular distance
/// perp_dot(û, q − a) (meters; positive = left of the chord direction).
///
/// Returns the margin beside the sign because one caller — the joint
/// classification — has to REPORT what it classified, and the others
/// (`line_line`'s four, [`arc_clear_of_carrier`]) discard it
/// deliberately: their question is which side, and a distance they
/// neither read nor render would be a second value to keep in step
/// with the first.
fn chord_side<T: Decide>(s: &Seg<T>, q: Point2<T>, band: Band) -> Result<(Sign, T), Escalation> {
    chord_side_reported(s, q, band).map(|(decided, margin)| (decided.sign, margin))
}

/// [`chord_side`], keeping the reading its classifier decided on.
fn chord_side_reported<T: Decide>(
    s: &Seg<T>,
    q: Point2<T>,
    band: Band,
) -> Result<(Decided, T), Escalation> {
    let margin = s.chord_line().side(q);
    Ok((
        decide_reported(Gate::ChordSide, Margin::of(margin), band)?,
        margin,
    ))
}

/// **`circle_side`** — which side of an arc's carrier circle a point
/// lies on. Margin: |q − c| − r, as [`Arc2::off_carrier`] spells it
/// (meters; positive = outside).
pub(crate) fn circle_side<T: Decide>(
    g: &ArcGeom<T>,
    q: Point2<T>,
    band: Band,
) -> Result<Sign, Escalation> {
    decide(Gate::CircleSide, Margin::of(g.arc.off_carrier(q)), band)
}

/// **`line_span`** — whether a point *known to lie on the carrier line*
/// lies within the segment's span. Margin: min(t, L − t) where
/// t = (q − a)·û is the arc-length parameter (meters along the carrier;
/// positive = strictly interior, Zero = at an endpoint, negative =
/// outside).
fn line_span<T: Decide>(s: &Seg<T>, q: Point2<T>, band: Band) -> Result<Sign, Escalation> {
    let t = s.chord_line().height(q);
    decide(Gate::LineSpan, Margin::of(t.min(s.len - t)), band)
}

/// **`arc_span`** — whether a point *known to lie on the carrier
/// circle* lies within the arc's span. Margin: |a − apex| − |q − apex|,
/// the chordal defect from the apex (meters; chord length is monotone
/// in angular distance up to π, and each half-arc spans |θ|/2 ≤ π, so
/// the comparison is exact in the reals). Positive = strictly on the
/// arc, Zero = at an endpoint, negative = on the complement arc.
///
/// Conditioning, stated honestly: near an endpoint the margin moves as
/// cos(|θ|/4)·(arc-length distance), so it degrades by 1/cos(θ/4) as
/// θ → 2π. The `Gate::ArcDiameterClearance` gate at segment construction
/// rejects arcs within band of a full circle, which bounds the
/// compression: surviving arcs have cos(θ/4) ≥ √(Kε/2r), so a Zero
/// here means the point is within ≈ √(2rε/K) of an endpoint *along the
/// carrier* — a √(rε)-scale endpoint zone, not the raw ε, and the
/// residual conditioning of chordal span testing (documented, not
/// hidden). No wrong-accept path exists through the zone: Zero routes
/// to endpoint-Touch contacts, which are errors for non-adjacent pairs
/// and are discounted only within ε of the actual shared vertex
/// (`Gate::ContactAtSharedVertex` is an uncompressed direct distance), and
/// an in-band reading of a candidate either escalates or hands it to
/// the segment's end ([`end_in_stretch`]), whose readings are direct
/// distances and do not depend on how far the zone reaches.
///
/// [`touches`] reads a segment end's radial foot here, so the same
/// compression is how far past the arc's end, along the carrier, an end
/// reads a touch or escalates: s* = 2r·asin(sin(θ/4) + Kε/2r) − rθ/2,
/// about Kε/cos(θ/4). That is 1.08Kε at a quarter turn, 1.41Kε at a
/// half, 2.6Kε at three quarters, 14Kε at 6 rad and 490Kε at 6.275 rad
/// (r = 1). Every such reading refuses or escalates, and none accepts.
///
/// A full turn ([`ArcSpan::FullTurn`]) holds every carrier point, so
/// nothing is decided: its vertex is not an endpoint.
///
/// [`arc_clear_of_carrier`] passes a point off the carrier, under its
/// own argument.
fn arc_span<T: Decide>(g: &ArcGeom<T>, q: Point2<T>, band: Band) -> Result<Sign, Escalation> {
    match g.span {
        ArcSpan::Chord { apex, span_chord } => decide(
            Gate::ArcSpan,
            Margin::of(span_chord - q.distance(apex)),
            band,
        ),
        ArcSpan::FullTurn => Ok(Sign::Positive),
    }
}

/// **`Gate::ContactAtSharedVertex`** (and other point-coincidence
/// questions, per the passed gate) — margin: |p − q| (meters, a direct
/// displacement). Zero = coincident (D4's positive claim).
pub(crate) fn coincident<T: Decide>(
    gate: Gate,
    p: Point2<T>,
    q: Point2<T>,
    band: Band,
) -> Result<Sign, Escalation> {
    decide(gate, Margin::of(p.distance(q)), band)
}

/// How the two carriers of a *joint* — adjacent segments at their
/// shared vertex — meet there (D1's profile-tangency classification
/// vocabulary).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JointClass {
    /// The directions agree and no shared carrier was read: a tangent
    /// joint. Tangent lines and circles share exactly one point, and the
    /// shared vertex lies on both, so the tangency *is* at the joint.
    Tangent,
    /// Distinct carriers meeting transversally (or, defensively, a
    /// definitely-negative clearance, unreachable for carriers sharing
    /// a vertex): definitely not tangent. A constructed tangent joint
    /// here is contradicted.
    Transversal,
    /// One shared carrier (collinear line/line, cocircular arc/arc —
    /// e.g. the minimal two-arc circle's joints): *continuation*, a
    /// tangent joint like any other — every zero-turn joint is one (Ev,
    /// in-chat, 2026-09-02), because identity is a fact about the
    /// carriers and tangency a fact about the directions, and the
    /// directions agree here. Both readers act on that: the verify
    /// layer's joint pass and the path door's stored-form read.
    SameCarrier,
}

/// A classified joint: the class, plus the predicate the funnel stopped
/// at and the margin it classified. A caller refusing a joint names
/// what the classification named, rather than re-deriving a second
/// expression for the same question.
pub(crate) struct JointReading<T: Real> {
    /// What the two carriers do at the shared vertex.
    pub class: JointClass,
    /// The gate that decided it.
    pub gate: Gate,
    /// The margin that gate classified, meters.
    pub margin: T,
    /// The reading that predicate's classifier decided on.
    pub diag: MarginDiag,
    /// The largest magnitude the margin's arithmetic passes through —
    /// the carrier radii, and the COORDINATES the centres and anchors
    /// are given in. A difference of them is read to the rounding of that
    /// magnitude however small it is, so past the run's rounding reach
    /// ([`Band::rounding_reach`]) the margin is no statement about the
    /// geometry, and a refusal built on this reading names this length.
    pub scale: T,
}

/// **`Gate::PathJunctionSide`** — whether a junction whose departure is
/// parallel to its arrival departs along it or REVERSES it (a cusp):
/// the alignment `cos φ` of the two unit headings, levered by the
/// arriving leg's arm. The one home of that question: the path door
/// asks it of a zero-turn junction it is about to refuse or construct,
/// and validation asks it of every tangent joint between distinct
/// carriers to record which are cusps
/// ([`crate::ValidatedLoop::cusp_joints`]).
///
/// `true` iff the alignment is definitely negative. A `Zero` reads as
/// NOT reversed — the arm itself is degenerate (both components
/// sub-ε), which the path door refuses as the tangent class and which
/// a validated loop cannot reach (its legs are definitely non-degenerate
/// and its tangent joints classified tangent, so the margin is ± the
/// arm).
pub(crate) fn junction_reverses<T: Decide>(
    arriving: Vec2<T>,
    departing: Vec2<T>,
    arm: T,
    band: Band,
) -> Result<bool, Escalation> {
    Ok(matches!(
        decide(
            Gate::PathJunctionSide,
            // Unsourced lever: the leg's arm ([`Seg::arm`]: a line's length, an arc's lesser of
            // radius and chord), a length of the consumed leg with no 2D door
            // (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
            Margin::levered(arriving.dot(departing), geom_core::Lever::unsourced(arm)),
            band
        )?,
        Sign::Negative
    ))
}

/// [`Seg::heading_at`] on a segment of kind `kind` whose chord
/// direction is `unit`.
fn heading_on<T: Real>(kind: &SegKind<T>, p: Point2<T>, unit: Vec2<T>) -> Vec2<T> {
    match kind {
        SegKind::Line => unit,
        SegKind::Arc(g) => {
            let ccw = perp(p - g.arc.centre) * (T::one() / g.arc.radius);
            match g.turn {
                ArcSweep::Cw => -ccw,
                ArcSweep::Ccw => ccw,
            }
        }
        SegKind::Ellipse(g) => g.ellipse.heading(g.ellipse.phase_at(p), g.turn).get(),
    }
}

/// **An arc leg's lever arm**: the smaller of its carrier's radius and
/// its chord. The radius is what an angular margin displaces over; the
/// chord bounds it for an arc shorter than its own radius, where the
/// radius would overstate how far the leg actually reaches.
pub(crate) fn arc_lever<T: Real>(radius: T, chord: T) -> T {
    radius.min(chord)
}

/// **An ellipse arc leg's lever arm at its end `p`**, on a chord of
/// length `chord`: its speed there, bounded by the chord as an arc's
/// radius is ([`Seg::arm`] states why). The path door's junctions and
/// validation's read it here.
pub(crate) fn ellipse_lever<T: Real>(ellipse: Ellipse2<T>, p: Point2<T>, chord: T) -> T {
    arc_lever(ellipse.conjugate(ellipse.phase_at(p)).norm(), chord)
}

impl<T: Real> Seg<T> {
    /// **The segment as the span `(0, 1)` of a planar line**: from `a`
    /// along the chord `b − a`, so [`Line2::at`] at a parameter is the
    /// point that fraction of the way to `b`.
    pub(crate) fn span_line(&self) -> Line2<T> {
        Line2 {
            origin: self.a,
            dir: self.chord,
        }
    }

    /// **The segment's chord as a planar line**: from `a` along the unit
    /// chord direction, so its [`Line2::height`] is a point's arc length
    /// along the chord from `a` and [`Line2::side`] its signed offset.
    pub(crate) fn chord_line(&self) -> Line2<T> {
        Line2 {
            origin: self.a,
            dir: self.unit,
        }
    }

    /// The leg's lever arm at a junction at its end `p`: a line's
    /// length, an arc's [`arc_lever`], a full turn's radius.
    ///
    /// **An ellipse arc's is the semi-diameter `d` conjugate to the one
    /// through `p`** ([`Ellipse2::conjugate`]), bounded by its chord. It is
    /// the leg's speed at `p`, which on a circle is the radius. It is a
    /// local arm, as the shorter leg's length is beside a long one: the
    /// joint is where the legs run side by side, and it says nothing of
    /// where they end.
    ///
    /// - *The leg reaches at least this far from `p`.* Its far end stands
    ///   the chord away. A full turn has none, and there the points a
    ///   quarter of the anomaly to each side stand `±d` from `−m`, `m` the
    ///   semi-diameter through `p`, so one of them is `‖d‖` or more from
    ///   `p`.
    /// - *It is no shorter than the stretch where the leg keeps to its
    ///   tangent*, which is over within its radius of curvature at the
    ///   sharp end, `semi_min²/semi_max` against `semi_min`.
    /// - *It is not how far the leg goes.* From a slender ellipse's sharp
    ///   end the leg reaches `semi_max`, so a turn read as none there can
    ///   move the leg's far end by ε times `semi_max/semi_min`, as one
    ///   read over a short line moves the long line beside it by the
    ///   ratio of their lengths.
    ///
    /// The radius of curvature `‖d‖³/(semi_u·semi_v)` is a circle's radius
    /// too, and is not the arm: at the sharp end the leg reaches far past
    /// it, and at the flat end it is `semi_max²/semi_min`, longer than the
    /// ellipse.
    pub(crate) fn arm(&self, p: Point2<T>) -> T {
        match &self.kind {
            SegKind::Line => self.len,
            SegKind::Arc(g) => match g.span {
                ArcSpan::Chord { .. } => arc_lever(g.arc.radius, self.len),
                ArcSpan::FullTurn => g.arc.radius,
            },
            SegKind::Ellipse(g) => {
                if g.full_turn {
                    g.ellipse.conjugate(g.ellipse.phase_at(p)).norm()
                } else {
                    ellipse_lever(g.ellipse, p, self.len)
                }
            }
        }
    }

    /// The length this segment's heading at its end `p` is taken across:
    /// a line's length (its unit is its chord over it), and a curve's
    /// radius of curvature there, over which a point moved along it turns
    /// its tangent. An arc's is its radius, an ellipse arc's
    /// `‖d‖³/(semi_u·semi_v)`, `d` as in [`Seg::arm`].
    pub(crate) fn heading_basis(&self, p: Point2<T>) -> T {
        match &self.kind {
            SegKind::Line => self.len,
            SegKind::Arc(g) => g.arc.radius,
            SegKind::Ellipse(g) => {
                let e = &g.ellipse;
                let speed = e.conjugate(e.phase_at(p)).norm();
                (speed / e.semi_u) * (speed / e.semi_v) * speed
            }
        }
    }

    /// The unit heading of the traversal at `p`, one of the segment's
    /// endpoints: a line's chord direction; an arc's counterclockwise
    /// carrier tangent at `p`, reversed on a clockwise turn.
    pub(crate) fn heading_at(&self, p: Point2<T>) -> Vec2<T> {
        heading_on(&self.kind, p, self.unit)
    }
}

/// Which way a [`junction_turn`] reading keeps its sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TurnSense {
    /// `sin φ`: the path door authors a direction, so which way it
    /// turns is part of what it decided (a range sweep reads a sign
    /// change as a branch change).
    Signed,
    /// `|sin φ|`: validation judges a loop canonicalization may reverse,
    /// so a joint read along either traversal must decide, and record,
    /// the same margin.
    Unsigned,
}

/// **`Gate::PathJunctionTurn`** — whether a junction turns: the cross
/// product `sin φ` of the arriving and departing unit headings (its
/// magnitude under [`TurnSense::Unsigned`]), levered by `arm`, the
/// shorter of the two legs' arms ([`Seg::arm`]): the two legs lie side
/// by side only over the shorter one, so that is the displacement the
/// turn opens between them. Zero = the directions agree (a continuation
/// or a reversal, which [`junction_reverses`] tells apart); definite = a
/// corner; in band escalates. The one home of that question: the path
/// door asks it of every junction it builds, and of a declared seam
/// arrival under that check's own gate (`Gate::PathSeamArrivalTurn`);
/// [`joint_tangency`] asks it of every joint validation judges and
/// every stored fillet joint the door verifies. Returned with the
/// signed levered turn, which a refusal quotes.
pub(crate) fn junction_turn<T: Decide>(
    gate: Gate,
    arriving: Vec2<T>,
    departing: Vec2<T>,
    arm: T,
    sense: TurnSense,
    band: Band,
) -> Result<(Decided, T), Escalation> {
    let turn = arriving.perp_dot(departing);
    let read = match sense {
        TurnSense::Signed => turn,
        TurnSense::Unsigned => turn.abs(),
    };
    Ok((
        decide_reported(
            gate,
            // Unsourced lever: the shorter leg's arm ([`Seg::arm`]: a line's length, an arc's
            // lesser of radius and chord), a length of the consumed legs with no 2D door
            // (`work/lever/profile-has-no-lever-door-a-2d-crate-can-call.md`).
            Margin::levered(read, geom_core::Lever::unsourced(arm)),
            band,
        )?,
        turn * arm,
    ))
}

/// The magnitude a segment's heading at its ends passes through: its
/// endpoints' coordinates, and an arc's centre and radius
/// ([`JointReading::scale`]).
fn heading_scale<T: Real>(s: &Seg<T>) -> T {
    let ends = reach(s.a).max(reach(s.b));
    match &s.kind {
        SegKind::Line => ends,
        SegKind::Arc(g) => ends.max(g.arc.radius).max(reach(g.arc.centre)),
        SegKind::Ellipse(g) => ends.max(g.ellipse.semi_max()).max(reach(g.ellipse.centre)),
    }
}

/// **`Gate::CarrierCirclesIdentity`** of two arcs: whether their circles
/// are one, with the margin. Any sign but Positive says so.
pub(crate) fn one_circle<T: Decide>(
    g1: &ArcGeom<T>,
    g2: &ArcGeom<T>,
    band: Band,
) -> Result<(Decided, T), Escalation> {
    let identity = carrier_pair(g1, g2).pair().identity();
    let same = decide_reported(Gate::CarrierCirclesIdentity, Margin::of(identity), band)?;
    Ok((same, identity))
}

/// Classifies the joint between two adjacent segments — `prev` arrives
/// at the shared vertex, `next` leaves it. The single per-junction
/// tangency question, kept separate from profile-wide validation so an
/// authoring layer can ask it per-junction.
///
/// Carrier identity is asked first, because it is a fact about the
/// carriers: line/line on `chord_side` of the next leg's far end
/// against the arriving carrier (the shared vertex is on both, so
/// identity ⟺ that end lies on it), arc/arc on
/// `Gate::CarrierCirclesIdentity`, and two ellipse arcs on
/// `Gate::CarrierEllipsesIdentity`. Every other joint is decided by its
/// turn ([`junction_turn`], `Gate::PathJunctionTurn`), because tangency is
/// a fact about the directions: Zero ⇒ [`JointClass::Tangent`],
/// definite ⇒ [`JointClass::Transversal`], in band or poisoned ⇒
/// escalated verbatim. The turn is levered by the shorter of the two
/// legs' arms ([`Seg::arm`]), as the path door levers it: the legs lie
/// side by side only over the shorter one, and the minimum does not
/// depend on which way the loop is traversed.
pub(crate) fn joint_tangency<T: Decide>(
    prev: &Seg<T>,
    next: &Seg<T>,
    turn_gate: Gate,
    band: Band,
) -> Result<JointReading<T>, Escalation> {
    let scale = heading_scale(prev).max(heading_scale(next));
    match (&prev.kind, &next.kind) {
        (SegKind::Line, SegKind::Line) => {
            let (side, margin) = chord_side_reported(prev, next.b, band)?;
            if side.sign == Sign::Zero {
                return Ok(JointReading {
                    class: JointClass::SameCarrier,
                    gate: Gate::ChordSide,
                    margin,
                    diag: side.margin,
                    scale,
                });
            }
        }
        (SegKind::Arc(g1), SegKind::Arc(g2)) => {
            let (same, identity) = one_circle(g1, g2, band)?;
            if same.sign != Sign::Positive {
                return Ok(JointReading {
                    class: JointClass::SameCarrier,
                    gate: Gate::CarrierCirclesIdentity,
                    margin: identity,
                    diag: same.margin,
                    scale,
                });
            }
        }
        (SegKind::Line, SegKind::Arc(_)) | (SegKind::Arc(_), SegKind::Line) => {}
        (SegKind::Ellipse(_), SegKind::Ellipse(_)) => {
            // Two with no decided frame are not compared: their pair
            // refuses, and their joint is its turn's.
            if let Some(gap) = crate::meeting::carriers_gap(prev, next) {
                let same = decide_reported(Gate::CarrierEllipsesIdentity, Margin::of(gap), band)?;
                if same.sign != Sign::Positive {
                    return Ok(JointReading {
                        class: JointClass::SameCarrier,
                        gate: Gate::CarrierEllipsesIdentity,
                        margin: gap,
                        diag: same.margin,
                        scale,
                    });
                }
            }
        }
        (SegKind::Ellipse(_), _) | (_, SegKind::Ellipse(_)) => {}
    }
    let arm = prev.arm(prev.b).min(next.arm(next.a));
    let (turn, margin) = junction_turn(
        turn_gate,
        prev.heading_at(prev.b),
        next.heading_at(next.a),
        arm,
        TurnSense::Unsigned,
        band,
    )?;
    Ok(JointReading {
        class: match turn.sign {
            Sign::Zero => JointClass::Tangent,
            Sign::Positive | Sign::Negative => JointClass::Transversal,
        },
        gate: turn_gate,
        margin,
        diag: turn.margin,
        scale,
    })
}

/// **`Gate::CarrierLineCircle`'s margin, in one place**: the clearance
/// `r − |h|` between a line's carrier and a circle's, where `h` is the
/// centre's signed offset from the line, [`Line2::side`], read through
/// [`geom_core::radius_gap`] at the offset's magnitude `|h|`: the same
/// real at every scalar's own accuracy. Over a box it is not the zero
/// form where the construction made the line tangent: an `abs` is an
/// atom whose square the tier does not reduce, so the fillet verb over
/// a wide box stops here. Spelled at `√(h²)` the numerator is `h² − r²`
/// and that verb passes, at a measured cost elsewhere (one of the
/// filleted bracket's theorems and more frozen forms on three
/// documents), so the magnitude it is. Returned with the SCALE its arithmetic passes
/// through — the radius and the two points' own coordinate magnitudes — because both
/// the subtraction and the `C − a` inside `h` cancel first-order in
/// that magnitude, and a joint's refusal names it
/// ([`JointReading::scale`]).
///
/// Every reader of this clearance goes through here — the pair contact
/// and the ray cast — and both place their crossings by
/// [`Line2::circle_heights`] (or its [`Line2::half_chord`]), which reads
/// the same `h`, so the
/// clearance and the crossings cannot drift apart.
pub(crate) fn carrier_line_circle_margin<T: Real>(line: Line2<T>, g: &ArcGeom<T>) -> (T, T) {
    let h = line.side(g.arc.centre);
    (
        -geom_core::radius_gap(h.abs(), g.arc.radius),
        g.arc
            .radius
            .max(reach(g.arc.centre))
            .max(reach(line.origin)),
    )
}

/// A point's coordinate magnitude — the largest `|x|`, `|y|`, which is
/// the size its stored representation rounds at. The infinity norm and
/// not the Euclidean one on purpose: rounding is per coordinate, and
/// this is read only to SCALE a resolution, never to compare lengths.
pub(crate) fn reach<T: Real>(p: Point2<T>) -> T {
    Vec2::from_array(p.to_array()).norm_inf()
}

/// The kind of an isolated contact between two segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CKind {
    /// Contact at a segment endpoint (of at least one of the two),
    /// found by a reading: an end on the other's carrier and in its span,
    /// or a candidate on both carriers at an end of either span. An
    /// adjacent pair's shared vertex is one wherever it is read rather
    /// than recognised (the curved arms).
    Touch,
    /// An adjacent pair's shared stored vertex ([`SharedEnds`]): an end
    /// of both, the adjacency's own contact by construction.
    SharedVertex,
    /// Transversal contact interior to both segments.
    Crossing,
    /// Tangential carrier contact interior to both segments (touching
    /// without crossing — semantically indeterminate for simplicity;
    /// the caller escalates it as a typed error).
    Tangency,
}

/// One isolated contact point.
pub(crate) struct Contact<T: Real> {
    /// Where the segments meet.
    pub point: Point2<T>,
    /// How they meet.
    pub kind: CKind,
}

/// The classified contact set of a segment pair.
pub(crate) enum PairOutcome<T: Real> {
    /// Finitely many isolated contacts (possibly none; duplicates
    /// allowed — the same touch seen from both segments).
    Contacts(Vec<Contact<T>>),
    /// A shared sub-locus of positive length (collinear or cocircular
    /// overlap).
    Overlap,
}

/// Why a pair's contacts were not classified.
#[derive(Debug)]
pub(crate) enum PairRefusal {
    /// A classification in band or poisoned (D4 ¶3).
    Escalated {
        /// The gate that was undecided.
        gate: Gate,
        /// Its reading.
        source: geom_core::Indeterminate,
    },
    /// The planar reader's own classification, in band or poisoned: no
    /// gate of this crate decided it.
    Undecided(geom_core::Indeterminate),
    /// The planar reader gave no answer ([`PairUnread`]).
    Unread(PairUnread),
}

impl From<Escalation> for PairRefusal {
    fn from(e: Escalation) -> Self {
        Self::Escalated {
            gate: e.decision(),
            source: *e.source(),
        }
    }
}

impl PairRefusal {
    /// How the pair's question ended on this refusal.
    pub(crate) fn ended(&self) -> AttemptEnd {
        match self {
            Self::Escalated { source, .. } | Self::Undecided(source) => {
                AttemptEnd::Undecided(*source)
            }
            Self::Unread(_) => AttemptEnd::Unread,
        }
    }

    /// This refusal, saying that a narrower box may decide the pair.
    pub(crate) fn softened(self) -> Self {
        match self {
            Self::Escalated { gate, source } => Self::Escalated {
                gate,
                source: source.a_split_may_decide(),
            },
            Self::Undecided(source) => Self::Undecided(source.a_split_may_decide()),
            unread @ Self::Unread(_) => unread,
        }
    }
}

/// **A line or a circular arc**, which the closed forms below read. An
/// ellipse arc is none, so no arm of theirs has one to answer for.
#[derive(Clone, Copy)]
pub(crate) struct Closed<'a, T: Real> {
    seg: &'a Seg<T>,
    kind: ClosedKind<'a, T>,
}

/// A [`Closed`] segment's carrier.
#[derive(Clone, Copy)]
enum ClosedKind<'a, T: Real> {
    Line,
    Arc(&'a ArcGeom<T>),
}

impl<'a, T: Real> Closed<'a, T> {
    /// `seg`, where it is a line or a circular arc.
    pub(crate) fn of(seg: &'a Seg<T>) -> Option<Self> {
        let kind = match &seg.kind {
            SegKind::Line => ClosedKind::Line,
            SegKind::Arc(g) => ClosedKind::Arc(g),
            SegKind::Ellipse(_) => return None,
        };
        Some(Self { seg, kind })
    }
}

impl<T: Real> core::ops::Deref for Closed<'_, T> {
    type Target = Seg<T>;

    fn deref(&self) -> &Seg<T> {
        self.seg
    }
}

/// Classifies every contact between two lines or circular arcs. Dispatches
/// on carrier kinds; all closed form. Errors are in-band / poisoned
/// classifications, propagated for the caller to wrap (D4 ¶3). `shared` is
/// [`crate::validate::meeting`]'s: two lines read the one that a pair of them can share
/// ([`line_line`]).
pub(crate) fn closed_contacts<T: Decide>(
    s1: Closed<'_, T>,
    s2: Closed<'_, T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let one = match shared {
        [end] => Some(*end),
        _ => None,
    };
    match (s1.kind, s2.kind) {
        (ClosedKind::Line, ClosedKind::Line) => line_line(s1, s2, one, band),
        (ClosedKind::Line, ClosedKind::Arc(g2)) => line_arc(s1, s2, g2, band),
        (ClosedKind::Arc(g1), ClosedKind::Line) => line_arc(s2, s1, g1, band),
        (ClosedKind::Arc(g1), ClosedKind::Arc(g2)) => arc_arc(s1, g1, s2, g2, band),
    }
}

/// [`closed_contacts`] of two segments; `None` where one is an ellipse arc.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn contacts_as_read<T: Decide>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Option<Result<PairOutcome<T>, Escalation>> {
    Some(closed_contacts(
        Closed::of(s1)?,
        Closed::of(s2)?,
        shared,
        band,
    ))
}

/// [`closed_contacts`] of two segments a row built of lines and circular
/// arcs.
#[cfg(test)]
pub(crate) fn pair_contacts<T: Decide>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    closed_contacts(closed(s1), closed(s2), shared, band)
}

/// A segment a row built as a line or a circular arc.
#[cfg(test)]
#[allow(clippy::panic, reason = "a row states its own segments")]
fn closed<T: Real>(seg: &Seg<T>) -> Closed<'_, T> {
    Closed::of(seg).unwrap_or_else(|| panic!("a line or a circular arc"))
}

/// Which ends of a pair are the one stored vertex an adjacent pair
/// shares: the loop stores each vertex once, and both segments' ends at
/// it are that point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SharedEnds {
    /// The first segment's end is the second's start.
    EndToStart,
    /// The first segment's start is the second's end.
    StartToEnd,
}

impl SharedEnds {
    /// The shared vertex, read off the first segment.
    pub(crate) fn point<T: Real>(self, s1: &Seg<T>) -> Point2<T> {
        match self {
            Self::EndToStart => s1.b,
            Self::StartToEnd => s1.a,
        }
    }

    /// Whether `end` is the shared vertex.
    fn holds(self, end: PairEnd) -> bool {
        matches!(
            (self, end),
            (Self::EndToStart, PairEnd::FirstEnd | PairEnd::SecondStart)
                | (Self::StartToEnd, PairEnd::FirstStart | PairEnd::SecondEnd)
        )
    }
}

/// One of a pair's four ends, which [`line_line`] reads against the
/// other segment's carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairEnd {
    FirstStart,
    FirstEnd,
    SecondStart,
    SecondEnd,
}

impl PairEnd {
    /// The end's stored point.
    fn point<T: Real>(self, s1: &Seg<T>, s2: &Seg<T>) -> Point2<T> {
        match self {
            Self::FirstStart => s1.a,
            Self::FirstEnd => s1.b,
            Self::SecondStart => s2.a,
            Self::SecondEnd => s2.b,
        }
    }

    /// The segment whose carrier the end is read against: the other one.
    fn host<'s, T: Real>(self, s1: Closed<'s, T>, s2: Closed<'s, T>) -> Closed<'s, T> {
        match self {
            Self::FirstStart | Self::FirstEnd => s2,
            Self::SecondStart | Self::SecondEnd => s1,
        }
    }
}

/// Joint span membership of a candidate contact point: `None` = not a
/// contact (outside a span), `Interior` = strictly interior to both,
/// `Boundary` = at an endpoint of at least one.
enum Joint {
    Interior,
    Boundary,
}

/// A point definitely outside either span is no contact at that point,
/// whatever the other span reads, so `m2` is not read past a definite
/// miss of `m1`; only then does an indeterminate reading escalate.
fn joint(
    m1: Result<Sign, Escalation>,
    m2: impl FnOnce() -> Result<Sign, Escalation>,
) -> Result<Option<Joint>, Escalation> {
    if let Ok(Sign::Negative) = m1 {
        return Ok(None);
    }
    match (m1, m2()) {
        (_, Ok(Sign::Negative)) => Ok(None),
        (Err(source), _) | (_, Err(source)) => Err(source),
        (Ok(Sign::Positive), Ok(Sign::Positive)) => Ok(Some(Joint::Interior)),
        _ => Ok(Some(Joint::Boundary)),
    }
}

/// **Two straight spans on one line**: [`on_one_line_2d`] of `other` along
/// `host`'s axis, the one reading [`gaps_apart`] and the collinear arm
/// decide on. The admission floor holds it at points inside the session
/// box, and past the box nothing is promised (the geom-core README,
/// "Float rounding"). The floor's family rows read it at `f64` and at
/// `Interval`.
pub(crate) fn on_one_line<T: Real>(host: &Seg<T>, other: &Seg<T>) -> OnOneLine<T> {
    on_one_line_2d(host.unit, (host.a, host.b), (other.a, other.b))
}

/// **What a pair's screen found**: whether it shows the two segments
/// clear of each other, and what it left undecided where it does not.
///
/// Not shown, the pair takes its general reading, which holds whichever
/// way the screen would have gone, so a screen leaves nothing on the
/// record. A refusal of the pair rests on it too ([`Self::before`]): a
/// smaller box may show the pair clear.
struct Screen {
    clear: bool,
    unshown: Wanting,
}

impl Screen {
    /// A screen of several readings, `clear` its answer.
    fn of(clear: impl FnOnce() -> bool) -> Self {
        let (clear, unshown) = Wanting::reading(
            "not shown clear, the pair's general reading holds either way",
            clear,
        );
        Self { clear, unshown }
    }

    /// The pair's outcome: no contact where the screen shows it clear,
    /// `general`'s otherwise. Where `general` leaves a reading undecided,
    /// refusing on it or answering past it, the screen's stand beside it.
    fn before<T: Real>(
        self,
        general: impl FnOnce() -> Result<PairOutcome<T>, Escalation>,
    ) -> Result<PairOutcome<T>, Escalation> {
        if self.clear {
            return Ok(PairOutcome::Contacts(Vec::new()));
        }
        let (read, left) = Wanting::reading(
            "the pair's readings are its question's, and what they leave open is kept below",
            general,
        );
        if left.undecided().is_some() {
            let _ = left.then(self.unshown).rests();
        }
        read
    }
}

/// Whether two straight segments' projections lie apart past the band
/// on either one's axis (the **`Gate::SegmentGap`** predicate, [`line_line`]):
/// on `s1`'s axis first, then on `s2`'s where `s1`'s did not decide.
/// Either axis apart holds every pair of points apart, so the reading is
/// the pair's, whichever segment is named first, as check 9's
/// (`topo::validate`'s `gaps_apart`) is.
///
/// It is a [`Screen`]. Two spans that end level read a gap of zero
/// however far apart they lie across the axis, and one that slides past
/// the other's end turns the gap's sign while the two stay clear.
fn gaps_apart<T: Decide>(s1: &Seg<T>, s2: &Seg<T>, band: Band) -> Screen {
    let apart = |a: &Seg<T>, b: &Seg<T>| {
        shows(
            Gate::SegmentGap,
            on_one_line(a, b).apart(),
            Sign::Positive,
            band,
        )
    };
    Screen::of(|| apart(s1, s2) || apart(s2, s1))
}

/// Whether two straight segments that share a stored vertex, an end of
/// each, can meet only within the band of it: `other` read along
/// `host`'s axis ([`on_one_line`]), on the **`collinear_overlap`**
/// predicate, where the overlap reads no more than Zero.
///
/// The shared vertex is an end of both, so its projection lies in both
/// projected intervals, and the overlap contains it. A point on both
/// segments projects into the overlap, and along `host` its projection is
/// its distance from `host`'s end, so every such point is within the band
/// of the shared vertex: the vertex's own touch. No angle between the two enters, so
/// it holds at a straight joint, a turned one and a reversal alike.
///
/// [`line_line`] asks it only where a carrier side has escalated, so a
/// decided verdict never moves. That pair's joint is then read in band
/// too: the short leg's far end stands off the long one's carrier by
/// `sin θ` times the short leg, the turn [`joint_tangency`] reads levered
/// by the shorter arm. So the escalation moves to the joint, the question
/// it is, and a refusal later in the pass is read.
///
/// topo's check 9 (`lines_meet`) has no such pair to read: it pairs a
/// ring's edges with its outer loop's, and a vertex the two loops share
/// is its arm 1's contact before any edge pair is read.
fn touches_only_near_the_shared_end<T: Decide>(host: &Seg<T>, other: &Seg<T>, band: Band) -> bool {
    matches!(
        decide(
            Gate::CollinearOverlap,
            Margin::of(on_one_line(host, other).extent()),
            band
        ),
        Ok(Sign::Zero | Sign::Negative)
    )
}

/// The collinear arm of [`line_line`]: `other` read along `host`'s axis,
/// through the one reading of two spans on one line
/// ([`on_one_line`]), on the **`collinear_overlap`** predicate — margin:
/// the overlap's signed length (meters; positive = overlap, Zero =
/// endpoint touch, at the overlap's middle, negative = disjoint). Where
/// the pair shares a vertex (`shared`, its point) that vertex is in both
/// spans, so a touch is that vertex, and it is returned as it is stored.
fn collinear_overlap<T: Decide>(
    host: &Seg<T>,
    other: &Seg<T>,
    shared: Option<Point2<T>>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let along = on_one_line(host, other);
    Ok(
        match decide(Gate::CollinearOverlap, Margin::of(along.extent()), band)? {
            Sign::Positive => PairOutcome::Overlap,
            Sign::Negative => PairOutcome::Contacts(Vec::new()),
            Sign::Zero => PairOutcome::Contacts(vec![match shared {
                Some(point) => Contact {
                    point,
                    kind: CKind::SharedVertex,
                },
                None => Contact {
                    point: host.a + host.unit * along.mid(),
                    kind: CKind::Touch,
                },
            }]),
        },
    )
}

/// Line/line contacts, read in the order in which check 9 reads two
/// straight edges (`topo::validate`'s `lines_meet`), on the same
/// predicates, each decided as it reads.
///
/// - First the **`Gate::SegmentGap`** predicate ([`gaps_apart`]): the gap
///   between the two spans' projections on either one's axis
///   ([`on_one_line`]; meters, positive = apart). Spans apart along either axis past the band hold every pair of points
///   apart by as much, so the pair has no contact whatever its sides
///   would read. The four points are the loop's stored vertices
///   (`build_loop_seg`), the geometry the simplicity pass reads, so
///   nothing here computed them and none is charged for its making. A
///   pair with a `shared` vertex is not read: that vertex projects into
///   both spans on either axis, so their gap is zero by construction,
///   never past the band.
/// - Then the four `chord_side` orientations (the Shewchuk-style segment
///   test, trileanized), each end against the other's carrier. Both of
///   one segment's ends definitely on one side of the other's carrier
///   separates them, so the pair has no contact, however the other two
///   sides read.
/// - Both of one segment's ends on the other's carrier ⇒ collinear,
///   resolved by [`collinear_overlap`] along that carrier's axis, however
///   the other pair of sides reads: the whole segment is within the band
///   of that carrier.
/// - Only then does an in-band side escalate. Strictly opposite sides
///   both ways ⇒ one proper crossing; any Zero ⇒ endpoint-on-carrier
///   configurations resolved by `line_span`.
///
/// The `shared` vertex is an end of both segments, so it is on the
/// other's carrier and within its span: its two sides are Zero and its
/// touch holds, none of them read. Read, they would recompute the
/// vertex's offset and arc length from the chord it ends, which over a
/// box carries the box on both factors and straddles the band.
fn line_line<T: Decide>(
    s1: Closed<'_, T>,
    s2: Closed<'_, T>,
    shared: Option<SharedEnds>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    if shared.is_none() {
        return gaps_apart(&s1, &s2, band).before(|| line_sides(s1, s2, None, band));
    }
    line_sides(s1, s2, shared, band)
}

/// [`line_line`], past its gap: read by the four sides.
fn line_sides<T: Decide>(
    s1: Closed<'_, T>,
    s2: Closed<'_, T>,
    shared: Option<SharedEnds>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    use PairEnd::{FirstEnd, FirstStart, SecondEnd, SecondStart};
    let is_shared = |end: PairEnd| shared.is_some_and(|ends| ends.holds(end));
    let side = |end: PairEnd| {
        if is_shared(end) {
            Ok(Sign::Zero)
        } else {
            chord_side(&end.host(s1, s2), end.point(&s1, &s2), band).map(|(sign, _)| sign)
        }
    };
    let shared_point = shared.map(|ends| ends.point(&s1));
    // One segment's two sides may settle the pair whatever the other's
    // read, so an undecided side is on the record only past that.
    let ((on_1, on_2), undecided) = Wanting::reading(
        "a pair settled by one segment's two sides rests on neither of the other's",
        || {
            (
                [side(SecondStart), side(SecondEnd)],
                [side(FirstStart), side(FirstEnd)],
            )
        },
    );
    let separated = |pair: &[Result<Sign, Escalation>; 2]| {
        matches!(
            pair,
            [Ok(Sign::Positive), Ok(Sign::Positive)] | [Ok(Sign::Negative), Ok(Sign::Negative)]
        )
    };
    if separated(&on_1) || separated(&on_2) {
        return Ok(PairOutcome::Contacts(Vec::new()));
    }
    // Both of one segment's ends within the band of the other's carrier
    // put all of it there, so the overlap along that carrier decides the
    // pair, whatever the other pair of sides reads.
    let collinear =
        |pair: &[Result<Sign, Escalation>; 2]| matches!(pair, [Ok(Sign::Zero), Ok(Sign::Zero)]);
    if collinear(&on_1) {
        return collinear_overlap(&s1, &s2, shared_point, band);
    }
    if collinear(&on_2) {
        return collinear_overlap(&s2, &s1, shared_point, band);
    }
    let _ = undecided.rests();
    let sides = (|| Ok([on_1[0]?, on_1[1]?, on_2[0]?, on_2[1]?]))();
    let [o_c, o_d, o_a, o_b] = match sides {
        Ok(sides) => sides,
        // An in-band side of an adjacent pair whose overlap along `s1`
        // is within the band: its only contact is the shared vertex.
        Err(_)
            if let Some(point) = shared_point
                && touches_only_near_the_shared_end(&s1, &s2, band) =>
        {
            return Ok(PairOutcome::Contacts(vec![Contact {
                point,
                kind: CKind::SharedVertex,
            }]));
        }
        Err(source) => return Err(source),
    };
    let opposite = |x: Sign, y: Sign| {
        matches!(
            (x, y),
            (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
        )
    };
    let mut contacts = Vec::new();
    if opposite(o_c, o_d) && opposite(o_a, o_b) {
        // Proper crossing, interior to both. The sides just decided settle
        // the determinant: `s1.chord × s2.chord` is `|s1|` times the rise
        // from `s2.a`'s side of `s1`'s line to `s2.b`'s, decided opposite
        // through the band, so it is definitely nonzero
        // (`Line2::meet_transversal`).
        let line1 = s1.span_line();
        let (t, _) = line1.meet_transversal(&s2.span_line());
        contacts.push(Contact {
            point: line1.at(t),
            kind: CKind::Crossing,
        });
    } else {
        // Non-collinear with some endpoint on a carrier: the carriers
        // meet exactly once, at that endpoint, read by [`touches`]' rule
        // from the side read above.
        for (end, o) in [
            (SecondStart, o_c),
            (SecondEnd, o_d),
            (FirstStart, o_a),
            (FirstEnd, o_b),
        ] {
            let point = end.point(&s1, &s2);
            if is_shared(end) {
                contacts.push(Contact {
                    point,
                    kind: CKind::SharedVertex,
                });
            } else if touches_from(end.host(s1, s2), point, Ok(o), band)? {
                contacts.push(Contact {
                    point,
                    kind: CKind::Touch,
                });
            }
        }
    }
    Ok(PairOutcome::Contacts(contacts))
}

/// Line/arc contacts via the **`Gate::CarrierLineCircle`** predicate —
/// margin: r − |h| where h is the center's signed distance to the
/// carrier line ([`Line2::side`]) (meters: the clearance between the line
/// and the circle; this is the tangency question, and its lever-arm
/// story is the D4 ¶1 one — an angular tangency deviation φ at contact
/// radius r displaces the carriers by ≈ r·φ²/2, so the *displacement*
/// is the honest margin). Negative = the carriers miss; Zero = tangent
/// (one candidate point, the foot of the perpendicular); Positive =
/// secant (two candidates, foot ± √(r² − h²) along the line,
/// [`Line2::circle_heights`] — the
/// radicand is a product of two definitely-positive factors
/// (r − |h|)(r + |h|), so it cannot poison in this branch).
///
/// Before it, the [`Screen`]: where the clearance shows the carriers miss,
/// or [`arc_clear_of_carrier`] certifies the arc away from the whole line,
/// or [`segment_clear_of_circle`] the segment away from the whole circle,
/// there is no contact, and where the carriers meet is not asked. The
/// certificates read **`Gate::CircleExtremePastArc`** and the sides, then
/// **`Gate::CircleFootPastSegment`** and **`Gate::CircleEndClear`**.
fn line_arc<T: Decide>(
    line: Closed<'_, T>,
    arc: Closed<'_, T>,
    g: &ArcGeom<T>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let chord_line = line.chord_line();
    let tc = chord_line.height(g.arc.centre);
    let foot = chord_line.at(tc);
    let (clearance, _) = carrier_line_circle_margin(chord_line, g);
    let screen = Screen::of(|| {
        shows(Gate::CarrierLineCircle, clearance, Sign::Negative, band)
            || arc_clear_of_carrier(&line, &arc, g, band)
            || segment_clear_of_circle(&line, g, tc, band)
    });
    screen.before(|| line_arc_carriers(line, arc, g, (tc, foot, clearance), band))
}

/// [`line_arc`], past its screens: read by where the carriers meet. `tc`
/// is the centre's height along the line, `foot` the point there.
fn line_arc_carriers<T: Decide>(
    line: Closed<'_, T>,
    arc: Closed<'_, T>,
    g: &ArcGeom<T>,
    (tc, foot, clearance): (T, Point2<T>, T),
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let chord_line = line.chord_line();
    let mut contacts = Vec::new();
    let spans = |q| (line_span(&line, q, band), arc_span(g, q, band));
    match decide(Gate::CarrierLineCircle, Margin::of(clearance), band)? {
        Sign::Negative => {}
        Sign::Zero => {
            candidates(
                &mut contacts,
                (line, arc),
                &[foot],
                CKind::Tangency,
                spans,
                Settle::InStretch,
                band,
            )?;
        }
        Sign::Positive => {
            // The centre's height `tc` is read once, above; the crossings
            // stand the half-chord either way of it (`Line2::circle_heights`).
            let half = chord_line.half_chord(g.arc.centre, g.arc.radius.powi(2));
            let crossings = [tc - half, tc + half].map(|t| chord_line.at(t));
            candidates(
                &mut contacts,
                (line, arc),
                &crossings,
                CKind::Crossing,
                spans,
                Settle::InStretch,
                band,
            )?;
        }
    }
    Ok(PairOutcome::Contacts(contacts))
}

/// Whether an arc certainly keeps off a line's whole carrier, read from
/// the arc's span rather than the carriers' clearance. Along a circle
/// the height over a line has one local minimum, at the point that faces
/// the line. An arc that misses that point ([`misses_nearest`]) is
/// therefore lowest at an endpoint, and with both endpoints definitely on
/// one side (`chord_side`) no point of it reaches the line. Where the
/// centre stands is not asked.
fn arc_clear_of_carrier<T: Decide>(
    line: &Seg<T>,
    arc: &Seg<T>,
    g: &ArcGeom<T>,
    band: Band,
) -> bool {
    let along = line.chord_line();
    let up = perp(line.unit);
    [T::one(), -T::one()].into_iter().any(|sense| {
        let away = |p| arc.heading_at(p).dot(up) * sense;
        let past = |q| shows(Gate::ChordSide, along.side(q) * sense, Sign::Positive, band);
        misses_nearest(g, (away(arc.a), away(arc.b)), band) && past(arc.a) && past(arc.b)
    })
}

/// Whether a margin shows `sign`: one reading of a [`Screen`], which holds
/// it off the record and keeps it where it is undecided.
fn shows<T: Decide>(gate: Gate, margin: T, sign: Sign, band: Band) -> bool {
    decide(gate, Margin::of(margin), band) == Ok(sign)
}

/// **Whether an arc definitely misses its circle's point nearest a line or
/// another circle's centre** (**`Gate::CircleExtremePastArc`**), read from
/// which way the arc heads at its two ends: each number is the heading there
/// along a unit direction, away from the line or from the other centre.
///
/// That is the sine of the turn from the nearest point to the end. An arc of
/// up to a half turn holds the nearest point exactly where the distance falls
/// at its start and rises at its end; one of more misses it exactly where the
/// distance rises at its start and falls at its end. At a half turn the two
/// ends' sines are opposite, and the rules are one. No angle is taken, so an
/// arc a sliver short of a turn is read as any other, and a full turn misses
/// nothing.
///
/// **The margin is a length along the arc**, the sine over the radius: how
/// far round the circle an end stands from the nearest point. It is the same
/// length whichever carrier the arc is read against, however long the arc is,
/// and however near one another two circles' centres stand.
///
/// **An end read on the wrong side of the nearest point is harmless.** A
/// heading good to a rounding `u` places an end only to about `δ = r·u`
/// along the arc. At the nearest point the distance is stationary, so an end
/// that far to its wrong side changes the least distance by about `δ²/2r`
/// where it is a line's. Where it is a centre's, `d` from the arc's own and
/// `|r − d|` from the arc, that is `(d/|r − d|)·δ²/2r`, and never more than
/// `δ`: nothing at any radius that a profile admits. As two centres near one
/// another the direction between them is good only to a rounding over `d`,
/// so `u` can be anything up to one; the distance then varies by at most `2d`
/// round the whole circle, and a direction wrong by `u` costs `d·u²/2`, which
/// is no more than the rounding. So nothing is charged
/// for `δ`. It says nothing of **where** the nearest point is, so a reader
/// that wants the place may not use this.
fn misses_nearest<T: Decide>(g: &ArcGeom<T>, (start, end): (T, T), band: Band) -> bool {
    if matches!(g.span, ArcSpan::FullTurn) {
        return false;
    }
    let (falls, rises) = (-start, end);
    let within_half = (g.arc.sweep * T::from_f64(0.5)).cos();
    let held = within_half.select_le_zero(falls.max(rises), falls.min(rises));
    shows(
        Gate::CircleExtremePastArc,
        held * g.arc.radius,
        Sign::Negative,
        band,
    )
}

/// Whether a line segment certainly keeps off an arc's whole carrier,
/// read from the segment's span rather than the carriers' clearance: the
/// line's side of [`arc_clear_of_carrier`]. Along a line the distance to
/// a circle's centre has one local minimum, at `foot`, the line's point
/// nearest the centre. A segment whose span definitely misses `foot` is
/// therefore nearest the centre at an end, and with both ends
/// definitely outside the circle ([`end_clear_of_circle`]) no point of
/// it reaches the circle.
///
/// **The miss** (**`Gate::CircleFootPastSegment`**). The foot is read by
/// its parameter `tc = (c − a)·û` along the segment, so the miss is
/// `line_span`'s margin `min(tc, L − tc)` ([`circle_foot_miss`]), and it
/// must read definitely negative.
fn segment_clear_of_circle<T: Decide>(line: &Seg<T>, g: &ArcGeom<T>, tc: T, band: Band) -> bool {
    let miss = circle_foot_miss(line, tc);
    shows(Gate::CircleFootPastSegment, miss, Sign::Negative, band)
        && [line.a, line.b]
            .into_iter()
            .all(|q| end_clear_of_circle(g, q, true, band))
}

/// **How far a circle's foot misses a segment's span**
/// (**[`Gate::CircleFootPastSegment`]**'s reading): `line_span`'s margin
/// `min(tc, L − tc)` at the foot's parameter `tc` along the chord
/// ([`Seg::chord_line`]'s height of the centre). The admission floor
/// holds it at points inside the session box, and past the box nothing is
/// promised (the geom-core README, "Float rounding"). The floor's family
/// rows read it at `f64` and at `Interval`.
pub(crate) fn circle_foot_miss<T: Real>(line: &Seg<T>, tc: T) -> T {
    tc.min(line.len - tc)
}

/// Whether a segment's end lies definitely outside a circle, or with
/// `outside` false definitely inside it (**`Gate::CircleEndClear`**,
/// positive = outside): `circle_side`'s margin.
fn end_clear_of_circle<T: Decide>(g: &ArcGeom<T>, q: Point2<T>, outside: bool, band: Band) -> bool {
    let sign = if outside {
        Sign::Positive
    } else {
        Sign::Negative
    };
    shows(Gate::CircleEndClear, g.arc.off_carrier(q), sign, band)
}

/// Whether an arc certainly keeps off another circle, read from the
/// arc's span rather than the carriers' clearances; `toward` is the unit
/// from the arc's centre to the other's. Along a circle the
/// distance to another centre has one local minimum, at the point facing
/// it, and one maximum, opposite. An arc that definitely misses the nearest
/// ([`misses_nearest`]) is nearest the other centre at an end, so with both
/// ends definitely outside the other circle ([`end_clear_of_circle`]) no
/// point of it reaches that circle; one missing the farthest is farthest at
/// an end, so with both ends definitely inside, no point of it does either.
///
/// The distance rises along the arc as the arc heads away from the other
/// centre. The end's own radius is square to its heading, so only the way
/// between the centres is left of that, and `toward` is read once for both
/// ends. Two arcs of nearly one circle are read as any others are: arcs drawn
/// on one circle with their points rounded have centres some tens of ε apart,
/// and stand clear of one another round it. Where the centres are one point
/// `toward` is no direction, nothing is shown, and the pair goes on to its
/// carriers.
fn arc_clear_of_circle<T: Decide>(
    arc: &Seg<T>,
    g: &ArcGeom<T>,
    toward: Vec2<T>,
    other: &ArcGeom<T>,
    band: Band,
) -> bool {
    let away = |p: Point2<T>| -arc.heading_at(p).dot(toward);
    let (start, end) = (away(arc.a), away(arc.b));
    let ends = |outside: bool| {
        [arc.a, arc.b]
            .into_iter()
            .all(|q| end_clear_of_circle(other, q, outside, band))
    };
    (misses_nearest(g, (start, end), band) && ends(true))
        || (misses_nearest(g, (-start, -end), band) && ends(false))
}

/// Arc/arc contacts. Predicates, in gate order, all margins in meters:
///
/// - **`Gate::CarrierCirclesIdentity`** — margin: |C₂ − C₁| + ||r₁| − |r₂||
///   (the carrier distance in "same circle" terms). Zero ⇒ cocircular:
///   contact is span overlap on the shared carrier, resolved by
///   `arc_span` of each other's endpoints plus the
///   **`Gate::ArcApexIdentity`** coincidence (identical spans have
///   coincident apexes; complementary spans have antipodal ones).
///   In-band ⇒ nearly-identical carriers — a genuine sliver, escalated.
/// - **`Gate::CarrierCirclesExternal`** — margin: d − (r₁ + r₂), the
///   external clearance g. Positive ⇒ separate; Zero ⇒ externally
///   tangent.
/// - **`Gate::CarrierCirclesInternal`** — margin: d − |r₁ − r₂|, the
///   internal clearance g. Negative ⇒ nested, no contact; Zero ⇒
///   internally tangent to within ε, which the next margin reads;
///   Positive (with external Negative) ⇒ two proper intersections, on
///   the radical line ([`Circles2::crossings`]), whose half-chord's
///   square is a product of four factors: the two clearances, each
///   definite in this branch, and `d + |r₁ − r₂|` and `d + r₁ + r₂`, so
///   it cannot poison.
/// - **`Gate::CarrierCirclesChord`** — margin: the radical foot's depth
///   inside both circles, the mean of rᵢ − |foot − Cᵢ|, the sagitta of
///   the chord the circles cut, or zero where the foot stands outside
///   them. Read where the internal clearance is Zero, which bounds g by
///   ε but not the chord: the foot stands g·r₂/d and g·r₁/d off the
///   circles (the two differ by g), so on near-concentric carriers a g
///   within ε cuts a chord whose ends lie far apart. Positive ⇒ two
///   crossings, [`Circles2::crossings`] as for a proper secant, whose
///   half-chord's square has the sign of g, which the depth past Kε
///   puts definitely positive; Zero ⇒ a tangency: the circles cross, if
///   at all, within √(2r·ε) of the foot, or are nested. In band the
///   pair is read both ways, and where the two readings agree on
///   whether the arcs meet away from their ends, it takes the contacts
///   of both: each is a point within ε of both arcs.
///
///   **What the band costs.** Where the readings disagree, the pair
///   escalates: a crossing pair and a tangency cannot be told apart
///   there, and which one the data is decides the verdict. That is two
///   arcs leaving a point near the tangency direction the same way, a
///   cusp among them, on carriers whose g lies within a factor
///   2d/(r₁ + r₂) of ε (d = 0.1, g from 0.2ε to ε, at r = 1). A smooth
///   joint, or a pair whose arcs hold neither crossing, reads the same
///   both ways. The escalation is sized: its ending offers the
///   tolerance at which the sagitta decides, and the near-tangency note
///   offers the PATHS `.fillet(r)` door, which constructs an exact
///   tangency.
///
/// The margins and the crossings read one [`Circles2`], so the factors
/// the crossings take are the margins decided, bit for bit.
///
/// Past the identity, the [`Screen`]: where a clearance shows the circles
/// apart or nested, or [`arc_clear_of_circle`] certifies either arc away
/// from the other's whole circle, there is no contact, and how the circles
/// meet is not asked. It reads **`Gate::CircleExtremePastArc`** and
/// **`Gate::CircleEndClear`**, in that order. It is not asked where the
/// identity margin is in band: arcs on nearly one circle stand within about
/// ε of each other's circle everywhere, so no radial margin separates them.
///
/// A tangency's candidate is the midpoint of the circles' nearest
/// points, which lie on the line of centres |g| apart, so it stands
/// |g|/2 off each and both spans read it as a carrier point, however
/// far the near-concentric radical foot falls from either circle.
///
/// Divisions by d occur only in branches where the identity margin was
/// definitely positive with the relevant clearances pinned, so d is
/// bounded away from zero there (documented per branch).
fn arc_arc<T: Decide>(
    s1: Closed<'_, T>,
    g1: &ArcGeom<T>,
    s2: Closed<'_, T>,
    g2: &ArcGeom<T>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let circles = carrier_pair(g1, g2);
    let pair = circles.pair();
    match decide(
        Gate::CarrierCirclesIdentity,
        Margin::of(pair.identity()),
        band,
    )? {
        Sign::Zero | Sign::Negative => {
            // Cocircular: span overlap on the shared carrier. Every end
            // lies on it, so the span alone decides each, and an end
            // strictly inside the other span is an overlap, not the
            // touch [`touches`] would read.
            let mut contacts = Vec::new();
            // A ladder over the four ends ([`climb`], [`Answering::Any`]:
            // a theorem, any end strictly inside the other span is an
            // overlap), so an end read in band is kept and refuses only
            // where no other end overlaps; an end at a span's end is a
            // touch.
            let ends = [(g1, s2.a), (g1, s2.b), (g2, s1.a), (g2, s1.b)];
            // any-climb: pin — an_end_inside_answers_past_an_end_in_band
            match climb(Answering::Any, ends, |(host, q)| {
                match arc_span(host, q, band) {
                    Ok(Sign::Positive) => Rung::Answers(()),
                    Ok(Sign::Zero) => {
                        contacts.push(Contact {
                            point: q,
                            kind: CKind::Touch,
                        });
                        Rung::Passes
                    }
                    Ok(Sign::Negative) => Rung::Passes,
                    // An `Escalation` wraps exactly one margin's
                    // refusal, so it stands by that margin.
                    Err(e) => Refusal::Margin(*e.source()).rung(e),
                }
            }) {
                Climb::Answered { .. } => return Ok(PairOutcome::Overlap),
                Climb::Undecided(e) => return Err(e),
                Climb::Passed => {}
            }
            // A full turn holds every carrier point, so a pair with
            // one never reaches here: the loop above found an overlap.
            if let (ArcSpan::Chord { apex: apex1, .. }, ArcSpan::Chord { apex: apex2, .. }) =
                (&g1.span, &g2.span)
                && coincident(Gate::ArcApexIdentity, *apex1, *apex2, band)? == Sign::Zero
            {
                // Same endpoints AND same apex: identical spans.
                return Ok(PairOutcome::Overlap);
            }
            Ok(PairOutcome::Contacts(contacts))
        }
        Sign::Positive => {
            let pair = circles.pair();
            let screen = Screen::of(|| {
                shows(
                    Gate::CarrierCirclesExternal,
                    pair.external(),
                    Sign::Positive,
                    band,
                ) || shows(
                    Gate::CarrierCirclesInternal,
                    pair.internal(),
                    Sign::Negative,
                    band,
                ) || arc_clear_of_circle(&s1, g1, circles.direction(), g2, band)
                    || arc_clear_of_circle(&s2, g2, -circles.direction(), g1, band)
            });
            screen.before(|| arc_arc_carriers((s1, g1), (s2, g2), &circles, band))
        }
    }
}

/// [`arc_arc`] on two circles decided distinct, past its screens: read
/// by where the carriers meet.
fn arc_arc_carriers<T: Decide>(
    (s1, g1): (Closed<'_, T>, &ArcGeom<T>),
    (s2, g2): (Closed<'_, T>, &ArcGeom<T>),
    circles: &Circles2<T>,
    band: Band,
) -> Result<PairOutcome<T>, Escalation> {
    let pair = circles.pair();
    let mut contacts = Vec::new();
    let spans = |q| (arc_span(g1, q, band), arc_span(g2, q, band));
    // A tangency's candidate: the midpoint of the circles'
    // nearest points c₁ + û·s₁ and c₂ + û·s₂, where each arm has
    // bounded d away from zero.
    let tangency = |s1: T, s2: T| {
        let u = circles.direction();
        let (p1, p2) = (g1.arc.centre + u * s1, g2.arc.centre + u * s2);
        p1.mid(p2)
    };
    match decide(
        Gate::CarrierCirclesExternal,
        Margin::of(pair.external()),
        band,
    )? {
        Sign::Positive => {}
        Sign::Zero => {
            // Externally tangent; d = r₁ + r₂ ≥ the definite
            // identity margin, so the division is safe.
            let q = tangency(g1.arc.radius, -g2.arc.radius);
            candidates(
                &mut contacts,
                (s1, s2),
                &[q],
                CKind::Tangency,
                spans,
                Settle::InStretch,
                band,
            )?;
        }
        Sign::Negative => {
            match decide(
                Gate::CarrierCirclesInternal,
                Margin::of(pair.internal()),
                band,
            )? {
                Sign::Negative => {}
                Sign::Zero => {
                    // Internally tangent: d = |Δr| and the
                    // identity margin d + |Δr| = 2d is definite,
                    // so d is bounded away from zero. The foot
                    // lies beyond the smaller circle's centre,
                    // and `radical` is its signed distance
                    // from c₁, about ±r₁.
                    let foot = circles.foot();
                    let depth = (g1.arc.radius - g1.arc.rim(foot) + g2.arc.radius
                        - g2.arc.rim(foot))
                        * T::from_f64(0.5);
                    let read = |points: &[Point2<T>], kind, settle| {
                        let mut found = Vec::new();
                        candidates(&mut found, (s1, s2), points, kind, spans, settle, band)
                            .map(|()| found)
                    };
                    let tangent = || {
                        let side = |r: T| pair.radical().select_le_zero(-r, r);
                        let q = tangency(side(g1.arc.radius), side(g2.arc.radius));
                        read(&[q], CKind::Tangency, Settle::InStretch)
                    };
                    // The carriers stay within ε between the
                    // crossings, so an end there is on both.
                    let secant =
                        || read(&circles.crossings(), CKind::Crossing, Settle::ApartFromEnds);
                    // Only a chord definitely deeper than the
                    // band changes the reading, so a foot outside
                    // the circles reads as the tangency it is.
                    let chord = decide(
                        Gate::CarrierCirclesChord,
                        Margin::of(depth.max(T::zero())),
                        band,
                    );
                    contacts = match chord {
                        Ok(Sign::Positive) => secant()?,
                        Ok(Sign::Zero | Sign::Negative) => tangent()?,
                        Err(undecided) => {
                            let interior = |found: &[Contact<T>]| {
                                found
                                    .iter()
                                    .any(|c| matches!(c.kind, CKind::Crossing | CKind::Tangency))
                            };
                            match (tangent(), secant()) {
                                (Ok(t), Ok(x)) if interior(&t) == interior(&x) => {
                                    t.into_iter().chain(x).collect()
                                }
                                _ => return Err(undecided),
                            }
                        }
                    };
                }
                Sign::Positive => {
                    // Proper secant: d > |Δr| definitely, so
                    // d > 0.
                    let crossings = circles.crossings();
                    candidates(
                        &mut contacts,
                        (s1, s2),
                        &crossings,
                        CKind::Crossing,
                        spans,
                        Settle::InStretch,
                        band,
                    )?;
                }
            }
        }
    }
    Ok(PairOutcome::Contacts(contacts))
}

/// Whether the two segments of a two-vertex loop lie along each other:
/// both are arcs, they bow to one side of the chord, and the second's
/// middle is on the first. An arc and its chord never do, and a full turn,
/// a loop of its own, is never one of two.
///
/// **The side is structure.** An arc stands wholly on the right of its own
/// chord where it turns counterclockwise and on the left where it turns
/// clockwise, and `Gate::SegmentStraightness` holds its middle past the
/// band from the chord. The loop runs the chord out along one arc and back
/// along the other, so two arcs of one turn, the halves of a disc or of a
/// lens, stand on opposite sides of it, and nothing is asked. Read by their
/// middles, the halves of a disc were undecided over a box of radii from
/// about a tenth of the radius up: the span's margin takes the radius
/// twice, and widens by both.
///
/// On one side, the gap between two circles grows only away from where
/// they are nearest, so between two shared corners it is greatest near the
/// middle, or it runs one way from corner to corner and is within ε
/// throughout. Either arc's middle would do: the two stand on one line
/// through both centres, the chord's bisector.
///
/// Whatever the gap does, a definite miss is a point of one arc
/// definitely apart from the other, so arcs within ε of each other
/// throughout never read clear.
///
/// This is [`touches`] with the span read before the circle.
pub(crate) fn arcs_lie_along<T: Decide>(
    first: &Seg<T>,
    second: &Seg<T>,
    band: Band,
) -> Result<bool, Escalation> {
    let (SegKind::Arc(host), SegKind::Arc(arc)) = (&first.kind, &second.kind) else {
        // They part by the arc's sagitta, which `Gate::SegmentStraightness`
        // holds past the band. A loop with an ellipse arc does not ask.
        return Ok(false);
    };
    let ArcSpan::Chord { apex: middle, .. } = arc.span else {
        return Ok(false);
    };
    if host.turn == arc.turn {
        return Ok(false);
    }
    let held = joint(arc_span(host, radial_foot(host, middle), band), || {
        on_carrier(circle_side(host, middle, band))
    })?;
    Ok(held.is_some())
}

/// The two carriers as [`arc_arc`] and [`joint_tangency`] read them.
/// The margins and the crossings read one [`Circles2`], so each factor
/// the crossings take is a margin the caller decided.
pub(crate) fn carrier_pair<T: Real>(g1: &ArcGeom<T>, g2: &ArcGeom<T>) -> Circles2<T> {
    Circles2::new(
        (g1.arc.centre, g1.arc.radius),
        (g2.arc.centre, g2.arc.radius),
    )
}

/// Which ends may settle a candidate a span reads in band
/// ([`end_in_stretch`]).
#[derive(Clone, Copy)]
enum Settle {
    /// Any end in the candidate's stretch.
    InStretch,
    /// An end in the candidate's stretch that stands definitely apart
    /// from both of the other segment's ends: for carriers within ε of
    /// each other between their crossings ([`end_in_stretch`] says
    /// why).
    ApartFromEnds,
}

/// Reads the candidate contacts of two carriers, `points`, each from
/// the two spans' readings of it (`spans`, through [`joint`]): held by
/// both, a candidate is a contact, of kind `interior` inside both spans
/// and a touch at an end. A candidate a span definitely misses settles
/// that point and nothing more, so the pair then reads its ends
/// ([`end_touches`]). In band on a span, it escalates unless the
/// segment's end nearest it stands inside its stretch
/// ([`end_in_stretch`]), and then the ends settle it as for a miss.
fn candidates<T: Decide>(
    contacts: &mut Vec<Contact<T>>,
    (s1, s2): (Closed<'_, T>, Closed<'_, T>),
    points: &[Point2<T>],
    interior: CKind,
    spans: impl Fn(Point2<T>) -> (Result<Sign, Escalation>, Result<Sign, Escalation>),
    settle: Settle,
    band: Band,
) -> Result<(), Escalation> {
    let mut missed = false;
    for (i, &q) in points.iter().enumerate() {
        let (m1, m2) = spans(q);
        let read = [(s1, s2, m1.is_err()), (s2, s1, m2.is_err())];
        match joint(m1, || m2) {
            Ok(None) => missed = true,
            Ok(Some(j)) => contacts.push(Contact {
                point: q,
                kind: match j {
                    Joint::Interior => interior,
                    Joint::Boundary => CKind::Touch,
                },
            }),
            Err(source) => {
                let rival = match points {
                    [first, second] => Some(if i == 0 { second } else { first }),
                    _ => None,
                };
                let settled = read
                    .into_iter()
                    .filter(|&(_, _, in_band)| in_band)
                    .all(|(seg, other, _)| end_in_stretch(seg, other, q, rival, settle, band));
                if !settled {
                    return Err(source);
                }
                missed = true;
            }
        }
    }
    if missed {
        end_touches(contacts, s1, s2, band)?;
    }
    Ok(())
}

/// Whether `seg`'s end nearest the candidate `q`, which `seg`'s span
/// reads in band, stands in `q`'s own stretch: the end `Gate::NearerEnd`
/// picks (margin (q − a)·û − L/2, the projection's offset from the
/// chord's bisector, so the end nearer `q` in distance; on a line, the
/// same t `line_span` reads, less L/2) reads on `other`'s carrier
/// (`circle_side` or `chord_side`), and, where the carriers have a
/// second candidate `rival`, definitely nearer `q` than `rival`
/// (`Gate::OwnCandidate`, margin |end − rival| − |end − q|).
/// Any other reading, in band included, is false, and the caller's
/// escalation stands.
///
/// When it holds, the ends settle the pair as they do after a miss
/// ([`end_touches`]). Were `q` on `seg`, the part of `seg` between `q`
/// and that end is the shorter way round `seg`'s carrier between them
/// (an end nearer in distance is nearer along the carrier, and the
/// part of an arc inside it is at most a half turn). Along `seg`'s
/// carrier the distance to `other`'s rises from each candidate to one
/// peak midway to the next, so that shorter way, from a candidate to a
/// point nearer it than the rival, holds no peak: the distance grows
/// from `q` to the end, which is within ε. That holds on a line and on
/// a circle of any radius or sweep, and whatever `arc_span`'s
/// compression lets the in-band reading reach, because the reading
/// asks the end, not the span. So were `q` on both segments, either
/// `other` holds the end's foot, and the end touches it, or `other`
/// ends between `q` and the foot, within ε of `seg`'s carrier and over
/// the part of `seg` between `q` and its end, and that end touches
/// `seg`. Neither reads clear, unless the touch is at a vertex the pair
/// shares, which the adjacency discounts. Were `q` off either segment, the
/// candidate is a miss, which the ends settle anyway.
///
/// **The discount may absorb a crossing settled on a shared vertex, however
/// far along it is.** The distance grows from `q` to that vertex and is
/// within ε there, so at every member of a box the vertex and all of `seg`'s
/// carrier back to `q` stand by `other`'s carrier as the joint itself does:
/// the lobe the two close is ε deep at most, or as deep as the vertex's
/// distances from the two carriers together, where two arcs end either side
/// of it. (An arc's own is within ε, by its consistency, and a line's is
/// none.) Near what two cells share every pair is within the band, and how
/// far that runs is not measured (`[topology.census]`). The bound rests on
/// both readings, each at every member: that the end is on `other`'s carrier,
/// and that it is nearer `q` than the rival, past which lies the peak. It is
/// why the settle does not read how far `q` is from the vertex.
///
/// So the end read confines the settle to `q`'s stretch, at any
/// crossing angle: at a steep crossing that stretch is short, and the
/// end lies in it only where it stands within about ε of `q` itself.
/// Where `seg` and `other` are adjacent, their shared vertex is on both
/// carriers. If the carriers read secant it is one candidate, `rival`
/// to the other, and settles that one only from nearer it than itself.
/// That fails where the carriers stay within ε between the crossings,
/// an internal near-tangency read as a secant: the shared vertex is on
/// both carriers anywhere there, and the touch the settle leaves may be
/// its own, which the discount absorbs. There the end must stand apart
/// from both of `other`'s ends ([`Settle::ApartFromEnds`], decided as
/// `Gate::ContactAtSharedVertex`).
/// If they read tangent, they cut no chord deeper than ε: a line's
/// `Gate::CarrierLineCircle` margin is that depth, and two circles' is
/// `Gate::CarrierCirclesChord`, which reads a deeper chord as a secant even
/// where the internal clearance is within ε, and a chord within the
/// band as a secant too, keeping a verdict only where the two readings
/// agree. So the carriers re-cross, if at all, within √(2rε) of the
/// tangency, the pair meets there only as the joint does, and the
/// joint pass classifies the joint by its turn ([`joint_tangency`]).
/// How far the two run within ε of each other past the joint is not
/// read: that neighbourhood is the joint's own, and its extent is not a
/// number any pass reads (`[topology.census]`).
fn end_in_stretch<T: Decide>(
    seg: Closed<'_, T>,
    other: Closed<'_, T>,
    q: Point2<T>,
    rival: Option<&Point2<T>>,
    settle: Settle,
    band: Band,
) -> bool {
    let half = seg.len * T::from_f64(0.5);
    let end = match decide(
        Gate::NearerEnd,
        Margin::of(seg.chord_line().height(q) - half),
        band,
    ) {
        Ok(Sign::Negative) => seg.a,
        Ok(Sign::Positive) => seg.b,
        Ok(Sign::Zero) | Err(_) => return false,
    };
    let own = rival.is_none_or(|&rival| {
        matches!(
            decide(
                Gate::OwnCandidate,
                Margin::of(end.distance(rival) - end.distance(q)),
                band
            ),
            Ok(Sign::Positive)
        )
    });
    let apart = || {
        [other.a, other.b].into_iter().all(|e| {
            matches!(
                coincident(Gate::ContactAtSharedVertex, end, e, band),
                Ok(Sign::Positive)
            )
        })
    };
    own && matches!(carrier_side(other, end, band), Ok(Sign::Zero))
        && match settle {
            Settle::InStretch => true,
            Settle::ApartFromEnds => apart(),
        }
}

/// Which side of `host`'s carrier the point `p` lies on: `chord_side`
/// for a line, `circle_side` for an arc.
fn carrier_side<T: Decide>(
    host: Closed<'_, T>,
    p: Point2<T>,
    band: Band,
) -> Result<Sign, Escalation> {
    match host.kind {
        ClosedKind::Line => chord_side(&host, p, band).map(|(side, _)| side),
        ClosedKind::Arc(g) => circle_side(g, p, band),
    }
}

/// The touches of two segments whose carriers meet near a candidate
/// one span definitely missed, or one [`end_in_stretch`] settled: every
/// end of either that touches the other ([`touches`]).
///
/// A candidate stands for a stretch, not a point. Carriers within ε at
/// a tangency stay within ε for about √(2rε) either side of it, and at
/// a crossing of angle φ for about ε/sin φ, which exceeds the Kε a span
/// reading resolves once φ < 1/K. Along either carrier the distance to
/// the other has one local minimum per candidate and grows away from
/// it, so the points of each segment within ε of the other carrier form
/// stretches whose ends inside that zone are segment ends. Two such
/// stretches meet only where an end of one lies in the other, so in the
/// reals the pair comes within ε exactly where some end does. Where the
/// two are adjacent, the stretch through their shared vertex is the
/// joint's own: the touch there is the vertex's to discount, the far
/// ends are what the pair reads (within ε touches, in band escalates,
/// definite is clear), and how far the stretch runs before them is not
/// read (`[topology.census]`).
///
/// The reading of that is one-sided. An end within ε of the other
/// segment never reads clear: each margin is at most the end's distance
/// from the segment. An end further off reads a touch or escalates out
/// to Kε from the carrier and to the span reading's reach past the
/// span's end, which is Kε along a line but grows toward a full turn
/// along an arc ([`arc_span`]'s compression): a refusal, never an
/// acceptance.
fn end_touches<T: Decide>(
    contacts: &mut Vec<Contact<T>>,
    s1: Closed<'_, T>,
    s2: Closed<'_, T>,
    band: Band,
) -> Result<(), Escalation> {
    for (host, other) in [(s1, s2), (s2, s1)] {
        for end in [other.a, other.b] {
            if touches(host, end, band)? {
                contacts.push(Contact {
                    point: end,
                    kind: CKind::Touch,
                });
            }
        }
    }
    Ok(())
}

/// Whether the point `p` touches the segment `host`: it lies on the
/// host's carrier (`chord_side`, or `circle_side` for an arc), and the
/// host's span holds its projection onto that carrier.
pub(crate) fn touches<T: Decide>(
    host: Closed<'_, T>,
    p: Point2<T>,
    band: Band,
) -> Result<bool, Escalation> {
    touches_from(host, p, carrier_side(host, p, band), band)
}

/// [`touches`], from `p`'s side of the host's carrier as already read.
/// On the carrier the point is held by it, and off it, on either side,
/// missed, so [`joint`] settles the pair of readings: a definite miss
/// of the carrier or of the span (`line_span`, or `arc_span` of the
/// radial projection) is no touch, and only then does an in-band
/// reading escalate.
fn touches_from<T: Decide>(
    host: Closed<'_, T>,
    p: Point2<T>,
    side: Result<Sign, Escalation>,
    band: Band,
) -> Result<bool, Escalation> {
    let held = || match host.kind {
        ClosedKind::Line => line_span(&host, p, band),
        ClosedKind::Arc(g) => arc_span(g, radial_foot(g, p), band),
    };
    Ok(joint(on_carrier(side), held)?.is_some())
}

/// A carrier-side reading as [`joint`] takes it: on the carrier is held,
/// and off it, on either side, missed.
fn on_carrier(side: Result<Sign, Escalation>) -> Result<Sign, Escalation> {
    side.map(|side| match side {
        Sign::Zero => Sign::Positive,
        Sign::Positive | Sign::Negative => Sign::Negative,
    })
}

/// `p`'s radial projection onto an arc's circle.
fn radial_foot<T: Decide>(g: &ArcGeom<T>, p: Point2<T>) -> Point2<T> {
    g.arc.centre + (p - g.arc.centre) * (g.arc.radius / g.arc.rim(p))
}

/// Why a ray's crossings of a segment were not counted.
pub(crate) enum RayRefusal {
    /// A grazing ray: the parity question could not be answered
    /// definitely with this ray (an endpoint or tangency on the ray line,
    /// an in-band margin, a contact at the origin). Not a profile error —
    /// the caller deterministically retries the next candidate ray
    /// (Mäntylä ch. 13's "try another ray" made principled: a grazing
    /// answer is refused, never fudged; exhaustion becomes a typed error
    /// at the validation layer).
    Graze,
    /// The segment is an ellipse arc, whose crossings no arm counts yet:
    /// no other ray would.
    EllipseUnbuilt,
}

/// Counts the crossings of the half-line from `origin` along unit `dir`
/// with one segment, for ray-parity containment.
///
/// Predicates: **`Gate::RaySide`** — margin: the signed perpendicular
/// distance of a segment endpoint from the ray's carrier line (meters);
/// any Zero ⇒ graze. **`Gate::RayAdvance`** — margin: the candidate
/// intersection's arc-length parameter along the ray (meters); Zero ⇒
/// the contact is at the ray origin ⇒ graze (unreachable for validated
/// disjoint loops, kept total). Arc segments reuse
/// `Gate::CarrierLineCircle` (tangent carrier ⇒ graze) and `arc_span`
/// (endpoint hit ⇒ graze). Every in-band or poisoned classification is
/// a graze, never a guess.
pub(crate) fn ray_crossings<T: Decide>(
    origin: Point2<T>,
    dir: Vec2<T>,
    seg: &Seg<T>,
    band: Band,
) -> Result<usize, RayRefusal> {
    let side = |q: Point2<T>| -> Result<Sign, RayRefusal> {
        decide(
            Gate::RaySide,
            Margin::of(Line2 { origin, dir }.side(q)),
            band,
        )
        .map_err(|_| RayRefusal::Graze)
    };
    match &seg.kind {
        SegKind::Line => {
            let o_a = side(seg.a)?;
            let o_b = side(seg.b)?;
            match (o_a, o_b) {
                (Sign::Zero, _) | (_, Sign::Zero) => Err(RayRefusal::Graze),
                (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative) => Ok(0),
                _ => {
                    // Endpoints strictly straddle the ray line: one
                    // carrier crossing; count it if strictly ahead. The
                    // sides just decided settle the determinant: `dir ×
                    // chord` is `|dir|` times the rise from `seg.a`'s side
                    // of the ray's line to `seg.b`'s, decided opposite, so
                    // it is definitely nonzero (`Line2::meet_transversal`).
                    let (s, _) = Line2 { origin, dir }.meet_transversal(&seg.span_line());
                    match decide(Gate::RayAdvance, Margin::of(s), band) {
                        Ok(Sign::Positive) => Ok(1),
                        Ok(Sign::Negative) => Ok(0),
                        Ok(Sign::Zero) | Err(_) => Err(RayRefusal::Graze),
                    }
                }
            }
        }
        SegKind::Arc(g) => {
            let ray = Line2 { origin, dir };
            let (clearance, _) = carrier_line_circle_margin(ray, g);
            match decide(Gate::CarrierLineCircle, Margin::of(clearance), band)
                .map_err(|_| RayRefusal::Graze)?
            {
                Sign::Negative => Ok(0),
                Sign::Zero => Err(RayRefusal::Graze),
                Sign::Positive => {
                    let mut count = 0;
                    for t in ray.circle_heights(g.arc.centre, g.arc.radius.powi(2)) {
                        match decide(Gate::RayAdvance, Margin::of(t), band) {
                            Ok(Sign::Negative) => {}
                            Ok(Sign::Positive) => {
                                let q = origin + dir * t;
                                match arc_span(g, q, band) {
                                    Ok(Sign::Positive) => count += 1,
                                    Ok(Sign::Negative) => {}
                                    Ok(Sign::Zero) | Err(_) => return Err(RayRefusal::Graze),
                                }
                            }
                            Ok(Sign::Zero) | Err(_) => return Err(RayRefusal::Graze),
                        }
                    }
                    Ok(count)
                }
            }
        }
        SegKind::Ellipse(_) => Err(RayRefusal::EllipseUnbuilt),
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
pub(crate) mod pair_contact_tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Tol};

    /// Every row here, by its name.
    pub(crate) fn every_row() -> Vec<(&'static str, fn())> {
        macro_rules! named {
            ($($row:ident),* $(,)?) => { vec![$((stringify!($row), $row as fn())),*] };
        }
        named![
            two_arcs_lie_along_each_other_by_their_middles,
            two_halves_of_a_disc_are_apart_over_a_box_of_radii,
            a_gap_read_apart_is_a_real_gap_on_points_in_the_box,
            the_collinear_arm_reads_the_old_arms_projections_and_verdict,
            a_pair_apart_only_along_the_second_axis_is_no_contact_both_ways,
            the_collinear_arm_keeps_its_contract_on_the_real_overlap,
            a_pair_reads_a_touch_near_its_shared_end_only_within_the_band_of_it,
            a_straight_continuation_touches_at_its_shared_vertex,
            every_pair_the_shared_end_touch_rescues_escalates_at_its_joint,
            a_pair_a_step_apart_reads_apart,
            an_end_reads_clear_only_past_the_span_readings_reach,
            a_crossing_read_in_band_settles_on_the_ends_inside_its_stretch,
            arcs_crossing_at_unequal_radii_never_read_no_contact,
            a_pair_reads_no_contact_only_off_both_segments,
            an_end_at_the_band_edge_touches_escalates_or_clears,
            a_tangency_reads_at_the_midpoint_of_the_nearest_points,
            an_end_inside_answers_past_an_end_in_band,
        ]
    }

    // The readers these rows ask, each also compared with the plane
    // instance on the pair it is given (`crate::plane_differential`).
    fn pair_contacts<T: crate::plane_differential::Lane>(
        s1: &Seg<T>,
        s2: &Seg<T>,
        shared: &[SharedEnds],
        band: Band,
    ) -> Result<PairOutcome<T>, Escalation> {
        crate::plane_differential::tap(s1, s2, shared, band);
        super::pair_contacts(s1, s2, shared, band)
    }
    fn collinear_overlap<T: crate::plane_differential::Lane>(
        s1: &Seg<T>,
        s2: &Seg<T>,
        shared: Option<Point2<T>>,
        band: Band,
    ) -> Result<PairOutcome<T>, Escalation> {
        crate::plane_differential::tap(s1, s2, &[], band);
        super::collinear_overlap(s1, s2, shared, band)
    }
    fn line_arc<T: crate::plane_differential::Lane>(
        s1: Closed<'_, T>,
        s2: Closed<'_, T>,
        g: &ArcGeom<T>,
        band: Band,
    ) -> Result<PairOutcome<T>, Escalation> {
        crate::plane_differential::tap(&s1, &s2, &[], band);
        super::line_arc(s1, s2, g, band)
    }
    fn arc_arc<T: crate::plane_differential::Lane>(
        s1: Closed<'_, T>,
        g1: &ArcGeom<T>,
        s2: Closed<'_, T>,
        g2: &ArcGeom<T>,
        band: Band,
    ) -> Result<PairOutcome<T>, Escalation> {
        crate::plane_differential::tap(&s1, &s2, &[], band);
        super::arc_arc(s1, g1, s2, g2, band)
    }

    /// What `line_arc` read: the contact count, or the predicate it
    /// escalated on.
    type Read = Result<usize, Option<geom_core::Predicate>>;

    /// What a pair read, kind by kind: its contacts' kinds, or the
    /// predicate it escalated on or that refused to build an arc.
    type KindsRead = Result<Vec<CKind>, Option<geom_core::Predicate>>;

    fn pt<T: Real>((x, y): (f64, f64)) -> Point2<T> {
        Point2::new(T::from_f64(x), T::from_f64(y))
    }

    fn line<T: crate::plane_differential::Lane>(
        a: (f64, f64),
        b: (f64, f64),
        band: Band,
    ) -> Seg<T> {
        build_seg(pt(a), pt(b), Segment::Line, Consistency::Decide, band)
            .unwrap_or_else(|e| panic!("line {a:?} → {b:?}: {}", e.decision()))
    }

    /// Whether a point stands in the session box.
    fn in_the_box((x, y): (f64, f64)) -> bool {
        x.abs().max(y.abs()) <= 1e3
    }

    /// A segment's two stored ends.
    type Ends = [(f64, f64); 2];

    /// The real gap between two stored segments on `a`'s axis and on
    /// `b`'s, enclosed in `Interval`: each the distance between the two
    /// projected intervals on that segment's real unit chord, negative
    /// where they overlap.
    fn real_gaps(a: Ends, b: Ends) -> [Interval; 2] {
        let p = pt::<Interval>;
        let gap = |[o0, o1]: Ends, [q0, q1]: Ends| {
            let (o0, o1) = (p(o0), p(o1));
            let chord = o1 - o0;
            let unit = chord * (Interval::one() / chord.norm());
            let along = |q: Point2<Interval>| (q - o0).dot(unit);
            let (t0, t1, end) = (along(p(q0)), along(p(q1)), along(o1));
            (t0.min(t1) - end).max(Interval::zero() - t0.max(t1))
        };
        [gap(a, b), gap(b, a)]
    }

    /// **Two arcs of a loop lie along each other by the second's middle**:
    /// out along one and back along the other, within ε they do, in band it
    /// is undecided, and past the band they do not. Two of one turn bow to
    /// opposite sides, and nothing is asked of them.
    ///
    /// Mutant: the turn not read, red on the disc's record.
    #[test]
    fn two_arcs_lie_along_each_other_by_their_middles() {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let eps = band.zero();
        let along = |gap: f64, turn: f64| {
            let one = arc::<f64>((0.0, 0.0), 1.0, 0.0, 1.0, band);
            let two = arc::<f64>((0.0, 0.0), 1.0 + gap * eps, turn, -turn, band);
            let read = |a, b| {
                let bracket = geom_core::k_stats::Bracket::open();
                let read = arcs_lie_along(a, b, band).map_err(|e| e.source().predicate);
                (read, bracket.finish().verdicts.len())
            };
            let first = read(&one, &two);
            assert_eq!(first, read(&two, &one), "gap {gap}ε, turn {turn}, order");
            first
        };
        for (gap, want) in [
            (0.5, Ok(true)),
            (-0.5, Ok(true)),
            (5.0, Err(Gate::CircleSide.erased())),
            (-5.0, Err(Gate::CircleSide.erased())),
            (12.0, Ok(false)),
        ] {
            assert_eq!(along(gap, 1.0).0, want, "gap {gap}ε");
        }
        let rest = 1.0 - core::f64::consts::TAU;
        for gap in [0.0, 5.0] {
            assert_eq!(along(gap, rest), (Ok(false), 0), "the disc's rest, {gap}ε");
        }
    }

    /// **The two halves of a disc are told apart over a box of its radii**,
    /// however wide, since they are told apart by their turn.
    ///
    /// Mutant: the turn not read, undecided on the span from ±0.04 up.
    #[test]
    fn two_halves_of_a_disc_are_apart_over_a_box_of_radii() {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        for half_width in [0.0, 0.01, 0.04, 0.2, 0.5] {
            let radius = Interval::from_bounds(0.55 - half_width, 0.55 + half_width);
            let half = |from: Interval, to: Interval| {
                let at = |x| Point2::new(x, Interval::zero());
                let turn = Segment::Arc(Arc2 {
                    centre: at(Interval::zero()),
                    radius,
                    sweep: Interval::pi(),
                });
                build_seg(at(from), at(to), turn, Consistency::ByConstruction, band)
                    .unwrap_or_else(|e| panic!("±{half_width}: {}", e.decision()))
            };
            let (one, two) = (half(-radius, radius), half(radius, -radius));
            let read = arcs_lie_along(&one, &two, band);
            assert!(matches!(read, Ok(false)), "±{half_width}: {read:?}");
        }
    }

    /// **The gap read apart is a real gap, on stored points anywhere in the
    /// session box.** Two segments whose coordinates are arbitrary `f64`s
    /// out to its walls, up to `390` m long, `b` starting a small step
    /// (`10⁻¹³` … `10⁻⁷` m, either sign) along `a`'s line past its end and
    /// in band across it. Wherever [`gaps_apart`] reads them apart at the
    /// fine band, the `Interval` enclosure of the real gap on one of the
    /// two axes is at least `ε`: the segments are apart in ℝ by the band's
    /// zero. A counterexample sweep: its seed varies, and
    /// [`a_pair_a_step_apart_reads_apart`] is its static witness that the
    /// reading fires here at all.
    #[test]
    fn a_gap_read_apart_is_a_real_gap_on_points_in_the_box() {
        let band = Band::new(1.37e-12, 1.37e-11).unwrap_or_else(|e| panic!("band: {e}"));
        let mut rng = test_utils::fuzz::start("seg-gap-far");
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let far = 10f64.powf(rng.range(0.0, 3.0));
            let a0 = (far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0));
            let th = rng.range(0.0, core::f64::consts::TAU);
            let (dx, dy) = (th.cos(), th.sin());
            let len = 10f64.powf(rng.range(-2.0, 2.59));
            let a1 = (a0.0 + dx * len, a0.1 + dy * len);
            let step = rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-13.0, -7.0));
            let across = rng.range(-1.0, 1.0) * 5e-12;
            let b0 = (
                a1.0 + dx * step - dy * across,
                a1.1 + dy * step + dx * across,
            );
            let phi = th + rng.range(-1.0, 1.0);
            let b1 = (b0.0 + phi.cos() * len, b0.1 + phi.sin() * len);
            let boxed = [a0, a1, b0, b1].iter().all(|&p| in_the_box(p));
            if !boxed || (b1.0 - a1.0) * dx + (b1.1 - a1.1) * dy < 0.0 {
                continue;
            }
            let (s1, s2) = (line::<f64>(a0, a1, band), line::<f64>(b0, b1, band));
            if !gaps_apart(&s1, &s2, band).clear {
                continue;
            }
            let gaps = real_gaps([a0, a1], [b0, b1]);
            assert!(
                gaps.iter().any(|g| g.lo() >= band.zero()),
                "read apart, but the real gaps enclose {gaps:?}: a {a0:?}→{a1:?}, \
                 b {b0:?}→{b1:?} — {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **The collinear arm reads the home's projections, bit for bit,
    /// and the old arm's verdict.** [`collinear_overlap`] reads two
    /// collinear spans through [`geom_core::one_line`]; before, `line_line`
    /// read its own `tc`, `td`, `lo = max(min(tc, td), 0)` and
    /// `hi = min(max(tc, td), L)`, kept here as the oracle.
    /// `s2`'s ends are drawn on `s1`'s line near either of its ends
    /// (`10⁻¹³` … `10⁻⁷` m either way), up to `10³` m out, `s1` up to
    /// `10³` m long. On every draw the home's `lo` is the old one's, bit
    /// for bit, and so is its `hi` except where it is bounded by `s1`'s
    /// own end, which the home projects (`(s1.b − s1.a)·û`) where the old
    /// arm read the stored length: there they differ by at most four
    /// ulps of `L`. And the verdict is the old arm's wherever the old
    /// margin stands further than that ulp gap from a band edge.
    #[test]
    fn the_collinear_arm_reads_the_old_arms_projections_and_verdict() {
        let band = Band::new(1e-12, 1e-11).unwrap_or_else(|e| panic!("band: {e}"));
        let mut rng = test_utils::fuzz::start("seg-collinear-home");
        let sign = |s: Result<Sign, Escalation>| s.map_err(|_| ());
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let far = 10f64.powf(rng.range(0.0, 3.0));
            let a0 = (far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0));
            let th = rng.range(0.0, core::f64::consts::TAU);
            let (dx, dy) = (th.cos(), th.sin());
            let len = 10f64.powf(rng.range(-2.0, 3.0));
            let a1 = (a0.0 + dx * len, a0.1 + dy * len);
            let (end0, end1) = if rng.range(0.0, 1.0) < 0.5 {
                (0.0, -len)
            } else {
                (len, 2.0 * len)
            };
            let mut near = |end: f64| {
                let step = rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-13.0, -7.0));
                let t = end + step;
                (a0.0 + dx * t, a0.1 + dy * t)
            };
            let (b0, b1) = (near(end0), near(end1));
            let (s1, s2) = (line::<f64>(a0, a1, band), line::<f64>(b0, b1, band));
            let tc = (s2.a - s1.a).dot(s1.unit);
            let td = (s2.b - s1.a).dot(s1.unit);
            let (lo, hi) = (tc.min(td).max(0.0), tc.max(td).min(s1.len));
            let along = on_one_line(&s1, &s2);
            let replay = test_utils::fuzz::replay;
            assert_eq!(along.lo().to_bits(), lo.to_bits(), "lo — {}", replay());
            let slack = if along.hi().to_bits() == hi.to_bits() {
                0.0
            } else {
                let end = (s1.b - s1.a).dot(s1.unit);
                assert!(
                    hi == s1.len
                        && along.hi() == end
                        && (end - s1.len).abs() <= 4.0 * s1.len * f64::EPSILON,
                    "hi {} against {hi}, s1's end projected {end}, L {} — {}",
                    along.hi(),
                    s1.len,
                    replay()
                );
                (end - s1.len).abs()
            };
            let margin = hi - lo;
            let edges = [band.zero(), band.escalate()];
            if edges.iter().any(|&e| (margin.abs() - e).abs() <= slack) {
                continue;
            }
            let old = sign(decide(Gate::CollinearOverlap, Margin::of(margin), band));
            let new = match collinear_overlap(&s1, &s2, None, band) {
                Ok(PairOutcome::Overlap) => Ok(Sign::Positive),
                Ok(PairOutcome::Contacts(c)) if c.is_empty() => Ok(Sign::Negative),
                Ok(PairOutcome::Contacts(_)) => Ok(Sign::Zero),
                Err(_) => Err(()),
            };
            assert_eq!(new, old, "margin {margin} — {}", replay());
        }
    }

    /// **A pair apart only along the second segment's axis is no contact,
    /// whichever is named first.** At ε `10⁻⁹`, `K` 10: `s2` runs from the
    /// origin to `(−0.3731…, 0.03117…)`, and `s1` from just past `s2`'s
    /// end on to `(−0.4665…, −0.0340…)`. On `s1`'s axis the projections
    /// touch within the band and no carrier side separates the pair; on
    /// `s2`'s axis the gap is apart. Read with `s1` first the pair needs
    /// the second axis, so both orders are pinned.
    #[test]
    fn a_pair_apart_only_along_the_second_axis_is_no_contact_both_ways() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("band: {e}"));
        let s2 = line::<f64>(
            (0.0, 0.0),
            (-0.3731081377223676, 0.031178661125134788),
            band,
        );
        let s1 = line::<f64>(
            (-0.3731081484093557, 0.03117866152700223),
            (-0.46657191024747935, -0.03400099107344501),
            band,
        );
        for (name, a, b) in [("s1 first", &s1, &s2), ("s2 first", &s2, &s1)] {
            match pair_contacts(a, b, &[], band) {
                Ok(PairOutcome::Contacts(c)) if c.is_empty() => {}
                Ok(PairOutcome::Contacts(c)) => panic!("{name}: {} contacts", c.len()),
                Ok(PairOutcome::Overlap) => panic!("{name}: an overlap"),
                Err(e) => panic!("{name}: escalated on {:?}", e.source().predicate),
            }
        }
    }

    /// The grid point nearest `s1`'s line whose projection along the
    /// Pythagorean direction `(a, b, c)` exceeds the origin's by exactly
    /// `n` (grid units times `c`): an integer solution of `a·x + b·y = n`,
    /// chosen of the family `(x + b·j, y − a·j)` to stand within `c/2`
    /// grid steps of the line.
    fn along_exactly(n: i128, (a, b, c): (i128, i128, i128)) -> [i128; 2] {
        // a·s + b·t = 1 (extended Euclid; a and b are coprime).
        let (mut r0, mut r1, mut s0, mut s1, mut t0, mut t1) = (a, b, 1i128, 0i128, 0i128, 1i128);
        while r1 != 0 {
            let q = r0.div_euclid(r1);
            (r0, r1) = (r1, r0 - q * r1);
            (s0, s1) = (s1, s0 - q * s1);
            (t0, t1) = (t1, t0 - q * t1);
        }
        let (s, t) = (s0 * r0.signum(), t0 * r0.signum());
        let (x, y) = (n * s, n * t);
        // The cross x·b − y·a moves by c² per j; take it nearest zero.
        let cross = x * b - y * a;
        let j = -(cross as f64 / (c * c) as f64).round() as i128;
        [x + b * j, y - a * j]
    }

    /// **The collinear arm's verdict holds of the real overlap, on exact
    /// points.** `s1` runs `k` times a Pythagorean direction `(a, b)` (its
    /// length `k·c` metres exactly, `k` up to `15`) from any point of the
    /// session box, every end in it and on the `2⁻³⁴` m grid. `s2` starts
    /// at a grid point whose projection along `s1` stands an exact
    /// `r ∈ [−30ε, 30ε]` past one of `s1`'s ends ([`along_exactly`], within
    /// the band's zero of `s1`'s line), and runs on away from `s1`, so the
    /// overlap is `r`, exact in `i128`. At ε `10⁻⁹`, `K` 10,
    /// [`collinear_overlap`] keeps its contract to the admission floor
    /// (the geom-core README, "Float rounding"): an overlap only where
    /// `r ≥ Kε`, disjoint only where `r ≤ −Kε`, a touch only where
    /// `|r| ≤ ε`, each less the floor. A counterexample sweep: the draws
    /// stand at those edges.
    #[test]
    fn the_collinear_arm_keeps_its_contract_on_the_real_overlap() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("band: {e}"));
        let (eps, k_eps) = (band.zero(), band.escalate());
        let floor = geom_core::tolerance::ADMISSION_FLOOR;
        let grid = 2f64.powi(-34);
        let unit = 1i128 << 34;
        let mut rng = test_utils::fuzz::start("seg-collinear-exact");
        let dirs: [(i128, i128, i128); 5] = [
            (3, 4, 5),
            (5, 12, 13),
            (8, 15, 17),
            (7, 24, 25),
            (20, 21, 29),
        ];
        let on_grid = |x: f64| (x / grid).round() as i128;
        let sign = |rng: &mut test_utils::fuzz::Rng| if rng.range(0.0, 1.0) < 0.5 { -1 } else { 1 };
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let (mut a, mut b, c) = dirs[(rng.range(0.0, 5.0) as usize).min(4)];
            if rng.range(0.0, 1.0) < 0.5 {
                core::mem::swap(&mut a, &mut b);
            }
            a *= sign(&mut rng);
            b *= sign(&mut rng);
            let k = rng.range(1.0, 15.0).round() as i128;
            let p0 = [on_grid(rng.range(-1e3, 1e3)), on_grid(rng.range(-1e3, 1e3))];
            let p1 = [p0[0] + k * a * unit, p0[1] + k * b * unit];
            // s2 starts `n` past an end of s1 (outward positive) and runs
            // away from s1: the overlap is −n in grid units over c.
            let (from, away) = if rng.range(0.0, 1.0) < 0.5 {
                (p0, -1)
            } else {
                (p1, 1)
            };
            let reach = 30.0 * eps / grid * c as f64;
            let n = rng.range(-reach, reach) as i128;
            let off = along_exactly(n * away, (a, b, c));
            let q0 = [from[0] + off[0], from[1] + off[1]];
            let k2 = rng.range(1.0, 15.0).round() as i128 * away;
            let q1 = [q0[0] + k2 * a * unit, q0[1] + k2 * b * unit];
            let f = |q: [i128; 2]| (q[0] as f64 * grid, q[1] as f64 * grid);
            if ![p0, p1, q0, q1].iter().all(|&p| in_the_box(f(p))) {
                continue;
            }
            let (s1, s2) = (
                line::<f64>(f(p0), f(p1), band),
                line::<f64>(f(q0), f(q1), band),
            );
            let along = |q: [i128; 2]| (q[0] - p0[0]) * a + (q[1] - p0[1]) * b;
            let (t0, t1, end) = (along(q0), along(q1), along(p1));
            let r = (t0.max(t1).min(end) - t0.min(t1).max(0)) as f64 * grid / c as f64;
            let read = match collinear_overlap(&s1, &s2, None, band) {
                Ok(PairOutcome::Overlap) => "overlap",
                Ok(PairOutcome::Contacts(c)) if c.is_empty() => "disjoint",
                Ok(PairOutcome::Contacts(_)) => "touch",
                Err(_) => continue,
            };
            let kept = match read {
                "overlap" => r >= k_eps - floor,
                "disjoint" => r <= -k_eps + floor,
                _ => r.abs() <= eps + floor,
            };
            assert!(
                kept,
                "read {read} at a real overlap of {r:e} m (ε {eps:e}): s1 {:?}→{:?}, \
                 s2 {:?}→{:?} — {}",
                f(p0),
                f(p1),
                f(q0),
                f(q1),
                test_utils::fuzz::replay()
            );
        }
    }

    /// **An adjacent pair reads a touch near its shared end only where
    /// every point it shares is within the band of it, on exact points.**
    /// [`the_collinear_arm_keeps_its_contract_on_the_real_overlap`]'s
    /// draw: `s1` runs `k` times a Pythagorean direction `(a, b)` from a
    /// point of the session box, every end in it and on the `2⁻³⁴` m grid.
    /// `s2` shares one of `s1`'s ends and reaches to a grid point whose
    /// projection along `s1` stands an exact `n ∈ [−30ε, 30ε]` past that
    /// end ([`along_exactly`]) and `j` grid steps across it, `j` from 1 to
    /// `10¹¹`, arriving or leaving at random. The real overlap is `−n`
    /// where `s2` reaches back over `s1`, else zero, exact in `i128`. At
    /// ε `10⁻⁹`, `K` 10, wherever [`touches_only_near_the_shared_end`]
    /// fires the real overlap is at most `ε` and the admission floor. A
    /// counterexample sweep: the draws stand at the band's zero edge.
    #[test]
    fn a_pair_reads_a_touch_near_its_shared_end_only_within_the_band_of_it() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("band: {e}"));
        let eps = band.zero();
        let grid = 2f64.powi(-34);
        let unit = 1i128 << 34;
        let mut rng = test_utils::fuzz::start("seg-adjacent-touch-exact");
        let dirs: [(i128, i128, i128); 5] = [
            (3, 4, 5),
            (5, 12, 13),
            (8, 15, 17),
            (7, 24, 25),
            (20, 21, 29),
        ];
        let on_grid = |x: f64| (x / grid).round() as i128;
        let sign = |rng: &mut test_utils::fuzz::Rng| if rng.range(0.0, 1.0) < 0.5 { -1 } else { 1 };
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let (mut a, mut b, c) = dirs[(rng.range(0.0, 5.0) as usize).min(4)];
            if rng.range(0.0, 1.0) < 0.5 {
                core::mem::swap(&mut a, &mut b);
            }
            a *= sign(&mut rng);
            b *= sign(&mut rng);
            let k = rng.range(1.0, 15.0).round() as i128;
            let p0 = [on_grid(rng.range(-1e3, 1e3)), on_grid(rng.range(-1e3, 1e3))];
            let p1 = [p0[0] + k * a * unit, p0[1] + k * b * unit];
            // `n` past the shared end, outward positive: the overlap is
            // `−n` where `s2` reaches back over `s1`.
            let (shared, away) = if rng.range(0.0, 1.0) < 0.5 {
                (p0, -1)
            } else {
                (p1, 1)
            };
            let reach = 30.0 * eps / grid * c as f64;
            let n = rng.range(-reach, reach) as i128;
            let off = along_exactly(n * away, (a, b, c));
            let j = 10f64.powf(rng.range(0.0, 11.0)).round() as i128 * sign(&mut rng);
            let q = [shared[0] + off[0] - j * b, shared[1] + off[1] + j * a];
            let at = |q: [i128; 2]| (q[0] as f64 * grid, q[1] as f64 * grid);
            if ![p0, p1, q].iter().all(|&p| in_the_box(at(p))) {
                continue;
            }
            let f = |q: [i128; 2]| pt::<f64>(at(q));
            let (from, to) = if rng.range(0.0, 1.0) < 0.5 {
                (shared, q)
            } else {
                (q, shared)
            };
            let Ok(s2) = build_seg(f(from), f(to), Segment::Line, Consistency::Decide, band) else {
                continue;
            };
            let s1: Seg<f64> = build_seg(f(p0), f(p1), Segment::Line, Consistency::Decide, band)
                .unwrap_or_else(|e| panic!("s1: {}", e.decision()));
            if !touches_only_near_the_shared_end(&s1, &s2, band) {
                continue;
            }
            let overlap = (-n).max(0) as f64 * grid / c as f64;
            assert!(
                overlap <= eps + geom_core::tolerance::ADMISSION_FLOOR,
                "read a touch near the shared end at a real overlap of {overlap:e} m \
                 (ε {eps:e}): s1 {:?}→{:?}, s2 {:?}→{:?} — {}",
                f(p0),
                f(p1),
                f(from),
                f(to),
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A straight continuation touches at its shared vertex**, whichever
    /// segment is the host: a leg of `240` m arrives at `(195.4, 159.4)`,
    /// and a `96` m leg leaves it on the same line. The overlap reads
    /// Zero, the shared vertex's own touch, returned as it is stored, and
    /// the joint reads a continuation.
    #[test]
    fn a_straight_continuation_touches_at_its_shared_vertex() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("band: {e}"));
        let v = (195.37792743973, 159.414105497221);
        let (dx, dy) = (0.891_904_4, -0.452_227_4);
        let leaving = line::<f64>(v, (v.0 + 96.0 * dx, v.1 + 96.0 * dy), band);
        let arriving = line::<f64>((v.0 - 240.0 * dx, v.1 - 240.0 * dy), v, band);
        match joint_tangency(&arriving, &leaving, crate::Gate::PathJunctionTurn, band) {
            Ok(reading) => assert!(
                matches!(reading.class, JointClass::SameCarrier),
                "the joint reads a continuation, got {:?}",
                reading.class
            ),
            Err(e) => panic!(
                "the joint decides, got an escalation on {:?}",
                e.source().predicate
            ),
        }
        for (host, other, ends) in [
            (&leaving, &arriving, SharedEnds::StartToEnd),
            (&arriving, &leaving, SharedEnds::EndToStart),
        ] {
            match pair_contacts(host, other, &[ends], band) {
                Ok(PairOutcome::Contacts(c)) => match c[..] {
                    [ref c] => assert!(
                        matches!(c.kind, CKind::SharedVertex) && (c.point.x, c.point.y) == v,
                        "the stored vertex"
                    ),
                    _ => panic!("one contact, got {}", c.len()),
                },
                Ok(_) => panic!("an overlap"),
                Err(e) => panic!("escalated on {:?}", e.source().predicate),
            }
        }
    }

    /// **The pairs the shared-end touch rescues escalate at their joint.**
    /// Two lines meeting at a vertex at angle `θ`, the shorter `Ls` from
    /// `10⁻²` to `10³` m and the longer up to `10³` times it, about a
    /// vertex up to `10⁵` m out, with `sin θ·Ls` drawn across the band
    /// (`0.5ε` … `1.5Kε`), arriving and leaving either way round. Wherever
    /// [`pair_contacts`] escalates and [`touches_only_near_the_shared_end`]
    /// rescues the pair (read with either segment as host, as
    /// `validate::judge_pair` reads a pair in pass order), the joint pass
    /// ([`joint_tangency`]) escalates too: the short leg's far end stands
    /// off the long one's carrier by `sin θ·Ls`, which is the turn the
    /// joint reads, levered by the shorter arm. So the rule moves an
    /// escalation to the joint and never accepts a loop the pair pass
    /// escalated; a change to the joint pass that lets one through reds
    /// here, and owes the rule's soundness its review then. A floor on the
    /// rescues keeps the row from passing empty.
    #[test]
    fn every_pair_the_shared_end_touch_rescues_escalates_at_its_joint() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("band: {e}"));
        let (eps, k_eps) = (band.zero(), band.escalate());
        let mut rng = test_utils::fuzz::start("seg-adjacent-joint-coupling");
        let mut rescued = 0usize;
        let draws = test_utils::fuzz::scaled(20_000);
        for _ in 0..draws {
            let far = 10f64.powf(rng.range(0.0, 5.0));
            let v = (far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0));
            let short = 10f64.powf(rng.range(-2.0, 3.0));
            let long = short * 10f64.powf(rng.range(0.0, 3.0));
            let h = rng.range(0.5 * eps, 1.5 * k_eps);
            let theta = (h / short).asin();
            let th = rng.range(0.0, core::f64::consts::TAU);
            // The long leg arrives along `th`; the short one leaves at
            // `θ` off it, either side, or the other way round.
            let turn = if rng.range(0.0, 1.0) < 0.5 {
                theta
            } else {
                -theta
            };
            let (lu, su) = (th, th + turn);
            let at = |len: f64, ang: f64| (v.0 + len * ang.cos(), v.1 + len * ang.sin());
            let (far_long, far_short) = (at(-long, lu), at(short, su));
            let (prev, next) = if rng.range(0.0, 1.0) < 0.5 {
                ((far_long, v), (v, far_short))
            } else {
                // Reversed traversal: the short leg arrives.
                ((at(-short, su), v), (v, at(long, lu)))
            };
            let build = |(a, b): ((f64, f64), (f64, f64))| {
                build_seg::<f64>(pt(a), pt(b), Segment::Line, Consistency::Decide, band)
            };
            let (Ok(prev), Ok(next)) = (build(prev), build(next)) else {
                continue;
            };
            for (host, other, ends) in [
                (&prev, &next, SharedEnds::EndToStart),
                (&next, &prev, SharedEnds::StartToEnd),
            ] {
                if pair_contacts(host, other, &[], band).is_ok() {
                    continue;
                }
                if pair_contacts(host, other, &[ends], band).is_err() {
                    continue;
                }
                rescued += 1;
                if let Ok(reading) =
                    joint_tangency(&prev, &next, crate::Gate::PathJunctionTurn, band)
                {
                    panic!(
                        "rescued, and the joint decided {:?} on {}: prev {:?}→{:?}, \
                         next {:?}→{:?} — {}",
                        reading.class,
                        reading.gate.erased(),
                        prev.a,
                        prev.b,
                        next.a,
                        next.b,
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
        assert!(
            rescued * 10 >= draws,
            "only {rescued} rescues in {draws} draws — {}",
            test_utils::fuzz::replay()
        );
    }

    /// **A pair a step apart along its line reads apart**: `a` runs
    /// `400` m from `(123.4, −654.3)`, and `b` continues on its line,
    /// starting `10⁻⁷` m past its end. [`gaps_apart`] reads the pair
    /// apart, and the real gap is at least `ε`.
    #[test]
    fn a_pair_a_step_apart_reads_apart() {
        let band = Band::new(1e-12, 1e-11).unwrap_or_else(|e| panic!("band: {e}"));
        let at = |t: f64| (123.4 + 0.6 * t, -654.3 + 0.8 * t);
        let ([a0, a1], [b0, b1]) = ([at(0.0), at(400.0)], [at(400.0 + 1e-7), at(800.0)]);
        let screen = gaps_apart(&line::<f64>(a0, a1, band), &line(b0, b1, band), band);
        assert!(screen.clear);
        let gaps = real_gaps([a0, a1], [b0, b1]);
        assert!(gaps.iter().any(|g| g.lo() >= band.zero()), "{gaps:?}");
    }

    /// The arc on the circle `centre`, `radius` from polar angle `start`
    /// through the signed `sweep`.
    fn arc<T: crate::plane_differential::Lane>(
        centre: (f64, f64),
        radius: f64,
        start: f64,
        sweep: f64,
        band: Band,
    ) -> Seg<T> {
        let at = |t: f64| (centre.0 + radius * t.cos(), centre.1 + radius * t.sin());
        let carrier = Arc2 {
            centre: pt(centre),
            radius: T::from_f64(radius),
            sweep: T::from_f64(sweep),
        };
        build_seg(
            pt(at(start)),
            pt(at(start + sweep)),
            Segment::Arc(carrier),
            Consistency::Decide,
            band,
        )
        .unwrap_or_else(|e| panic!("arc at {centre:?}, r = {radius}: {}", e.decision()))
    }

    fn read<T: crate::plane_differential::Lane>(line: &Seg<T>, arc: &Seg<T>, band: Band) -> Read {
        let SegKind::Arc(g) = &arc.kind else {
            panic!("the arc row is a line")
        };
        match line_arc(closed(line), closed(arc), g, band) {
            Ok(PairOutcome::Contacts(contacts)) => Ok(contacts.len()),
            Ok(PairOutcome::Overlap) => panic!("a line and an arc overlapped"),
            Err(source) => Err(Some(source.source().predicate)),
        }
    }

    fn read_arcs<T: crate::plane_differential::Lane>(s1: &Seg<T>, s2: &Seg<T>, band: Band) -> Read {
        let (SegKind::Arc(g1), SegKind::Arc(g2)) = (&s1.kind, &s2.kind) else {
            panic!("an arc x arc row holds a line")
        };
        match arc_arc(closed(s1), g1, closed(s2), g2, band) {
            Ok(PairOutcome::Contacts(contacts)) => Ok(contacts.len()),
            Ok(PairOutcome::Overlap) => panic!("two arcs on distinct carriers overlapped"),
            Err(source) => Err(Some(source.source().predicate)),
        }
    }

    /// Every row at one scalar: (name, what the pair must read, what it
    /// read). Offsets are in the run's ε and K: `mid` is inside the
    /// band, `2·Kε` and `3·Kε` past it.
    fn rows<T: crate::plane_differential::Lane>() -> Vec<(&'static str, Read, Read)> {
        let t = Tol::witness().get();
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let (eps, k) = (t.eps, t.k);
        let mid = eps * ((1.0 + k) / 2.0);
        let quarter = std::f64::consts::FRAC_PI_2;
        let pi = std::f64::consts::PI;
        // The circle tangent to y = 0 at the origin, where its carrier
        // clearance is decided Zero; the arc runs down its left side.
        let tangent = |sweep| arc::<T>((0.0, 1.0), 1.0, pi, sweep, band);
        // The circle under y = 0, externally tangent to it there; the
        // arc runs clockwise over its top from its left end.
        let below = |sweep: f64| arc::<T>((0.0, -1.0), 1.0, pi, -sweep, band);
        // The circle of radius 2 internally tangent to it there.
        let around = |sweep| arc::<T>((0.0, 2.0), 2.0, pi, sweep, band);
        // How far short of the tangency point an arc of the unit
        // circle stops for its end to stand 3Kε off the other carrier:
        // past the reach.
        let past = (1.0 - 3.0 * k * eps).acos();
        // The same carrier secant to y = 0 by an in-band clearance.
        let secant = arc::<T>((0.0, 1.0), 1.0 + mid, pi, quarter - 3.0 * k * eps, band);
        // The unit circle, cut by y = 0 at (±1, 0), its arc ending an
        // in-band distance past (1, 0).
        let unit = arc::<T>((0.0, 0.0), 1.0, quarter, -(quarter + mid), band);
        let kk = k * eps;
        vec![
            // The tangency point one segment misses and the other holds:
            // the missing segment's end stands within ε of the other,
            // which holds its foot, so the pair touches there.
            (
                "tangent: the line holds the foot, the arc stops 2Kε short of it",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (1.0, 0.0), band),
                    &tangent(quarter - 2.0 * kk),
                    band,
                ),
            ),
            (
                "tangent: the line holds the foot in band, the arc stops 2Kε short of it",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (mid, 0.0), band),
                    &tangent(quarter - 2.0 * kk),
                    band,
                ),
            ),
            (
                "tangent: the line stops 2Kε short of the foot, the arc holds it",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (-2.0 * kk, 0.0), band),
                    &tangent(quarter + 2.0 * kk),
                    band,
                ),
            ),
            (
                "tangent: the line stops 2Kε short of the foot, the arc holds it in band",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (-2.0 * kk, 0.0), band),
                    &tangent(quarter + mid),
                    band,
                ),
            ),
            (
                "tangent: both stop short of the foot on one side, the arc's end over the line",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (-2.0 * kk, 0.0), band),
                    &tangent(quarter - 4.0 * kk),
                    band,
                ),
            ),
            (
                "external tangency: one arc stops 2Kε short of it, the other holds it",
                Ok(1),
                read_arcs(
                    &tangent(quarter - 2.0 * kk),
                    &below(quarter + 2.0 * kk),
                    band,
                ),
            ),
            (
                "external tangency: one arc stops 2Kε short of it, the other holds it in band",
                Ok(1),
                read_arcs(&tangent(quarter - 2.0 * kk), &below(quarter + mid), band),
            ),
            (
                "internal tangency: one arc stops 2Kε short of it, the other holds it in band",
                Ok(1),
                read_arcs(
                    &tangent(quarter - 2.0 * kk),
                    &around(quarter + mid / 2.0),
                    band,
                ),
            ),
            // Separated: the miss is past the reach, or the two stop
            // short on opposite sides of the tangency point.
            (
                "tangent: the line holds the foot, the arc stops past the reach",
                Ok(0),
                read(
                    &line((-1.0, 0.0), (1.0, 0.0), band),
                    &tangent(quarter - past),
                    band,
                ),
            ),
            (
                "tangent: the line stops past the reach, the arc holds the foot",
                Ok(0),
                read(
                    &line(
                        (-1.0, 0.0),
                        (-((1.0 + 3.0 * kk).powi(2) - 1.0).sqrt(), 0.0),
                        band,
                    ),
                    &tangent(quarter + 0.1),
                    band,
                ),
            ),
            (
                "tangent: the line and the arc stop 2Kε short of the foot on opposite sides",
                Ok(0),
                read(
                    &line((-1.0, 0.0), (-2.0 * kk, 0.0), band),
                    &arc::<T>((0.0, 1.0), 1.0, 0.0, -(quarter - 2.0 * kk), band),
                    band,
                ),
            ),
            (
                "external tangency: one arc stops past the reach, the other holds it",
                Ok(0),
                read_arcs(&tangent(quarter - past), &below(quarter + 0.1), band),
            ),
            (
                "internal tangency: one arc stops past the reach, the other holds it",
                Ok(0),
                read_arcs(&tangent(quarter - past), &around(quarter + 0.1), band),
            ),
            (
                "in-band secant: the arc skips the facing point but ends across the line",
                Err(Some(Gate::CarrierLineCircle.erased())),
                read(&line((-2.0, 0.0), (2.0, 0.0), band), &secant, band),
            ),
            (
                "secant: the line misses (1, 0), the arc holds it in band",
                Ok(0),
                read(&line((2.0, 0.0), (3.0, 0.0), band), &unit, band),
            ),
        ]
    }

    /// The rows whose touching end stands at an edge of the band off the
    /// other carrier, the pair's candidate missed by more than Kε: an
    /// arc of the circle tangent to y = 0 at the origin stops short of
    /// it, so that its end stands `δ` above the line (`chord_side`),
    /// outside the circle under it (`circle_side`, positive) or inside
    /// the circle of radius 2 around it (`circle_side`, negative), each
    /// holding the end's foot. Within ε the end touches; in band it
    /// escalates; past Kε the pair is apart.
    fn band_edge_rows<T: crate::plane_differential::Lane>() -> Vec<(String, Read, Read)> {
        let t = Tol::witness().get();
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let (eps, k) = (t.eps, t.k);
        let quarter = std::f64::consts::FRAC_PI_2;
        let pi = std::f64::consts::PI;
        // How far short of the origin the arc stops for its end to stand
        // `δ` off each carrier, in the half-angle forms that keep `δ`'s
        // own digits.
        let over_line = |delta: f64| 2.0 * (delta / 2.0).sqrt().asin();
        let over_below = |delta: f64| 2.0 * ((2.0 * delta + delta * delta) / 8.0).sqrt().asin();
        let inside_around = |delta: f64| 4.0 * (delta.sqrt() / 2.0).asin();
        let short = |alpha: f64| arc::<T>((0.0, 1.0), 1.0, pi, quarter - alpha, band);
        let line = line::<T>((-1.0, 0.0), (1.0, 0.0), band);
        let below = arc::<T>((0.0, -1.0), 1.0, pi, -(quarter + 0.1), band);
        let around = arc::<T>((0.0, 2.0), 2.0, pi, quarter + 0.1, band);
        let mut rows = Vec::new();
        for (name, delta) in [
            ("0.5ε", 0.5 * eps),
            ("0.999ε", 0.999 * eps),
            ("1.001ε", 1.001 * eps),
            ("2ε", 2.0 * eps),
            ("0.999Kε", 0.999 * k * eps),
            ("1.001Kε", 1.001 * k * eps),
            ("2Kε", 2.0 * k * eps),
        ] {
            let want = |predicate| match delta {
                d if d <= eps => Ok(1),
                d if d <= k * eps => Err(Some(predicate)),
                _ => Ok(0),
            };
            rows.push((
                format!("an end {name} above the line"),
                want(Gate::ChordSide.erased()),
                read(&line, &short(over_line(delta)), band),
            ));
            rows.push((
                format!("an end {name} outside the circle under the line"),
                want(Gate::CircleSide.erased()),
                read_arcs(&short(over_below(delta)), &below, band),
            ));
            rows.push((
                format!("an end {name} inside the circle around it"),
                want(Gate::CircleSide.erased()),
                read_arcs(&short(inside_around(delta)), &around, band),
            ));
        }
        rows
    }

    /// **An end reads clear past the span reading's reach, and not
    /// before it**, at `f64` and at `Interval`. Past a line's end that
    /// reach is Kε. Past an arc's end, along its carrier, it is the arc
    /// length at which `arc_span`'s chordal margin leaves the band:
    /// s* = 2r·asin(sin(θ/4) + Kε/2r) − rθ/2 for extent θ, about
    /// Kε/cos(θ/4), which grows without bound toward a full turn. Off
    /// the carrier the reach is Kε.
    #[test]
    fn an_end_reads_clear_only_past_the_span_readings_reach() {
        fn reads<T: crate::plane_differential::Lane>(band: Band) -> Vec<String> {
            let t = Tol::witness().get();
            let ke = t.k * t.eps;
            let at = |angle: f64, r: f64| (r * angle.cos(), r * angle.sin());
            let mut wrong = Vec::new();
            let mut check = |name: String, host: &Seg<T>, p: (f64, f64), clear: bool| {
                let got = touches(closed(host), pt(p), band);
                if matches!(got, Ok(false)) != clear {
                    wrong.push(format!("{name}: clear {clear}, read {got:?}"));
                }
            };
            let line = line::<T>((0.0, 0.0), (1.0, 0.0), band);
            for f in [0.99, 1.01] {
                check(
                    format!("{f}·Kε past a line's end"),
                    &line,
                    (-f * ke, 0.0),
                    f > 1.0,
                );
                check(format!("{f}·Kε off a line"), &line, (0.5, f * ke), f > 1.0);
            }
            let quarter = std::f64::consts::FRAC_PI_2;
            for theta in [quarter, 2.0 * quarter, 3.0 * quarter, 6.0, 6.2] {
                let host = arc::<T>((0.0, 0.0), 1.0, 0.0, theta, band);
                let reach = 2.0 * ((theta / 4.0).sin() + ke / 2.0).asin() - theta / 2.0;
                for f in [0.99, 1.01] {
                    let name = format!("{f}·s* past the end of an arc of extent {theta:.3}");
                    check(name, &host, at(-f * reach, 1.0), f > 1.0);
                    let name = format!("{f}·Kε off an arc of extent {theta:.3}");
                    check(name, &host, at(theta / 2.0, 1.0 + f * ke), f > 1.0);
                }
            }
            wrong
        }
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let mut wrong_reads = reads::<f64>(band);
        wrong_reads.extend(reads::<Interval>(band));
        assert!(wrong_reads.is_empty(), "{}", wrong_reads.join("\n"));
    }

    /// The rows whose crossing a span reads in band. Two unit circles
    /// cross at the origin at angle `phi`, both carriers heading along
    /// +x there; one segment arrives from the left and the other leaves
    /// to the right, each ending `s` (in arc length) short of the
    /// crossing or past it. The chordal span reading of the crossing is
    /// then in band on both, and the segments are 2s apart, or cross.
    /// `rejections`'s dome is the same crossing read as a whole profile,
    /// through the public door, which cannot name these builders. A
    /// line tangent to a circle reads its one candidate in band where
    /// the line ends 0.8Kε either side of the tangency, and its end,
    /// on the circle, touches the arc.
    fn in_band_rows<T: crate::plane_differential::Lane>() -> Vec<(&'static str, Read, Read)> {
        let t = Tol::witness().get();
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let kk = t.k * t.eps;
        let quarter = std::f64::consts::FRAC_PI_2;
        let s = 0.8 * kk;
        // The unit circle through the origin, heading +x there when
        // clockwise, turned by `phi` about the origin: its centre and
        // the polar angle of the origin about it.
        let circle = |phi: f64| ((phi.sin(), -phi.cos()), quarter + phi);
        // Arriving clockwise at the origin's polar angle less `end`.
        let arrive = |phi: f64, end: f64| {
            let (c, at) = circle(phi);
            arc::<T>(c, 1.0, at + quarter, -(quarter - end), band)
        };
        // Leaving clockwise from the origin's polar angle less `start`.
        let leave = |phi: f64, start: f64| {
            let (c, at) = circle(phi);
            arc::<T>(c, 1.0, at - start, -quarter, band)
        };
        let shallow = 0.03;
        // A unit circle's arc of three quarter turns whose end is 2Kε
        // past the crossing, crossed square by a radial line.
        let three_quarters = 3.0 * quarter;
        let x = (three_quarters - 2.0 * kk).sin_cos();
        let radial = line::<T>((0.5 * x.1, 0.5 * x.0), (1.5 * x.1, 1.5 * x.0), band);
        vec![
            (
                "shallow arc x arc: each stops 0.8Kε short of the crossing, opposite sides",
                Ok(0),
                read_arcs(&arrive(0.0, s), &leave(shallow, s), band),
            ),
            (
                "shallow line x arc: each stops 0.8Kε short of the crossing, opposite sides",
                Ok(0),
                read(
                    &line((-1.0, 0.0), (-s, 0.0), band),
                    &leave(shallow, s),
                    band,
                ),
            ),
            (
                "shallow arc x arc: each runs 0.8Kε past the crossing, so they cross",
                Ok(2),
                read_arcs(&arrive(0.0, -s), &leave(shallow, -s), band),
            ),
            (
                "shallow line x arc: each runs 0.8Kε past the crossing, so they cross",
                Ok(2),
                read(
                    &line((-1.0, 0.0), (s, 0.0), band),
                    &leave(shallow, -s),
                    band,
                ),
            ),
            (
                "shallow tangency: the line ends 0.8Kε past the tangency, on the arc",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (s, 0.0), band),
                    &arc::<T>((0.0, 1.0), 1.0, -quarter - 1.0, 2.0, band),
                    band,
                ),
            ),
            (
                "shallow tangency: the line ends 0.8Kε short of the tangency, on the arc",
                Ok(1),
                read(
                    &line((-1.0, 0.0), (-s, 0.0), band),
                    &arc::<T>((0.0, 1.0), 1.0, -quarter - 1.0, 2.0, band),
                    band,
                ),
            ),
            (
                "square: the arc holds the crossing 2Kε from its end, read in band",
                Err(Some(Gate::ArcSpan.erased())),
                read(
                    &radial,
                    &arc::<T>((0.0, 0.0), 1.0, 0.0, three_quarters, band),
                    band,
                ),
            ),
        ]
    }

    /// **A crossing a span reads in band settles on the segments' ends
    /// only inside its stretch**, at `f64` and at `Interval`
    /// ([`in_band_rows`]). At a shallow crossing two segments stopping
    /// short on opposite sides read no contact and two running past it
    /// touch; a line ending either side of its tangency with an arc
    /// touches it at that end; at a square crossing the arc's end lies
    /// off the line, and the in-band reading escalates.
    #[test]
    fn a_crossing_read_in_band_settles_on_the_ends_inside_its_stretch() {
        let mut wrong_rows = wrong("f64", in_band_rows::<f64>());
        wrong_rows.extend(wrong("Interval", in_band_rows::<Interval>()));
        assert!(wrong_rows.is_empty(), "{}", wrong_rows.join("\n"));
    }

    /// Arcs whose carriers cross inside both, as (centre, radius, start,
    /// sweep), their radii orders of magnitude apart: r = 62.76 against
    /// 1.28e-7, crossing 2.43 inside the first and 46ε at ε = 1e-9
    /// inside the second's ends, and r = 80.44 against 0.0317, crossing
    /// 20ε at ε = 1e-12 inside the first's end and 0.157 inside the
    /// second.
    #[allow(clippy::type_complexity)]
    const UNEQUAL_RADII: [(&str, [((f64, f64), f64, f64, f64); 2]); 2] = [
        (
            "r = 62.76 x 1.28e-7",
            [
                (
                    (-106.677_448_867_187_27, 59.130_528_391_886_16),
                    62.755_865_313_469_435,
                    0.986_377_959_232_007_9,
                    4.084_286_531_899_824,
                ),
                (
                    (-86.959_987_196_933_17, -0.447_322_568_277_620_46),
                    1.284_420_198_932_770_8e-7,
                    3.022_777_867_117_959_3,
                    -3.855_885_774_703_99,
                ),
            ],
        ),
        (
            "r = 80.44 x 0.0317",
            [
                (
                    (6.744_101_644_309_793, 79.705_363_072_029_3),
                    80.443_149_988_593_5,
                    5.633_354_791_777_812,
                    -0.902_846_282_788_287_3,
                ),
                (
                    (8.183_130_461_020_52, -0.750_331_493_417_868_4),
                    0.031_696_690_544_870_94,
                    2.274_954_781_868_850_7,
                    4.970_712_391_069_452,
                ),
            ],
        ),
    ];

    /// What each [`UNEQUAL_RADII`] pair reads, both ways round: its
    /// contact count, the predicate it escalated on, or the predicate
    /// that refused to build an arc.
    fn unequal_radii_reads<T: crate::plane_differential::Lane>() -> Vec<(String, KindsRead)> {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let build = |(c, r, start, sweep): ((f64, f64), f64, f64, f64)| {
            let at = |t: f64| (c.0 + r * t.cos(), c.1 + r * t.sin());
            let carrier = Arc2 {
                centre: pt(c),
                radius: T::from_f64(r),
                sweep: T::from_f64(sweep),
            };
            build_seg(
                pt(at(start)),
                pt(at(start + sweep)),
                Segment::Arc(carrier),
                Consistency::Decide,
                band,
            )
            .map_err(|e| Some(e.decision()))
        };
        let mut reads = Vec::new();
        for (name, [first, second]) in UNEQUAL_RADII {
            for (order, (p, q)) in [("", (first, second)), (", reversed", (second, first))] {
                let read = build(p).and_then(|p| {
                    let q = build(q)?;
                    match pair_contacts(&p, &q, &[], band) {
                        Ok(PairOutcome::Contacts(contacts)) => {
                            Ok(contacts.iter().map(|c| c.kind).collect())
                        }
                        Ok(PairOutcome::Overlap) => {
                            panic!("two arcs on distinct carriers overlapped")
                        }
                        Err(refusal) => Err(Some(refusal.source().predicate)),
                    }
                });
                reads.push((format!("{name}{order}"), read));
            }
        }
        reads
    }

    /// **Arcs that cross read a contact at any ratio of their radii**,
    /// at `f64` and at `Interval` ([`UNEQUAL_RADII`]), and at each ε row
    /// exactly what [`unequal_radii_want`] says: never no contact, never
    /// an escalation, never a second crossing.
    #[test]
    fn arcs_crossing_at_unequal_radii_never_read_no_contact() {
        let eps = Tol::witness().eps();
        let want = unequal_radii_want(eps);
        let mut wrong_reads = Vec::new();
        for (scalar, reads) in [
            ("f64", unequal_radii_reads::<f64>()),
            ("Interval", unequal_radii_reads::<Interval>()),
        ] {
            for (i, (name, read)) in reads.into_iter().enumerate() {
                let bad = match &want {
                    Some(want) => read != want[i],
                    None => read.as_ref().is_ok_and(Vec::is_empty),
                };
                if bad {
                    wrong_reads.push(format!("{scalar}: {name} at eps {eps:e}: got {read:?}"));
                }
            }
        }
        assert!(wrong_reads.is_empty(), "{}", wrong_reads.join("\n"));
        if want.is_none() {
            test_utils::vacuity::stood_down(
                "unequal-radii reads",
                &format!(
                    "no pinned reads at eps {eps:e}; asserted only that no pair reads no contact"
                ),
            );
        } else if eps >= 1e-6 {
            test_utils::vacuity::stood_down(
                "unequal-radii reads",
                "the r = 62.76 x 1.28e-7 pair's small arc is sub-eps and refuses to build, \
                 so only the r = 80.44 x 0.0317 pair asserts a crossing here",
            );
        }
    }

    /// The reads [`unequal_radii_reads`] gives at the ε rows the suite
    /// runs, in its order. The first pair's small arc spans about
    /// 4.9e-7, so at 1e-6 its ends stand within ε and it refuses to
    /// build. The second pair crosses 2.0e-11 inside the large arc's
    /// end: within ε of it at 1e-9 and 1e-6, where the crossing reads
    /// at that end, a touch, and the end touches again; 20ε inside it at
    /// 1e-12, a crossing.
    fn unequal_radii_want(eps: f64) -> Option<[KindsRead; 4]> {
        use CKind::{Crossing, Touch};
        let (small, large): (KindsRead, KindsRead) = if eps == 1e-6 {
            (
                Err(Some(Gate::VertexSeparation.erased())),
                Ok(vec![Touch, Touch]),
            )
        } else if eps == 1e-9 {
            (Ok(vec![Crossing]), Ok(vec![Touch, Touch]))
        } else if eps == test_utils::least_eps() {
            // Measured at the least ε: the large pair's circle side reads in
            // band and refuses typed (at 1e-12 it read one crossing).
            (Ok(vec![Crossing]), Err(Some(Gate::CircleSide.erased())))
        } else {
            return None;
        };
        Some([small.clone(), small, large.clone(), large])
    }

    fn wrong<N: std::fmt::Display>(scalar: &str, rows: Vec<(N, Read, Read)>) -> Vec<String> {
        rows.into_iter()
            .filter(|(_, want, got)| want != got)
            .map(|(name, want, got)| format!("{scalar}: {name}: want {want:?}, got {got:?}"))
            .collect()
    }

    /// **A pair reads no contact only where its segments are apart**,
    /// at `f64` and at `Interval`. Decided-tangent carriers stay within
    /// ε of each other for ≈ √(2rε) along them, so where one span misses
    /// the tangency point the pair touches at an end that stands within
    /// ε of the other segment, line × arc and arc × arc, and reads no
    /// contact where every end is past that reach or off the other
    /// span. An in-band secant whose arc skips the facing point but ends
    /// across the line is not certified clear, and a definite line miss
    /// of a secant crossing is no contact whatever the arc reads there.
    #[test]
    fn a_pair_reads_no_contact_only_off_both_segments() {
        let mut wrong_rows = wrong("f64", rows::<f64>());
        wrong_rows.extend(wrong("Interval", rows::<Interval>()));
        assert!(wrong_rows.is_empty(), "{}", wrong_rows.join("\n"));
    }

    /// **An end at an edge of the band reads as its distance says**, at
    /// `f64` and at `Interval`: within ε of the other segment it
    /// touches, in band it escalates on the carrier reading, and past Kε
    /// the pair is apart ([`band_edge_rows`]).
    #[test]
    fn an_end_at_the_band_edge_touches_escalates_or_clears() {
        let mut wrong_rows = wrong("f64", band_edge_rows::<f64>());
        wrong_rows.extend(wrong("Interval", band_edge_rows::<Interval>()));
        assert!(wrong_rows.is_empty(), "{}", wrong_rows.join("\n"));
    }

    /// What two arcs about their circles' facing angles read: the
    /// contacts' kinds and points, or the predicate they escalated on.
    fn facing_contacts<T: crate::plane_differential::Lane>(
        (c1, r1, t1): ((f64, f64), f64, f64),
        (c2, r2, t2): ((f64, f64), f64, f64),
        band: Band,
    ) -> Result<Vec<(CKind, Point2<T>)>, Option<geom_core::Predicate>> {
        let s1 = arc::<T>(c1, r1, t1 - 0.5, 1.0, band);
        let s2 = arc::<T>(c2, r2, t2 - 0.5, 1.0, band);
        match pair_contacts(&s1, &s2, &[], band) {
            Ok(PairOutcome::Contacts(contacts)) => {
                Ok(contacts.into_iter().map(|c| (c.kind, c.point)).collect())
            }
            Ok(PairOutcome::Overlap) => panic!("two arcs on distinct carriers overlapped"),
            Err(refusal) => Err(Some(refusal.source().predicate)),
        }
    }

    /// **A tangency's contact is the midpoint of the circles' nearest
    /// points**, `|g|/2` off each, wherever the radical foot falls, and
    /// a chord the circles cut deeper than the band reads as its two
    /// crossings although their internal clearance `g` is within ε. Two
    /// arcs a radian long about the facing points, at `f64` (kinds and
    /// point) and `Interval` (kinds); near-concentric circles stand
    /// `17ε` apart, where the foot is `g·r/d`, 0.03, off both.
    #[test]
    fn a_tangency_reads_at_the_midpoint_of_the_nearest_points() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let (d, g) = (17.0 * eps, 0.5 * eps);
        let pi = core::f64::consts::PI;
        let rows = [
            (
                "internal",
                ((0.0, 0.0), 1.0, 0.0),
                ((0.5, 0.0), 0.5 + g, 0.0),
                Some(1.0 + g / 2.0),
            ),
            (
                "internal, larger second",
                ((0.5, 0.0), 0.5 + g, 0.0),
                ((0.0, 0.0), 1.0, 0.0),
                Some(1.0 + g / 2.0),
            ),
            (
                "external",
                ((0.0, 0.0), 1.0, 0.0),
                ((2.0 + g, 0.0), 1.0, pi),
                Some(1.0 + g / 2.0),
            ),
            (
                "near-concentric, nested",
                ((0.0, 0.0), 1.0, 0.0),
                ((d, 0.0), 1.0 - d - g, 0.0),
                Some(1.0 - g / 2.0),
            ),
            (
                "near-concentric, nested, larger second",
                ((d, 0.0), 1.0 - d - g, 0.0),
                ((0.0, 0.0), 1.0, 0.0),
                Some(1.0 - g / 2.0),
            ),
            (
                "near-concentric chord",
                ((0.0, 0.0), 1.0, 0.0),
                ((d, 0.0), 1.0 - d + g, 0.0),
                None,
            ),
        ];
        let mut wrong_rows = Vec::new();
        for (name, one, two, at) in rows {
            let want = match at {
                Some(_) => vec![CKind::Tangency],
                None => vec![CKind::Crossing, CKind::Crossing],
            };
            match facing_contacts::<f64>(one, two, band) {
                Ok(got) => {
                    let kinds: Vec<CKind> = got.iter().map(|c| c.0).collect();
                    if kinds != want {
                        wrong_rows.push(format!("f64: {name}: want {want:?}, got {kinds:?}"));
                    }
                    if let (Some(x), [(_, p)]) = (at, got.as_slice()) {
                        let off = p.distance(Point2::new(x, 0.0));
                        if off > 0.01 * eps {
                            wrong_rows
                                .push(format!("f64: {name}: contact {p:?}, {off:e} off ({x}, 0)"));
                        }
                    }
                }
                Err(e) => wrong_rows.push(format!("f64: {name}: escalated on {e:?}")),
            }
            match facing_contacts::<Interval>(one, two, band) {
                Ok(got) if got.iter().map(|c| c.0).collect::<Vec<_>>() == want => {}
                got => wrong_rows.push(format!(
                    "Interval: {name}: want {want:?}, got {:?}",
                    got.map(|g| g.into_iter().map(|c| c.0).collect::<Vec<_>>())
                )),
            }
        }
        assert!(
            wrong_rows.is_empty(),
            "at eps {eps:e}:\n{}",
            wrong_rows.join("\n")
        );
    }

    /// **An end inside the other span answers past an end in band**
    /// (`arc_arc`'s cocircular climb, `Any`). Two arcs of the unit
    /// circle: the first from angle 0 over a quarter turn; the second
    /// starts an in-band distance past the first's end and runs back to
    /// `π/4`. The second's start, read first, is in band of the first's
    /// span; its end, strictly inside it, is an overlap. A first-refusal
    /// loop escalated at the start.
    #[test]
    fn an_end_inside_answers_past_an_end_in_band() {
        let t = Tol::witness().get();
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let mid = t.eps * ((1.0 + t.k) / 2.0);
        let quarter = std::f64::consts::FRAC_PI_2;
        let first = arc::<f64>((0.0, 0.0), 1.0, 0.0, quarter, band);
        let second = arc::<f64>((0.0, 0.0), 1.0, quarter + mid, -(quarter / 2.0 + mid), band);
        let (SegKind::Arc(g1), SegKind::Arc(g2)) = (&first.kind, &second.kind) else {
            panic!("two arcs")
        };
        assert!(
            arc_span(g1, second.a, band).is_err(),
            "the second's start is in band of the first's span"
        );
        assert!(
            matches!(
                arc_arc(closed(&first), g1, closed(&second), g2, band),
                Ok(PairOutcome::Overlap)
            ),
            "an end strictly inside the other span is an overlap"
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod ellipse_seg_tests {
    use super::*;
    use geom_core::{Tol, UnitVec2};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"))
    }

    /// The chord arc of a `semi_u` by `semi_v` ellipse about the origin,
    /// its principal along x, from anomaly `from` through `sweep`.
    fn arc((semi_u, semi_v): (f64, f64), from: f64, sweep: f64) -> Seg<f64> {
        let ellipse = Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u,
            semi_v,
            sweep,
        };
        let at = |e| ellipse.on_phase(UnitVec2::of_angle(e));
        build_seg(
            at(from),
            at(from + sweep),
            Segment::Ellipse(ellipse),
            Consistency::Decide,
            band(),
        )
        .unwrap_or_else(|e| panic!("({semi_u}, {semi_v}): {}", e.decision()))
    }

    /// **What is said of a segment's own ends is so, and no more than is so**
    /// ([`Landed`]): of arcs that the checks admit, each vertex as far off as they let it
    /// stand, no own end is farther from its vertex than is said, and of a circle's one is
    /// more than a zero short of none. An ellipse arc's start is read nearer than is said.
    ///
    /// Red where either figure of an arc's is a zero less, which is a false clear
    /// (`crate::boxed_joint_fuzz`), or a zero more.
    #[test]
    fn a_segments_own_ends_stand_where_they_are_said_to() {
        let zero = band().zero();
        let (mut said, mut most) = ([0; 2], [0.0_f64; 2]);
        for off in [0.0, 0.95, -0.95] {
            for miss in [0.0, 0.95, -0.95] {
                for (ratio, sweep) in [(1.0, 1.2), (1.0, -2.5), (0.5, 1.2), (0.5, -2.5)] {
                    // An ellipse's ends are both read from either end, and share the zero.
                    let share = if ratio == 1.0 { 1.0 } else { 0.25 };
                    let (off, miss) = (off * share, miss * share);
                    // Both radially, so that the two add up at the stop.
                    let (start, stop) = (UnitVec2::of_angle(0.0), UnitVec2::of_angle(sweep));
                    let (arc, own) = if ratio == 1.0 {
                        let arc = Arc2 {
                            centre: Point2::new(0.0, 0.0),
                            radius: 1.0,
                            sweep,
                        };
                        let own = [start, stop].map(|u| arc.centre + u.get());
                        (Segment::Arc(arc), own)
                    } else {
                        let ellipse = Ellipse2 {
                            centre: Point2::new(0.0, 0.0),
                            principal: UnitVec2::exact_x(),
                            semi_u: 1.0,
                            semi_v: ratio,
                            sweep,
                        };
                        let own = [start, stop].map(|u| ellipse.on_phase(u));
                        (Segment::Ellipse(ellipse), own)
                    };
                    let out = |p: Point2<f64>, by: f64| p + (p - Point2::new(0.0, 0.0)) * by;
                    // The end is off the landing, which is off the circle as the start is.
                    let a = out(own[0], off * zero);
                    let b = if ratio == 1.0 {
                        out(own[1], (off + miss) * zero)
                    } else {
                        out(own[1], miss * zero)
                    };
                    let seg = build_seg(a, b, arc, Consistency::Decide, band());
                    let Ok(Seg {
                        landed: Some(landed),
                        ..
                    }) = seg
                    else {
                        panic!("{off}, {miss}, {ratio}, {sweep}: none, or nothing said");
                    };
                    let stands = [own[0].distance(a), own[1].distance(b)].map(|d| d / zero);
                    for end in 0..2 {
                        assert!(
                            stands[end] <= f64::from(landed.zeros()[end]),
                            "{off}, {miss}, {ratio}, {sweep}: {stands:?} zeros, said {landed:?}"
                        );
                        if ratio == 1.0 {
                            said[end] = landed.zeros()[end];
                            most[end] = most[end].max(stands[end]);
                        }
                    }
                }
            }
        }
        for end in 0..2 {
            assert!(
                most[end] > f64::from(said[end]) - 1.0,
                "{most:?} zeros at most, said {said:?}"
            );
        }
        let straight = line(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0));
        assert_eq!(straight.landed.map(Landed::zeros), Some([0, 0]));
    }

    /// The straight segment from `a` to `b`.
    fn line(a: Point2<f64>, b: Point2<f64>) -> Seg<f64> {
        build_seg(a, b, Segment::Line, Consistency::Decide, band())
            .unwrap_or_else(|e| panic!("line: {}", e.decision()))
    }

    /// **A meeting is excused by the names of the ends that meet**: where
    /// both are a vertex the pair shares, and not where the pair shares
    /// none, or where the two meet at another end too, or where one end
    /// alone is there.
    #[test]
    fn a_meeting_is_excused_only_at_the_named_ends() {
        use crate::meeting::Lowered;
        use crate::validate::{Meeting, meeting};
        let host = || arc((2.0, 1.0), 0.0, 1.0);
        let (from, to) = (host().a, host().b);
        let out = to + (to - Point2::new(0.0, 0.0));
        let read = |leg: [Point2<f64>; 2], shared: &[SharedEnds]| {
            let leg = line(leg[0], leg[1]);
            let loops = [vec![host(), leg]];
            meeting(&Lowered::of(&loops), [(0, 0), (0, 1)], shared, band())
                .unwrap_or_else(|e| panic!("{shared:?}: {e:?}"))
        };
        let (named, other) = (SharedEnds::EndToStart, SharedEnds::StartToEnd);
        let leaving = [to, out];
        assert_eq!(read(leaving, &[named]), Meeting::Clear);
        assert_eq!(read(leaving, &[]), Meeting::Touch);
        let closing = [to, from];
        assert_eq!(read(closing, &[named, other]), Meeting::Clear);
        assert_eq!(read(closing, &[named]), Meeting::Touch);
        assert_eq!(read(closing, &[other]), Meeting::Touch);
        // The arc's end inside the leg, whose own start is off the arc.
        let past = [to.mid(Point2::new(0.0, 0.0)), out];
        assert_eq!(read(past, &[]), Meeting::Touch);
    }

    /// **A crossing names the pair before an end on the other segment does**,
    /// whichever way the line runs: from outside an ellipse's arc across it,
    /// to its end on the arc's far side.
    #[test]
    fn a_crossing_names_a_pair_that_also_touches() {
        use crate::meeting::Lowered;
        use crate::validate::{Meeting, meeting};
        let host = || arc((2.0, 1.0), 0.0, core::f64::consts::PI);
        let on = |t: f64| Point2::new(2.0 * t.cos(), t.sin());
        let (near, far) = (on(0.8), on(2.5));
        let outside = near + (near - far);
        for leg in [line(outside, far), line(far, outside)] {
            let loops = [vec![host(), leg]];
            let lowered = Lowered::of(&loops);
            for pair in [[(0, 0), (0, 1)], [(0, 1), (0, 0)]] {
                let read = meeting(&lowered, pair, &[], band());
                assert!(matches!(read, Ok(Meeting::Crossing)), "{read:?}");
            }
        }
        let short = line(near.mid(far), far);
        let loops = [vec![host(), short]];
        let read = meeting(&Lowered::of(&loops), [(0, 0), (0, 1)], &[], band());
        assert!(matches!(read, Ok(Meeting::Touch)), "{read:?}");
    }

    /// **A shared vertex that is a box is one vertex.** The ends' names excuse
    /// the joint. A box of a zero or more leaves open how far the curves' own
    /// crossing stands from the vertex, and the pair is then undecided and
    /// never named a meeting
    /// (`work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md`).
    #[test]
    fn a_boxed_vertex_is_excused_by_its_name() {
        use crate::meeting::Lowered;
        use crate::validate::{Meeting, meeting};
        use geom_core::Interval;
        let f = |x: f64| Interval::from_bounds(x, x);
        let at = |x: f64, y: Interval| Point2::new(f(x), y);
        let half = Segment::Ellipse(Ellipse2 {
            centre: at(0.0, f(0.0)),
            principal: UnitVec2::exact_x(),
            semi_u: f(2.0),
            semi_v: f(1.0),
            sweep: Interval::pi(),
        });
        let built = |a, b, segment| {
            build_seg(a, b, segment, Consistency::ByConstruction, band())
                .unwrap_or_else(|e| panic!("{}", e.decision()))
        };
        for (zeros, clear) in [(0.0, true), (0.1, true), (0.3, true), (5.0, false)] {
            let wide = zeros * band().zero();
            let corner = at(-2.0, Interval::from_bounds(-wide, wide));
            let arc = built(at(2.0, f(0.0)), corner, half);
            let leg = built(corner, at(0.0, f(-3.0)), Segment::Line);
            let read = meeting(
                &Lowered::of(&[vec![arc, leg]]),
                [(0, 0), (0, 1)],
                &[SharedEnds::EndToStart],
                band(),
            );
            let undecided = matches!(read, Err(PairRefusal::Undecided(_)));
            assert!(
                matches!(read, Ok(Meeting::Clear)) || (undecided && !clear),
                "{zeros}: {read:?}"
            );
        }
    }

    /// **The lever at an ellipse end is the leg's speed there**, whichever
    /// end: a quarter of a 1 : `b` ellipse has its long
    /// semi-axis for lever at the flat end and `b` at the sharp one, and
    /// a turn at either is levered by its own.
    #[test]
    fn the_lever_is_the_conjugate_semi_diameter() {
        for b in [0.5, 0.1, 1e-3] {
            let quarter = arc((1.0, b), 0.0, core::f64::consts::FRAC_PI_2);
            let (sharp, flat) = (quarter.arm(quarter.a), quarter.arm(quarter.b));
            assert!((sharp - b).abs() < 1e-12, "b = {b}: sharp end {sharp}");
            assert!((flat - 1.0).abs() < 1e-12, "b = {b}: flat end {flat}");
        }
        // A short arc reaches no further than its chord.
        let short = arc((1.0, 0.5), 1.5, 0.1);
        assert_eq!(short.arm(short.a).to_bits(), short.len.to_bits());
    }

    /// **A turn that swings a slender leg clear of the line it leaves
    /// is a corner at its sharp end**, where the radius of curvature,
    /// `b²`, would put the same turn in the band.
    #[test]
    fn a_turn_at_a_sharp_end_is_read_at_the_legs_speed() {
        let band = band();
        let b = 1e-3;
        let leg = arc((1.0, b), 0.0, core::f64::consts::FRAC_PI_2);
        let turn = 3.0 * band.escalate() / b;
        assert!(turn * b * b < band.zero(), "the curvature's lever is none");
        let arriving = UnitVec2::of_angle(core::f64::consts::FRAC_PI_2 - turn).get();
        let read = junction_turn(
            Gate::PathJunctionTurn,
            arriving,
            leg.heading_at(leg.a),
            leg.arm(leg.a),
            TurnSense::Signed,
            band,
        )
        .unwrap_or_else(|e| panic!("escalated: {e:?}"));
        assert_eq!(read.0.sign, Sign::Positive);
    }

    /// The whole 1 by `b` ellipse about the origin, its vertex at
    /// anomaly `from`, its facts trusted.
    fn whole(b: f64, from: f64) -> Result<Seg<f64>, ShapeIssue<f64>> {
        let ellipse = Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0,
            semi_v: b,
            sweep: core::f64::consts::TAU,
        };
        full_turn_ellipse(ellipse.on_phase(UnitVec2::of_angle(from)), ellipse, band())
    }

    /// A full turn's lever is its speed at its vertex, and its reach is
    /// metered at the lesser semi-axis, so a needle within the band is no
    /// turn however long it is.
    #[test]
    fn a_full_turn_is_metered_where_it_is_narrow() {
        let quarter = core::f64::consts::FRAC_PI_2;
        for (from, want) in [(0.0, 0.1), (quarter, 1.0)] {
            let seg = whole(0.1, from).unwrap_or_else(|e| panic!("{}", e.decision()));
            assert!((seg.arm(seg.a) - want).abs() < 1e-12, "from {from}");
        }
        assert!(matches!(
            whole(0.25 * band().zero(), 0.0),
            Err(ShapeIssue::DegenerateTurn { .. })
        ));
    }

    /// The heading's basis is the radius of curvature: `b²` at the sharp
    /// end of a 1 by `b` ellipse and `1/b` at the flat one.
    #[test]
    fn a_heading_is_taken_across_the_radius_of_curvature() {
        let quarter = arc((1.0, 0.1), 0.0, core::f64::consts::FRAC_PI_2);
        let (sharp, flat) = (
            quarter.heading_basis(quarter.a),
            quarter.heading_basis(quarter.b),
        );
        assert!((sharp - 0.01).abs() < 1e-12, "{sharp}");
        assert!((flat - 10.0).abs() < 1e-9, "{flat}");
    }

    /// **A joint with an ellipse arc is read at its lever**: against a
    /// line, at the sharp end and at the flat one, a turn within ε at the
    /// lever is tangent, one in the band escalates and one past it is a
    /// corner.
    #[test]
    fn a_joint_with_an_ellipse_arc_is_read_at_its_lever() {
        let band = band();
        let b = 0.01;
        for (from, lever) in [(0.0, b), (core::f64::consts::FRAC_PI_2, 1.0)] {
            let leg = arc((1.0, b), from, 1.3);
            let read = |margin: f64| {
                let turn = margin / lever;
                let h = leg.heading_at(leg.a);
                let arriving = Vec2::new(h.x + h.y * turn, h.y - h.x * turn);
                let before = leg.a - arriving * (2.0 / arriving.norm());
                let line = build_seg(before, leg.a, Segment::Line, Consistency::Decide, band)
                    .unwrap_or_else(|e| panic!("a line: {}", e.decision()));
                joint_tangency(&line, &leg, Gate::PathJunctionTurn, band).map(|j| j.class)
            };
            let mid = 0.5 * (band.zero() + band.escalate());
            assert!(matches!(read(0.0), Ok(JointClass::Tangent)), "{from}");
            let within = read(0.5 * band.zero());
            assert!(matches!(within, Ok(JointClass::Tangent)), "{from}");
            assert!(read(mid).is_err(), "{from}: in band");
            let past = read(3.0 * band.escalate());
            assert!(matches!(past, Ok(JointClass::Transversal)), "{from}");
        }
    }

    /// An ellipse arc leaves and lands along its carrier's tangent, in
    /// its own sense.
    #[test]
    fn an_ellipse_arc_heads_along_its_tangent() {
        for sweep in [1.2, -1.2] {
            let from = 0.4_f64;
            let leg = arc((2.0, 1.0), from, sweep);
            for (got, e) in [
                (leg.heading_at(leg.a), from),
                (leg.heading_at(leg.b), from + sweep),
            ] {
                let v = Vec2::new(-2.0 * e.sin(), e.cos()) * sweep.signum();
                let want = v * (1.0 / v.norm());
                assert!((got - want).norm() < 1e-14, "sweep {sweep}: {got:?}");
            }
        }
    }

    /// **Containment against a loop with an ellipse arc is unbuilt**: a
    /// ray's crossing refuses, and is no graze that another ray would
    /// settle.
    #[test]
    fn a_ray_at_an_ellipse_arc_is_unbuilt_and_no_graze() {
        let leg = arc((2.0, 1.0), 0.0, 1.0);
        let from = Point2::new(5.0, 5.0);
        for dir in [Vec2::new(1.0, 0.0), Vec2::new(-0.6, -0.8)] {
            let got = ray_crossings(from, dir, &leg, band());
            assert!(matches!(got, Err(RayRefusal::EllipseUnbuilt)), "{dir:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod sweep_range_tests {
    use super::*;
    use geom_core::{Interval, Tol};

    /// What [`build_seg`] read: the segment's kind, or the predicate
    /// that refused it.
    type Read = Result<&'static str, geom_core::Predicate>;

    /// The carrier's radius and the short arc's sweep δ: a chord rδ
    /// = 1e-4 past every ε row's band, and a sagitta rδ²/8 ≈ 1.3e-13
    /// within every row's ε, so the short arc reads as its chord at
    /// each row.
    const R: f64 = 1e4;
    const DELTA: f64 = 1e-8;

    /// The arc on the circle of radius [`R`] about the origin from
    /// (R, 0) to the polar angle [`DELTA`], storing `sweep`.
    fn read<T: Decide>(sweep: f64, band: Band) -> Read {
        let pt = |t: f64| Point2::new(T::from_f64(R * t.cos()), T::from_f64(R * t.sin()));
        let carrier = Arc2 {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::from_f64(R),
            sweep: T::from_f64(sweep),
        };
        match build_seg(
            pt(0.0),
            pt(DELTA),
            Segment::Arc(carrier),
            Consistency::Decide,
            band,
        ) {
            Ok(Seg {
                kind: SegKind::Line,
                ..
            }) => Ok("line"),
            Ok(Seg {
                kind: SegKind::Arc(..),
                ..
            }) => Ok("arc"),
            Ok(Seg {
                kind: SegKind::Ellipse(..),
                ..
            }) => panic!("an arc read as an ellipse arc"),
            Err(issue) => Err(issue.decision()),
        }
    }

    /// **A stored sweep outside 0 < |Δθ| ≤ 2π refuses whatever its
    /// sagitta**, at `f64` and at `Interval`. The quarter tangent the
    /// straightness read takes is 4π-periodic, so 4π ± δ bows like δ;
    /// 2π + δ bows far off its chord; δ itself is a legitimate arc
    /// whose sagitta is within ε, read as its chord.
    #[test]
    fn a_stored_sweep_past_a_full_turn_refuses_whatever_its_sagitta() {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let tau = std::f64::consts::TAU;
        let rows: [(&str, f64, Read); 4] = [
            (
                "4π + δ",
                2.0 * tau + DELTA,
                Err(Gate::ArcSweepRange.erased()),
            ),
            (
                "−4π − δ",
                -2.0 * tau - DELTA,
                Err(Gate::ArcSweepRange.erased()),
            ),
            ("2π + δ", tau + DELTA, Err(Gate::ArcSweepRange.erased())),
            ("δ", DELTA, Ok("line")),
        ];
        let mut wrong = Vec::new();
        for (name, sweep, want) in rows {
            for (scalar, got) in [
                ("f64", read::<f64>(sweep, band)),
                ("Interval", read::<Interval>(sweep, band)),
            ] {
                if got != want {
                    wrong.push(format!("{scalar}: {name}: want {want:?}, got {got:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod circles_accuracy_tests {
    use crate::dd::{off_circle, radical_foot};
    use geom_core::exact::Dd;
    use geom_core::{Circles2, Point2};

    type P = (f64, f64);

    /// The most a crossing or a foot may sit off, in ulps of the pair's
    /// scale (the largest radius, centre distance or centre coordinate).
    /// The head reads at most 2.3 here, and each spelling that cancels
    /// reads 10⁴ or more on some row.
    const ULPS: f64 = 8.0;

    fn circles((c1, r1): (P, f64), (c2, r2): (P, f64)) -> Circles2<f64> {
        Circles2::new((Point2::new(c1.0, c1.1), r1), (Point2::new(c2.0, c2.1), r2))
    }

    fn scale((c1, r1): (P, f64), (c2, r2): (P, f64)) -> f64 {
        [
            c1.0,
            c1.1,
            c2.0,
            c2.1,
            r1,
            r2,
            (c2.0 - c1.0).hypot(c2.1 - c1.1),
        ]
        .into_iter()
        .fold(0.0, |m, x| m.max(x.abs()))
    }

    /// Two circles whose centres stand `d` apart along the unit
    /// direction (0.6, 0.8) from `c1`.
    fn pair(c1: P, r1: f64, d: f64, r2: f64) -> [(P, f64); 2] {
        [(c1, r1), ((c1.0 + 0.6 * d, c1.1 + 0.8 * d), r2)]
    }

    /// Proper secants: near-concentric, near either tangency, radii
    /// orders of magnitude apart (the issue's two pairs among them), and
    /// centres far from the origin.
    fn secants() -> Vec<(&'static str, [(P, f64); 2])> {
        vec![
            (
                "near-concentric, r = 1",
                pair((0.3, 0.7), 1.0, 1e-6, 1.0 + 3e-7),
            ),
            (
                "near-concentric, r = 1e3",
                pair((-2.0, 5.0), 1e3, 1e-5, 1e3 - 4e-6),
            ),
            (
                "near internal tangency",
                pair((1.0, -1.0), 10.0, 7.0 + 1e-9, 3.0),
            ),
            (
                "near external tangency",
                pair((1.0, -1.0), 10.0, 13.0 - 1e-9, 3.0),
            ),
            ("ratio 1e10", pair((0.5, 0.25), 1e4, 1e4, 1e-6)),
            (
                "ratio 1e6, far out",
                pair((1e3, 1e3), 1e3, 1e3 + 1e-4, 1e-3),
            ),
            ("ratio 1.5, far out", pair((1e5, -3e4), 139.0, 120.0, 90.0)),
            (
                "r = 62.76 x 1.28e-7",
                [
                    (
                        (-106.677_448_867_187_27, 59.130_528_391_886_16),
                        62.755_865_313_469_435,
                    ),
                    (
                        (-86.959_987_196_933_17, -0.447_322_568_277_620_46),
                        1.284_420_198_932_770_8e-7,
                    ),
                ],
            ),
            (
                "r = 80.44 x 0.0317",
                [
                    (
                        (6.744_101_644_309_793, 79.705_363_072_029_3),
                        80.443_149_988_593_5,
                    ),
                    (
                        (8.183_130_461_020_52, -0.750_331_493_417_868_4),
                        0.031_696_690_544_870_94,
                    ),
                ],
            ),
        ]
    }

    /// Internally tangent pairs, as the Zero arm reads them:
    /// near-concentric, radii orders of magnitude apart, and far out.
    fn tangents() -> Vec<(&'static str, [(P, f64); 2])> {
        vec![
            (
                "near-concentric, r = 1",
                pair((0.3, 0.7), 1.0, 1e-6, 1.0 - 1e-6),
            ),
            (
                "near-concentric, far out",
                pair((1e3, 2e3), 500.0, 1e-4, 500.0 - 1e-4),
            ),
            ("ratio 1e5", pair((-3.0, 4.0), 100.0, 100.0 - 1e-3, 1e-3)),
        ]
    }

    /// **The crossings of two circles sit on both carriers, and an
    /// internal tangency's foot where the radical line truly meets the
    /// line of centres, to a few ulps of the pair's scale**, at any
    /// ratio of the radii and near concentric, near tangent or far from
    /// the origin, in either order. The crossings are measured by their
    /// double-double residual on each circle and the foot against the
    /// textbook form in double-double ([`crate::dd`]), neither of which
    /// shares the factored algebra.
    #[test]
    fn circle_pair_points_sit_within_a_few_ulps_of_scale() {
        let mut wrong = Vec::new();
        let ulps = |err: f64, at: f64| err.abs() / (f64::EPSILON * at);
        for (name, [p, q]) in secants() {
            for (order, (first, second)) in [("", (p, q)), (", reversed", (q, p))] {
                let at = scale(first, second);
                for x in circles(first, second).crossings() {
                    let x = (x.x, x.y);
                    for (c, r) in [first, second] {
                        let off = ulps(off_circle(x, c, r), at);
                        if off.is_nan() || off > ULPS {
                            wrong.push(format!(
                                "secant {name}{order}: crossing {x:?} sits {off:.3e} ulps off \
                                 the circle at {c:?}, r = {r:e}"
                            ));
                        }
                    }
                }
            }
        }
        for (name, [p, q]) in tangents() {
            for (order, (first, second)) in [("", (p, q)), (", reversed", (q, p))] {
                let at = scale(first, second);
                let foot = circles(first, second).foot();
                let (x, y) = radical_foot(first.0, first.1, second.0, second.1);
                let err = (Dd::of(foot.x) - x).hi().hypot((Dd::of(foot.y) - y).hi());
                let off = ulps(err, at);
                if off.is_nan() || off > ULPS {
                    wrong.push(format!(
                        "internal tangency {name}{order}: foot ({}, {}) sits {off:.3e} ulps \
                         from the radical foot",
                        foot.x, foot.y
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}

/// The radial certificates' fuzz ([`segment_clear_of_circle`],
/// [`arc_clear_of_circle`]).
#[cfg(test)]
#[allow(clippy::panic)]
mod clear_of_circle_tests {
    use super::*;
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;

    fn pt<T: Real>((x, y): (f64, f64)) -> Point2<T> {
        Point2::new(T::from_f64(x), T::from_f64(y))
    }

    /// The arc rows' band: ε `10⁻¹²`, where a computed point's rounding
    /// at `10⁶` m out passes the band's room.
    fn fine_band() -> Band {
        Band::new(1e-12, 1e-11).unwrap_or_else(|e| panic!("band: {e}"))
    }

    /// The least admitted band, the least ε ([`test_utils::least_eps`])
    /// at K 10: its headroom is the admission floor.
    fn least_band() -> Band {
        let eps = test_utils::least_eps();
        Band::new(eps, 10.0 * eps).unwrap_or_else(|e| panic!("band: {e}"))
    }

    /// **A full turn that a construction made is held to the bound on its
    /// radius too**, as a table's is (`an_arc_past_the_rounding_reach_is_refused`).
    /// No door constructs one yet, so it is asked here.
    ///
    /// Red with a constructed full turn's radius unasked.
    #[test]
    fn a_constructed_full_turn_is_held_to_the_bound() {
        let band = least_band();
        let bound = band.stored_extent_width().get();
        for (part, past) in [(0.999, false), (1.001, true)] {
            let r = part * bound;
            let turn = Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: core::f64::consts::TAU,
            });
            for consistency in [Consistency::ByConstruction, Consistency::Decide] {
                let read = build_loop_seg(&[Point2::new(r, 0.0)], &[turn], 0, consistency, band);
                let refused =
                    matches!(read, Err(SegIssue::Shape(ShapeIssue::PastRoundingReach(_))));
                assert_eq!(
                    (refused, read.is_err()),
                    (past, past),
                    "{part} of the bound"
                );
            }
        }
    }

    /// **A cap beside a near-full arc's gap is not certified away.** The
    /// radius is 900 m, inside the least band's bound, and the gap 0.9 m; the
    /// line cuts a cap a tenth of a millimetre deep, 1 m along from the arc's
    /// start, so it crosses the arc twice, with both ends on one side of it.
    ///
    /// Red with an arc of more than a half turn read by the rule of a lesser
    /// one ([`misses_nearest`]).
    #[test]
    fn a_cap_beside_a_near_full_arcs_gap_is_not_certified_away() {
        let band = least_band();
        let (c, r, from, gap) = ((40.0, -30.0), 900.0, 0.3_f64, 1e-3);
        let turn = core::f64::consts::TAU - gap;
        let on = |at: f64, r: f64| (c.0 + r * at.cos(), c.1 + r * at.sin());
        let made = |a, b, kind| {
            build_seg(pt::<f64>(a), pt(b), kind, Consistency::ByConstruction, band)
                .ok()
                .unwrap_or_else(|| panic!("the segment builds"))
        };
        let arc = made(
            on(from, r),
            on(from + turn, r),
            Segment::Arc(Arc2 {
                centre: pt(c),
                radius: r,
                sweep: turn,
            }),
        );
        let facing = from + 1.0 / r;
        let (deep, along) = (on(facing, r - 1e-4), (-facing.sin(), facing.cos()));
        let line = made(
            (deep.0 - 50.0 * along.0, deep.1 - 50.0 * along.1),
            (deep.0 + 50.0 * along.0, deep.1 + 50.0 * along.1),
            Segment::Line,
        );
        let SegKind::Arc(g) = &arc.kind else {
            panic!("an arc")
        };
        assert!(!arc_clear_of_carrier(&line, &arc, g, band));
    }

    /// **A box of sweeps about a half turn misses its nearest point only where
    /// every member does** ([`misses_nearest`]): sweeps a thousandth either way
    /// of a half turn, each from a stated turn past the nearest point.
    /// One whose shorter members stop short of the point and whose longer ones
    /// hold it is not said to miss it, though the rule for a lesser arc alone
    /// would say so.
    ///
    /// Red with either rule taken for both.
    #[test]
    fn a_box_about_a_half_turn_misses_only_what_every_member_does() {
        let band = Band::linear(geom_core::Tol::witness())
            .unwrap_or_else(|e| panic!("the run's band: {e}"));
        let (r, half, wide) = (3.0, core::f64::consts::PI, 1e-3);
        let k = Interval::from_f64;
        // Whether an arc of `sweep` that starts `past` the nearest point,
        // which stands at angle zero, misses it.
        let misses = |past: f64, sweep: Interval| {
            let on = |t: Interval| Point2::new(t.cos() * k(r), t.sin() * k(r));
            let (from, to) = (k(past), k(past) + sweep);
            let arc = Arc2 {
                centre: pt((0.0, 0.0)),
                radius: k(r),
                sweep,
            };
            let made = Consistency::ByConstruction;
            let arc = build_seg(on(from), on(to), Segment::Arc(arc), made, band)
                .ok()
                .unwrap_or_else(|| panic!("the arc builds"));
            let SegKind::Arc(g) = &arc.kind else {
                panic!("an arc")
            };
            misses_nearest(g, (from.sin(), to.sin()), band)
        };
        let short = k(half - wide);
        let long = k(half + wide);
        let both = k(half) + Interval::from_bounds(-wide, wide);
        for (past, want) in [
            // A quarter turn past it, and a quarter turn short of it.
            (0.5 * half, [true, true, true]),
            (-0.5 * half, [false, false, false]),
            // Ending short of it, or just past it.
            (-half - 0.5 * wide, [true, false, false]),
            // Starting just past the farthest point, and ending likewise.
            (half + 0.25 * wide, [true, false, false]),
        ] {
            assert_eq!([short, long, both].map(|s| misses(past, s)), want, "{past}");
        }
    }

    /// A draw's scale: `10^lo … 10^hi`, log-uniform.
    fn decades(rng: &mut test_utils::fuzz::Rng, lo: f64, hi: f64) -> f64 {
        10f64.powf(rng.range(lo, hi))
    }

    /// A sign, either way with even odds.
    fn signed(rng: &mut test_utils::fuzz::Rng) -> f64 {
        if rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 }
    }

    /// The arcs' reach at the fine band: no arc builds whose radius is past
    /// 731 m ([`length_within_reach`]), so the sweeps draw a radius, and a
    /// distance from the origin, up to `10^REACH` m.
    const REACH: f64 = 2.86;

    /// An arc sweep's distance from the origin, radius and step past the
    /// point the certificate reads, inside the reach: `10⁰` … `10^REACH`
    /// m out, radius `10⁻²` … `10^REACH` m, step `10⁻¹³` … `10⁻⁷` m.
    fn draw_scales(rng: &mut test_utils::fuzz::Rng) -> (f64, f64, f64) {
        (
            decades(rng, 0.0, REACH),
            decades(rng, -2.0, REACH),
            signed(rng) * decades(rng, -13.0, -7.0),
        )
    }

    /// [`segment_clear_of_circle`] on one built case, and whether its
    /// premises hold in ℝ: the circle of radius `r` about `c`, and a
    /// segment of length `len` along the direction `th`, on the line `h`
    /// from the centre, starting `step` past the centre's foot. `None`
    /// where the case does not build; otherwise whether the certificate
    /// fired and, if it did, whether the `Interval` reading of its
    /// premises on the stored points (the real foot off the span, both
    /// ends outside the circle) holds.
    fn segment_case(
        c: (f64, f64),
        r: f64,
        th: f64,
        (h, step, len): (f64, f64, f64),
        band: Band,
    ) -> Option<(bool, bool)> {
        let (ux, uy) = (th.cos(), th.sin());
        let a = (c.0 - uy * h + ux * step, c.1 + ux * h + uy * step);
        let b = (a.0 + ux * len, a.1 + uy * len);
        let carrier = Arc2 {
            centre: pt(c),
            radius: r,
            sweep: core::f64::consts::PI,
        };
        let circle = build_seg(
            pt::<f64>((c.0 + r, c.1)),
            pt((c.0 - r, c.1)),
            Segment::Arc(carrier),
            Consistency::Decide,
            band,
        )
        .ok()?;
        let SegKind::Arc(g) = &circle.kind else {
            return None;
        };
        let s = build_seg(pt(a), pt(b), Segment::Line, Consistency::Decide, band).ok()?;
        let tc = (g.arc.centre - s.a).dot(s.unit);
        if !segment_clear_of_circle(&s, g, tc, band) {
            return Some((false, true));
        }
        let p = pt::<Interval>;
        let (ia, ib, ic) = (p(a), p(b), p(c));
        let along = (ic - ia).dot(ib - ia);
        let off = along.hi() < 0.0 || (along - (ib - ia).dot(ib - ia)).lo() > 0.0;
        let outside = |q: Point2<Interval>| ((q - ic).norm() - Interval::from_f64(r)).lo() > 0.0;
        Some((true, off && outside(ia) && outside(ib)))
    }

    /// **A segment read clear of a circle is clear of it in ℝ**
    /// ([`segment_clear_of_circle`]): a counterexample sweep
    /// ([`segment_case`]), at the least admitted band ([`least_band`]),
    /// each circle and both ends of each segment inside the session box:
    /// what the admission floor covers, the foot being read uncharged. A
    /// segment on a line `10⁻¹²` … `10⁻⁵` m either side of
    /// the circle's tangent starts a small step (either sign) past the
    /// centre's foot, or ends that step short of it, so the foot is read
    /// from either end. Two families, half the draws each:
    /// - the whole range: the circle and step of [`draw_scales`], the
    ///   segment `10⁻²` … `10³` m long;
    /// - **where the foot's rounding is greatest**: a circle of radius
    ///   `Kε` … `10⁻⁶` m, a segment `10²` … `10^REACH` m long whose far end
    ///   is the one the foot is read from, and a step of `10⁻¹¹` … `10⁻⁷`
    ///   m, so the ends clear the tiny circle and the foot alone decides.
    ///
    /// Wherever the certificate fires, its premises hold in ℝ. A floor of
    /// fires in each family keeps the row from passing empty. Red where
    /// the miss is read two floors low; one floor low reddens
    /// [`a_segment_reads_clear_from_the_bands_edge_on`] alone.
    #[test]
    fn a_segment_read_clear_of_a_circle_is_clear_of_it() {
        let band = least_band();
        let half = geom_core::tolerance::SESSION_BOX_EXTENT;
        let inside = |(x, y): (f64, f64), r: f64| x.abs().max(y.abs()) + r <= half;
        let mut rng = test_utils::fuzz::start("seg-segment-clear-of-circle");
        let draws = test_utils::fuzz::scaled(20_000);
        let (mut drawn, mut fired) = ([0usize; 2], [0usize; 2]);
        for i in 0..draws {
            let long = i % 2 == 1;
            let (far, r, step, len) = if long {
                (
                    decades(&mut rng, 0.0, REACH),
                    decades(&mut rng, (band.escalate()).log10(), -6.0),
                    signed(&mut rng) * decades(&mut rng, -11.0, -7.0),
                    decades(&mut rng, 2.0, REACH),
                )
            } else {
                let (far, r, step) = draw_scales(&mut rng);
                (far, r, step, decades(&mut rng, -2.0, 3.0))
            };
            let c = (far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0));
            let th = rng.range(0.0, core::f64::consts::TAU);
            let h = r + signed(&mut rng) * decades(&mut rng, -12.0, -5.0);
            // From the far end: the segment runs up to the foot, ending
            // `step` short of it (or past it), so its start is `len` back.
            let from_far = long || rng.range(0.0, 1.0) < 0.5;
            let start = if from_far { -step - len } else { step };
            let at = |s: f64| {
                (
                    c.0 - th.sin() * h + th.cos() * s,
                    c.1 + th.cos() * h + th.sin() * s,
                )
            };
            if !(inside(c, r) && inside(at(start), 0.0) && inside(at(start + len), 0.0)) {
                continue;
            }
            drawn[usize::from(long)] += 1;
            if let Some((true, holds)) = segment_case(c, r, th, (h, start, len), band) {
                fired[usize::from(long)] += 1;
                assert!(
                    holds,
                    "read clear, but its premises fail in ℝ: c {c:?} r {r} th {th} h {h} \
                     start {start} len {len} — {}",
                    test_utils::fuzz::replay()
                );
            }
        }
        for (k, family) in ["the whole range", "a long segment"].iter().enumerate() {
            let (n, of) = (fired[k], drawn[k]);
            assert!(
                of * 20 >= draws && n * 20 >= of,
                "{family}: only {n} fires in {of} draws in the box — {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A segment reads clear of a circle from the band's edge on.** A
    /// circle of radius `10²` m about `(500.3, −700.7)`, in the session
    /// box, and a 10 m segment on a line `10⁻⁶` m outside it, so both ends
    /// clear it, at the least admitted band. A step of `1.1·Kε` past the
    /// foot reads clear, and its premises hold in ℝ; one of `0.9·Kε` does
    /// not. Red where the miss is widened by a charge of its rounding,
    /// which at this distance is past `0.1·Kε`.
    #[test]
    fn a_segment_reads_clear_from_the_bands_edge_on() {
        let band = least_band();
        let (c, r, th) = ((500.3, -700.7), 1e2, 0.65);
        let read = |step: f64| segment_case(c, r, th, (r + 1e-6, step, 10.0), band);
        assert_eq!(
            read(1.1 * band.escalate()),
            Some((true, true)),
            "a step past the band"
        );
        assert_eq!(
            read(0.9 * band.escalate()),
            Some((false, true)),
            "a step inside the band must not read clear"
        );
    }

    /// [`arc_clear_of_circle`] on one built case, and whether its
    /// premises hold in ℝ: an arc of the circle `(c1, r1)` from the polar
    /// angle `start` through `sweep` (under half a turn), against the
    /// circle `(c2, r2)`. `None` where the case does not build; otherwise
    /// whether the certificate fired and, if it did, whether the
    /// `Interval` reading of its premises on the stored points holds: the
    /// real extreme's direction off the arc's span (cross-product signs),
    /// and both ends outside, or both inside, the second circle.
    fn arc_case(
        (c1, r1): ((f64, f64), f64),
        (c2, r2): ((f64, f64), f64),
        (start, sweep): (f64, f64),
        band: Band,
    ) -> Option<(bool, bool)> {
        let on = |c: (f64, f64), r: f64, t: f64| (c.0 + r * t.cos(), c.1 + r * t.sin());
        let build = |c: (f64, f64), r: f64, t: f64, sweep: f64| {
            let carrier = Arc2 {
                centre: pt(c),
                radius: r,
                sweep,
            };
            build_seg(
                pt::<f64>(on(c, r, t)),
                pt(on(c, r, t + sweep)),
                Segment::Arc(carrier),
                Consistency::Decide,
                band,
            )
            .ok()
        };
        let (s1, s2) = (build(c1, r1, start, sweep)?, build(c2, r2, 0.0, 1.0)?);
        let (SegKind::Arc(g1), SegKind::Arc(g2)) = (&s1.kind, &s2.kind) else {
            return None;
        };
        let toward = carrier_pair(g1, g2).direction();
        if !arc_clear_of_circle(&s1, g1, toward, g2, band) {
            return Some((false, true));
        }
        let p = pt::<Interval>;
        let (ia, ib, ic1, ic2) = (p((s1.a.x, s1.a.y)), p((s1.b.x, s1.b.y)), p(c1), p(c2));
        let (va, vb) = (ia - ic1, ib - ic1);
        let rim = |q: Point2<Interval>| (q - ic2).norm() - Interval::from_f64(r2);
        // Off the span of an arc under half a turn: on the far side of
        // either end's radius, in the arc's sense.
        let off = |v: Vec2<Interval>| {
            let (from_a, to_b) = (va.perp_dot(v), v.perp_dot(vb));
            if sweep > 0.0 {
                from_a.hi() < 0.0 || to_b.hi() < 0.0
            } else {
                from_a.lo() > 0.0 || to_b.lo() > 0.0
            }
        };
        let near = ic2 - ic1;
        let outside = off(near) && rim(ia).lo() > 0.0 && rim(ib).lo() > 0.0;
        let inside = off(-near) && rim(ia).hi() < 0.0 && rim(ib).hi() < 0.0;
        Some((true, outside || inside))
    }

    /// **An arc read clear of another circle is clear of it in ℝ**
    /// ([`arc_clear_of_circle`]): a counterexample sweep ([`arc_case`]),
    /// every circle inside the arcs' reach ([`REACH`]). Two circles, the
    /// second of radius `10⁻²` … `10^REACH` m, externally or internally
    /// tangent but for `10⁻¹²` … `10⁻⁵` m either way, and an arc of the first, under half a
    /// turn, starting a small step (either sign, along it) past its point
    /// nearest or farthest from the second centre, at the scales of
    /// [`draw_scales`]. Wherever the certificate fires, its premises hold
    /// in ℝ, and a floor of fires keeps the row from passing empty.
    /// [`an_arc_reads_clear_from_the_bands_edge_on`] pins where it starts to.
    #[test]
    fn an_arc_read_clear_of_a_circle_is_clear_of_it() {
        let band = fine_band();
        let mut rng = test_utils::fuzz::start("seg-arc-clear-of-circle");
        let draws = test_utils::fuzz::scaled(20_000);
        let mut fired = 0usize;
        for _ in 0..draws {
            let (far, r1, step) = draw_scales(&mut rng);
            let c1 = (far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0));
            let r2 = decades(&mut rng, -2.0, REACH);
            let th = rng.range(0.0, core::f64::consts::TAU);
            let gap = signed(&mut rng) * decades(&mut rng, -12.0, -5.0);
            let d = if rng.range(0.0, 1.0) < 0.5 {
                r1 + r2 + gap
            } else {
                (r1 - r2).abs() + gap
            };
            if d <= 0.0 {
                continue;
            }
            let c2 = (c1.0 + d * th.cos(), c1.1 + d * th.sin());
            let extreme = if rng.range(0.0, 1.0) < 0.5 {
                th
            } else {
                th + core::f64::consts::PI
            };
            let sweep = rng.range(0.1, 3.0) * signed(&mut rng);
            let start = extreme + sweep.signum() * step / r1;
            if let Some((true, holds)) = arc_case((c1, r1), (c2, r2), (start, sweep), band) {
                fired += 1;
                assert!(
                    holds,
                    "read clear, but in ℝ neither half holds: c1 {c1:?} r1 {r1}, c2 {c2:?} \
                     r2 {r2}, start {start} sweep {sweep} — {}",
                    test_utils::fuzz::replay()
                );
            }
        }
        assert!(
            fired * 20 >= draws,
            "only {fired} fires in {draws} draws — {}",
            test_utils::fuzz::replay()
        );
    }

    /// **An arc reads clear of another circle from about the band's edge
    /// on.** A circle of radius 700 m about `(1500.3, −1700.7)`, a circle
    /// of radius 5 m externally `10⁻⁶` m clear of it along the direction
    /// `0.65`, and an arc of the first turning one radian away from its point
    /// facing the second, starting `step` along the circle past it. The
    /// margin there is the step: past `Kε` it reads clear, and its
    /// premises hold in ℝ, and short of it it does not. Red with a rounding of
    /// the circle's size taken off the miss.
    #[test]
    fn an_arc_reads_clear_from_the_bands_edge_on() {
        let band = fine_band();
        let (c1, r1, r2, th) = ((1500.3, -1700.7), 700.0, 5.0, 0.65);
        let d = r1 + r2 + 1e-6;
        let c2 = (c1.0 + d * th.cos(), c1.1 + d * th.sin());
        let read = |step: f64| arc_case((c1, r1), (c2, r2), (th + step / r1, 1.0), band);
        assert_eq!(
            read(1.2 * band.escalate()),
            Some((true, true)),
            "a step past the band"
        );
        assert_eq!(
            read(0.8 * band.escalate()),
            Some((false, true)),
            "a step inside the band must not read clear"
        );
    }
}
