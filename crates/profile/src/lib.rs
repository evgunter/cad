//! 2-D sketch profiles as data: the [`Profile`] of closed loops and its
//! trilean validation into [`ValidatedProfile`] (M2 PR 2).
//!
//! A profile is the *input* to sweeps (M2 PR 4/5): closed 2-D loops on a
//! [`SketchPlane`], stored as plain data. The stored form is redundant
//! — an arc's carrier and sweep agree with its two vertices — and
//! that agreement is never trusted: [`Profile::validate`] decides it
//! per arc of a table as ε-decisions, and an arc the path lattice
//! constructs is verified at its construction, so
//! [`ConstructedProfile::validate`] does not decide it again. Sweeps
//! accept only a [`ValidatedProfile`], the canonicalized output of
//! validation; arcs lower to `geom` circle carriers at
//! sweep time — this crate stays 2-D and depends on `geom-core` only.
//!
//! # Profile conventions (normative, stated once)
//!
//! - **Units (D6):** coordinates in meters in the sketch plane's (x, y)
//!   chart; angles in radians.
//! - **The stored form.** A [`ProfileLoop`] is its vertices, stored
//!   verbatim, plus one canonical [`Segment`] per edge: segment k runs
//!   from vertex k to vertex k+1, and the **last segment is the
//!   closing one back to the first vertex** — there is no open/closed
//!   flag; an open chain is a different type, the path lattice's
//!   [`PlanarChain`], whose last leg ends where it ends. A segment is a carrier
//!   plus a signed interval on it: a [`Segment::Line`] (the chord), or
//!   a [`Segment::Arc`] (centre, radius, and the signed sweep Δθ,
//!   positive counterclockwise). The vertices are authoritative;
//!   an arc's carrier and sweep are stored beside them and carried
//!   verbatim, never re-derived from them. That the two agree (the
//!   start on the carrier, the swept start landing on the end, and
//!   0 < |Δθ| ≤ 2π) is decided by a table's validation and verified by
//!   a construction at its construction.
//! - **The bulge input form.** The lattice's bulge mode writes a
//!   segment as a (position, bulge) pair — vertex k's bulge describes
//!   the segment leaving it — and LOWERS it to the stored form once: a
//!   bulge of exactly zero (either sign) is a line, and any other an arc
//!   whose carrier is the closed form below and whose sweep is
//!   Δθ = 4·atan(b). The bulge is not stored.
//! - **Bulge semantics (DXF-compatible, ratified).** For the segment
//!   from vertex A to vertex B, `bulge` b = tan(θ/4) where θ is the
//!   arc's signed included angle; b = 0 is a straight line segment.
//!   **Positive b sweeps counterclockwise** about the arc's center
//!   (θ > 0): the path *turns left* in chain order, and the arc's apex
//!   bows to the **right** of the chord A→B — true for every θ (the
//!   sagitta formula below is exact for all b). The center's side
//!   depends on the arc class: for a **minor** arc (|b| < 1, |θ| < π)
//!   the center lies to the **left** of the chord (a minor arc bows
//!   away from its center); at |b| = 1 (a semicircle) the center is
//!   *on* the chord; for a **major** arc (|b| > 1, |θ| > π) the
//!   apothem L·(1 − b²)/(4b) changes sign and the center crosses to
//!   the **same side as the apex** (the arc wraps more than half the
//!   circle around it). Negative b is the mirror image of all of the
//!   above (clockwise sweep, apex left). The sign is *geometry, not
//!   winding*: it says which way this one segment curves, independent
//!   of the loop's traversal role.
//!   Closed forms used throughout, with L = |B − A|, û = (B − A)/L, and
//!   n̂ = û rotated +90° (the left normal):
//!   - signed sagitta (apex offset): apex = midpoint − n̂·(L·b/2);
//!   - signed apothem: center = midpoint + n̂·(L·(1 − b²)/(4b));
//!   - radius r = L·(1 + b²)/(4|b|); included angle θ = 4·atan(b).
//! - **Reversal is an involution.** Reversing a chain retraces each
//!   segment (same locus, opposite traversal): an arc keeps its carrier
//!   and its sweep changes sign; [`ProfileLoop::reversed`] implements
//!   the reindexing and `reversed ∘ reversed` is the identity,
//!   bit-exactly (negation is exact). Under test.
//! - **|Δθ| < 2π in the bulge form**: b = tan(θ/4) is finite, so no
//!   segment the bulge input form writes closes a full period, and its
//!   minimal circle is two arcs. The canonical form also holds D1's
//!   full turn, one arc at one vertex ([`validate::is_full_turn`]); validation
//!   refuses only a loop with no vertex.
//! - **Winding is invisible.** There is no direction concept in the
//!   API: users write loops in either traversal; [`Profile::validate`]
//!   derives nesting from containment and canonicalizes traversal
//!   internally (outers counterclockwise, holes clockwise, in sketch
//!   coordinates). No winding errors exist.
//! - **Tangency is constructed or decided, never stored (D1).** A
//!   *joint* (the junction of two adjacent segments at their shared
//!   vertex) is a tangent joint when its two segments leave it along
//!   one line: a fillet, a tangent continuation, `.cusp()`'s reversal,
//!   or two segments on one carrier. Every zero-turn joint is a tangent
//!   joint (Ev, in-chat, 2026-09-02): identity is a fact about the
//!   carriers and tangency a fact about the directions, which agree
//!   there. The [`path`] lattice's constructors make tangent joints
//!   exactly, and validation verifies each one, never trusting it
//!   ([`ProfileError::TangencyContradicted`]); they ride the lattice's
//!   result ([`ConstructedLoop::constructed_joints`]), not the loop. A
//!   joint no constructor made is a tangent joint all the same when
//!   validation decides its carriers' margin Zero, and it is recorded
//!   for the `unproven-coincidence` lint
//!   ([`ValidatedLoop::decided_joints`]). The set is derived at
//!   validation ([`ValidatedLoop::tangent_joints`]); a [`ProfileLoop`]
//!   stores none.
//! - **The sketch plane is a frame, and validation never reads it.**
//!   [`SketchPlane`] holds one [`geom_core::RigidMotion`] and nothing
//!   else: profile (x, y) ↦ origin + x·u + y·v, its placement map
//!   derived from the frame, never stored. Rigidity — u, v, normal
//!   orthonormal and right-handed — is the frame's type, so every
//!   sweep door that takes the plane reads a witnessed normal. No door
//!   takes a bare [`geom_core::Affine3`]. A plane exists at a scalar
//!   only by being minted there, from its frame; its one crossing is
//!   down, [`SketchPlane::point_value`] (geom-core's
//!   `linalg::rigid_motion`, "Crossing scalars"; Ev on #5068,
//!   2026-10-14). Validation is purely 2-D (the plane is passed through
//!   untouched).
//!
//! # Validation and canonical form
//!
//! [`Profile::validate`] is the single gate: arity, degeneracy,
//! simplicity, the containment forest, and canonicalization, every
//! decision through named trilean predicates (geom-core's
//! [`geom_core::Decide`] door — see `crate::validate` docs for the
//! predicate inventory and `geom_core::k_stats` for the margin-statistics
//! hook). Its canonical-form rules (the authored starting vertex, loop
//! order, traversal senses) are documented on [`ValidatedProfile`]; the
//! canonical form is invariant under input traversal order of every
//! loop (under test — D9-load-bearing, since recipes replay this) and
//! keeps each loop's authored start. It is **not** invariant under
//! reordering the input's loop list: the outer is hoisted first, but
//! holes keep their discovery (input) order — a D9 recipe replays the
//! loop order it recorded, so reordering loops is a *different*
//! recipe, deliberately.
//!
//! **Deferred (named): session-box enforcement (D4 ¶4).** Nothing in
//! this crate rejects geometry outside the documented model size range
//! — construction sugar can mint absurd carriers from near-degenerate
//! input (e.g. [`bulge_from_via`] with a collinear-ish through-point
//! yields a ~1e15 m radius arc that validates if simple). D4 ¶4 wants
//! out-of-range geometry rejected at construction; that check is a
//! kernel-wide boundary (shared with `topo`/`geom`), not a
//! per-crate ad-hoc test, and lands as its own design item — this is
//! the first site where innocent input reaches the gap.
//!
//! # Totality
//!
//! Construction and sugar are evaluation code: total, comparison-free,
//! no panics; garbage in (NaN coordinates, a through-point coincident
//! with a chord endpoint) produces well-defined poison or degenerate
//! data *values*, which validation catches with typed errors — never a
//! guess (the poison policy of `geom_core::real`). The lowering adds no
//! poison of its own: a bulge of exactly zero lowers to a line, so no
//! stored arc has its centre at infinity. A stored arc's carrier is
//! poison only when its input was — a bulge or coordinate that is not
//! finite, which validation refuses typed — or when a tiny finite bulge
//! overflows its radius, which is a sub-tolerance arc that validation
//! classifies a line before any carrier is checked.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
#[cfg(test)]
mod admission_family_rows;
// Double-double residuals for the test oracles.
#[cfg(test)]
mod dd;
mod fillet_recourse;
mod fillet_select;
pub mod gate;
pub mod lift;
pub mod path;
/// PROBE (never merged): which spelling of a tangent arc's quarter-tangent
/// runs, `RV_MODE` in the environment or [`set`] on this thread.
#[doc(hidden)]
pub mod rv_mode {
    use std::cell::Cell;
    use std::sync::OnceLock;
    static ENV: OnceLock<u32> = OnceLock::new();
    thread_local!(static HERE: Cell<Option<u32>> = const { Cell::new(None) });
    /// The mode in force.
    pub fn get() -> u32 {
        HERE.with(Cell::get).unwrap_or_else(|| {
            *ENV.get_or_init(|| {
                std::env::var("RV_MODE")
                    .ok()
                    .and_then(|m| m.parse().ok())
                    .unwrap_or(0)
            })
        })
    }
    /// Sets it on this thread.
    pub fn set(mode: u32) {
        HERE.with(|h| h.set(Some(mode)));
    }
}
mod round_leg;
mod seg;
mod stride;
// `seg`'s randomized pair sweep, in a module of its own so the per-file test
// gate can skip it without skipping that file's deterministic pair rows.
#[cfg(test)]
mod seg_reach_fuzz;
// The pairs' question over a box against its members, in a module of its own
// for the same reason.
#[cfg(test)]
mod pair_question_fuzz;
pub mod structure;
mod sugar;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
#[cfg(test)]
mod turn_rows;
pub mod validate;

use geom_core::spline::SpanLocate;
use geom_core::{
    Affine3, Arc2, Ellipse2, Point2, Point3, Real, RigidMotion, Tol, UnitVec2, UnitVec3,
};

/// The fillet gates' levers, under `test-support` only: prose a caller
/// reads, so a suite that pins what a caller reads names them rather
/// than restating the strings.
#[cfg(any(test, feature = "test-support"))]
pub use fillet_recourse::{
    FILLET_ANCHOR_TURN_RECOURSE, FILLET_ENCLOSING_RECOURSE, FILLET_FIT_RECOURSE,
    FILLET_FLATTENED_RECOURSE, FILLET_HALF_TURN_RECOURSE, FILLET_LEG_EXTENT_RECOURSE,
    FILLET_NO_CORNER_RECOURSE, FILLET_SCENE_RESOLUTION_RECOURSE,
    FILLET_STORED_FORM_INBAND_RECOURSE, FILLET_TURN_INBAND_RECOURSE,
};
pub use gate::Gate;
pub use lift::{Fidelity, LiftOutcome, LiftRefusal, lift, lift_checked};
pub use path::program::{
    ArcData, ArcMode, ClosedLoop, ConstructedLoop, PenAt, Refused, ReplayError, ReplayErrorKind,
    SpecForms, Step, Takes, Target, TargetKind, TipState, Verb, Vocabulary, arc_specs_at, replay,
    replay_guided, replay_open, replay_open_drawn_recording, replay_open_guided,
    replay_open_recording, replay_recording,
};
pub use path::words::ReadAs;
pub use path::{
    ArcCarrierScalar, ArcForm, ArcLeg, ArcLen, ArcSide, ArrivesTangent, AtX, AtY, Bulge, Center,
    ChainShape, Closer, CoordinateAxis, CoordinateMissed, CornerReason, CornerRefusal,
    CornerWindow, Course, Deferral, DirectionBoundBy, EllipseLeg, End, EscalatedAt, FormLowered,
    FormTarget, HalfTurnRadius, Joint, JointKind, Leg, LegFit, LeveredTurn, LineTarget, OntoTarget,
    Open, OpenPath, OrderFault, PartialPath, PathError, PathErrorKind, PathLever,
    PathNoCornerReason, PlanarChain, Radius, Recourse, Schedule, Scheduled, Settles, ShapeFault,
    ShapeFaultKind, Start, StepForm, StraightTarget, Stretched, Sweep, TurnLever, Via, chain_shape,
    chain_so_far, chain_states, circle, circle_split, ellipse, path_shape, rectangle, start,
};
pub use seg::ArcRead;
/// The path door's read-back rounding bounds and its magnitude
/// headroom (`seg::read_back_arc`), for the suites that hold a scene's
/// answer against them rather than restating them.
#[cfg(any(test, feature = "test-support"))]
pub use seg::{LANDING_ULPS as READ_BACK_LANDING_ULPS, READ_BACK_RIM_ULPS, resolution_headroom};
pub use stride::Stride;
pub use structure::{
    CIRCLE_PIECES, CanonicalStructure, CornerGate, Decision, DecisionValue, FilletDecision,
    LoopCanonical, Piece, PieceRole, ProfileStructure, RECTANGLE_PIECES, RadiusEmission,
    RadiusRole, ReplayStructure, RoleList, SegmentShape, StepSpan, StructureRefusal,
    StructureRefusalKind, carrier_pieces,
};
pub use sugar::{ArcSweep, FilletLegShape, bulge_from_center, bulge_from_via};
#[cfg(any(test, feature = "test-support"))]
pub use validate::scene::ARC_SCENE_RESOLUTION_RECOURSE;
pub use validate::{
    ArcCheck, BlendArc, ConstructedProfile, ContactKind, DecidedJoint, EllipseCheck,
    EscalationSite, FilletLeg, FilletLegCarrier, JointCarriers, LoopRole, NoCornerReason,
    OverrunLegs, ProfileError, SegmentKind, SegmentRef, ValidatedLoop, ValidatedProfile,
    ValidatedSegment, ValueNotAPoint,
};

/// One segment of a loop in its canonical form: a carrier plus a signed
/// interval on it (see the crate docs' segment semantics).
///
/// Segment `k` leaves vertex `k` and ends at vertex `k + 1 (mod n)`; the
/// vertices themselves are stored verbatim beside it and are
/// authoritative, so a segment carries no endpoint.
///
/// **The stored kind is exact, not a tolerance decision.** The bulge
/// mode stores a `Line` exactly when the bulge it lowers is exactly
/// zero, of either sign, so it never builds a stored `Arc` from b = 0.
/// A stored `Arc` may still be sub-tolerance: whether it is too shallow
/// to be an arc is validation's ε-decision, and a
/// [`ValidatedSegment`]'s [`SegmentKind`] may classify it `Line`.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub enum Segment<T: Real> {
    /// A straight segment: its carrier is the chord between its two
    /// vertices, and the interval is the chord itself.
    Line,
    /// A circular arc: its carrier (sketch coordinates) and the signed
    /// sweep Δθ from the segment's start vertex to its end vertex about
    /// the centre, positive counterclockwise.
    Arc(Arc2<T>),
    /// An ellipse arc: its carrier (sketch coordinates) and the signed
    /// sweep in the eccentric anomaly from the segment's start vertex to
    /// its end vertex, positive counterclockwise. `ellipse_to`
    /// writes one ([`path::Stretched`]).
    Ellipse(Ellipse2<T>),
}

impl<T: SpanLocate> Segment<T> {
    /// The same segment's value channel at `f64`: each number's point
    /// value and an ellipse's principal direction's, NaN where one has
    /// none.
    #[must_use]
    pub fn value_channel(self) -> Segment<f64> {
        match self {
            Self::Line => Segment::Line,
            Self::Arc(arc) => Segment::Arc(geom_core::scalar_map::Reads::point_values(&arc)),
            Self::Ellipse(ellipse) => Segment::Ellipse(ellipse.value_channel()),
        }
    }
}

/// **A segment as its construction built it**: its kind, with the
/// unit directions the construction recorded held in that kind's arm,
/// as a [`ConstructedLoop`] carries them into validation; a validated
/// segment holds them in the arms of its [`SegmentKind`]. Each is a
/// [`UnitVec2`], a unit by the maker that made it.
///
/// An arc's `None` is "this construction recorded none": validation
/// decides its radials from the points, as it decides every direction of
/// a table. A line always holds its stride ([`Stride`]): the chain that
/// stores it mints one from its chord where its verb measured none.
///
/// Readable, not writable into a loop: a loop of these is minted only
/// by the lattice's closings, and nothing outside this crate takes one
/// in.
///
/// ```compile_fail,E0451
/// use profile::{ConstructedLoop, ConstructedSegment};
/// let _ = ConstructedLoop::<f64> {
///     vertices: Vec::new(),
///     segments: Vec::new(),
///     joints: Vec::new(),
/// };
/// ```
///
/// A line's segment holds no radials, and no direction is held apart
/// from its segment and its length:
///
/// ```compile_fail,E0559
/// use geom_core::UnitVec2;
/// use profile::ConstructedSegment;
/// let _ = ConstructedSegment::<f64>::Line {
///     radials: Some([UnitVec2::exact_x(), UnitVec2::exact_y()]),
/// };
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::UnitVec2;
/// use profile::ConstructedSegment;
/// let _: ConstructedSegment<f64> = UnitVec2::exact_x();
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::UnitVec2;
/// use profile::ConstructedSegment;
/// let _ = ConstructedSegment::<f64>::Line {
///     stride: UnitVec2::exact_x(),
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub enum ConstructedSegment<T: Real> {
    /// A straight segment, with the director its verb drew it along
    /// and its signed length, minted together ([`Stride`]).
    Line {
        /// The director and the length.
        stride: Stride<T>,
    },
    /// A circular arc ([`Segment::Arc`]), with its unit radials, centre
    /// to vertex, at the start and at the end.
    Arc {
        /// The carrier and signed sweep.
        arc: Arc2<T>,
        /// The radials.
        radials: Option<[UnitVec2<T>; 2]>,
    },
    /// An ellipse arc ([`Segment::Ellipse`]). Its construction holds its
    /// end only to a decision, so it records no phase, and validation
    /// mints both from the vertices, as it mints a `Center` arc's
    /// radials.
    Ellipse {
        /// The carrier and signed sweep.
        ellipse: Ellipse2<T>,
    },
}

impl<T: Real> ConstructedSegment<T> {
    /// The segment as a table stores it: its kind and carrier.
    #[must_use]
    pub fn segment(self) -> Segment<T> {
        match self {
            Self::Line { .. } => Segment::Line,
            Self::Arc { arc, .. } => Segment::Arc(arc),
            Self::Ellipse { ellipse } => Segment::Ellipse(ellipse),
        }
    }

    /// The same segment traversed the other way: a line's director
    /// negated and its length kept; an arc reversed ([`Arc2::reversed`]) with its two
    /// radials swapped; an ellipse arc reversed ([`Ellipse2::reversed`]). Nothing turns, so reversal is an involution bit
    /// for bit.
    #[must_use]
    pub fn reversed(self) -> Self {
        match self {
            Self::Line { stride } => Self::Line {
                stride: stride.reversed(),
            },
            Self::Arc { arc, radials } => Self::Arc {
                arc: arc.reversed(),
                radials: radials.map(|[start, end]| [end, start]),
            },
            Self::Ellipse { ellipse } => Self::Ellipse {
                ellipse: ellipse.reversed(),
            },
        }
    }

    /// The same segment's value channel at `f64`: the carrier by its
    /// point values ([`geom_core::scalar_map::Reads::point_values`], each
    /// number through [`SpanLocate::value_channel`]), each direction through the
    /// witness's own read down ([`UnitVec2::value_channel`]).
    #[must_use]
    pub fn value_channel(self) -> ConstructedSegment<f64>
    where
        T: SpanLocate,
    {
        match self {
            Self::Line { stride } => ConstructedSegment::Line {
                stride: stride.value_channel(),
            },
            Self::Arc { arc, radials } => ConstructedSegment::Arc {
                arc: geom_core::scalar_map::Reads::point_values(&arc),
                radials: radials.map(|r| r.map(UnitVec2::value_channel)),
            },
            Self::Ellipse { ellipse } => ConstructedSegment::Ellipse {
                ellipse: ellipse.value_channel(),
            },
        }
    }
}

/// **A link of a loop's chain**: a vertex and the segment leaving it,
/// as either kind of loop stores it (`S` a [`Segment`] or a
/// [`ConstructedSegment`]).
pub(crate) type Link<T, S> = (Point2<T>, S);

/// **A segment as a loop stores it**, read the one way validation and
/// reversal read either kind of loop: a table's [`Segment`] records no
/// direction; a [`ConstructedSegment`] records those of its own kind.
pub(crate) trait StoredSegment<T: Real>: Copy {
    /// The kind and carrier.
    fn segment(self) -> Segment<T>;
    /// The same segment traversed the other way.
    fn retraced(self) -> Self;
    /// The director and length its construction recorded, where it is
    /// a line that recorded them.
    fn stride(self) -> Option<Stride<T>>;
    /// The radials its construction recorded, where it is an arc that
    /// recorded them.
    fn radials(self) -> Option<[UnitVec2<T>; 2]>;
}

impl<T: Real> StoredSegment<T> for Segment<T> {
    fn segment(self) -> Segment<T> {
        self
    }

    fn retraced(self) -> Self {
        match self {
            Self::Line => Self::Line,
            Self::Arc(arc) => Self::Arc(arc.reversed()),
            Self::Ellipse(ellipse) => Self::Ellipse(ellipse.reversed()),
        }
    }

    fn stride(self) -> Option<Stride<T>> {
        None
    }

    fn radials(self) -> Option<[UnitVec2<T>; 2]> {
        None
    }
}

impl<T: Real> StoredSegment<T> for ConstructedSegment<T> {
    fn segment(self) -> Segment<T> {
        Self::segment(self)
    }

    fn retraced(self) -> Self {
        self.reversed()
    }

    fn stride(self) -> Option<Stride<T>> {
        match self {
            Self::Line { stride } => Some(stride),
            Self::Arc { .. } | Self::Ellipse { .. } => None,
        }
    }

    fn radials(self) -> Option<[UnitVec2<T>; 2]> {
        match self {
            Self::Line { .. } | Self::Ellipse { .. } => None,
            Self::Arc { radials, .. } => radials,
        }
    }
}

/// **The reversed chain**, the reindexing both kinds of loop (and
/// validation's orientation) reverse by: it visits `v0, v(n−1), …, v1`,
/// and its segment `k` retraces segment `(n−k−1) mod n`
/// ([`StoredSegment::retraced`]). A validated loop's traversal writes
/// the same relabelling in the sweep (`sweep::swept::swept_segments`).
pub(crate) fn retraced_chain<T: Real, S: StoredSegment<T>>(
    vertices: &[Point2<T>],
    segments: &[S],
) -> (Vec<Point2<T>>, Vec<S>) {
    let n = vertices.len();
    (0..n)
        .map(|k| (vertices[(n - k) % n], segments[(n - k - 1) % n].retraced()))
        .unzip()
}

/// **The bulge mode's lowering rule**: the canonical segment that the
/// segment leaving `start` with `bulge` and ending at `end` lowers to —
/// a [`Segment::Line`] exactly when the bulge is exactly zero (either
/// sign), and otherwise the arc [`bulge_leg`] stores, its turn read
/// off the bulge as the `Bulge` leg reads it ([`seg::turn_of_bulge`]).
///
/// A bulge whose sign does not read ([`seg::turn_of_bulge`]: one boxed
/// across zero, or poison) names no arc. The fixture door is
/// total, so it stores the chord's carrier with a poisoned radius,
/// which validation refuses typed; the path door refuses the same
/// bulge itself ([`path::PathError`]).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn lower_to<T: geom_core::Decide>(
    start: Point2<T>,
    bulge: T,
    end: Point2<T>,
) -> Segment<T> {
    if is_exact_zero(bulge) {
        return Segment::Line;
    }
    match seg::turn_of_bulge(bulge) {
        Ok(Some(turn)) => bulge_leg(start, end, bulge, turn)
            .map_or(Segment::Line, |built| Segment::Arc(built.arc)),
        Ok(None) | Err(_) => Segment::Arc(Arc2 {
            radius: geom_core::poison(),
            ..lower_arc(start, end, bulge, ArcSweep::Ccw)
        }),
    }
}

/// **The bulge mode's one conversion** in the lattice: `None`, a line,
/// exactly at a zero bulge (either sign), and otherwise the arc
/// [`BuiltArc::lowered`] builds with its endpoint facts, turning as
/// `turn` says: the bulge's sense, from whatever the caller holds that
/// decided it. A caller that holds nothing which did has no arc to ask
/// for, and refuses.
pub(crate) fn bulge_leg<T: Real>(
    start: Point2<T>,
    end: Point2<T>,
    bulge: T,
    turn: ArcSweep,
) -> Option<BuiltArc<T>> {
    (!is_exact_zero(bulge)).then(|| BuiltArc::lowered(start, end, bulge, turn))
}

/// The bulge mode's lowering over a whole chain: each (position,
/// bulge) pair becomes its vertex and the [`lower_to`] segment on its
/// chord to the next pair's position, the last one's closing back to
/// the first. Registers nothing: it is the fixture door's lowering, and
/// a fixture holds no witness.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn lower_chain<T: geom_core::Decide>(
    chain: &[(Point2<T>, T)],
) -> Vec<(Point2<T>, Segment<T>)> {
    let n = chain.len();
    (0..n)
        .map(|k| {
            let ((start, bulge), end) = (chain[k], chain[(k + 1) % n].0);
            (start, lower_to(start, bulge, end))
        })
        .collect()
}

/// **The arc lowering from a chord**: [`Arc2::from_chord`], the carrier
/// on the chord `start → end` for `bulge`, the sweep Δθ = 4·atan(b) and
/// the radius signed by `turn`, the literal ±1 of the bulge's sign.
/// Pure arithmetic over its inputs, so it is the same expression at
/// every scalar. A bulge of exactly zero has no carrier
/// (its centre is at infinity), and the lowering rule sends it to a
/// line before it reaches here.
///
/// **Its endpoint facts are theorems** ([`Facts::Registered`]). With
/// `L` the chord length, `mid` its midpoint and `n̂` its unit left
/// normal, the carrier is `centre = mid + n̂·L(1 − b²)/(4b)` and
/// `radius = σ·L(1 + b²)/(4b)`. Each endpoint sits `L/2` from `mid`
/// along the chord, so `‖q − centre‖² = (L/2)² + L²(1 − b²)²/(16b²) =
/// L²(1 + b²)²/(16b²) = radius²`, an identity of rational functions at
/// every `b ≠ 0`. The centre lies on the chord's perpendicular
/// bisector, so the angle about it from `start` to `end` is the
/// included angle θ whose quarter-tangent the bulge is by definition
/// (crate docs), and `4·atan(b)` is that θ for every finite `b`
/// (|θ| < 2π).
pub(crate) fn lower_arc<T: Real>(
    start: Point2<T>,
    end: Point2<T>,
    bulge: T,
    turn: ArcSweep,
) -> Arc2<T> {
    Arc2::from_chord(start, end, bulge, turn)
}

/// How a construction holds a point it put on a carrier: by its own
/// algebra at every value of its inputs, or only to an ε-decision the
/// path door made inline (a `Center` arc's
/// `Gate::PathArcCenterEquidistant`, a fillet's decided offset tangency or
/// exact fit). What an arc's ends are held by decides its [`Facts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    /// By the construction's algebra, at every value of its inputs.
    ByConstruction,
    /// Only to a decision.
    ByDecision,
}

/// What a construction proved about the arc it built, beyond the arc
/// itself (D1: an identity the algebra does not close is registered by
/// the construction that proves it). An arc whose ends are proved and
/// whose construction holds the unit radials it proved them by carries
/// those radials in the same value, so a proof without its radials is
/// a separate, named arm.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Facts<T: Real> {
    /// Every endpoint fact [`Arc2::register_endpoints`] states is a
    /// theorem of the reals at every value of the construction's
    /// inputs, the arc's builder carries the proof in its doc comment,
    /// and `radials` are the unit radials at its start and end, each
    /// the construction's own unit at that end turned (no root, no
    /// mint): the centre plus the stored radius along each is, over the
    /// reals, the vertex it points at ([`Arc2::on_radial`]). Where the
    /// centre is spelled from that vertex the difference is the zero
    /// form; at a line×line fillet's start it closes through the
    /// registered tangency. The chain registers the endpoint and radial
    /// facts at its close, on the vertices it closed with.
    Registered {
        /// The unit radials at the arc's start and end.
        radials: [UnitVec2<T>; 2],
    },
    /// The endpoint facts are theorems and registered as
    /// [`Facts::Registered`]'s are, but the construction built an end
    /// from a unit it does not keep (a projection's spoke over its own
    /// length), so its radials are minted at validation.
    RegisteredRadialMinted,
    /// The construction proves no endpoint identity: some endpoint is
    /// on the carrier only to a decision, and nothing is registered.
    Decided,
}

/// **The radial at an arc's end, from its tangent there**: the unit
/// tangent `t` in the arc's direction of travel, turned a quarter away
/// from the centre. An arc turning `sense` has its centre a quarter turn
/// toward `sense` from its tangent, so the radial is `t` turned the
/// other way: no root and no mint. The one spelling of it for every
/// construction that records its radials from a direction it holds (the
/// tangent arc, the line×line fillet, the endpoint-free leg).
pub(crate) fn radial_from_tangent<T: Real>(t: UnitVec2<T>, sense: ArcSweep) -> UnitVec2<T> {
    t.quarter_turn().sensed(sense.reversed())
}

impl<T: Real> Facts<T> {
    /// The facts of an arc whose ends are held as `held` by a
    /// construction that keeps no radial.
    pub(crate) fn minted(held: Held) -> Self {
        match held {
            Held::ByConstruction => Self::RegisteredRadialMinted,
            Held::ByDecision => Self::Decided,
        }
    }

    /// Whether the endpoint facts are registered.
    pub(crate) fn registers(&self) -> bool {
        !matches!(self, Self::Decided)
    }

    /// The radials the construction proved the ends by, where it holds
    /// them.
    pub(crate) fn radials(&self) -> Option<[UnitVec2<T>; 2]> {
        match *self {
            Self::Registered { radials } => Some(radials),
            Self::RegisteredRadialMinted | Self::Decided => None,
        }
    }
}

/// An arc as the construction that built it left it: the stored arc
/// and what the construction proved about it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BuiltArc<T: Real> {
    /// The stored arc.
    pub(crate) arc: Arc2<T>,
    /// What its construction proved, with the radials it proved the
    /// ends by where it holds them.
    pub(crate) facts: Facts<T>,
    /// An authored point its carrier passes through that the stored
    /// arc does not keep: a `Via` arc's `q`. The path door reads the
    /// carrier back against it at a point scalar, and it goes no
    /// further than the door.
    pub(crate) through: Option<Point2<T>>,
    /// The turn sense the construction states, from a decision on its
    /// inputs rather than from the sweep it stored (a winding, a side,
    /// the side of the chord a through-point or a target lies on, a
    /// corner's turn): which of the two arcs on the carrier between its
    /// ends it meant. The door reads the stored sweep's branch against
    /// it. Where that decision also fixes the sign of the quarter-tangent
    /// the sweep was computed from, the read sees a defect after the
    /// sign, not one in it. `None` for a `Bulge` leg, whose bulge is the
    /// authored data.
    pub(crate) sense: Option<ArcSweep>,
    /// The bulge is the authored data itself (the `Bulge` leg), so a
    /// stored arc that reads as a line is a line as authored, and the
    /// door does not read it back.
    pub(crate) bulge_authored: bool,
    /// The arc's own data fix its tangents, and a check held them to a
    /// direction already bound, so the turn between the directions of its
    /// joints is its sweep only to the tolerance over its arm
    /// ([`path::Course`]). Otherwise the two are equal over the reals.
    pub(crate) turn_checked: bool,
}

impl<T: Real> BuiltArc<T> {
    /// `arc` as its construction built it, with what it proved; nothing
    /// further authored.
    pub(crate) fn new(arc: Arc2<T>, facts: Facts<T>) -> Self {
        Self {
            arc,
            facts,
            through: None,
            sense: None,
            bulge_authored: false,
            turn_checked: false,
        }
    }

    /// The arc the chord `start → end` and `x` lower to, turning as
    /// `turn`, `x`'s decided sense, with its endpoint facts — theorems
    /// of that lowering ([`lower_arc`]) — and the lowering's radials
    /// ([`Arc2::from_chord_radials`], whose doc carries their proof).
    pub(crate) fn lowered(start: Point2<T>, end: Point2<T>, x: T, turn: ArcSweep) -> Self {
        let (arc, radials) = Arc2::from_chord_radials(start, end, x, turn);
        Self::new(arc, Facts::Registered { radials })
    }

    /// The same arc traversed the other way, from its end to its start:
    /// the carrier kept and the sweep negated, the authored sense
    /// reversed, and its facts the arc's, with the two radials swapped
    /// along with the ends: each stays at the vertex it was proved at,
    /// which is now the other end.
    pub(crate) fn reversed(self) -> Self {
        Self {
            arc: Arc2 {
                sweep: -self.arc.sweep,
                ..self.arc
            },
            sense: self.sense.map(ArcSweep::reversed),
            facts: match self.facts {
                Facts::Registered {
                    radials: [start, end],
                } => Facts::Registered {
                    radials: [end, start],
                },
                other => other,
            },
            ..self
        }
    }

    /// The same arc, authored as a bulge.
    pub(crate) fn authored_as_bulge(self) -> Self {
        Self {
            bulge_authored: true,
            ..self
        }
    }

    /// The same arc, its tangents held to a joint's direction by a check.
    pub(crate) fn turn_checked(self) -> Self {
        Self {
            turn_checked: true,
            ..self
        }
    }

    /// The arc as a constructed loop stores it, with the radials its
    /// construction holds.
    pub(crate) fn constructed(&self) -> ConstructedSegment<T> {
        ConstructedSegment::Arc {
            arc: self.arc,
            radials: self.facts.radials(),
        }
    }

    /// The same arc, authored through `q`.
    pub(crate) fn through(self, q: Option<Point2<T>>) -> Self {
        Self { through: q, ..self }
    }

    /// The same arc, authored to turn in `sense`.
    pub(crate) fn sensed(self, sense: ArcSweep) -> Self {
        Self {
            sense: Some(sense),
            ..self
        }
    }

    /// The same arc with its endpoint facts held only to a decision:
    /// for a caller that stores it between vertices other than the ones
    /// its construction proved them at.
    ///
    /// Its radials go with the facts: they were the construction's at
    /// the vertices it proved them at.
    pub(crate) fn decided(self) -> Self {
        Self {
            facts: Facts::Decided,
            ..self
        }
    }

    /// **Registers the endpoint facts** of this arc between `start` and
    /// `end` at the run's `tol`, when its construction proved them; a
    /// lie the exact witness disproves aborts here, live in release.
    pub(crate) fn register(self, start: Point2<T>, end: Point2<T>, tol: Tol) {
        if self.facts.registers() {
            for (fact, answer) in self.arc.register_endpoints(start, end, tol) {
                answer.handle(fact);
            }
            if let Some(radials) = self.facts.radials() {
                for (fact, answer) in self.arc.register_radials(start, end, radials, tol) {
                    answer.handle(fact);
                }
            }
        }
    }
}

/// An ellipse arc as `ellipse_to` or `ellipse` built it: the stored arc and the
/// winding it was authored to, which the door reads the stored sweep's
/// branch against. Its end is on the carrier only to a decision
/// (`Gate::PathStretchEnd`), so nothing is registered, as for a `Center`
/// arc. An `ellipse`'s full turn starts and ends on its carrier exactly.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BuiltEllipse<T: Real> {
    /// The stored arc.
    pub(crate) ellipse: Ellipse2<T>,
    /// The authored winding.
    pub(crate) turn: ArcSweep,
}

impl<T: Real> BuiltEllipse<T> {
    /// The arc as a constructed loop stores it.
    pub(crate) fn constructed(&self) -> ConstructedSegment<T> {
        ConstructedSegment::Ellipse {
            ellipse: self.ellipse,
        }
    }
}

/// Whether a bulge is exactly zero, of either sign — the line of the
/// bulge input form ([`geom_core::is_exact_zero`]). A poisoned bulge is
/// not a line; it lowers to an arc whose carrier is poison, which
/// validation refuses typed. Whether a nonzero bulge is too shallow to
/// be an arc is validation's `Gate::SegmentStraightness` question, asked of
/// the bulge itself.
fn is_exact_zero<T: Real>(b: T) -> bool {
    geom_core::is_exact_zero(b)
}

/// A closed loop: a vertex chain, closed by construction (the last
/// vertex's segment returns to the first — see the crate docs).
///
/// Plain data — conventions are carried by data (D2), and nothing is
/// checked at construction: [`Profile::validate`] is the gate.
///
/// **A cache, not an authoring form.** The vertex table is what an
/// intensional recipe evaluates INTO — the same recipe→geometry seam
/// the kernel draws everywhere else — so nothing authors one by
/// writing coordinates down. **This is the one home for what mints a
/// loop; everywhere else points here.**
///
/// A shipped build has one PRIVATE constructor, which stores a chain
/// of (vertex, canonical segment) pairs verbatim, and two public doors
/// reach it:
///
/// - **the authoring door** — the [`path`] lattice's emission layer.
///   It classifies every junction as the chain is written, lowers each
///   segment in its authored mode, and closes into a
///   [`ConstructedLoop`]; giving that loop's provenance up
///   ([`ConstructedLoop::into_loop`]) hands the crate's private
///   constructor (`ProfileLoop::from_chain`) its (vertex, segment)
///   chain. The only door on the presented surface.
/// - **the materialization door** — `ProfileLoop::fixture_at`: a
///   table that already exists, read at another scalar. It authors
///   nothing; there is no table it can make that did not exist a moment
///   earlier.
/// - **fixtures** — `RawLoop` (unlinked deliberately: in a shipped
///   build it is a crate-private item, so a link from this public page
///   would name something the page's reader does not have), which
///   writes the canonical form verbatim, and `test_support::bulge_loop`,
///   which hands a bulge chain to the bulge mode's lowering. Both are exported under
///   `test`/`test-support` only. In a shipped build the trait item
///   itself is `pub(crate)`, so no re-export of it compiles and no
///   downstream build can name it, and the helper's module does not
///   exist.
///
/// Two further materialization doors were anticipated by the Q1 ruling
/// and **do not exist**: a STEP-import face loop (`crates/step-import`
/// never names this crate) and a persisted-document read
/// (deserialization can never mint a `ProfileLoop` —
/// `editor-core/src/persist/wire.rs`'s header says so at the site).
///
/// **Sealed at the crate boundary.** The fields are private and read
/// back through [`vertices`](Self::vertices) /
/// [`segments`](Self::segments), so outside this crate
/// there is no route around those three. Naming the type, reading it,
/// and matching on error payloads all still work; spelling one from a
/// vertex table does not. The seal is a CRATE boundary, not a module
/// one — `crates/profile`'s own internals construct loops directly and
/// stay on the sealed-verbs discipline instead.
///
/// A doctest is a separate crate, so these two blocks are the seal
/// executed at the boundary it claims. A struct literal is a PRIVACY
/// error, not a missing-import one:
///
/// ```compile_fail,E0451
/// use geom_core::Point2;
/// use profile::{ProfileLoop, Segment};
/// let _: ProfileLoop<f64> = ProfileLoop {
///     vertices: Vec::<Point2<f64>>::new(),
///     segments: Vec::<Segment<f64>>::new(),
/// };
/// ```
///
/// The authoring door compiles, in the same position — and it is the
/// lattice, which classifies each junction as it is authored rather
/// than accepting the table and waiting for [`Profile::validate`]:
///
/// ```
/// use geom_core::{Point2, Tol};
/// use profile::{ProfileLoop, Start, start};
///
/// let tol = Tol::witness();
/// let square: ProfileLoop<f64> = start(Point2::new(0.0, 0.0))
///     .line_to(Point2::new(1.0, 0.0), tol)?
///     .line_to(Point2::new(1.0, 1.0), tol)?
///     .line_to(Point2::new(0.0, 1.0), tol)?
///     .line_to(Start, tol)?
///     .into();
/// assert_eq!(square.vertices().len(), 4);
/// # Ok::<(), profile::PathError<f64>>(())
/// ```
///
/// A loop read as this table gives up what its verbs made: the
/// directions they drew each segment along are decided again from its
/// points at validation, and its constructed joints from values. To keep
/// them, validate the loop the lattice constructed
/// ([`ConstructedProfile`]).
#[derive(Clone, Debug, geom_core::MapScalar)]
pub struct ProfileLoop<T: Real> {
    /// The vertices, verbatim, in traversal order (either winding —
    /// winding is invisible, see the crate docs).
    vertices: Vec<Point2<T>>,
    /// The canonical segments, segment `k` leaving vertex `k`.
    segments: Vec<Segment<T>>,
}

/// **A profile read by name** ([`geom_core::scalar_map::Reads`]). An
/// ellipse arc holds a direction, so its `f64` shadow is
/// [`ProfileLoop::value_channel`]'s, which reads the direction by its
/// own door.
impl<T: Real> geom_core::scalar_map::Reads<T> for ProfileLoop<T> {}
impl<T: Real> geom_core::scalar_map::Reads<T> for Segment<T> {}

/// Spells the raw door at a given VISIBILITY, so that the trait ITEM's
/// visibility follows the gate rather than a re-export's.
///
/// **Why a macro and not two `mod` arms.** The seal has to be
/// structural: while the trait was `pub` inside a private module and
/// only its RE-EXPORT was gated, one added line anywhere in the crate —
/// `pub use crate::raw_loop::RawLoop as LoopMint;` inside the carried
/// `path` module — put the minting tier back on every shipped build's
/// surface, and no census row saw it, because a census reads the
/// spellings it was taught. With the item itself `pub(crate)` in the
/// shut arm, that line is a compile error (E0365: a private item cannot
/// be re-exported), and the compiler is checking the invariant instead
/// of a test checking a spelling. Two cfg'd `mod` arms would say the
/// same thing by writing the trait and its impl out twice, and two
/// copies of a body drift; one macro body, instantiated once per arm,
/// cannot.
macro_rules! raw_door {
    ($vis:vis) => {
        /// The raw loop-minting door — **a dev-only fixture door**,
        /// absent from every shipped build (Ev's Q1 ruling half (ii),
        /// in-chat 2026-09-01).
        ///
        /// A [`ProfileLoop`] is a CACHE: the materialized form an
        /// intensional recipe evaluates into, like the kernel's other
        /// recipe→geometry seams. Nothing AUTHORS one from a vertex
        /// table; the ways one comes to exist are listed at
        /// [`ProfileLoop`] itself, and this trait is the fixture one.
        ///
        /// **What "absent" means here, exactly.** In a build that
        /// satisfies neither `test` nor `test-support` this trait is
        /// declared `pub(crate)`. Not "declared public and not
        /// re-exported" — declared crate-private, so no re-export of it
        /// can compile anywhere in this crate and a downstream build
        /// has no route to it at all. Nothing in a shipped build mints
        /// through it — the emission layer calls the lowering itself —
        /// so the shut arm's item is dead code there, and says so with
        /// an `expect` that fires the day something reaches it.
        ///
        /// Why a trait rather than inherent methods, still: inherent
        /// methods travel with their type, and the type must stay
        /// nameable (read-back, error payloads and
        /// [`ValidatedLoop`](crate::ValidatedLoop) all hand one back).
        /// Trait methods travel with the TRAIT, so gating the trait
        /// gates the authoring tier without touching the type.
        ///
        /// The seal is what makes the door total: [`ProfileLoop`]'s
        /// fields are private, so outside this crate there is no
        /// struct-literal route around it — a downstream
        /// `ProfileLoop { .. }` does not compile (E0451, under test).
        #[cfg_attr(
            not(any(test, feature = "test-support")),
            expect(
                dead_code,
                reason = "a shipped build mints no loop through the fixture door; the \
                          shut arm declares the item crate-private so no re-export compiles"
            )
        )]
        $vis trait RawLoop<T: Real>: Sized {
            /// Builds a loop from its canonical form, verbatim: each
            /// vertex paired with the [`Segment`] leaving it.
            ///
            /// Nothing is lowered and nothing is checked, so a fixture
            /// can write any table the stored form can hold — a
            /// one-segment full circle included — and
            /// [`Profile::validate`] is what decides it. Every reader
            /// carries the given carrier verbatim.
            ///
            /// The one method of this trait that is NOT gated, so the
            /// trait has the same shape in both arms.
            fn new(chain: impl IntoIterator<Item = (Point2<T>, Segment<T>)>) -> Self;

            /// Builds a loop of straight segments through the given
            /// points — [`RawLoop::new`] with a [`Segment::Line`] per
            /// edge — polygon sugar.
            #[cfg(any(test, feature = "test-support"))]
            fn polygon(points: impl IntoIterator<Item = Point2<T>>) -> Self;
        }

        impl<T: Real> RawLoop<T> for ProfileLoop<T> {
            fn new(chain: impl IntoIterator<Item = (Point2<T>, Segment<T>)>) -> Self {
                Self::from_chain(chain)
            }

            #[cfg(any(test, feature = "test-support"))]
            fn polygon(points: impl IntoIterator<Item = Point2<T>>) -> Self {
                <Self as RawLoop<T>>::new(points.into_iter().map(|pos| (pos, Segment::Line)))
            }

        }
    };
}

// The door's two arms: ONE body, spelled at the visibility its arm
// grants. The shut arm's `pub(crate)` is the seal — see the macro's
// own docs for what it buys over a gated re-export.
#[cfg(any(test, feature = "test-support"))]
raw_door!(pub);
#[cfg(not(any(test, feature = "test-support")))]
raw_door!(pub(crate));

impl<T: Real> ProfileLoop<T> {
    /// **A test's fixture loop built at `U`**, every number through `f`
    /// by the walk its record map takes (each vertex, and an arc's
    /// carrier and sweep), every structure kept: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> ProfileLoop<U> {
        geom_core::scalar_map::MapScalar::walked(self, &geom_core::lift::Stated(f))
    }

    /// **The constructor** every `ProfileLoop` comes out of: a chain of
    /// (vertex, canonical segment) pairs stored verbatim, segment `k`
    /// leaving vertex `k`. [`ConstructedLoop::into_loop`], the fixture
    /// doors, `Self::fixture_at` and the lift's re-seaming all build
    /// through it; none of them derives a segment from its vertices
    /// here.
    pub(crate) fn from_chain(chain: impl IntoIterator<Item = Link<T, Segment<T>>>) -> Self {
        let (vertices, segments) = chain.into_iter().unzip();
        Self { vertices, segments }
    }
}

impl<T: SpanLocate> ProfileLoop<T> {
    /// **The loop's value channel at `f64`**: each vertex's point value
    /// and each segment's ([`Segment::value_channel`]), NaN where one has
    /// none.
    #[must_use]
    pub fn value_channel(&self) -> ProfileLoop<f64> {
        ProfileLoop {
            vertices: (self.vertices.iter())
                .map(geom_core::scalar_map::Reads::point_values)
                .collect(),
            segments: self.segments.iter().map(|s| s.value_channel()).collect(),
        }
    }
}

impl<T: Real> ProfileLoop<T> {
    /// The vertices, verbatim, in traversal order (either winding —
    /// winding is invisible, see the crate docs).
    pub fn vertices(&self) -> &[Point2<T>] {
        &self.vertices
    }

    /// The canonical segments, segment `k` running from vertex `k` to
    /// vertex `k + 1 (mod n)`: a line, or a circular or elliptic arc's
    /// carrier and signed sweep.
    ///
    /// A stored `Arc` may be sub-tolerance, and validation may classify
    /// it a line (see [`Segment`]).
    pub fn segments(&self) -> &[Segment<T>] {
        &self.segments
    }

    /// The reversed chain: the same locus traversed the other way.
    ///
    /// Reindexing: the reversed chain visits `v0, v(n−1), v(n−2), …,
    /// v1`, and each segment retraces the original segment
    /// `(n−k−1) mod n` backwards: a line stays a line, and an arc keeps
    /// its carrier circle and radius, copied, with its sweep negated
    /// ([`Arc2::reversed`]). Nothing is re-derived from the retraced
    /// chord.
    ///
    /// `reversed ∘ reversed` is the identity bit-exactly (the
    /// reindexing round-trips and IEEE negation is exact) — under test.
    /// Joint j of the chain is joint (n − j) mod n of the reversed one
    /// ([`structure::reversed_joint`]).
    #[must_use]
    pub fn reversed(&self) -> Self {
        let (vertices, segments) = retraced_chain(&self.vertices, &self.segments);
        Self { vertices, segments }
    }
}

/// The rigid placement of a sketch plane in 3-space: profile (x, y) ↦
/// origin + x·u + y·v, with the plane normal the third axis.
///
/// **The plane is its frame.** It holds one [`RigidMotion`] and
/// nothing else, so u, v and the normal are orthonormal and
/// right-handed as a property of the TYPE: every door that makes one
/// goes through a frame mint, and the placement map is derived from
/// the frame ([`Self::placement`]), never stored. No door takes a bare
/// [`Affine3`]; a caller holding twelve numbers admits them as a frame
/// at [`RigidMotion::check_rigid`] first.
#[derive(Clone, Copy, Debug)]
pub struct SketchPlane<T: Real> {
    frame: RigidMotion<T>,
}

impl<T: Real> SketchPlane<T> {
    /// The world xy-plane: u = x̂, v = ŷ, normal = ẑ, origin at the
    /// world origin — the identity placement, spelled as the frame it
    /// is so all three world planes come from one mint.
    pub fn xy() -> Self {
        Self::xy_at(Point3::origin())
    }

    /// The world xy-plane's axes at `origin`: u = x̂, v = ŷ,
    /// normal = ẑ.
    pub fn xy_at(origin: Point3<T>) -> Self {
        Self::from_frame(RigidMotion::axes_xy(origin))
    }

    /// The world yz-plane: u = ŷ, v = ẑ, normal = ŷ × ẑ = x̂, origin at
    /// the world origin.
    ///
    /// The cyclic convention (x→y→z→x) is what the tour's letterforms
    /// captions mean by "a yz sketch extruded +x": sketch (x, y) maps
    /// to world (0, x, y), and the extrusion normal is +x̂.
    pub fn yz() -> Self {
        Self::from_frame(RigidMotion::axes_yz(Point3::origin()))
    }

    /// The world zx-plane: u = ẑ, v = x̂, normal = ẑ × x̂ = ŷ, origin at
    /// the world origin.
    ///
    /// Same cyclic convention as [`Self::yz`] one step further round,
    /// so the captions' "a zx sketch extruded +y" is literal: sketch
    /// (x, y) maps to world (y, 0, x), and the extrusion normal is +ŷ.
    pub fn zx() -> Self {
        Self::from_frame(RigidMotion::axes_zx(Point3::origin()))
    }

    /// The plane a frame places: u, v and the normal are the frame's
    /// three axes, in that order, and its origin is sketch (0, 0).
    ///
    /// There is no spelling of this door that takes three bare
    /// vectors. A caller holding an authored pair mints the frame
    /// first — [`RigidMotion::gram_schmidt`] under its own band, or one
    /// of the exact world frames — which is where "these axes are
    /// orthonormal" stops being the caller's obligation. A SKEWED pair
    /// is not refused there: the mint orthonormalizes it, keeping the
    /// first axis and yielding the second. Only a pair that spans no
    /// plane refuses.
    pub fn from_frame(frame: RigidMotion<T>) -> Self {
        Self { frame }
    }

    /// The frame this plane is.
    pub fn frame(&self) -> RigidMotion<T> {
        self.frame
    }

    /// The placement map, derived: [`RigidMotion::to_affine`], whose
    /// linear columns are u, v and the normal and whose translation is
    /// the origin.
    pub fn placement(&self) -> Affine3<T> {
        self.frame.to_affine()
    }

    /// Maps a sketch point to world space: the placement applied to
    /// (x, y, 0), exactly [`Affine3::transform_point`] on the embedded
    /// point (fixed order, D9).
    pub fn to_world(&self, p: Point2<T>) -> Point3<T> {
        self.placement()
            .transform_point(Point3::new(p.x, p.y, T::zero()))
    }

    /// Whether every component of the placement is finite for every value
    /// it stands for ([`Real::is_bounded`]): not poison, an infinity, or
    /// an enclosure reaching one.
    pub fn is_finite(&self) -> bool {
        self.placement().components().iter().all(|c| c.is_bounded())
    }

    /// The plane's origin — sketch (0, 0) in world space.
    pub fn origin(&self) -> Point3<T> {
        self.frame.origin()
    }

    /// The plane's u direction, the world direction sketch +x runs.
    pub fn u(&self) -> UnitVec3<T> {
        self.frame.u()
    }

    /// The plane's v direction, the world direction sketch +y runs.
    pub fn v(&self) -> UnitVec3<T> {
        self.frame.v()
    }

    /// The plane's normal, the frame's third axis: the direction an
    /// extrusion of a profile on this plane runs.
    pub fn normal(&self) -> UnitVec3<T> {
        self.frame.w()
    }
}

impl SketchPlane<f64> {
    /// Bit-exact frame equality (the `Doc::bit_eq` precedent, spec
    /// D7): every one of the placement's twelve components compared
    /// by BITS, so `0.0` and `-0.0` are different planes here.
    ///
    /// Bit comparison, not tolerance comparison, is the only equality
    /// this type can honestly offer: a sketch plane carries no ε, and
    /// "the same plane" up to tolerance is a geometric question the
    /// kernel answers about BODIES, at tier 3. Two planes equal here
    /// place every sketch point identically, by construction.
    pub fn bit_eq(&self, other: &Self) -> bool {
        let bits = |p: &Self| {
            // **What holds the twelve complete is patterns, not this
            // function's own arithmetic.** A field added to
            // `SketchPlane` is an E0027 here, and the frame's placement
            // is its origin and three axes, all of which
            // `Affine3::components` binds by pattern.
            let Self { frame } = p;
            frame.to_affine().components().map(f64::to_bits)
        };
        bits(self) == bits(other)
    }
}

impl<T: SpanLocate> SketchPlane<T> {
    /// The `f64` plane this one's value channel holds — the frame's
    /// [`RigidMotion::point_value`] — or `None` when a component has
    /// no single finite `f64`.
    #[must_use]
    pub fn point_value(self) -> Option<SketchPlane<f64>> {
        self.frame.point_value().map(SketchPlane::from_frame)
    }
}

/// `==` IS [`SketchPlane::bit_eq`] — the comparison this type already
/// means, spelled as the trait so every caller reaches the same
/// answer.
///
/// Only `f64` carries it, because only `f64` has the bit reading
/// [`SketchPlane::bit_eq`] compares; a plane over another [`Real`] has
/// no equality here.
///
/// PARTIAL and no [`Eq`], deliberately: the type carries no hash on
/// either side of the binding boundary, and a plane is a placement to
/// compare, not a key to tally by.
///
/// **The tie to the declaration is inside [`SketchPlane::bit_eq`] and
/// no census can see it from here.** The arrival census over hand-written
/// `PartialEq` and `Debug` impls
/// (`crates/test-utils/tests/hand_written_impl_census.rs`) reads impl
/// bodies as text: this one calls a method, and no text reader can tell
/// a getter or a delegation from any other call without resolving it,
/// so the census records "reads no field" and would record the same
/// whether or not the twelve coordinates one level down were bound by
/// name. Putting a pattern HERE would buy nothing and cost the truth —
/// the reading is in `bit_eq`, so the tie belongs there, beside it.
impl PartialEq for SketchPlane<f64> {
    fn eq(&self, other: &Self) -> bool {
        self.bit_eq(other)
    }
}

/// A sketch profile: closed loops on a sketch plane — the raw input
/// data. [`Profile::validate`] is the only way to make it consumable by
/// sweeps.
#[derive(Clone, Debug)]
pub struct Profile<T: Real> {
    /// The plane the profile lives on (passed through validation
    /// untouched once it is finite — validation is 2-D).
    pub plane: SketchPlane<T>,
    /// The loops, in any order and either winding (winding is
    /// invisible; nesting is derived by validation).
    pub loops: Vec<ProfileLoop<T>>,
}

impl<T: Real> Profile<T> {
    /// Builds a profile from a plane and loops.
    pub fn new(plane: SketchPlane<T>, loops: Vec<ProfileLoop<T>>) -> Self {
        Self { plane, loops }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod lowering_tests {
    use super::*;
    use geom_core::interval::certification::Certification;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual, Dual64, DualInterval, Interval};

    /// The kind `b` lowers to on a unit chord.
    fn kind_of<T: geom_core::Decide>(b: T) -> &'static str {
        match lower_to(
            Point2::new(T::zero(), T::zero()),
            b,
            Point2::new(T::one(), T::zero()),
        ) {
            Segment::Line => "line",
            Segment::Arc(..) => "arc",
            Segment::Ellipse(..) => "ellipse",
        }
    }

    /// **The lowering rule, at every lane scalar**: a line exactly at a
    /// bulge of exactly zero — `±0`, and at `Interval` only the
    /// degenerate hull `[−0, 0]` — and an arc for anything else, poison
    /// and every enclosure that merely contains zero included. A dual
    /// is read on its value: its derivative, seeded or not, does not
    /// make a zero bulge an arc.
    #[test]
    fn exact_zero_read_across_scalars() {
        for (b, want) in [
            (0.0, "line"),
            (-0.0, "line"),
            (f64::MIN_POSITIVE / 4.0, "arc"),
            (-1e-300, "arc"),
            (1.0, "arc"),
            (f64::NAN, "arc"),
            (f64::INFINITY, "arc"),
        ] {
            assert_eq!(kind_of(b), want, "f64 {b:e}");
            assert_eq!(kind_of(Dual64::from_f64(b)), want, "Dual {b:e}");
            assert_eq!(kind_of(Dual::variable(b)), want, "seeded Dual {b:e}");
            assert_eq!(kind_of(Dual::new(b, -3.5)), want, "Dual {b:e}, d = −3.5");
            if b.is_finite() {
                let i = Interval::from_f64(b);
                assert_eq!(kind_of(i), want, "Interval {b:e}");
                assert_eq!(
                    kind_of(DualInterval::from_f64(b)),
                    want,
                    "Dual<Interval> {b:e}"
                );
                assert_eq!(
                    kind_of(Dual::variable(i)),
                    want,
                    "seeded Dual<Interval> {b:e}"
                );
            }
        }
        let hull =
            |lo: f64, hi: f64| Interval::hull(Interval::from_f64(lo), Interval::from_f64(hi));
        for (lo, hi, want) in [
            (-0.0, 0.0, "line"),
            (0.0, -0.0, "line"),
            (-0.0, -0.0, "line"),
            (0.0, 1e-300, "arc"),
            (-1e-300, 0.0, "arc"),
            (-1e-300, 1e-300, "arc"),
            (-1.0, 1.0, "arc"),
            (0.5, 2.0, "arc"),
        ] {
            assert_eq!(kind_of(hull(lo, hi)), want, "Interval [{lo:e}, {hi:e}]");
            assert_eq!(
                kind_of(Dual::constant(hull(lo, hi))),
                want,
                "Dual<Interval> [{lo:e}, {hi:e}]"
            );
        }
    }

    /// A loop of three arcs and a line, the arcs' chords three orders
    /// of magnitude apart in x — where a centre re-derived on the
    /// retraced chord would differ from the forward one in its last
    /// bits.
    fn discriminating() -> Vec<(Point2<f64>, f64)> {
        vec![
            (Point2::new(0.1, 0.3), 0.37),
            (Point2::new(0.000_524_560_164_915_884, 0.7), 0.37),
            (Point2::new(0.039_166_573_353_688_7, 1.9), 0.0),
            (Point2::new(0.9, 1.1), -1.3),
        ]
    }

    /// Asserts that `back` is `lp` reversed segment by segment: each
    /// reversed segment is the forward one retraced, its carrier copied
    /// bit for bit and its sweep negated.
    fn check_reversal<T: Real>(lp: &ProfileLoop<T>, back: &ProfileLoop<T>) {
        let bits = |x: &dyn core::fmt::Debug| format!("{x:?}");
        let n = lp.segments().len();
        for k in 0..n {
            let j = (n - k - 1) % n;
            assert_eq!(
                bits(&back.vertices()[k]),
                bits(&lp.vertices()[(n - k) % n]),
                "vertex {k}"
            );
            match (lp.segments()[j], back.segments()[k]) {
                (Segment::Line, Segment::Line) => {}
                (Segment::Arc(f), Segment::Arc(r)) => {
                    assert_eq!(bits(&r.centre), bits(&f.centre), "segment {k} centre");
                    assert_eq!(bits(&r.radius), bits(&f.radius), "segment {k} radius");
                    assert_eq!(
                        bits(&r.sweep),
                        bits(&(T::zero() - f.sweep)),
                        "segment {k} sweep"
                    );
                }
                (f, r) => panic!("segment {k}: {f:?} reversed to {r:?}"),
            }
        }
    }

    /// **Reversal copies the carrier and negates the sweep**, at `f64`
    /// and at `Interval`, and reversing twice is the identity bit for
    /// bit.
    #[test]
    fn reversal_negates_the_sweep_and_keeps_the_carrier() {
        let lp = ProfileLoop::from_chain(lower_chain(&discriminating()));
        let bits = |l: &ProfileLoop<f64>| format!("{:?}", (l.vertices(), l.segments()));
        check_reversal(&lp, &lp.reversed());
        assert_eq!(bits(&lp.reversed().reversed()), bits(&lp), "an involution");
        let lp = lp.fixture_at(geom_core::Interval::from_f64);
        check_reversal(&lp, &lp.reversed());
    }

    /// **The scalar lift copies the stored fields**: a carrier that is
    /// not the lowering of its chord — here the forward centre moved by
    /// an ulp — comes back at `Interval` as the degenerate enclosure of
    /// the stored value, not of a re-derived one.
    #[test]
    fn fixture_at_carries_the_stored_carrier() {
        let chain = lower_chain(&discriminating());
        let nudged: Vec<_> = chain
            .into_iter()
            .map(|(pos, segment)| match segment {
                Segment::Arc(arc) => {
                    let centre =
                        Point2::new(f64::from_bits(arc.centre.x.to_bits() + 1), arc.centre.y);
                    (pos, Segment::Arc(Arc2 { centre, ..arc }))
                }
                Segment::Line | Segment::Ellipse(_) => (pos, segment),
            })
            .collect();
        let lp = ProfileLoop::from_chain(nudged);
        let lifted = lp.fixture_at(geom_core::Interval::from_f64);
        for (k, (f, i)) in lp.segments().iter().zip(lifted.segments()).enumerate() {
            match (f, i) {
                (Segment::Line, Segment::Line) => {}
                (Segment::Arc(f), Segment::Arc(i)) => {
                    let lohi = |x: Interval| (x.lo(), x.hi());
                    assert_eq!(lohi(i.centre.x), (f.centre.x, f.centre.x), "segment {k}");
                    assert_eq!(lohi(i.radius), (f.radius, f.radius), "segment {k}");
                    assert_eq!(lohi(i.sweep), (f.sweep, f.sweep), "segment {k}");
                }
                (f, i) => panic!("segment {k}: {f:?} lifted to {i:?}"),
            }
        }
    }
}
