//! Trilean **point-in-loop** containment — the ring re-homing decision
//! (ch. 14's `laringmv`, Problem 13.5) and the seed of F8's 3-D
//! containment machinery. Kept general: a planar loop plus a query
//! point in its plane → In / Out / OnBoundary, with typed escalation —
//! **no unbanded raw comparisons** (every decision is a named K
//! predicate through the Q1 funnel).
//!
//! # Method: in-plane ray parity with a deterministic retry schedule
//!
//! [`point_in_loop`] first certifies its plane: the loop and `q` lie
//! in the plane through the loop's first vertex square to the frame's
//! axis (the `LoopRead::Plane` and `LoopRead::Query` rows below). It then reads the loop on its edges' own
//! carriers. A loop of lines is the polygon through its vertices, and
//! its walk — the boundary pre-pass and one ray's parity count — is
//! [`crate::ray_walk`], shared with the 2-D chart-space consumer. A
//! loop bearing any other edge crosses each conic on its conic, and
//! each spiric or spline arc piece by piece (the `point_in_arc_loop_*`
//! rows). What this module owns is the *3-D* half: reading the loop out
//! of the body, and turning each member of the space-direction schedule
//! into an in-plane frame.
//!
//! Cast a ray from `q` in a direction lying in the loop's plane and
//! count proper crossings; odd ⇒ In. Grazing configurations (an
//! endpoint on the ray line, a crossing at the query point) are not
//! errors of the geometry but of the *ray choice*: retry with the next
//! direction of a fixed schedule (profile's device of a fixed ray
//! schedule, promoted to 3-D; profile steps by the golden angle, this
//! table is dyadic). The schedule directions are built from a fixed
//! table of space directions projected into the plane — no basis
//! choice by coordinate comparison anywhere (a comparison-picked basis
//! could diverge between the f64 and interval lanes; a fixed schedule
//! whose degenerate members are *detected by predicate* cannot):
//! direction k is `r_k − n(n·r_k)` for the k-th schedule vector `r_k`,
//! accepted iff the in-plane displacement it commands at the loop's
//! own scale — `(|r_k − n(n·r_k)| / |r_k|) · extent`, not the bare
//! projected length — is definitely positive (**`LoopRead::PolygonArm`**;
//! a near-parallel `r_k` casts no ray, an in-band one is set aside like
//! any ray-level reading ([`ray_walk::walk`]), and a loop collapsed
//! onto `q` zeroes the arm for *every* member and ends in
//! `RayExhausted`).
//!
//! # Predicates (all K-tagged, meters)
//!
//! - **`LoopRead::Plane`**, **`LoopRead::Query`**: the plane
//!   certification — a loop feature's distance off the
//!   plane (a vertex, a conic's centre, its tilt levered by its larger
//!   semi-axis, a spiric's cutting plane the same way, a spline's
//!   control point); `q`'s distance off it.
//!   Anything but `Zero` refuses ([`PointInLoopError::OffPlane`]).
//! - **`LoopRead::PolygonSegment`**: an edge segment's own length — the
//!   degeneracy gate. Zero-length segments are legal null scaffolding
//!   in mid-join loops, and the clamped-foot division would poison on
//!   them, so they measure the point distance directly; a
//!   certified-short-but-nonzero segment is a genuine sliver and
//!   escalates. A *different question* from the row below, hence a
//!   different name.
//! - **`LoopRead::PolygonBoundary`**: distance of `q` to an edge segment
//!   (perpendicular distance when the foot lies inside the span,
//!   endpoint distance otherwise) — Zero ⇒ `OnBoundary`.
//! - **`LoopRead::PolygonArm`**: a projected schedule direction's
//!   in-plane fraction levered by the loop's reach from `q` (skip
//!   gate, see above) — the loop's own extent is half of it.
//! - **`LoopRead::PolygonSide`**: signed offset of an edge endpoint from
//!   the ray line — anything but definitely off it ⇒ grazing ⇒ next ray.
//! - **`LoopRead::PolygonAdvance`**: the crossing's advance along the
//!   ray — anything but definitely positive or negative would put a
//!   crossing at `q` itself (contradicting the boundary pre-pass) ⇒
//!   next ray.
//!
//! Both are facts about one ray, never about `q`: an in-band reading on
//! either sets the ray aside, and is the walk's refusal only if no ray
//! decides.
//!
//! [`point_in_loop`] reads the polygon rows only for a loop of lines; on a
//! loop bearing any other edge, its walk and the one boundary reading
//! of an edge on its carrier ([`LoopEdge::contact`]) carry their own
//! rows, each caller naming them through a [`BoundaryRows`] value
//! (the walk's are `WALK_ROWS`; `contain`'s pre-pass passes
//! `bool_contact_*` names):
//!
//! - **`point_in_arc_loop_{segment,boundary,side,advance}`**: the four
//!   rows above, over the loop's STRAIGHT edges.
//! - **`LoopRead::ArcArm`**: the schedule gate, with the curved
//!   edges' covers' reach in the extent.
//! - **`point_in_arc_loop_spiric_{end,clear,on,leaf}`**: the boundary
//!   reading of a spiric edge ([`PiecedArc::contact`] on a
//!   [`SpiricArc`]) — the distance to an end, a piece's ball's clearance
//!   from the point, the distance to a point of the arc, and a piece's
//!   own radius, or a multiple of it, which ends the halving
//!   (`rows::ArcRows`).
//! - **`point_in_arc_loop_spline_{end,clear,on,leaf}`**: the boundary
//!   reading of a spline edge ([`PiecedArc::contact`] on a
//!   [`SplineArc`]) — the distance to an end, a piece's control ball's
//!   clearance from the point, the distance to the piece's start point,
//!   and the control ball's own radius, or a multiple of it, which ends
//!   the halving (`rows::ArcRows`).
//! - **`point_in_arc_loop_spline_{side,turn,advance}`**: a ray's
//!   crossing of a spline piece ([`PiecedCrossing::crossings`]) — a control
//!   point's offset from the ray line, a step of those offsets along the
//!   control polygon, and a control point's advance along the ray —
//!   where anything undecided halves the piece, and a piece still
//!   unsettled at the depth grazes the ray.
//! - **`LoopRead::ConicWound`**: whether a conic arc is wound definitely
//!   past a period, which is no edge. Anything else is an arc, a whole turn
//!   included (its two ends coincide). It is answered by the arc's gap to a
//!   full period, `(τ − w)` metered (`LoopRead::ConicSpan`), which is on no
//!   record ([`ConicArc::read`]).
//! - **A boundary point against a conic arc** ([`ConicArc::hit`]) is
//!   read by the two readings at the point's foot on the carrier:
//!   `geom`'s on-carrier reading (`geom::CarrierRead::Gap`, and off only on the
//!   lower bound `geom::CarrierRead::Clear`, the ellipse's Hessian-bounded
//!   root, the two straddling on `geom::CarrierRead::Straddle`), and the span's
//!   reading of its ends (`geom_brep::SpanRead`'s end rows).
//! - **A ray's crossing of a conic or a spiric arc** ([`arc_crossings`])
//!   is a co-surface pair's (C5): the arc across the ray's square plane
//!   through `geom_brep`'s co-surface arm (a spiric's through the
//!   spiric × plane door), on the curve × face pose's and
//!   crossing's rows (`curve_face_pose_*`, `curve_face_cross_*`, the
//!   root's place on the arc's span included),
//!   then **`LoopRead::ConicAdvance`**, the root's distance
//!   along the ray in metres; an arc parallel to the ray's square plane
//!   (only on the projected read) is the pose's offset. A `Zero` grazes
//!   the ray and an in-band margin sets it aside.
//!
//! **`LoopRead::ConicStraddle`** classifies nothing: it names an
//! ellipse's two decided bounds on its span's overlap straddling the
//! whole band ([`geom_core::k_stats::straddle`]).

pub(crate) use crate::rows::BoundaryRows;
use geom::cover::{Cover, Site};
use geom_brep::ExtentBall;
use geom_brep::recourse::{LeverOnly, RefusedArm, RefusedSide, SizedDecision, SizedPass};
use geom_core::k_stats::{self, Answered, AttemptEnd};
use geom_core::ladder::{IdentityLadder, read_identity};
use geom_core::period::{Exact, Extent, Turn, TurnRow, TurnRows, TurnUndecided};
use geom_core::{
    Band, Decide, Indeterminate, Interval, Lever, Margin, MarginDiag, Point3, Sign, Vec3,
};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, LoopKey};
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::live::{AreaCycle, NoArea};
use crate::pieced_arc::{ArcHit, ArcRefusal, PiecedArc, PiecedCrossing};
use crate::ray_walk::{self, ParityRows, RayFault, SegmentRows};
use crate::read_as::{AsStored, AsValue, ReadAs};
use crate::spiric_arc::SpiricArc;
use crate::spiric_oval::SpiricOval;
use crate::spline_arc::SplineArc;
use crate::stands::Strict;
use crate::validate::decide;

geom_core::decisions! {
    /// Where a point lies against a planar loop.
    pub enum LoopRead {
        /// A loop and the point asked of it lie in one plane, asked of every
        /// datum together.
        InPlane,
        /// A point is on a polygon, asked of every edge together.
        OnPolygon,
        /// The ray has a direction to be cast along.
        PolygonArm,
        /// Which side of the loop a point off its boundary lies on,
        /// whichever ray read it.
        PolygonRead,
        /// The same, of a loop with curved edges.
        ArcRead,
        /// The loop's vertices lie on its plane.
        Plane,
        /// The point is on the loop's plane.
        Query,
        /// A side has a length.
        PolygonSegment,
        /// The point is on a side.
        PolygonBoundary,
        /// Which side of the ray a vertex is on.
        PolygonSide,
        /// A side's crossing is ahead along the ray.
        PolygonAdvance,
        /// The ray has a direction to be cast along, in a loop with
        /// curved edges.
        ArcArm,
        /// A conic edge's crossing is ahead along the ray.
        ConicAdvance,
        /// A straight edge has a length.
        Segment,
        /// The point is on a straight edge.
        Boundary,
        /// Which side of the ray a vertex is on, in a loop with
        /// curved edges.
        Side,
        /// A straight edge's crossing is ahead along the ray.
        Advance,
        /// A conic edge's span holds the point.
        ConicSpan,
        /// A conic span's two readings disagree.
        ConicStraddle,
        /// A conic edge winds past a whole turn.
        ConicWound,
        /// Which side of the ray a spline piece is on.
        SplineSide,
        /// A spline piece crosses the ray once.
        SplineTurn,
        /// A spline piece's crossing is ahead along the ray.
        SplineAdvance,
        /// The point is an end of a spiric edge.
        SpiricEnd,
        /// The point is clear of a piece of a spiric edge.
        SpiricClear,
        /// The point is on a spiric edge.
        SpiricOn,
        /// A piece of a spiric edge is a point within the band.
        SpiricLeaf,
        /// The point is an end of a spline edge.
        SplineEnd,
        /// The point is clear of a piece of a spline edge.
        SplineClear,
        /// The point is on a spline edge.
        SplineOn,
        /// A piece of a spline edge is a point within the band.
        SplineLeaf,
    }
}

/// This consumer's K rows for the shared walk, and the greppable
/// roster entry for all four (see [`ParityRows`]). The 3-D loop's
/// `LoopRead::PolygonArm` row is not among them: it gates the *frame*
/// construction below, which is this consumer's own, and is written
/// at its own `decide` call.
const ROWS: ParityRows<LoopRead> = crate::rows::POINT_IN_LOOP;

/// The trilean answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopContainment {
    /// Strictly inside the loop's plane region.
    In,
    /// Strictly outside.
    Out,
    /// On the loop's boundary (within the band) — the caller decides
    /// what that means (ring re-homing treats it as ill-conditioned).
    OnBoundary,
}

/// **The question the planar loop walk escalated on** (D4 ¶1 (i)): the
/// closed type [`PointInLoopError::Escalated`] carries, so its ending is an
/// exhaustive match over the decision rather than a lookup by predicate
/// name ([`Self::ending`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopDecision {
    /// Whether the point stands on the loop's boundary — a vertex, an
    /// edge, an arc or an arc's end — or clear of it. Its margins are
    /// lengths: the point's distance from each, and a straight edge's own
    /// length where the edge is short enough to read as a point. Every
    /// definite reading answers.
    Boundary,
    /// Where one ray of the walk's fixed schedule meets the boundary: a
    /// corner's offset from the ray's line, a crossing's advance along
    /// it, how far the ray's direction lies in the loop's plane. The
    /// point is already clear of the boundary here; the margin is a fact
    /// about the kernel's choice of ray, not a size the user chose.
    Ray,
    /// Whether an arc stays short of a full turn: its gap to one. On an
    /// elliptic edge a gap of zero is a whole ellipse, which passes, and
    /// the walk escalates only on an arc over-wound by less than the band,
    /// or on its two bounds straddling the band; on a scaffold conic a
    /// positive gap passes.
    ArcSpan,
    /// Whether the loop and the point lie in the plane the caller handed
    /// [`point_in_loop`] (its preconditions, certified): a residual, which
    /// passes only at zero.
    Plane,
}

impl LoopDecision {
    /// Every decision, for the rows that sample them.
    pub const ALL: [Self; 4] = [Self::Boundary, Self::Ray, Self::ArcSpan, Self::Plane];

    /// What the decision decides, as a clause.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Boundary => "whether a point lies on the loop's boundary or clear of it",
            Self::Ray => "where a test ray from a point meets the loop's boundary",
            Self::ArcSpan => "whether an arc of the loop stays short of a full turn",
            Self::Plane => "whether a point and the face lie in one plane",
        }
    }

    /// The decision's geometry lever, after "Recourse: " — the one source
    /// every rendering of it reads.
    #[must_use]
    pub const fn lever(self) -> &'static str {
        match self {
            Self::Boundary => "move the point exactly onto the boundary or clearly off it",
            Self::Ray => "nudge the point so no boundary corner lines up with it",
            // The edge interval's winding decision's own lever: one arc
            // short of a full turn, whichever reader asks.
            Self::ArcSpan => geom_brep::recourse::SpanDecision::Winding.lever(),
            Self::Plane => geom_core::move_lever!("so the face is flat and the point lies on it"),
        }
    }

    /// The one ending an escalation of this decision carries, read at
    /// `reading` (D4 ¶1 (i)), from the shared table: the point's place is
    /// a size the user may intend, and every definite reading of it
    /// answers; an arc's gap to a full turn passes at zero and above; a
    /// ray's margin is no size the user chose, and the plane is a
    /// residual, so each ends in its lever alone.
    #[must_use]
    pub fn ending(
        self,
        escalation: Escalation,
        diag: &Indeterminate,
        reading: impl Into<geom_brep::recourse::ReadAt>,
    ) -> String {
        self.end(escalation.arm(diag)).render(reading)
    }

    /// [`Self::ending`]'s [`geom_brep::recourse::End`], which a reader at
    /// rest stands the refusal by too.
    #[must_use]
    pub fn end(self, arm: RefusedArm<'_>) -> geom_brep::recourse::End<'_> {
        use geom_brep::recourse::End;
        let sized = |size, passes| placement_sized(self.lever(), size, passes);
        match self {
            Self::Boundary => End::Sized(sized("distance", SizedPass::AnySign), arm),
            Self::ArcSpan => End::Sized(sized("arc", SizedPass::NonNegative), arm),
            Self::Ray | Self::Plane => End::Lever(
                LeverOnly {
                    lever: self.lever(),
                },
                arm,
            ),
        }
    }
}

/// A placement decision on a size the user may intend, read over stored
/// geometry by its lever: the one shape every sized placement decision
/// (the walk's and contfp's) takes.
pub(crate) const fn placement_sized(
    lever: &'static str,
    size: &'static str,
    passes: SizedPass,
) -> SizedDecision {
    SizedDecision {
        lever,
        size,
        passes,
        side: RefusedSide::Lever,
        no_size: None,
    }
}

/// **How an escalation's refused reading stands**, as the site that
/// raised it knows it: the one thing the carried [`Indeterminate`] cannot
/// say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escalation {
    /// The carried margin is the reading: in the band, or unreadable.
    Margin,
    /// Two sound bounds on the one quantity straddle the band, so no
    /// verdict of either states the reading; the carried diagnostic is
    /// their enclosure, under the site's straddle row.
    Straddle,
}

impl Escalation {
    /// The refused arm the shared table reads this escalation as.
    #[must_use]
    pub fn arm(self, diag: &Indeterminate) -> RefusedArm<'_> {
        match self {
            Self::Margin => RefusedArm::Undecided(diag),
            Self::Straddle => RefusedArm::Straddle,
        }
    }
}

/// An escalation a boundary reading raises, and how its reading stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReadEscalation {
    /// How the reading stands.
    pub(crate) escalation: Escalation,
    /// The diagnostic (named predicate inside).
    pub(crate) diag: Indeterminate,
}

impl From<Indeterminate> for ReadEscalation {
    fn from(diag: Indeterminate) -> Self {
        Self {
            escalation: Escalation::Margin,
            diag,
        }
    }
}

/// Typed failure of [`point_in_loop`].
#[derive(Clone, Debug, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(PointInLoopErrorKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum PointInLoopError {
    /// A predicate escalated.
    Escalated {
        /// The loop being tested.
        r#loop: LoopKey,
        /// The question it escalated on.
        decision: LoopDecision,
        /// How its refused reading stands.
        escalation: Escalation,
        /// The escalation diagnostics (named predicate inside).
        diag: Indeterminate,
    },
    /// No schedule ray settled — each grazed or gave nothing to read
    /// ([`crate::ray_walk::NoRaySettled`]; profile's
    /// `RayCastingExhausted`).
    RayExhausted {
        /// The loop being tested.
        r#loop: LoopKey,
    },
    /// The loop is not a walkable cycle of resolvable geometry
    /// ([`carrier_loop`]).
    CorruptLoop {
        /// The loop.
        r#loop: LoopKey,
    },
    /// The loop has no extent, so bounds no region to place a point in:
    /// it is one point (a lone vertex, or placeholders alone), or holds a
    /// self-loop whose curve has not arrived. Tier 1 admits it; tier 2
    /// refuses it at rest
    /// ([`ScaffoldingEmptyLoop`](crate::ValidationError::ScaffoldingEmptyLoop),
    /// [`NoCarrierAtRest`](crate::ValidationError::NoCarrierAtRest)).
    /// Its standing is the crate's one lone-loop standing
    /// (`live::LONE_LOOP_REFUSAL`).
    LoneLoop {
        /// The loop.
        r#loop: LoopKey,
    },
    /// The walk could not decide: a ray definitely met an edge it could
    /// not cross, and no ray settled.
    Uncrossable(Uncrossable),
    /// A precondition of [`point_in_loop`] does not hold: the walk was
    /// handed a plane the loop or the point does not lie in.
    OffPlane(OffPlane),
}

impl ray_walk::AttemptRefusal for PointInLoopError {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        ray_walk::ending_of(self.refusal())
    }
}

impl PointInLoopError {
    /// What this refusal is to a ladder over several points
    /// ([`geom_core::ladder::Refusal`]): an escalation by its margin, a
    /// schedule no ray settled in band, an edge no ray crosses or a
    /// lone-vertex loop a limit, and a loop that does not walk or a point off its plane a refusal
    /// of the whole query ([`geom_core::ladder::Aborts`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`], for a refusal of the whole query.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated { diag, .. } => Ok(Refusal::Margin(*diag)),
            Self::RayExhausted { .. } => Ok(Refusal::InBand),
            Self::Uncrossable(_) => Ok(Refusal::Limit),
            Self::LoneLoop { .. } => Ok(crate::live::LONE_LOOP_REFUSAL),
            Self::CorruptLoop { .. } | Self::OffPlane(_) => Err(Aborts),
        }
    }
}

/// **Which of [`point_in_loop`]'s preconditions failed**, for `loop`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffPlane {
    /// The loop being tested.
    pub r#loop: LoopKey,
    /// What lies off the plane.
    pub cause: OffPlaneCause,
}

/// What lies off the plane [`point_in_loop`] was handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffPlaneCause {
    /// The loop does not lie in the plane through its first vertex with
    /// that normal — it is not planar, or the normal is not its plane's.
    /// `edge` is the first, in cycle order, with a vertex or carrier off
    /// the plane.
    Loop {
        /// That edge.
        edge: EdgeKey,
    },
    /// The query point does not lie in the loop's plane.
    Query,
}

impl core::fmt::Display for OffPlane {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.cause {
            OffPlaneCause::Loop { .. } => write!(
                f,
                "the loop does not lie in the plane given for it: it is not planar, or the \
                 normal is not its plane's"
            ),
            OffPlaneCause::Query => write!(f, "the point does not lie in the loop's plane"),
        }
    }
}

/// **Where the arc-aware walk could not read an edge**: `edge`, a spiric
/// or spline edge of `loop`, is crossed piece by piece, and its boundary
/// reading ran out of depth or pieces before placing the point. (A piece
/// meeting a ray that the halving's depth settles neither way grazes
/// that ray instead.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Uncrossable {
    /// The loop the walk could not read.
    pub r#loop: LoopKey,
    /// The first edge, in loop order, whose reading ran out.
    pub edge: EdgeKey,
    /// That edge's carrier.
    pub carrier: UncrossableCarrier,
}

/// The carrier of an edge the in-plane walk could not cross.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UncrossableCarrier {
    /// A plane's section of a torus.
    Spiric,
    /// A NURBS curve.
    Spline,
}

impl UncrossableCarrier {
    /// The carrier in a user's words.
    pub fn word(self) -> &'static str {
        match self {
            Self::Spiric => "torus-section",
            Self::Spline => "spline",
        }
    }
}

impl core::fmt::Display for Uncrossable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the test could not place the point against a {} edge of the outline: \
             cutting the edge into pieces ran out before the point was clear of every one",
            self.carrier.word()
        )
    }
}

impl PointInLoopError {
    /// This refusal as a consumer's own: `doing` names the walk's use
    /// ("re-homing a hole loop"), `subject` the question it answers
    /// ("which piece holds a hole loop"), and `recourse` the consumer's
    /// lever for a loop off the plane it was handed. One rendering for
    /// every consumer, so the endings cannot drift:
    ///
    /// - an escalation ends in its decision's lever;
    /// - an exhausted ray schedule names the walk's own levers;
    /// - an uncrossable spiric or spline edge is a limit of the walk, which
    ///   no move of the geometry lifts: `NOT_YET_ENDING`;
    /// - a loop the walk cannot walk is a torn body: `KERNEL_DEFECT_ENDING`;
    /// - a loop or point off the plane is the consumer's geometry, so
    ///   `recourse`.
    pub(crate) fn render_as(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        doing: &str,
        subject: &str,
        recourse: &str,
    ) -> core::fmt::Result {
        match self {
            Self::Escalated {
                decision,
                escalation,
                diag,
                ..
            } => write!(
                f,
                "{doing}: {}",
                diag.undecided(
                    decision.subject(),
                    crate::contain::ContainDecision::Loop(*decision)
                        .lever_ending(*escalation, diag),
                )
            ),
            Self::RayExhausted { .. } => write!(
                f,
                "{subject}{}: {}",
                geom_core::undecided!(),
                ray_walk::NoRaySettled
            ),
            Self::Uncrossable(u) => write!(
                f,
                "{subject} cannot be read: {u}. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::CorruptLoop { .. } => write!(
                f,
                "{subject} cannot be read: {NOT_WALKABLE}. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
            Self::LoneLoop { .. } => write!(
                f,
                "{subject} cannot be read: {NO_EXTENT}. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            Self::OffPlane(o) => write!(f, "{subject} cannot be read: {o}. Recourse: {recourse}"),
        }
    }
}

/// What a loop that does not walk is, in words.
const NOT_WALKABLE: &str = "the loop is not walkable";
/// What a loop with no extent is, in words.
const NO_EXTENT: &str = "the loop is a single point or not drawn yet, so it bounds no region";

impl PointInLoopError {
    /// This refusal's payload with its loop said in words, as a loop of
    /// `whose` ("one of its faces"), for a sentence a user reads: what
    /// its `Display` says, without the arena keys.
    ///
    /// # Errors
    ///
    /// The formatter's.
    pub fn write_unnamed(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
        whose: &str,
    ) -> core::fmt::Result {
        match self {
            Self::RayExhausted { .. } => write!(
                f,
                geom_core::undecided!("whether the point lies in a loop of {}", payload),
                whose,
                ray_walk::NoRaySettled
            ),
            Self::Uncrossable(u) => write!(
                f,
                geom_core::undecided!("whether the point lies in a loop of {}", payload),
                whose, u
            ),
            Self::CorruptLoop { .. } => write!(f, "a loop of {whose}: {NOT_WALKABLE}"),
            Self::LoneLoop { .. } => write!(f, "a loop of {whose}: {NO_EXTENT}"),
            Self::Escalated { .. } | Self::OffPlane(_) => self.write(f, at),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Escalated {
                decision,
                escalation,
                diag,
                ..
            } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    decision.subject(),
                    at.map(|at| decision.ending(*escalation, diag, at)),
                )
            ),
            Self::RayExhausted { r#loop } => write!(
                f,
                geom_core::undecided!("whether a point lies in loop {}", payload),
                r#loop,
                ray_walk::NoRaySettled
            ),
            Self::CorruptLoop { r#loop } => {
                write!(f, "loop {loop} is not walkable")
            }
            Self::LoneLoop { r#loop } => {
                write!(
                    f,
                    "loop {loop} is a single point or not drawn yet, so it bounds no region"
                )
            }
            Self::Uncrossable(u) => write!(
                f,
                geom_core::undecided!("whether a point lies in loop {} at edge {}", payload),
                u.r#loop, u.edge, u
            ),
            Self::OffPlane(o) => write!(f, "{o}"),
        }
    }
}

geom_brep::ended_by_write!(PointInLoopError);

impl std::error::Error for PointInLoopError {}

impl PointInLoopError {
    /// An escalation of `decision` on `loop`, for a `map_err`.
    fn on(r#loop: LoopKey, decision: LoopDecision) -> impl Fn(ReadEscalation) -> Self + Copy {
        move |ReadEscalation { escalation, diag }| Self::Escalated {
            r#loop,
            decision,
            escalation,
            diag,
        }
    }

    /// An escalation of `decision` on `loop` on an in-band or
    /// unreadable margin, for a `map_err`.
    fn on_margin(r#loop: LoopKey, decision: LoopDecision) -> impl Fn(Indeterminate) -> Self + Copy {
        move |diag| Self::on(r#loop, decision)(diag.into())
    }
}

/// The fixed schedule of space directions (module docs). 16 entries:
/// three axes plus oblique members of dyadic components — for any unit
/// plane normal, most members project to a definitely-nonzero in-plane
/// direction (an all-graze outcome is the typed exhaustion error).
///
/// **The one table**, and no consumer owns it: this module's in-plane
/// ray parity (which projects each triple into the loop plane and
/// skips the near-parallel members), [`crate::solid_contain`]'s containment sweep (which
/// normalizes the raw triple), and [`crate::sphere_region`]'s
/// ray directions. They do not
/// sweep the same directions. What each needs is only that its own
/// schedule is a `const` in a fixed order every run, which holds per
/// site — so a single definition buys the absence of drift between
/// copies, not determinism, which was never at risk.
///
/// **Editing an entry is not free, and what catches you is
/// incidental.** `tests/review_m3_pr3_pil.rs` hand-copies the fifteen
/// non-degenerate `+z` in-plane projections of this table (values), a side
/// effect of testing something else.
///
/// `pub(crate)` is the minimum visibility that reaches `boolean`, a
/// sibling of `splitting` rather than a descendant. `chart_region`'s
/// `SCHEDULE_2D` is a different table by dimension, not a fourth
/// reader of this one.
pub(crate) const SCHEDULE: [Vec3<f64>; 16] = [
    Vec3::new(1.0, 0.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    Vec3::new(0.0, 0.0, 1.0),
    Vec3::new(0.5, 0.25, 1.0),
    Vec3::new(1.0, 0.5, 0.25),
    Vec3::new(0.25, 1.0, 0.5),
    Vec3::new(-0.5, 1.0, 0.125),
    Vec3::new(0.125, -0.5, 1.0),
    Vec3::new(1.0, 0.125, -0.5),
    Vec3::new(0.75, -1.0, 0.375),
    Vec3::new(0.375, 0.75, -1.0),
    Vec3::new(-1.0, 0.375, 0.75),
    Vec3::new(0.625, 0.9375, 0.3125),
    Vec3::new(0.3125, -0.625, 0.9375),
    Vec3::new(0.9375, 0.3125, -0.625),
    Vec3::new(-0.75, -0.25, 1.0),
];

/// The ray walk of the polygon through `points`, the vertices of `r#loop`,
/// for a point a boundary pass has placed off its edges: `In` or `Out`,
/// whichever way the unit plane normal `normal` points. The polygon is the
/// loop's region only where every edge is straight.
pub(crate) fn polygon_walk<T: Decide>(
    r#loop: LoopKey,
    points: &[Point3<T>],
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<LoopContainment, PointInLoopError> {
    polygon_walk_among(r#loop, points, |_| true, normal, q, band)
}

/// [`polygon_walk`] over the polygon's edges `i → i + 1` for which `counted(i)`
/// holds, the others left out of the count: edges that `q` lies on, which it is
/// then beside, on the side that the walk's ray leaves to.
fn polygon_walk_among<T: Decide>(
    r#loop: LoopKey,
    points: &[Point3<T>],
    counted: impl Fn(usize) -> bool,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<LoopContainment, PointInLoopError> {
    let escalate = PointInLoopError::on_margin(r#loop, LoopDecision::Ray);
    // The loop's own reach from q (evaluation-lane fold): the lever
    // arm for the probe-direction gate below. A degenerate loop
    // collapsed onto q gives a zero arm, every schedule member skips,
    // and the walk ends in the typed `RayExhausted` — fail-loud.
    let extent = points
        .iter()
        .fold(ExtentBall::point(q).lever(), |extent, &p| {
            extent.max(ExtentBall::point(p).lever_from(q))
        });
    let side = walk_schedule(
        r#loop,
        normal,
        extent,
        (LoopRead::PolygonRead, LoopRead::PolygonArm),
        band,
        |d, side_axis| {
            RayFault::of(
                ray_walk::ray_crossings(points, q, d, side_axis, &ROWS, band, &counted)
                    .map(|crossed| crossed.map(|n| !n.is_multiple_of(2))),
                escalate,
            )
        },
    )?;
    Ok(match side {
        Strict::In => LoopContainment::In,
        Strict::Out => LoopContainment::Out,
    })
}

/// **How the runs of the polygon through `points` lie at `q`, a point of a ray from
/// `from`**, in their plane of unit normal `normal`: how many of them run along the ray
/// there, and whether the side of the ray that a walk's ray leaves to is in the
/// polygon. With an even number along it, both sides are alike. For the runs
/// of `r#loop` that a caller leaves some out of.
///
/// `None` where a corner of the polygon stands on the ray past `from` and not past
/// `q`: what runs along the ray at `q` is then not what does where it leaves
/// `from`.
///
/// # Errors
///
/// As [`polygon_walk`], and an escalation where a corner or a run is in band of `q`
/// or of the way to it.
pub(crate) fn sides_of_a_point_among<T: Decide>(
    r#loop: LoopKey,
    points: &[Point3<T>],
    (from, q): (Point3<T>, Point3<T>),
    normal: Vec3<T>,
    band: Band,
) -> Result<Option<(usize, bool)>, PointInLoopError> {
    let escalate = PointInLoopError::on_margin(r#loop, LoopDecision::Boundary);
    let rows = ROWS.segment_rows();
    let on = |a: Point3<T>, b: Point3<T>, p: Point3<T>| {
        ray_walk::on_segment(a, b, p, &rows, band).map_err(escalate)
    };
    for &corner in points {
        if on(from, q, corner)? && !on(from, from, corner)? {
            return Ok(None);
        }
    }
    // No corner is at `q`, so a run that holds it runs on past it both ways, and a
    // run of a face's loop crosses no other: it runs along the ray.
    let n = points.len();
    let mut along = vec![false; n];
    for (i, run) in along.iter_mut().enumerate() {
        *run = on(points[i], points[(i + 1) % n], q)?;
    }
    let count = along.iter().filter(|&&run| run).count();
    let side = polygon_walk_among(r#loop, points, |i| !along[i], normal, q, band)?;
    Ok(Some((count, side == LoopContainment::In)))
}

/// **Ray parity over the fixed schedule, in a loop's plane** — the
/// frame both walks here share, driven by [`ray_walk::walk`]: each
/// schedule member projected into the plane, gated on the in-plane
/// displacement it commands at the loop's own `extent` (`arm_row`), and
/// handed to `ray` as the in-plane frame `(d, n̂ × d)`. A near-parallel
/// member casts no ray, and an in-band arm is a reading about that
/// member, not about `q`.
fn walk_schedule<N: geom_core::decision::Names, T: Decide>(
    r#loop: LoopKey,
    normal: Vec3<T>,
    extent: Lever<T>,
    (question, arm_row): (N, N),
    band: Band,
    mut ray: impl FnMut(Vec3<T>, Vec3<T>) -> Result<bool, RayFault<PointInLoopError>>,
) -> Result<Strict, PointInLoopError> {
    ray_walk::walk(
        question,
        &SCHEDULE,
        |r| {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table
            //   held as f64): a fixed ray direction of the schedule
            let r = r.map(T::from_f64);
            let d_raw = r - normal * normal.dot(r);
            // sin(schedule member, plane NORMAL) × loop extent: the
            // SCHEDULE triples are bare numbers, so the honest margin is
            // the in-plane displacement the probe direction commands at
            // the loop's own scale.
            let arm = Margin::levered(d_raw.norm() / r.norm(), extent);
            match decide(arm_row, arm, band) {
                Ok(Sign::Positive) => {}
                // Within the band of the normal: no ray in the plane.
                Ok(_) => return Err(RayFault::Unread),
                Err(diag) => {
                    return Err(RayFault::InBand(PointInLoopError::on_margin(
                        r#loop,
                        LoopDecision::Ray,
                    )(N::erase(diag))));
                }
            }
            let d = d_raw.normalize();
            ray(d, normal.cross(d)).map(Strict::of_inside)
        },
        || PointInLoopError::RayExhausted { r#loop },
    )
}

/// The arc-bearing walk's K rows over a loop's STRAIGHT edges — the
/// boundary pre-pass and the straddle count, [`ParityRows`]' four —
/// kept apart from [`polygon_walk`]'s so the two walks'
/// populations stay separable. Its own rows, written at their `decide` calls:
/// `LoopRead::ArcArm` (the schedule gate), and the conic and spiric
/// arcs' `point_in_arc_loop_conic_{span,advance,in_plane}` beside the
/// curve × face pose's and crossing's (`curve_face_pose_*`,
/// `curve_face_cross_*`, [`arc_crossings`]).
const ARC_LOOP_ROWS: ParityRows<LoopRead> = crate::rows::ARC_LOOP;

pub(crate) use crate::rows::ConicRows;

/// [`point_in_loop`]'s rows for a loop's boundary.
const WALK_ROWS: BoundaryRows<LoopRead> = crate::rows::ARC_LOOP_WALK;

/// A conic arc of a planar loop — a circle or an ellipse — over
/// `θ ∈ [t0, t1]` of its carrier (for an ellipse `θ` is the eccentric
/// anomaly, the carrier's own parameter).
#[derive(Clone)]
pub(crate) struct ConicArc<T: geom_core::Real> {
    /// The carrier, a circle or an ellipse.
    carrier: geom::Curve3<T>,
    /// The arc's two end points, evaluated as certification evaluates
    /// them (`Curve3::eval`), so every reading of an end reads the point
    /// whose pin to its vertex was certified.
    ends: [Point3<T>; 2],
    /// The arc's parameter interval on its carrier ([`Self::carrier`]).
    span: (T, T),
}

/// Why a conic carrier gives no [`ConicArc`].
pub(crate) enum ConicArcError {
    /// The window winds definitely past a period: no edge at all.
    WoundPastPeriod,
    /// An ellipse's overlap past a period is neither definitely within
    /// the band nor definitely past it ([`ConicArc::of`]'s span rule): in
    /// band on the smaller lever, or its two levers' readings straddling
    /// the band.
    Escalated(ReadEscalation),
}

/// Where a point sits against one conic edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ConicHit {
    /// Definitely off the arc and clear of both its ends. Whether the
    /// point is on the conic beyond the arc is not said.
    Off,
    /// On the arc, definitely clear of both ends, by the margin that
    /// decided the point on the conic.
    On(MarginDiag),
    /// On the conic within the band of one of the arc's ends.
    End,
    /// Not placed: an ellipse's `Past` stands on the span walk
    /// ([`geom::Curve3::clear_of`]), which ran past its budget, or the
    /// carrier bounds no speed to walk by.
    Unsettled,
}

impl<T: Decide> ConicArc<T> {
    /// The arc a certified conic carrier spans over `(t0, t1)`, whose
    /// certified extent is `extent`; `None` for a carrier that is not a
    /// circle or an ellipse.
    ///
    /// **The span is read for "not over"**, through the turn rule
    /// ([`geom_core::period::Period::turn`]): exact on a circle, between the smaller
    /// semi-axis and the speed over the turn's defect on an ellipse.
    ///
    /// - **Wound past a period** — no edge at all — where the rule reads
    ///   [`Turn::Over`].
    /// - **An arc** wherever the rule settles `Short` or `Whole`, and
    ///   wherever the sup reads the headroom definitely positive
    ///   ([`TurnUndecided::not_over_at_sup`], the one home of that
    ///   admission): the edge is then short of a turn in its parameter. A
    ///   gap, of any length, is an arc like any other: the distance trim
    ///   reads a whole circle, a near-whole one and a short one alike —
    ///   on a whole turn its two ends coincide at the edge's one vertex —
    ///   so no gap is read as closed.
    /// - **Any other undecided reading** — a circle's in-band `Δ·r`, an
    ///   ellipse whose sup reads the headroom in the band or definitely
    ///   negative — escalates, on the rule's row ([`TurnUndecided`]).
    ///   Reading it as an arc could put a stretch of the edge on both
    ///   sides of its own trim, and a point ON it would read off the
    ///   edge. A certified edge read at its certification's band reaches
    ///   neither: check 2 settled its turn on these readings.
    pub(crate) fn of<N: geom_core::decision::Names>(
        carrier: &geom::Curve3<T>,
        turn: Option<&geom_brep::SpanTurn<T>>,
        rows: ConicRows<N>,
        band: Band,
    ) -> Result<Option<Self>, ConicArcError> {
        if !matches!(
            carrier,
            geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..)
        ) {
            return Ok(None);
        }
        let Some(turn) = turn else {
            unreachable!("a certified circle or ellipse carries its turn (check 2)")
        };
        Self::read(carrier, turn.params(), turn.extent(), rows, band)
    }

    /// [`Self::of`] over an interval and its extent. **One question of the
    /// reader door** ([`ConicRows::wound`]): whether the edge winds past a
    /// whole turn, Positive no edge and Zero an arc. An arc short of a turn,
    /// a whole one and one its sup alone reads short are one answer, so
    /// which of the rule's two readings gave it is on no record. An answer
    /// rests on neither reading left undecided: a sup read positive or zero
    /// leaves no member past a turn by the band, whatever the inf reads.
    fn read<N: geom_core::decision::Names>(
        carrier: &geom::Curve3<T>,
        span: (T, T),
        extent: Extent<T>,
        rows: ConicRows<N>,
        band: Band,
    ) -> Result<Option<Self>, ConicArcError> {
        // A conic arc, read in its carrier's own period.
        if carrier.conic().is_none() || carrier.period().is_none() {
            return Ok(None);
        }
        let readings = || {
            let turn = k_stats::step(
                "the sup rate's reading answers, whatever the inf rate's left undecided",
                || Self::turn(carrier, span.0, extent, rows, band),
                |turn| matches!(turn, Err(undecided) if undecided.not_over_at_sup()),
            );
            match turn {
                Ok(Turn::Over(_)) => Ok(Sign::Positive),
                Ok(Turn::Short(_) | Turn::Whole(_)) => Ok(Sign::Zero),
                Err(undecided) if undecided.not_over_at_sup() => Ok(Sign::Zero),
                Err(undecided) => Err(undecided),
            }
        };
        let read = k_stats::ask(
            rows.wound(),
            || readings().map(Answered::<Sign, ()>::bare),
            |undecided| AttemptEnd::Undecided(N::erase(undecided.diag)),
        );
        match read {
            Ok(Answered {
                answer: Sign::Positive,
                ..
            }) => Err(ConicArcError::WoundPastPeriod),
            Ok(_) => Ok(Some(Self {
                carrier: carrier.clone(),
                ends: [carrier.eval(span.0), carrier.eval(span.1)],
                span,
            })),
            Err(TurnUndecided { diag, on, .. }) => Err(ConicArcError::Escalated(ReadEscalation {
                escalation: match on {
                    TurnRow::Turn => Escalation::Margin,
                    TurnRow::Straddle => Escalation::Straddle,
                },
                diag: N::erase(diag),
            })),
        }
    }

    /// The span's turn by the turn rule, in the carrier's own period: the
    /// readings of [`Self::read`]'s question.
    fn turn<N: geom_core::decision::Names>(
        carrier: &geom::Curve3<T>,
        t0: T,
        extent: Extent<T>,
        rows: ConicRows<N>,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>> {
        let (Some(one_turn), Some(floor)) =
            (carrier.period(), geom::carrier_speed::speed_floor(carrier))
        else {
            unreachable!("a circle and an ellipse have a period and a speed floor")
        };
        // A circle's two levers are one, its radius. An ellipse's are
        // certification's: the inf and the sup of the speed over the
        // turn's defect itself ([`geom::carrier_speed::turn_defect_rate`]),
        // bounds on the
        // speed anywhere on it and tight as it shrinks, so a certified
        // window (its ends pinned within the band of its vertex) is never
        // read as over-wound.
        match carrier {
            geom::Curve3::Circle(_) => one_turn.turn(
                TurnRows::exact(rows.rows().turn()),
                extent,
                Exact::new(floor.get()),
                band,
            ),
            _ => {
                let rate = geom::carrier_speed::turn_defect_rate(carrier, t0, extent);
                one_turn.turn(rows.rows(), extent, rate, band)
            }
        }
    }

    /// The carrier read as a conic: the probes' placement.
    #[cfg(test)]
    fn conic(&self) -> &dyn geom::Conic<T> {
        self.carrier
            .conic()
            .unwrap_or_else(|| unreachable!("a conic arc's carrier is a circle or an ellipse"))
    }

    /// The carrier's point at parameter `t`: the probes' placement (the
    /// ends are [`Self::ends`]).
    #[cfg(test)]
    fn point(&self, t: T) -> Point3<T> {
        self.conic().point_at(t)
    }

    /// **Where `q` sits against this edge**: the arc's span read by
    /// [`geom_brep::curve_pair::Span::read`], the one composition of the
    /// carrier's reading at `q`'s foot ([`geom::Foot::on_carrier`], off
    /// only on a lower bound on its distance from the whole conic, the
    /// ellipse's Hessian-bounded root) with the span's reading of its ends
    /// ([`geom_brep::curve_pair::Span::place`]). A point off the arc is
    /// [`ConicHit::Off`]. Whether it lies on the arc's conic beyond the
    /// arc is another question, which no reader here asks. The ellipse's straddle stays a straddle, and a
    /// span walk that cannot certify its `Past` is
    /// [`ConicHit::Unsettled`].
    pub(crate) fn hit(&self, q: Point3<T>, band: Band) -> Result<ConicHit, ReadEscalation>
    where
        T: geom::StoresFoot,
    {
        use geom_brep::curve_pair::{Reading, Span};
        let span = Span::new(&self.carrier, self.span);
        let near = geom::mid_param(self.span.0, self.span.1);
        Ok(match span.read(q, near, band).map_err(|r| r.refused()) {
            Ok(Reading::Off) => ConicHit::Off,
            Ok(Reading::On { margin, .. }) => ConicHit::On(margin),
            Ok(Reading::End(_)) => ConicHit::End,
            Err(geom::CarrierRefusal::Escalated(
                geom::CarrierEscalation::Gap(diag) | geom::CarrierEscalation::InBand(diag),
            )) => {
                return Err(diag.into());
            }
            // The ellipse's two bounds on its distance, which no margin
            // says: a straddle, typed.
            Err(geom::CarrierRefusal::Escalated(geom::CarrierEscalation::Straddle(diag))) => {
                return Err(ReadEscalation {
                    escalation: Escalation::Straddle,
                    diag,
                });
            }
            // An ellipse's `Past` stands on the span walk, which can run
            // past its budget: not placed, typed.
            Err(geom::CarrierRefusal::Unwalked(geom::PieceWalkRefusal::Exhausted)) => {
                ConicHit::Unsettled
            }
            // The walk's speed bound is the carrier's greatest speed, at
            // least its speed floor, which certification decided positive
            // (`IntervalNotForward` refuses one that is not), and the
            // conic's lengths are finite (`geom`'s `conic` module): this
            // arc was built from that certificate.
            Err(geom::CarrierRefusal::Unwalked(geom::PieceWalkRefusal::Unbounded)) => {
                unreachable!("a certified conic bounds its speed (check 2's speed floor)")
            }
        })
    }
}

/// One boundary edge of a planar loop, on its own carrier.
pub(crate) enum LoopEdge<T: geom_core::Real> {
    /// A line, on the one it is read on through its two vertices
    /// ([`crate::straight_edge::course`]); or null scaffolding, a zero-length
    /// coincident copy, which has none.
    Straight(Option<geom_brep::StraightEdge<T>>),
    /// A circle or ellipse arc.
    Conic(ConicArc<T>),
    /// An arc of a spiric oval.
    Spiric(SpiricArc<T>),
    /// An arc of a spline.
    Spline(SplineArc<T>),
}

/// An [`EdgeContact`] that places the point off the edge: what a caller's
/// boundary pass hands [`carrier_loop_side`] for each edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OffEdge {
    /// [`EdgeContact::Off`].
    Off,
    /// [`EdgeContact::Unread`].
    Unread,
}

/// An [`EdgeContact`] that places the point on the edge or at one of its
/// ends: what stops a boundary pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OnEdge {
    /// [`EdgeContact::On`].
    On(MarginDiag),
    /// [`EdgeContact::End`].
    End,
}

impl EdgeContact {
    /// This reading split by whether it places the point off the edge:
    /// [`OffEdge`] is what a walk behind a boundary pass still needs of
    /// it, [`OnEdge`] what ends that pass.
    pub(crate) fn off(self) -> Result<OffEdge, OnEdge> {
        match self {
            Self::Off => Ok(OffEdge::Off),
            Self::Unread => Ok(OffEdge::Unread),
            Self::On(margin) => Err(OnEdge::On(margin)),
            Self::End => Err(OnEdge::End),
        }
    }
}

/// Where a point sits against one boundary edge — [`LoopEdge::contact`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EdgeContact {
    /// Definitely off the edge.
    Off,
    /// On the edge, clear of a conic's ends, by the margin that decided
    /// the point on it.
    On(MarginDiag),
    /// Within the band of one of a curved edge's two carrier ends.
    End,
    /// The reading could not place the point: a spiric's or a spline's
    /// whose pieces ran out of depth or budget, which the region walk
    /// refuses on ([`Uncrossable`]); or a conic's that did not settle,
    /// which it does not, since a conic's crossing count reads its own
    /// carrier.
    Unread,
}

/// **Whether `q` lies within the band of the straight edge between `ends`**,
/// read on the line [`geom_brep::line_through`] gives it: the margin that
/// put it there, or `None` off it.
fn on_straight_edge<N: geom_core::decision::Names, T: Decide>(
    read: Option<geom_brep::StraightEdge<T>>,
    ends: (Point3<T>, Point3<T>),
    q: Point3<T>,
    rows: &SegmentRows<N>,
    band: Band,
) -> Result<Option<geom_core::MarginDiag>, Indeterminate> {
    let distance = || {
        let read = read.unwrap_or_else(|| geom_brep::line_through(None, ends));
        read.line.distance_within(q, (T::zero(), read.length))
    };
    ray_walk::on_segment_margin(ends.0, ends.1, q, distance, rows, band)
}

impl<T: Decide> LoopEdge<T> {
    /// **The one boundary reading of an edge** `a → b`, shared by every
    /// point-in-loop door: a straight edge by the distance to its closed
    /// segment ([`ray_walk::on_segment_margin`]), a conic by
    /// [`ConicArc::hit`], a spiric or a spline by
    /// [`PiecedArc::contact`].
    pub(crate) fn contact<N: geom_core::decision::Names>(
        &self,
        (a, b): (Point3<T>, Point3<T>),
        q: Point3<T>,
        rows: BoundaryRows<N>,
        band: Band,
    ) -> Result<EdgeContact, ReadEscalation>
    where
        T: geom::StoresFoot,
    {
        Ok(match self {
            Self::Straight(read) => {
                let rows = rows.line().segment_rows();
                match on_straight_edge(*read, (a, b), q, &rows, band)? {
                    Some(on) => EdgeContact::On(on),
                    None => EdgeContact::Off,
                }
            }
            Self::Conic(k) => match k.hit(q, band)? {
                ConicHit::Off => EdgeContact::Off,
                ConicHit::On(on) => EdgeContact::On(on),
                ConicHit::End => EdgeContact::End,
                ConicHit::Unsettled => EdgeContact::Unread,
            },
            Self::Spiric(k) => pieced_contact(k.contact(q, rows.spiric(), band))?,
            Self::Spline(k) => pieced_contact(k.contact(q, rows.spline(), band))?,
        })
    }

    /// A curved edge's two carrier end points (at its start and end
    /// parameters).
    pub(crate) fn carrier_ends(&self) -> Option<[Point3<T>; 2]> {
        match self {
            Self::Conic(k) => Some(k.ends),
            Self::Spiric(k) => Some(k.ends()),
            Self::Spline(k) => Some(k.ends()),
            Self::Straight(_) => None,
        }
    }
}

/// A pieced arc's boundary reading as an edge's. A reading that ran out
/// cannot place the point, which the region walk refuses on.
fn pieced_contact(hit: Result<ArcHit, ArcRefusal>) -> Result<EdgeContact, ReadEscalation> {
    match hit {
        Ok(ArcHit::Off) => Ok(EdgeContact::Off),
        Ok(ArcHit::On(on)) => Ok(EdgeContact::On(on)),
        Ok(ArcHit::End) => Ok(EdgeContact::End),
        Err(ArcRefusal::Unsettled) => Ok(EdgeContact::Unread),
        Err(ArcRefusal::Escalated(diag)) => Err(diag.into()),
    }
}

/// A loop whose every edge [`LoopEdge::contact`] placed one point off,
/// with those readings in edge order: built only by
/// [`CarrierLoop::place_off`], so each edge has exactly one.
pub(crate) struct OffLoop<T: geom_core::Real> {
    lp: CarrierLoop<T>,
    off: Vec<OffEdge>,
}

/// The first edge [`CarrierLoop::place_off`] found the point on, and the
/// loop it read.
pub(crate) struct OnLoop<T: geom_core::Real> {
    /// The loop.
    pub(crate) lp: CarrierLoop<T>,
    /// The edge's index in `lp`.
    pub(crate) edge: usize,
    /// Where on it the point lies.
    pub(crate) on: OnEdge,
}

impl<T: Decide> CarrierLoop<T> {
    /// Whether every edge of the loop is straight, so that the polygon
    /// through its vertices is its region.
    fn straight(&self) -> bool {
        self.edges
            .iter()
            .all(|edge| matches!(edge, LoopEdge::Straight(_)))
    }

    /// **Whether `q` lies on the boundary of a loop that is
    /// [`Self::straight`]** ([`ray_walk::any_segment`]), each edge read on its
    /// own line ([`on_straight_edge`]).
    fn on_straight_boundary(&self, q: Point3<T>, band: Band) -> Result<bool, Indeterminate> {
        let n = self.verts.len();
        ray_walk::any_segment(LoopRead::OnPolygon, n, |i| {
            let LoopEdge::Straight(read) = self.edges[i] else {
                unreachable!("every edge is straight")
            };
            let ends = (self.verts[i], self.verts[(i + 1) % n]);
            on_straight_edge(read, ends, q, &ROWS.segment_rows(), band).map(|on| on.is_some())
        })
    }

    /// **The boundary pass**: [`LoopEdge::contact`] of `q` against each
    /// edge in turn, under `rows`, to the first that places it on the
    /// edge or at an end.
    ///
    /// Which edge holds `q` is the answer (its key is what the face door
    /// reports, `FaceContainment::OnEdge`), so an edge read in band may be
    /// the true holder and no later edge answers past it: the first
    /// escalation refuses.
    ///
    /// # Errors
    ///
    /// The first edge's escalation.
    pub(crate) fn place_off<N: geom_core::decision::Names>(
        self,
        q: Point3<T>,
        rows: BoundaryRows<N>,
        band: Band,
    ) -> Result<Result<OffLoop<T>, OnLoop<T>>, ReadEscalation>
    where
        T: geom::StoresFoot,
    {
        let n = self.verts.len();
        let mut off = Vec::with_capacity(n);
        let mut hit = None;
        for (i, edge) in self.edges.iter().enumerate() {
            // question-mark: which — place_off names which edge holds the point (ruled, PR 6553).
            match edge
                .contact((self.verts[i], self.verts[(i + 1) % n]), q, rows, band)?
                .off()
            {
                Ok(reading) => off.push(reading),
                Err(on) => {
                    hit = Some((i, on));
                    break;
                }
            }
        }
        Ok(match hit {
            None => Ok(OffLoop { lp: self, off }),
            Some((edge, on)) => Err(OnLoop { lp: self, edge, on }),
        })
    }
}

/// A loop in cycle order: each vertex, and each edge (vertex `i` to
/// `i + 1`) with its key and on its own carrier.
pub(crate) struct CarrierLoop<T: geom_core::Real> {
    /// The surface record of the loop's face: what its edges are keyed by
    /// where the walk reads one against its ray ([`arc_crossings`]).
    face: SurfaceKey,
    /// The vertices' points.
    pub(crate) verts: Vec<Point3<T>>,
    /// The edges' keys.
    pub(crate) keys: Vec<EdgeKey>,
    /// The edges on their carriers.
    pub(crate) edges: Vec<LoopEdge<T>>,
    /// The covers of each edge's carrier arc ([`step_cover`]), which
    /// with `verts` hold the whole loop ([`extent_from`]).
    covers: Vec<Cover<T>>,
}

/// One step of a loop's cycle, read with no decision: its start
/// vertex's point, its edge, and the edge's certified curve (`None` for
/// null scaffolding, a zero-length chord its vertex holds).
struct LoopStep<'b, T: geom_core::Real> {
    point: Point3<T>,
    edge: EdgeKey,
    curve: Option<&'b geom_brep::EdgeCurve<T>>,
}

/// The steps of a loop's cycle from its half-edge `first`, which the
/// caller read out of the loop: every hop is a link, and a miss panics.
fn cycle_steps<T: Decide>(
    body: &Body<T>,
    first: crate::entity::HalfEdgeKey,
) -> Vec<LoopStep<'_, T>> {
    let mut steps = Vec::new();
    for he in body.loop_walk(first).closed("loop", first) {
        let h = proven(&body.half_edges, he, EntityId::HalfEdge);
        let edge = body.linked_edge(h.edge, EntityId::HalfEdge(he), "edge");
        // A null-scaffolding curve is a zero-length chord.
        steps.push(LoopStep {
            point: body.linked_vertex_point(h.start, EntityId::HalfEdge(he), "start"),
            edge: h.edge,
            curve: edge.certified(),
        });
    }
    steps
}

/// The cover of a step's edge (`boolean::crate::cover::edge_cover`): `None`
/// for null scaffolding, a zero-length chord its vertex holds.
///
/// # Errors
///
/// [`PointInLoopError::CorruptLoop`] for an edge with no cover: a
/// carrier whose own reading refuses (a spline net carrying poison, data
/// or a computed point that is not finite), or an end vertex that is not
/// a finite point.
fn step_cover<T: Decide>(
    body: &Body<T>,
    r#loop: LoopKey,
    step: &LoopStep<'_, T>,
) -> Result<Option<Cover<T>>, PointInLoopError> {
    step_cover_as::<AsStored, T>(body, r#loop, step)
}

/// [`step_cover`], read as `A` takes the body.
///
/// # Errors
///
/// As [`step_cover`].
fn step_cover_as<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    r#loop: LoopKey,
    step: &LoopStep<'_, T>,
) -> Result<Option<Cover<A::At>>, PointInLoopError> {
    // cover-reader: two-sided — each edge's cover folded into a ball about the point levers the point-in-loop crossing decisions, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner
    match crate::cover::edge_cover_as::<A, T>(body, step.edge) {
        Ok(cover) => Ok(Some(cover)),
        Err(crate::cover::EdgeUncovered::Scaffold) => Ok(None),
        Err(crate::cover::EdgeUncovered::Carrier(_) | crate::cover::EdgeUncovered::Ends) => {
            Err(PointInLoopError::CorruptLoop { r#loop })
        }
    }
}

/// The loop's vertices and its edges on their carriers, as `A` takes the
/// body, a conic's span read on `conic`, the only rows building the loop
/// reads.
///
/// # Errors
///
/// [`PointInLoopError::CorruptLoop`] for an edge with no cover, or a
/// conic wound past a period; [`PointInLoopError::Escalated`] for an
/// ellipse's span the band cannot place.
pub(crate) fn carrier_loop<A: ReadAs<T, At: Decide>, N: geom_core::decision::Names, T: Decide>(
    lp: AreaCycle<'_, T>,
    conic: ConicRows<N>,
    band: Band,
) -> Result<CarrierLoop<A::At>, PointInLoopError> {
    let (cycle, r#loop) = (lp.cycle_loop(), lp.key());
    let body = cycle.body();
    let corrupt = || PointInLoopError::CorruptLoop { r#loop };
    let face = body
        .linked_face(cycle.face(), EntityId::Loop(r#loop), "face")
        .record()
        .surface;
    let steps = cycle_steps(body, cycle.first());
    let mut verts = Vec::new();
    let mut keys = Vec::new();
    let mut edges = Vec::new();
    let mut covers = Vec::new();
    for step in &steps {
        verts.push(A::point(step.point));
        keys.push(step.edge);
        covers.extend(step_cover_as::<A, T>(body, r#loop, step)?);
        let Some(curve) = step.curve else {
            edges.push(LoopEdge::Straight(None));
            continue;
        };
        let (carrier, params) = (A::curve(curve.carrier()), A::span(curve.params()));
        let turn = curve.turn().copied().map(A::turn);
        match ConicArc::of(&carrier, turn.as_ref(), conic, band) {
            Ok(Some(k)) => edges.push(LoopEdge::Conic(k)),
            Ok(None) => edges.push(match *carrier {
                geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) => {
                    unreachable!("a circle or an ellipse is a conic arc above")
                }
                // A line, read through its two end vertices.
                geom::Curve3::Line(_) => {
                    LoopEdge::Straight(crate::straight_edge::course_as::<A, T>(body, step.edge))
                }
                geom::Curve3::Spiric { .. } => LoopEdge::Spiric(SpiricArc::new(
                    SpiricOval::of(&carrier).ok_or_else(corrupt)?,
                    params,
                )),
                // A certified edge's span is forward, between point
                // parameters.
                geom::Curve3::Nurbs(ref n) => {
                    LoopEdge::Spline(SplineArc::new(n, params).ok_or_else(corrupt)?)
                }
                // An edge is read on its clamped view, a spline.
                geom::Curve3::Periodic(_) => return Err(corrupt()),
            }),
            Err(ConicArcError::WoundPastPeriod) => return Err(corrupt()),
            Err(ConicArcError::Escalated(e)) => {
                return Err(PointInLoopError::on(r#loop, LoopDecision::ArcSpan)(e));
            }
        }
    }
    Ok(CarrierLoop {
        face,
        verts,
        keys,
        edges,
        covers,
    })
}

/// **A lower bound on the distance from `q` to the arc `span` of
/// `carrier`**, read on the carrier with no decision: its cover's nearest
/// distance over the span ([`geom::cover::Cover::nearest_from`]: a
/// line's segment, a conic's own arc and its annulus), and, where that is
/// a bound and not the arc's own distance
/// ([`geom_brep::extent::cover_is_exact`]: on an ellipse, a spiric and a
/// spline), the arc's pieces past it ([`ArcPieces`]). A segment's and a
/// circle arc's cover holds the arc alone, so no piece can clear what it
/// does not, and none is walked. `None` for a carrier with no cover over
/// the span. The one home, over every carrier, of the question "is this
/// edge clear of that point by more than a radius", which the boolean's
/// touch gate asks here and the clearance cell door asks through
/// [`held_arc_floor`].
pub(crate) fn arc_distance_floor<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    q: Point3<T>,
) -> Option<ArcFloor<'_, T>> {
    // The carrier's half of an edge's cover: the callers read carrier
    // spans, some with no edge record behind them, and read their ends
    // as vertices of their own.
    // cover-reader: refuses — the arc's cover's nearest distance is the floor the touch gate clears on: a looser cover lowers the floor and clears less, never a wrong clear
    let near = crate::cover::arc_cover(carrier, (t0, t1))
        .ok()?
        .nearest_from(&Site::Point(q));
    Some(arc_floor(carrier, (t0, t1), q, near))
}

/// **[`arc_distance_floor`] for an edge asked from many points**: the same
/// reading, off a cover that is kept ([`crate::cover::run_edge_nearest`]).
pub(crate) fn held_arc_floor(
    edge: &geom_brep::RunEdge<Interval>,
    q: Point3<Interval>,
) -> Option<ArcFloor<'_, Interval>> {
    let (carrier, &span) = edge.parts();
    // cover-reader: refuses — the arc's cover's nearest distance is the floor the cell door clears on: a looser cover lowers the floor and clears less, never a wrong clear
    let near = crate::cover::run_edge_nearest(edge, q)?;
    Some(arc_floor(carrier, span, q, near))
}

/// **How near a conic edge comes to `q`, from below, read as one piece**
/// ([`ArcPieces`]): its middle point's distance, less the most that any point
/// of the arc lies from there. `None` off a conic.
///
/// It is loose by about the arc's length, and saves time alone: a conic's
/// cover's distance ([`held_arc_floor`]) costs many times as much,
/// more than a near run from a straight piece does.
pub(crate) fn conic_floor(
    edge: &geom_brep::RunEdge<Interval>,
    q: Point3<Interval>,
) -> Option<Interval> {
    let (carrier, &span) = edge.parts();
    carrier.conic()?;
    let hi = geom::carrier_speed::speed_sup(carrier);
    let whole = carrier.point_walk(q, span, hi, |p| geom::PieceStep::Stop(p.gap - p.reach));
    whole.ok().flatten()
}

/// The floor whose cover's nearest distance is `near`.
fn arc_floor<T: Decide>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    q: Point3<T>,
    near: T,
) -> ArcFloor<'_, T> {
    let pieces =
        (!geom_brep::extent::cover_is_exact(carrier, geom_brep::extent::CoverRead::Distance))
            .then_some(ArcPieces { carrier, span, q });
    let reading = match carrier {
        geom::Curve3::Line(_) => FloorReading::Segment,
        geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) => FloorReading::Conic,
        geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
            FloorReading::Ball
        }
    };
    ArcFloor {
        reading,
        near,
        pieces,
    }
}

/// **A distance floor on an arc** ([`arc_distance_floor`]): its cover's
/// nearest distance, then the arc's pieces where the cover's is a bound.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcFloor<'c, T: geom_core::Real> {
    /// Which carrier's reading it is: its decisions count on a row of
    /// their own ([`Self::clears_as`]).
    reading: FloorReading,
    /// The cover's nearest distance.
    near: T,
    /// The arc, read piece by piece where `near` does not clear; `None`
    /// where `near` is the arc's own distance.
    pieces: Option<ArcPieces<'c, T>>,
}

/// **The carrier an [`ArcFloor`] was read on**, by the row its decisions
/// count on: a line's segment, a circle's or an ellipse's arc, or a
/// spiric's or a spline's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FloorReading {
    Segment,
    Conic,
    Ball,
}

impl<T: Decide> ArcFloor<'_, T> {
    /// Whether `clear` decides the floor clear: the cover's nearest
    /// distance, or else every piece of its arc's.
    pub(crate) fn clears(self, clear: impl Fn(T) -> bool) -> bool {
        self.reads_clear(clear) == Some(true)
    }

    /// [`Self::clears`], and where it does not whether the arc was read:
    /// `Some(false)` where `clear` stopped at the arc, and `None` where its
    /// pieces ran out of budget, those not reached being unread.
    pub(crate) fn reads_clear(self, clear: impl Fn(T) -> bool) -> Option<bool> {
        if clear(self.near) {
            return Some(true);
        }
        self.pieces
            .map_or(Some(false), |pieces| pieces.clear(clear))
    }

    /// [`Self::clears`], each decision on the row of `rows` its reading
    /// names, so the populations stay apart.
    pub(crate) fn clears_as(
        self,
        rows: crate::cell_region::FloorRows,
        clear: impl Fn(crate::cell_region::CellRegionRead, T) -> bool,
    ) -> bool {
        let row = match self.reading {
            FloorReading::Segment => rows.segment,
            FloorReading::Conic => rows.conic,
            FloorReading::Ball => rows.ball,
        };
        self.clears(|d| clear(row, d))
    }
}

/// **An arc read piece by piece against a point `q`.** A piece `(a, b)`
/// lies within [`geom_core::bisect::reach`] `ℓ` of its middle point `m`
/// at the carrier's speed bound ([`geom::carrier_speed::speed_range`]),
/// so `|q − m| − ℓ` is a floor on its distance from `q`. A piece whose
/// floor is not clear is halved; one whose middle point is not clear
/// answers that the arc is not, since no piece holding that point
/// clears. A walk that runs out of [`geom_core::bisect::PIECE_BUDGET`]
/// answers not clear too: the pieces it did not reach are unread, and an
/// arc may stay just past the ball for more pieces than the budget and
/// enter it further on (a near-round ellipse coaxial with the ball,
/// `a_grazing_arc_that_exhausts_the_walk_is_not_cleared`). That holds on
/// every carrier walked: an ellipse, a spiric and a spline.
#[derive(Clone, Copy, Debug)]
struct ArcPieces<'c, T: geom_core::Real> {
    carrier: &'c geom::Curve3<T>,
    span: (T, T),
    q: Point3<T>,
}

impl<T: Decide> ArcPieces<'_, T> {
    /// Whether `clear` decides every piece's floor clear on the
    /// carrier's point walk ([`geom::Curve3::point_walk`]), within the
    /// budget. Unlike [`geom::Curve3::clear_by`], which decides on its own
    /// logged row at the band and stops on a piece whose reach falls
    /// within it, this decides on the caller's lever and stops on the
    /// first middle point that lever does not clear. `None` where the
    /// budget ran out.
    fn clear(self, clear: impl Fn(T) -> bool) -> Option<bool> {
        self.walk(clear).ok().map(|stopped| stopped.is_none())
    }

    /// The walk [`Self::clear`] reads: `Ok(None)` where every piece
    /// settled, `Ok(Some(()))` at a middle point `clear` does not clear,
    /// `Err` where the budget ran out.
    fn walk(self, clear: impl Fn(T) -> bool) -> Result<Option<()>, geom_core::bisect::Exhausted> {
        let hi = geom::carrier_speed::speed_sup(self.carrier);
        self.carrier.point_walk(self.q, self.span, hi, |p| {
            if !clear(p.gap) {
                return geom::PieceStep::Stop(());
            }
            if clear(p.gap - p.reach) {
                return geom::PieceStep::Settled;
            }
            geom::PieceStep::Halve
        })
    }
}

/// The points and covers [`extent_from`] folds for `loop`, read with no
/// decision: every vertex, and each edge's [`step_cover`].
#[allow(clippy::type_complexity)] // two lists, each named at its reader
pub(crate) fn loop_hull<T: Decide>(
    lp: AreaCycle<'_, T>,
) -> Result<(Vec<Point3<T>>, Vec<Cover<T>>), PointInLoopError> {
    let (cycle, r#loop) = (lp.cycle_loop(), lp.key());
    let body = cycle.body();
    let steps = cycle_steps(body, cycle.first());
    let mut covers = Vec::new();
    for step in &steps {
        covers.extend(step_cover(body, r#loop, step)?);
    }
    Ok((steps.iter().map(|s| s.point).collect(), covers))
}

/// **The radius of a ball about `from` holding a loop**, given its
/// vertices and each edge's cover: `|v − from|`, and each cover's
/// farthest distance from `from`, folded by their maximum. A poisoned term
/// is refused rather than folded, so no lever built on the extent
/// carries it on.
///
/// # Errors
///
/// [`PointInLoopError::CorruptLoop`] for a poisoned term.
fn extent_from<T: Decide>(
    r#loop: LoopKey,
    from: Point3<T>,
    verts: &[Point3<T>],
    covers: &[Cover<T>],
) -> Result<Lever<T>, PointInLoopError> {
    let poisoned = |term: Lever<T>| match term.length().is_poison() {
        true => Err(PointInLoopError::CorruptLoop { r#loop }),
        false => Ok(term),
    };
    let mut extent = ExtentBall::point(from).lever();
    for v in verts {
        extent = extent.max(poisoned(ExtentBall::point(*v).lever_from(from))?);
    }
    for cover in covers {
        extent = extent.max(poisoned(
            ExtentBall::of_cover_from(Some(cover), from).lever_from(from),
        )?);
    }
    Ok(extent)
}

/// Whether the walk reads the boundary itself, or its caller has.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Boundary<'a> {
    /// Answer `OnBoundary` where the point is on an edge.
    Verdict,
    /// The caller's boundary pass ([`CarrierLoop::place_off`]) placed the
    /// point off every edge of the loop, one reading per edge in edge
    /// order; the walk takes those readings rather than deciding them
    /// again.
    Decided(&'a [OffEdge]),
}

/// **Trilean containment of `q` in a planar loop's region, read on its
/// edges' own carriers.** The polygon through the vertices is the
/// region only when every edge is a line. An arc moves region across
/// its chord: a revolved cap is a half-disc whose three vertices are
/// COLLINEAR, an extruded disc's cap has two, and in both the polygon
/// has no area; an arc bowing into a polygon puts region the loop does
/// not bound inside it, and one bowing out leaves region outside it.
///
/// - **Every edge a line**: ray parity over the polygon through the
///   vertices (`polygon_walk`), once the boundary pass has read each edge
///   on its own line.
/// - **Circle and ellipse arcs** (with lines): ray parity over the same
///   schedule (`walk_schedule`), the straight edges counted by
///   `ray_walk::ray_crossings` and each arc crossed on its conic —
///   in the arc's unit coordinates the conic is the unit circle, the
///   ray a line, and a crossing a root of `|P + D·s|² = 1` inside the
///   arc's window. The discriminant is taken in its perpendicular-offset
///   form `1 − h²` (`h` the unit-coordinate line's distance from the
///   centre), which does not cancel far from a small conic. The
///   boundary pre-pass is `LoopEdge::contact` — never an arc's chord,
///   which is not boundary. A point on an arc's conic but off the arc
///   skips its own `s = 0` root. Every graze — a vertex on the ray line,
///   a ray tangent to a conic, a root at an arc's endpoint, a zero
///   advance — passes to the next ray.
/// - **Spiric and spline arcs**: the boundary pass reads the arc by
///   halving it until every piece's ball is definitely clear of the
///   point, or a point of the arc is within the band of it
///   ([`PiecedArc::contact`]). A ray counts a spiric arc's crossings as a
///   conic's, across the ray's square plane ([`arc_crossings`]), and a
///   spline's piece by piece ([`PiecedCrossing::crossings`]): a spline
///   piece is settled when its control points all lie definitely on one side of the
///   ray line or behind the point, or when their offsets from the ray
///   line are definitely monotone ([`super::spline_arc`]). A ray with a
///   piece still unsettled at the depth grazes; a boundary reading that
///   runs out of depth or pieces is that edge's
///   [`PointInLoopError::Uncrossable`] at once — it is no reading in the
///   band. The crossing count presumes the point off the arc, which only
///   that boundary reading says: behind a caller's pass the walk takes
///   the caller's.
///
/// `plane` is the loop's plane, as its carrier's frame (a face's
/// `Plane` chart, a split's section plane), read for its axis alone; `q`
/// must lie in that plane. The loop and `q` are certified to lie in the
/// plane through the loop's first vertex square to the axis before the
/// walk, and a loop or point that does not refuses rather than being
/// read in some other plane.
///
/// # Which of the plane's two frames
///
/// A plane has frames of opposite axes (a chart, the same chart under a
/// face's sense), and the verdict does not depend on which is handed
/// over: the axis is read only to recover the PLANE. The derivation is
/// this walk's property, and it holds over lines and conics alike.
///
/// - **The preconditions.** A conic's tilt reads `|axis × n|`, which
///   is unchanged. Every plane offset
///   `(p − o)·n` is negated, and the band's classifier is symmetric
///   about zero, so each decides `Zero` or not the same way.
/// - **The schedule.** Each member is projected as `r − n̂(n̂·r)`, which
///   is invariant under `n̂ ↦ −n̂`, and so is the arm row on its norm;
///   the walk then runs in the in-plane frame `(d, n̂ × d)`, whose
///   second axis is the only thing a sign flip moves.
/// - **Straight edges.** Negating that axis negates every vertex
///   ordinate `y`, so the straddle test `sign(yᵢ) ≠ sign(yⱼ)` is
///   unchanged, the vertex-on-the-ray `Zero` graze is unchanged, and the
///   crossing's advance `(xᵢyⱼ − xⱼyᵢ)/(yⱼ − yᵢ)` has numerator and
///   denominator both negated.
/// - **Conics.** A conic's crossing reads the ray `q + d·t` in the
///   conic's own frame, which does not read `n̂ × d`. The boundary
///   pre-pass reads no normal at all.
/// - **Spirics.** A spiric's crossing reads the ray's square plane, of
///   normal `n̂ × d`: the same plane either way, its tilt off the oval's
///   plane read as a norm and its height negated. The line where the two
///   planes meet has the same point and runs the other way, so the line
///   × torus ladder's odd coefficient is negated, which swaps its two
///   factors' linear terms and negates each root exactly: the same
///   points, the same tube angles.
/// - **Spline pieces.** Every offset from the ray line along `n̂ × d` is
///   negated: the side rows are symmetric in it; a spline's control
///   offsets all of one sign, or all steps of one sign, swap that sign;
///   and two ends on one side stay on one side.
///
/// Negation is exact, so **the verdict is bit-identical either way**,
/// and a refusal is identical in variant, predicate and band. One thing
/// is NOT identical, and saying so is what keeps that sentence true: a
/// refusal on a signed margin — a plane offset, or a ray's in-band
/// ordinate (the first ray's, when no ray decides) — carries it signed,
/// so the two signs refuse with `MarginKind::Value(−m)` against
/// `Value(m)`. That is
/// diagnostic payload — [`geom_core::Indeterminate`]'s own docs call its
/// fields *"honest diagnostic data … for actionable error messages and
/// later margin telemetry"*, and nothing here reads a margin back — but
/// a differential test comparing whole `Debug` renderings would see it.
/// `topo/tests/review_m3_pr3_pil.rs`'s
/// `the_verdict_is_blind_to_the_normals_sign` pins the straight-edge
/// verdicts, and `validate.rs`'s
/// `point_in_loop_is_blind_to_the_normals_sign_on_an_arc_bearing_loop`
/// the conic half; both compare variant, predicate and band rather than
/// the rendering.
///
/// # Errors
///
/// [`PointInLoopError`] — an escalation, exhaustion, a loop key that
/// does not resolve or does not walk ([`PointInLoopError::CorruptLoop`]),
/// a loop with no extent ([`PointInLoopError::LoneLoop`]), a spiric or
/// spline edge whose reading ran out, or a broken precondition
/// ([`PointInLoopError::OffPlane`]).
pub fn point_in_loop<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    r#loop: LoopKey,
    plane: geom::Frame<T>,
    q: Point3<T>,
    band: Band,
) -> Result<LoopContainment, PointInLoopError> {
    let normal = plane.axis();
    let lp = body.area_cycle(r#loop).map_err(|miss| match miss {
        NoArea::Torn => PointInLoopError::CorruptLoop { r#loop },
        NoArea::Point | NoArea::Undescribed => PointInLoopError::LoneLoop { r#loop },
    })?;
    certify_plane(lp, normal, q, band)?;
    point_in_loop_projected(lp, normal, q, band)
}

/// [`point_in_loop`] with no precondition certified: the loop is read
/// as its projection along `normal`. For `solid_contain`'s
/// in-face test alone, which reads a face's trim at the face's OWN
/// surface plane, `q` a ray's hit on that plane: an operand the
/// boolean's gates admit may hold a vertex off that plane by more than
/// a tightened run's band (a re-described face), and the face's region
/// there is its trim's projection, not a refusal.
///
/// The loop is read on the value channel: the answer is a selection
/// (`geom-core` README, DL5.3).
///
/// # Errors
///
/// As [`point_in_loop`], but never [`PointInLoopError::OffPlane`], and
/// never one for a loop with no extent or an unwalkable one, which the
/// [`AreaCycle`] rules out.
pub(crate) fn point_in_loop_projected<T: geom_brep::ScalarLanes>(
    cycle: AreaCycle<'_, T>,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<LoopContainment, PointInLoopError> {
    let (normal, q) = (normal.map(T::without_tangent), q.map(T::without_tangent));
    let lp = carrier_loop::<AsValue, _, _>(cycle, WALK_ROWS.conic(), band)?;
    if lp.straight() {
        if lp.verts.len() < 2 {
            return Err(PointInLoopError::CorruptLoop {
                r#loop: cycle.key(),
            });
        }
        let escalate = PointInLoopError::on_margin(cycle.key(), LoopDecision::Boundary);
        if lp.on_straight_boundary(q, band).map_err(escalate)? {
            return Ok(LoopContainment::OnBoundary);
        }
        return polygon_walk(cycle.key(), &lp.verts, normal, q, band);
    }
    Ok(
        match carrier_walk(cycle.key(), &lp, normal, q, band, Boundary::Verdict)? {
            WalkSide::In => LoopContainment::In,
            WalkSide::Out => LoopContainment::Out,
            WalkSide::OnBoundary => LoopContainment::OnBoundary,
        },
    )
}

/// **[`point_in_loop`]'s preconditions, certified**: the whole loop lies
/// in the plane through its first vertex with the unit vector `normal`
/// (a frame's axis, unit by type), and so does `q` (the module docs' two
/// rows). A wrong plane is a different region, so anything but a definite
/// `Zero` refuses. An edge is read at its cover's range along the
/// normal (`crate::cover::edge_cover`); null scaffolding at its vertex.
fn certify_plane<T: Decide>(
    lp: AreaCycle<'_, T>,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<(), PointInLoopError> {
    let (cycle, r#loop) = (lp.cycle_loop(), lp.key());
    let body = cycle.body();
    let corrupt = || PointInLoopError::CorruptLoop { r#loop };
    let escalate = PointInLoopError::on_margin(r#loop, LoopDecision::Plane);
    let off_plane = |cause| PointInLoopError::OffPlane(OffPlane { r#loop, cause });
    let steps = cycle_steps(body, cycle.first());
    let origin = steps.first().ok_or_else(corrupt)?.point;
    // One identity over every datum ([`read_identity`]): every point and
    // axis of the loop's carriers lies on the plane, and so does `q`. Any
    // datum decided apart answers "off the plane", whatever an earlier
    // one read; its cause only names which.
    let mut data = Vec::new();
    let off = |p: Point3<T>| Margin::of(geom::plane_offset(origin, normal, p));
    for step in &steps {
        let mut margins = vec![off(step.point)];
        if let Some(cover) = step_cover(body, r#loop, step)? {
            // The edge's region off the plane, either way.
            let (lo, hi) = cover.range_along(origin, normal);
            margins.extend([Margin::of(lo), Margin::of(hi)]);
        }
        let cause = OffPlaneCause::Loop { edge: step.edge };
        data.extend(margins.into_iter().map(|m| (LoopRead::Plane, m, cause)));
    }
    data.push((LoopRead::Query, off(q), OffPlaneCause::Query));
    // Which datum is off the plane names the refusal and decides nothing, so
    // no record states it.
    let mut off_by = None;
    let in_plane = geom_core::k_stats::ask(
        LoopRead::InPlane,
        || {
            let read = read_identity(data.iter().map(|&(name, m, _)| (name, m)), band);
            if let IdentityLadder::Apart { at, .. } = read {
                off_by = Some(data[at].2);
            }
            read.holds()
                .map(Answered::<bool, ()>::bare)
                .map_err(|cause| escalate(cause.erased()))
        },
        |_| AttemptEnd::Unread,
    )?;
    match off_by {
        Some(cause) if !in_plane.answer => Err(off_plane(cause)),
        _ => Ok(()),
    }
}

/// [`point_in_loop`] for a caller whose own boundary pass
/// ([`CarrierLoop::place_off`]) has already placed `q` off every edge
/// of the loop it read: `true` inside, `false` outside. The walk reads no edge's boundary again: a crossing at `q`
/// itself, which that pass rules out, is a graze, and a spiric that pass
/// could not read refuses as uncrossable.
///
/// # Errors
///
/// As [`point_in_loop`].
pub(crate) fn carrier_loop_side<T: geom_brep::ScalarLanes>(
    r#loop: LoopKey,
    read: &OffLoop<T>,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<bool, PointInLoopError> {
    let OffLoop { lp, off } = read;
    if lp.straight() {
        return Ok(polygon_walk(r#loop, &lp.verts, normal, q, band)? == LoopContainment::In);
    }
    Ok(carrier_walk(r#loop, lp, normal, q, band, Boundary::Decided(off))? == WalkSide::In)
}

/// What [`carrier_walk`] says of a point.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WalkSide {
    In,
    Out,
    /// Only under [`Boundary::Verdict`].
    OnBoundary,
}

fn carrier_walk<T: geom_brep::ScalarLanes>(
    r#loop: LoopKey,
    lp: &CarrierLoop<T>,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
    boundary: Boundary<'_>,
) -> Result<WalkSide, PointInLoopError> {
    let on_boundary = PointInLoopError::on(r#loop, LoopDecision::Boundary);
    let escalate = PointInLoopError::on_margin(r#loop, LoopDecision::Ray);
    let (verts, edges) = (&lp.verts, &lp.edges);
    // The loop's reach from `q`: the schedule gate's lever.
    let extent = extent_from(r#loop, q, verts, &lp.covers)?;
    let n = verts.len();
    // ---- Boundary pass. ----
    for (i, edge) in edges.iter().enumerate() {
        let off = match boundary {
            Boundary::Decided(off) => off[i],
            // question-mark: hand-rolled — work/standing/two-searches-return-a-band-refusal-ahead-of-a-later-answer
            Boundary::Verdict => match edge
                .contact((verts[i], verts[(i + 1) % n]), q, WALK_ROWS, band)
                .map_err(on_boundary)?
                .off()
            {
                Ok(off) => off,
                Err(_) => return Ok(WalkSide::OnBoundary),
            },
        };
        // A pieced arc's crossing count presumes `q` definitely off the
        // arc, which only its own reading says.
        let pieced = match edge {
            LoopEdge::Spiric(_) => Some(UncrossableCarrier::Spiric),
            LoopEdge::Spline(_) => Some(UncrossableCarrier::Spline),
            LoopEdge::Straight(_) | LoopEdge::Conic(_) => None,
        };
        match (off, pieced) {
            (OffEdge::Unread, Some(carrier)) => {
                return Err(PointInLoopError::Uncrossable(Uncrossable {
                    r#loop,
                    edge: lp.keys[i],
                    carrier,
                }));
            }
            (OffEdge::Off | OffEdge::Unread, _) => {}
        }
    }
    // ---- The rays. ----
    // The boundary pass (this walk's own, or its caller's) has decided
    // `q` off every edge and arc by more than the band, so each reading
    // below is about one ray ([`ray_walk`]).
    let side = walk_schedule(
        r#loop,
        normal,
        extent,
        (LoopRead::ArcRead, LoopRead::ArcArm),
        band,
        |d, side_axis| {
            let mut crossings = RayFault::of(
                ray_walk::ray_crossings(verts, q, d, side_axis, &ARC_LOOP_ROWS, band, |i| {
                    matches!(edges[i], LoopEdge::Straight(_))
                }),
                escalate,
            )?;
            for edge in edges {
                crossings += match edge {
                    LoopEdge::Conic(k) => RayFault::of(
                        arc_crossings(lp.face, (&k.carrier, k.span), normal, q, d, band),
                        escalate,
                    )?,
                    LoopEdge::Spiric(k) => {
                        RayFault::of(k.crossings(lp.face, normal, (q, d), band), escalate)?
                    }
                    // A piece still unsettled at the depth is a graze, or a
                    // crossing at a piece's end ([`PiecedCrossing::crossings`]).
                    LoopEdge::Spline(k) => {
                        k.crossings(q, d, side_axis, band).ok_or(RayFault::Graze)?
                    }
                    LoopEdge::Straight(_) => 0,
                };
            }
            Ok(!crossings.is_multiple_of(2))
        },
    )?;
    Ok(match side {
        Strict::In => WalkSide::In,
        Strict::Out => WalkSide::Out,
    })
}

/// **The plane square to a ray, at its start**: on the loop's unit
/// normal `normal` and the ray's direction `d`, which the walk's
/// schedule decided in the loop's plane, levered over its extent
/// (`LoopRead::ArcArm`, [`walk_schedule`]): the frame they state
/// about the normal
/// ([`geom_core::RigidMotion::squared_about_stated`]), its stated-point
/// read at an enclosure scalar kept. The decision is the schedule's, so
/// nothing is decided again here.
fn ray_plane<T: geom_core::Real>(q: Point3<T>, normal: Vec3<T>, d: Vec3<T>) -> geom::Frame<T> {
    geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
        q,
        geom_core::UnitVec3::along(normal),
        d,
    ))
}

/// How many times the ray `q + d·t`, `t > 0`, crosses the arc `k`, an
/// edge of the loop whose face's surface record is `face` — `None` for a
/// graze. A root at `q` itself grazes, but for one the end rule gives to an
/// end of the arc: `q` can stand on the arc's conic a little past an end,
/// the carrier's run between them in the ray's square plane, and the root
/// at `q` is then that end's meeting. The end is where it stands: behind
/// `q`, the ray has left the arc and the root is passed over; ahead of it
/// or beside it, the ray passes the end's vertex and grazes. A root inside
/// the arc is none a pre-pass that placed `q` off the arc leaves at `q`.
///
/// **A co-surface pair** (C5): the ray lies in the loop's plane (of unit
/// normal `normal`) and the arc on it, so they meet where the arc crosses
/// the ray's square plane, through `geom_brep`'s co-surface arm
/// ([`geom_brep::curve_pair::on_surface`]): the ray is the `u`-line through
/// `q` of the plane through `q` along `d`, and the arc an edge on it. On
/// the projected read (`point_in_loop_projected`) an arc a little off the
/// plane is read as its projection along `normal`, the region the walk
/// reads there. Each root is then read along the ray
/// (`LoopRead::ConicAdvance`) and on the arc's span by the
/// crossing reading ([`OnSpan`](geom_brep::curve_face::OnSpan)): a meeting
/// at an end grazes, and a window sets the ray aside.
///
/// **The ray's plane is built, not read off `face`'s record**: the plane
/// through `q` with `u_ref = d` and the caller's `normal`
/// ([`Charted::held`](geom_brep::curve_pair::on_surface::Charted::held)),
/// under `face`'s key. That it carries the loop's arcs is the premise
/// that the loop and `q` lie in the plane through the loop of normal
/// `normal`, and each way in holds it differently:
/// - [`point_in_loop`] certifies it ([`certify_plane`]).
/// - On the projected read it is that read's own premise, above.
/// - [`contfp`](crate::contain::contfp), through
///   [`carrier_loop_side`], takes it unchecked from its caller: "`q`
///   already on the plane of `face`, with unit plane normal `normal`".
///
/// Both readings of the pair check the key (C5); the walk reads the one,
/// the arc across the ray's square plane.
///
/// # Errors
///
/// The raw [`Indeterminate`] of an in-band margin on any of its rows,
/// which sets the ray aside ([`ray_walk`]).
pub(crate) fn arc_crossings<T: geom_brep::ScalarLanes>(
    face: SurfaceKey,
    (carrier, span): (&geom::Curve3<T>, (T, T)),
    normal: Vec3<T>,
    q: Point3<T>,
    d: Vec3<T>,
    band: Band,
) -> Result<Option<usize>, Indeterminate> {
    use geom_brep::curve_face::OnSpan;
    use geom_brep::curve_pair::on_surface::{
        AcrossRefusal, Charted, CoSurface, OnSurface, SurfaceCurve,
    };
    let plane = Charted::held(
        face,
        geom::Surface::Plane {
            frame: ray_plane(q, normal, d),
        },
    );
    let Ok(ray) = SurfaceCurve::u_line(&plane, geom_core::Point2::new(T::zero(), T::zero())) else {
        unreachable!("a plane has its u-lines")
    };
    let meetings = match OnSurface::edge(face, carrier, span).across(&ray, band) {
        Ok(CoSurface::Roots(meetings)) => meetings,
        // Tangent to the carrier where a root can reach the arc, or the
        // arc wholly in the ray's square plane (an arc stood on edge, only
        // on the projected read): a graze.
        Ok(CoSurface::Touch(_) | CoSurface::InPlane) => return Ok(None),
        // A count needs every root: a stretch of the arc the reading
        // could not read sets the ray aside, on its margin where it was
        // read in band, else as a graze. A fault among the windows is a
        // kernel fault, whatever else stands.
        Err(AcrossRefusal::Windows(refusal)) => {
            if let Some(fault) = refusal.windows.iter().find_map(|w| w.why.fault()) {
                unreachable!("the ray's crossing reading is a kernel fault: {fault}");
            }
            return refusal
                .windows
                .iter()
                .find_map(|w| w.why.diag())
                .map_or(Ok(None), Err);
        }
        Err(AcrossRefusal::OffRecord { edge, curve }) => {
            unreachable!("the walk keys its arc and its ray by one face: {edge:?}, {curve:?}")
        }
        Err(AcrossRefusal::NoPlane | AcrossRefusal::AgainstTheTable) => {
            unreachable!("the table reads every edge across the walk's ray's square plane")
        }
    };
    let mut crossings = 0;
    for m in meetings {
        // The table reads every edge across the ray's plane by a closed
        // form: a root is solved.
        let Some((_, point)) = m.place.solved() else {
            unreachable!("an edge's crossing of the walk's ray's plane is a closed form")
        };
        let advance = Margin::of((point - q).dot(d));
        // question-mark: not-a-search — arc_crossings is a crossing count, which needs every root.
        match decide(LoopRead::ConicAdvance, advance, band)
            .map_err(geom_core::decision::Escalation::erased)?
        {
            Sign::Positive => {}
            Sign::Negative => continue,
            Sign::Zero => {
                let end = match m.on_span {
                    OnSpan::End(end) | OnSpan::Joined { end, .. } => end,
                    // A crossing at `q` the pre-pass did not see.
                    OnSpan::Inside => return Ok(None),
                };
                let at = carrier.eval(match end {
                    geom_brep::curve_pair::SpanEnd::Start => span.0,
                    geom_brep::curve_pair::SpanEnd::Stop => span.1,
                });
                // question-mark: not-a-search — arc_crossings is a crossing count, which needs every root.
                match decide(LoopRead::ConicAdvance, Margin::of((at - q).dot(d)), band)
                    .map_err(geom_core::decision::Escalation::erased)?
                {
                    Sign::Negative => continue,
                    // Ahead or beside, the ray passes the loop's vertex,
                    // which its side row has set it aside on: a graze all
                    // the same, never a count.
                    Sign::Positive | Sign::Zero => return Ok(None),
                }
            }
        }
        match m.on_span {
            OnSpan::Inside => crossings += 1,
            // An endpoint's neighbourhood. The endpoint is a vertex of
            // the loop, and a ray through a vertex has already grazed on
            // its side row, so this arm answers only where that row and
            // the crossing reading's span reading disagree inside the
            // band — a graze all the same, never a count.
            OnSpan::End(_) | OnSpan::Joined { .. } => return Ok(None),
        }
    }
    Ok(Some(crossings))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_brep::recourse::Reading;

    /// **An edge read in band refuses ahead of a later edge that places
    /// the point** ([`CarrierLoop::place_off`]): which edge holds the
    /// point is the face door's answer, and the edge in band may be it. A
    /// point at the band's distance past a square's corner along its
    /// second edge lies in band of the first edge and on the second.
    #[test]
    fn an_edge_in_band_refuses_ahead_of_a_later_edge_that_places_the_point() {
        let band = Band::new(1e-9, 1e-8).expect("a valid band");
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let square = || CarrierLoop {
            face: Default::default(),
            verts: vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)],
            keys: vec![EdgeKey::default(); 4],
            edges: (0..4).map(|_| LoopEdge::Straight(None)).collect(),
            covers: Vec::new(),
        };
        assert!(
            square().place_off(p(1.0, 5e-9), WALK_ROWS, band).is_err(),
            "the first edge in band refuses: it may be the edge that holds the point"
        );
        match square().place_off(p(1.0, 0.5), WALK_ROWS, band) {
            Ok(Err(OnLoop { edge, .. })) => assert_eq!(edge, 1, "the second edge holds the point"),
            _ => panic!("a point on the second edge, clear of the first, is on it"),
        }
    }

    /// **The point-in-loop walk of an all-straight loop reads each edge
    /// along its planes' direction, as the face's door does**: a brick whose far side is a
    /// box 1e-4 wide, at a point on an edge that runs to it. Both place it on
    /// the boundary, at `Interval`, where the chord of the two vertices
    /// leaves it undecided. Red with the loop read as the polygon of its
    /// vertices.
    #[test]
    fn an_all_straight_loop_is_read_along_its_edges_directions() {
        use geom_core::{Interval, Real, test_support::RawEnds as _};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::brick::<Interval>(
            (0.0, 1.5),
            (0.0, 1.0),
            (0.0, 1.0),
            tol,
        );
        let keys: Vec<_> = body.points.keys().collect();
        for key in keys {
            let x = body.points[key].x.lo();
            if x > 1.0 {
                body.points[key].x = Interval::from_bounds(x - 5e-5, x + 5e-5);
            }
        }
        let c = Interval::from_f64;
        // On an edge that runs from a fixed corner to a boxed one.
        let q = Point3::new(c(0.7), c(0.0), c(0.0));
        let mut asked = 0;
        for (key, _) in body.faces() {
            let face = body.face(key).unwrap();
            let geom::Surface::Plane { frame } = face.surface().unwrap() else {
                continue;
            };
            let normal = frame.axis();
            for (cycle, _) in face.area_loops().unwrap().cycles() {
                let read = carrier_loop::<AsStored, _, _>(cycle, WALK_ROWS.conic(), band).unwrap();
                if !read
                    .verts
                    .iter()
                    .all(|p| p.z.lo() == 0.0 && p.z.hi() == 0.0)
                {
                    continue;
                }
                asked += 1;
                assert_eq!(
                    point_in_loop_projected(cycle, normal, q, band),
                    Ok(LoopContainment::OnBoundary)
                );
                assert!(matches!(
                    crate::contain::contfp(&body, key, normal, q, band),
                    Ok(crate::contain::FaceContainment::OnEdge(_))
                ));
                assert!(
                    ray_walk::on_boundary(LoopRead::OnPolygon, &read.verts, q, &ROWS, band)
                        .is_err(),
                    "the polygon's chords leave it open"
                );
            }
        }
        assert_eq!(asked, 1, "the bottom face's loop");
    }

    /// **A straight edge over a box holds the points on its line**
    /// ([`LoopEdge::contact`]): an edge along x a metre and a half long, its
    /// far vertex a box 1e-4 wide, read at a point 0.7 m along it: on the
    /// edge, with a direction stated for it and by the chord of its two
    /// vertices alone, which runs along x over the whole box.
    #[test]
    fn a_straight_edge_over_a_box_holds_the_points_on_its_line() {
        use geom_core::{Interval, Real};
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |x| Point3::new(x, Interval::from_f64(0.0), Interval::from_f64(0.0));
        let near = at(Interval::from_f64(0.0));
        let ends = (near, at(Interval::from_bounds(1.5 - 5e-5, 1.5 + 5e-5)));
        let read = |edge: LoopEdge<Interval>| {
            edge.contact(ends, at(Interval::from_f64(0.7)), WALK_ROWS, band)
        };
        assert!(matches!(
            read(LoopEdge::Straight(Some(geom_brep::line_through(
                Some(geom_core::UnitVec3::exact_x()),
                ends
            )))),
            Ok(EdgeContact::On(_))
        ));
        assert!(matches!(
            read(LoopEdge::Straight(None)),
            Ok(EdgeContact::On(_))
        ));
    }

    /// **A ball in a short arc's annulus that the cover cannot clear is
    /// cleared of it piece by piece; a ball the arc enters is not**
    /// ([`arc_distance_floor`]). The arc `t ∈ [0, 1]` of the ellipse of
    /// semi-axes 2 along x and 0.2 along y sweeps polar angles to 0.155.
    /// Its cover reads the ellipse's annulus, polar radii 0.2 to 2, over
    /// that sector, and the ellipse's gauge. The ball of radius 1e-2 about
    /// `(1.947, 0.0128, 0)`, 0.03 inside the arc beside its point at
    /// `t = 0.2`, lies in the annulus, and the gauge reads it at 0.0049
    /// (a tenth of the distance, the minor semi-axis over the major), so
    /// the cover does not clear it; the arc's pieces do. About the
    /// ellipse's point at `t = 1.005`, past the arc's end by 0.0085, the
    /// ball holds the arc's end: not cleared, nor is the ball about the
    /// arc's middle.
    #[test]
    fn a_ball_in_a_short_arcs_annulus_away_from_it_is_cleared_of_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let e = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.2),
        ));
        let floor = |q: Point3<f64>| {
            arc_distance_floor(&e, (0.0, 1.0), q).expect("an ellipse's arc has a cover")
        };
        let clears = |q: Point3<f64>| floor(q).clears(|gap| gap - 1e-2 > band.zero());
        let inside = Point3::new(1.947, 0.0128, 0.0);
        let near = floor(inside).near;
        assert!(
            (near - 0.0049).abs() < 1e-4,
            "the cover reads the ball in the annulus at {near}, not its gauge's 0.0049"
        );
        assert!(
            clears(inside),
            "the ball in the annulus, 0.03 from the arc, is not cleared of it"
        );
        assert!(
            !clears(e.eval(1.005)),
            "the ball the arc's end enters is cleared of it"
        );
        assert!(!clears(e.eval(0.5)), "the ball on the arc is cleared of it");
    }

    /// **The cover alone clears a ball in a short arc's annulus far from
    /// it** ([`arc_distance_floor`]): the arc and ellipse of
    /// [`a_ball_in_a_short_arcs_annulus_away_from_it_is_cleared_of_it`],
    /// and the ball of radius 1e-2 about `(0.5, 0.025, 0)`, at polar angle
    /// 0.05 and polar radius 0.5, inside the annulus and 0.6 from the arc.
    /// The annulus reads it at zero; the ellipse's gauge reads it at
    /// `0.2·(1 − √(0.25² + 0.125²)) = 0.144`, so the cover's nearest
    /// distance clears it before any piece is read. Red if the gauge leaves
    /// the cover (the reading falls to the annulus's zero).
    #[test]
    fn the_cover_alone_clears_a_ball_in_a_short_arcs_annulus_far_from_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let e = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.2),
        ));
        let floor = arc_distance_floor(&e, (0.0, 1.0), Point3::new(0.5, 0.025, 0.0))
            .expect("an ellipse's arc has a cover");
        let want = 0.2 * (1.0 - 0.25_f64.hypot(0.125));
        assert!(
            (floor.near - want).abs() < 1e-12 && floor.near - 1e-2 > band.zero(),
            "the cover reads the ball in the annulus at {}, not the gauge's {want}",
            floor.near
        );
    }

    /// **The cover of an ellipse held on its arc alone clears a ball in
    /// its annulus far from it** ([`arc_distance_floor`]): the ellipse of
    /// semi-axes 2 along x and 0.2 along y about the origin, held at its
    /// vertex `(2, 0, 0)`, over its whole turn, and the ball of radius
    /// 1e-2 about `(0.5, 0.025, 0)`, inside the annulus and about 0.17
    /// from the ellipse. The arc-held cover's four chords less their
    /// bulges read it at zero (a quarter turn's bulge, 0.29 of the point
    /// at its middle, passes over it); the ellipse's gauge reads it at
    /// `0.2·(1 − √(0.25² + 0.125²)) = 0.144`, so the cover's nearest
    /// distance clears it before any piece is read. Red if the gauge
    /// leaves the arc-held cover.
    #[test]
    fn the_cover_of_an_arc_held_ellipse_alone_clears_a_ball_in_its_annulus() {
        let band = Band::linear(Tol::witness()).unwrap();
        let e = geom::Curve3::ellipse_anchored(
            Point3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
            (geom_core::Size::fixture(2.0), geom_core::Size::fixture(0.2)),
        )
        .expect("an ellipse");
        let floor = arc_distance_floor(
            &e,
            (0.0, core::f64::consts::TAU),
            Point3::new(0.5, 0.025, 0.0),
        )
        .expect("an ellipse's arc has a cover");
        let want = 0.2 * (1.0 - 0.25_f64.hypot(0.125));
        assert!(
            (floor.near - want).abs() < 1e-12 && floor.near - 1e-2 > band.zero(),
            "the arc-held cover reads the ball in the annulus at {}, not the gauge's {want}",
            floor.near
        );
    }

    /// **A grazing arc that exhausts the piece walk is not cleared**
    /// ([`ArcPieces`]): the ellipse of semi-axes 1 and 0.9999 in `z = 0`,
    /// over `[0, π/2]`, against the ball about `(0, 0, 1)` whose radius is
    /// `d(0) − 0.9·Δ`, `d(θ)` the arc's distance from the centre, falling
    /// by `Δ` over the span. Through the span's first half the arc stays
    /// about 1e-4 outside the ball, so the walk, depth first, halves its
    /// pieces there until the budget runs out; the arc enters the ball by
    /// `0.1·Δ`, 7.1e-6, only near `π/2`. At `f64` on the floor, and at
    /// `Interval` through the cell door's ball. Red if a walk that runs
    /// out of budget answers clear.
    #[test]
    fn a_grazing_arc_that_exhausts_the_walk_is_not_cleared() {
        use core::f64::consts::FRAC_PI_2;
        use geom_core::{Interval, Real as _};
        // The premise below (the arc enters past a hundred escalations) is
        // drawn at ε = 1e-9; the floor's answer is the same at every ε.
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let (a, b, h) = (1.0_f64, 0.9999_f64, 1.0_f64);
        let d = |t: f64| (h * h + (a * t.cos()).powi(2) + (b * t.sin()).powi(2)).sqrt();
        let r = d(0.0) - 0.9 * (d(0.0) - d(FRAC_PI_2));
        let span = (0.0, FRAC_PI_2);
        fn ellipse<T: geom_core::Real>(a: f64, b: f64) -> geom::Curve3<T> {
            let at = T::from_f64;
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(at(0.0), at(0.0), at(0.0)),
                    Vec3::new(at(0.0), at(0.0), at(1.0)),
                    Vec3::new(at(1.0), at(0.0), at(0.0)),
                ),
                geom_core::Size::fixture(at(a)),
                geom_core::Size::fixture(at(b)),
            ))
        }
        let e: geom::Curve3<f64> = ellipse(a, b);
        let q = Point3::new(0.0, 0.0, h);
        assert!(
            r - d(FRAC_PI_2) > 1e2 * band.escalate(),
            "the arc enters the ball past the band"
        );
        let lever = |gap: f64| {
            matches!(
                decide(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(gap - r),
                    band
                ),
                Ok(Sign::Positive)
            )
        };
        let floor = arc_distance_floor(&e, span, q).expect("an ellipse's arc has a cover");
        let walk = floor.pieces.expect("an ellipse is walked").walk(lever);
        assert!(walk.is_err(), "the walk runs out of budget: {walk:?}");
        assert!(!lever(floor.near), "the cover does not clear the ball");
        assert!(
            !floor.clears(lever),
            "the floor clears an arc that enters the ball"
        );
        let ei: geom::Curve3<Interval> = ellipse(a, b);
        let qi = q.map(Interval::from_f64);
        let ball = crate::cell_region::Ball::holding(
            qi,
            Point3::new(qi.x + Interval::from_f64(r), qi.y, qi.z),
        );
        assert!(
            !ball.clear_of_edge(
                &geom_brep::RunEdge::new(
                    ei,
                    (Interval::from_f64(span.0), Interval::from_f64(span.1)),
                ),
                crate::cell_region::StopError::Band,
                band
            ),
            "the cell's ball is cleared of an arc that enters it"
        );
    }

    /// [`ConicArc::of`] over a fixture span, its extent decided forward
    /// as certification decides it.
    fn conic_of<N: geom_core::decision::Names, T: Decide>(
        carrier: &geom::Curve3<T>,
        (t0, t1): (T, T),
        rows: ConicRows<N>,
        band: Band,
    ) -> Result<Option<ConicArc<T>>, ConicArcError> {
        let extent = Extent::forward(
            geom_core::test_support::StandIn::Reading,
            t0,
            t1,
            geom_core::InfSpeed::new(T::one()),
            band,
        )
        .expect("a forward fixture span");
        ConicArc::read(carrier, (t0, t1), extent, rows, band)
    }

    /// The turn [`conic_of`]'s question reads, on the same fixture span.
    fn conic_turn_of<N: geom_core::decision::Names, T: Decide>(
        carrier: &geom::Curve3<T>,
        (t0, t1): (T, T),
        rows: ConicRows<N>,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>> {
        let extent = Extent::forward(
            geom_core::test_support::StandIn::Reading,
            t0,
            t1,
            geom_core::InfSpeed::new(T::one()),
            band,
        )
        .expect("a forward fixture span");
        ConicArc::turn(carrier, t0, extent, rows, band)
    }
    use geom_core::Tol;

    /// An arc's end neighbourhood is the band's own width along the
    /// carrier, however short or long the arc: on a `w = 0.02` arc of
    /// radius 10, and on its complement, a point `s` along the carrier
    /// from an end is on or off the arc for every `s` past the band —
    /// including the `ε < s < 10ε / sin(w/2)` stretch a cosine window
    /// compresses into its zero or escalation zone — and only within
    /// the band is it the end's.
    #[test]
    fn an_arcs_end_zone_is_the_bands_own_width() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let r = 10.0;
        let carrier = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let at = |theta: f64| Point3::new(r * theta.cos(), r * theta.sin(), 0.0);
        for (t0, t1) in [(0.0, 0.02), (0.0, core::f64::consts::TAU - 0.02)] {
            let Ok(Some(k)) = conic_of(&carrier, (t0, t1), WALK_ROWS.conic(), band) else {
                panic!("a circle arc under a period");
            };
            let ask = |q| k.hit(q, band).expect("decided");
            for s in [20.0 * eps, 50.0 * eps, 500.0 * eps, 5000.0 * eps] {
                let d = s / r;
                assert!(
                    matches!(ask(at(t1 - d)), ConicHit::On(_)),
                    "w = {t1}: {s} m inside the end"
                );
                assert_eq!(
                    ask(at(t1 + d)),
                    ConicHit::Off,
                    "w = {t1}: {s} m past the end"
                );
                assert!(
                    matches!(ask(at(t0 + d)), ConicHit::On(_)),
                    "w = {t1}: {s} m inside the start"
                );
                assert_eq!(
                    ask(at(t0 - d)),
                    ConicHit::Off,
                    "w = {t1}: {s} m before the start"
                );
            }
            assert_eq!(
                ask(at(t1 + 0.5 * eps / r)),
                ConicHit::End,
                "w = {t1}: within the band of the end"
            );
            assert_eq!(
                ask(at(t0 - 0.5 * eps / r)),
                ConicHit::End,
                "w = {t1}: within the band of the start"
            );
        }
    }

    /// **A point off an arc is recorded once, and alike over a box**
    /// ([`ConicArc::hit`]): off the arc's circle, inside and outside it,
    /// and on it beyond the arc, where a box a little wider than the
    /// band's zero leaves the carrier undecided. The record holds the
    /// answer and does not say which carrier reading there was. Red where
    /// `hit` asks the carrier itself, or keeps a reading of it.
    #[test]
    fn a_point_off_an_arc_is_recorded_once_and_alike_over_a_box() {
        use geom_core::Interval;
        fn hit<T: geom_brep::ScalarLanes>(
            q: Point3<T>,
        ) -> (ConicHit, Vec<(geom_core::Predicate, Sign)>) {
            let band = Band::linear(Tol::witness()).unwrap();
            let (o, x) = (T::zero(), T::one());
            let carrier = geom::Curve3::Circle(geom::Circle::new(
                geom::Frame::new(Point3::new(o, o, o), Vec3::new(o, o, x), Vec3::new(x, o, o)),
                geom_core::Size::fixture(x),
            ));
            let Ok(Some(k)) = conic_of(&carrier, (o, x), WALK_ROWS.conic(), band) else {
                panic!("a circle arc under a period");
            };
            let bracket = geom_core::k_stats::Bracket::open();
            let got = k.hit(q, band).expect("decided");
            let log = bracket.finish();
            assert!(log.escalations.is_empty(), "{:?}", log.escalations);
            (
                got,
                log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
            )
        }
        let off = (
            ConicHit::Off,
            vec![(geom_brep::SpanRead::On.erased(), Sign::Positive)],
        );
        let over = 1.1 * Band::linear(Tol::witness()).unwrap().zero();
        for (x, y) in [(0.2, 0.1), (1.5, 0.3), (-1.0, 0.0)] {
            assert_eq!(hit(Point3::new(x, y, 0.0)), off, "({x}, {y}) at f64");
            let at = |x: f64| Interval::from_bounds(x, x);
            let boxed = Point3::new(at(x), at(y), Interval::from_bounds(0.0, over));
            assert_eq!(hit(boxed), off, "({x}, {y}) over a box");
        }
    }

    /// **A ray from a point on the arc's circle beyond the arc counts the
    /// arc's crossings alone** ([`arc_crossings`]): the ray meets the
    /// circle at the point too, and that is no root of the arc. Over a box
    /// the count is the same or the ray is set aside. Red where a root of
    /// the carrier off the arc is listed: it grazes.
    #[test]
    fn a_ray_from_the_circle_beyond_an_arc_counts_the_arcs_crossings_alone() {
        use geom_core::Interval;
        fn count<T: geom_brep::ScalarLanes>(along: T) -> Result<Option<usize>, Indeterminate> {
            let band = Band::linear(Tol::witness()).unwrap();
            let (o, x) = (T::zero(), T::one());
            let carrier = geom::Curve3::Circle(geom::Circle::new(
                geom::Frame::new(Point3::new(o, o, o), Vec3::new(o, o, x), Vec3::new(x, o, o)),
                geom_core::Size::fixture(x),
            ));
            // From (-1, 0) at angle 1/4: the circle again at angle 1/2.
            let d = Vec3::new(T::from_f64(0.25).cos(), T::from_f64(0.25).sin(), o);
            arc_crossings(
                SurfaceKey::default(),
                (&carrier, (o, x)),
                Vec3::new(o, o, x),
                Point3::new(-x + along, o, o),
                d,
                band,
            )
        }
        assert_eq!(count(0.0), Ok(Some(1)), "the arc's own crossing");
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let mut counted = 0;
        for width in [0.0, 0.1, 0.5, 0.9, 1.1, 2.0, 20.0] {
            let w = width * zero;
            match count(Interval::from_bounds(-w, w)) {
                Ok(Some(1)) => counted += 1,
                Err(_) => {}
                other => panic!("{width}: {other:?}"),
            }
        }
        assert!(counted > 0, "some box counts");
    }

    /// **A ray leaving an arc's circle just past the arc's end is not
    /// lost** ([`arc_crossings`]): from twelve zeros past the stop, within
    /// about five degrees of the tangent and away from the arc, the run
    /// from the point back to the end lies in the ray's plane, so the
    /// crossing reading joins the root at the point to that end and lists
    /// it. The boundary pass reads the point off the arc. The meeting is the
    /// end's, twelve zeros behind the ray, so it is no crossing. Red where
    /// the root's own advance, zero, grazes the ray.
    #[test]
    fn a_ray_leaving_the_circle_just_past_the_arcs_end_is_not_lost() {
        let band = Band::linear(Tol::witness()).unwrap();
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let span = (0.0, 1.0);
        let Ok(Some(k)) = conic_of(&carrier, span, WALK_ROWS.conic(), band) else {
            panic!("a circle arc under a period");
        };
        let t = 1.0 + 12.0 * band.zero();
        let q = carrier.eval(t);
        assert_eq!(k.hit(q, band), Ok(ConicHit::Off));
        let along = t + core::f64::consts::FRAC_PI_2 + 3.0_f64.to_radians();
        let d = Vec3::new(along.cos(), along.sin(), 0.0);
        let got = arc_crossings(
            SurfaceKey::default(),
            (&carrier, span),
            Vec3::unit_z(),
            q,
            d,
            band,
        );
        assert_eq!(got, Ok(Some(0)), "the ray leaves the arc behind");
    }

    /// **A root at the point is listed where the ray's plane joins it to
    /// the arc's end** ([`arc_crossings`]): a point on the circle thirty
    /// zeros past the arc, and a ray a hundredth off the tangent: near
    /// enough that the end is within the zero of the ray's plane, and far
    /// enough that the circle bulges past the band from it, so the ray is
    /// no graze. The ray crosses the arc nowhere: the root is the end's,
    /// thirty zeros behind it. Red where the root's own advance grazes the
    /// ray.
    #[test]
    fn a_ray_near_the_tangent_from_just_past_an_arc_is_counted() {
        let band = Band::linear(Tol::witness()).unwrap();
        let carrier = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let at = 1.0 + 30.0 * band.zero();
        let along = at + core::f64::consts::FRAC_PI_2 + 1e-2;
        let got = arc_crossings(
            SurfaceKey::default(),
            (&carrier, (0.0, 1.0)),
            Vec3::new(0.0, 0.0, 1.0),
            Point3::new(at.cos(), at.sin(), 0.0),
            Vec3::new(along.cos(), along.sin(), 0.0),
            band,
        );
        assert_eq!(got, Ok(Some(0)));
    }

    /// A steep ellipse (`a/b = 20`) read at the band's own width in
    /// metres, not in unit coordinates: a point `12ε` off the major
    /// vertex, either side, is not on the conic — the smaller semi-axis
    /// would have levered its unit-coordinate miss down to `0.6ε` — and a
    /// point on the conic `15ε` of arc from the end at the minor vertex
    /// (where the speed is `a`, so a unit chord levered by `b` would read
    /// it `0.75ε` away) is on the arc, not at its end.
    #[test]
    fn a_steep_ellipse_reads_the_band_in_metres() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let (a, b) = (20.0, 1.0);
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        // The arc from the minor vertex (π/2) round through the major
        // vertex at π to 3π/2.
        let (t0, t1) = (core::f64::consts::FRAC_PI_2, 1.5 * core::f64::consts::PI);
        let Ok(Some(k)) = conic_of(&carrier, (t0, t1), WALK_ROWS.conic(), band) else {
            panic!("an ellipse arc under a period");
        };
        for s in [12.0, 15.0, 40.0] {
            for side in [1.0, -1.0] {
                let q = Point3::new(-a - side * s * eps, 0.0, 0.0);
                let got = k.hit(q, band);
                assert_eq!(
                    got,
                    Ok(ConicHit::Off),
                    "{s}ε off the major vertex ({side}): a definite answer, neither on nor an escalation"
                );
            }
        }
        // `15ε` of arc from the minor vertex: the speed there is `a`.
        for s in [11.0, 15.0, 18.0, 40.0] {
            let q = k.point(t0 + s * eps / a);
            let got = k.hit(q, band);
            assert!(
                matches!(got, Ok(ConicHit::On(_))),
                "{s}ε along the arc from its end: on the arc, neither its end nor an escalation"
            );
        }
    }

    /// **No reading of a thin ellipse arc measured leaves its point
    /// unplaced** ([`ConicHit::Unsettled`]): 300 000 arcs of ellipses of
    /// semi-axes `1` and `b ∈ [1e-6, 1e-1]` over random spans, each read
    /// at a point of the carrier past the span (or just short of its
    /// start), moved up to `2ε` off the carrier. The span walk does run on
    /// them (its straddles are among the answers); its refusal surfaces
    /// only where the carrier reads the point on at a foot the span's ends
    /// read past, which the end rule reads at an end first. Evidence for
    /// `region::circle_edge_hit`'s fold of the arm, not a gate (about 11 s
    /// unoptimised): run it with
    /// `cargo nextest run -p topo --lib --run-ignored only -E 'test(no_thin_ellipse_reading_measured_is_unsettled)'`.
    /// The seed is a fixture identifier; the count is what the claim
    /// rests on.
    #[test]
    #[ignore = "evidence for an unreached arm; about 11 s"]
    fn no_thin_ellipse_reading_measured_is_unsettled() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let tau = core::f64::consts::TAU;
        let mut unsettled = Vec::new();
        for _ in 0..300_000 {
            let b = 10f64.powf(-1.0 - 5.0 * rnd());
            let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(1.0),
                geom_core::Size::fixture(b),
            ));
            let t0 = tau * rnd();
            let len = tau * (0.05 + 0.94 * rnd());
            let Ok(Some(k)) = conic_of(&carrier, (t0, t0 + len), WALK_ROWS.conic(), band) else {
                continue;
            };
            let qt = if rnd() < 0.5 {
                t0 + len + (tau - len) * rnd()
            } else {
                t0 - 10f64.powf(-9.0 + 8.0 * rnd())
            };
            let normal = Vec3::new(b * qt.cos(), qt.sin(), 0.0).normalize();
            let q = k.point(qt) + normal * (eps * 4.0 * (rnd() - 0.5));
            if matches!(k.hit(q, band), Ok(ConicHit::Unsettled)) {
                unsettled.push((b, t0, len, qt));
            }
        }
        assert!(unsettled.is_empty(), "unplaced readings: {unsettled:?}");
    }

    /// The steep ellipse of [`a_steep_ellipse_reads_the_band_in_metres`].
    fn steep(band: Band, (t0, t1): (f64, f64)) -> Result<Option<ConicArc<f64>>, ConicArcError> {
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(20.0),
            geom_core::Size::fixture(1.0),
        ));
        conic_of(&carrier, (t0, t1), WALK_ROWS.conic(), band)
    }

    /// **A nearly full ellipse arc keeps its gap; a full one has none.**
    /// A full period less a gap of `15ε` at the MINOR vertex (`a/b = 20`,
    /// where the gap runs at speed `a`): the span is read only for a
    /// window wound past a period, so the arc keeps both ends, and the
    /// point in the middle of the gap — on the carrier, `7.5ε` from each
    /// end — is never ON the arc. Levered by `b` as a CLOSED verdict, that
    /// gap read `0.75ε` and the arc read closed. A true full period keeps
    /// its two coincident ends at the edge's one vertex, and every other
    /// point of the carrier is on it.
    #[test]
    fn a_nearly_full_ellipse_arc_is_not_closed() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let gap = 15.0 * eps / 20.0;
        let t0 = core::f64::consts::FRAC_PI_2 + 0.5 * gap;
        let t1 = t0 + core::f64::consts::TAU - gap;
        let Ok(Some(k)) = steep(band, (t0, t1)) else {
            panic!("the arc is read");
        };
        let mid_gap = k.hit(k.point(core::f64::consts::FRAC_PI_2), band);
        assert!(
            !matches!(mid_gap, Ok(ConicHit::On(_))),
            "the gap is not the arc: {mid_gap:?}"
        );
        for s in [5.0, 11.0] {
            // `s·ε` of arc into the gap from the arc's end at `t1`.
            let past = k.hit(k.point(t1 + s * eps / 20.0), band);
            assert!(
                !matches!(past, Ok(ConicHit::On(_))),
                "{s}ε past the end, in the gap: {past:?}"
            );
        }
        assert!(matches!(k.hit(k.point(1.0), band), Ok(ConicHit::On(_))));
        let Ok(Some(full)) = steep(band, (0.0, core::f64::consts::TAU)) else {
            panic!("the full ellipse is read");
        };
        for t in [0.3, core::f64::consts::FRAC_PI_2, 3.0, 5.0] {
            assert!(
                matches!(full.hit(full.point(t), band), Ok(ConicHit::On(_))),
                "a full period is on the arc at {t}"
            );
        }
        assert_eq!(full.hit(full.point(0.0), band), Ok(ConicHit::End));
    }

    /// **An over-wound ellipse window is not read as an arc.** The review's
    /// repro: `a = 14, b = 1`, a window of a full period plus a `30ε`
    /// overlap at the minor vertex (where the edge runs at speed `a`).
    /// Levered by `b` alone the overlap read `2.1ε`, in band and not
    /// negative, so the window read as an arc and a point ON the doubled
    /// stretch — `15ε` from each end — read `Off`, off the edge. The
    /// span is now read at the inf over the overlap itself, which reads
    /// its `30ε` definitely past the band: wound past a period.
    #[test]
    fn an_over_wound_ellipse_window_is_not_an_arc() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let ellipse = |a: f64| {
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(1.0),
            ))
        };
        // The repro, as the review spelled it at ε = 1e-9.
        if eps == 1e-9 {
            let got = conic_of(
                &ellipse(14.0),
                (1.570796325723468, 7.853981635045912),
                WALK_ROWS.conic(),
                band,
            );
            assert!(
                matches!(got, Err(ConicArcError::WoundPastPeriod)),
                "the repro is wound past a period"
            );
        }
        // The population: overlaps of 30ε and 100ε of arc, at a/b 14, 20 and
        // 100, centred at the minor vertex, the major vertex and between.
        // Never an arc: escalated, or wound past a period.
        for a in [14.0f64, 20.0, 100.0] {
            for overlap in [30.0 * eps, 100.0 * eps] {
                for at in [
                    core::f64::consts::FRAC_PI_2,
                    0.0,
                    core::f64::consts::FRAC_PI_4,
                ] {
                    let speed = (a.powi(2) * at.sin().powi(2) + at.cos().powi(2)).sqrt();
                    let dt = overlap / speed;
                    let span = (at - 0.5 * dt, at - 0.5 * dt + core::f64::consts::TAU + dt);
                    let got = conic_of(&ellipse(a), span, WALK_ROWS.conic(), band);
                    assert!(
                        matches!(
                            got,
                            Err(ConicArcError::Escalated(_) | ConicArcError::WoundPastPeriod)
                        ),
                        "a/b {a}, overlap {overlap} at {at}: read as an arc"
                    );
                }
            }
        }
        // A window whose overlap reads in the band at both rates (`2ε` at
        // the MAJOR vertex, where the larger semi-axis would overstate it
        // twentyfold) escalates: no reading settles a turn, and the sup
        // does not read it short. Check 2 escalates on the same readings,
        // so no edge certified at this band is such a window.
        for a in [20.0f64, 100.0] {
            let dt = 2.0 * eps;
            let got = conic_of(
                &ellipse(a),
                (-0.5 * dt, core::f64::consts::TAU + 0.5 * dt),
                WALK_ROWS.conic(),
                band,
            );
            assert!(
                matches!(got, Err(ConicArcError::Escalated(_))),
                "a/b {a}: a 2ε overlap at the major vertex escalates"
            );
        }
        // A circle: an overlap in its band escalates, one past it is wound.
        let circle = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(1.0),
        ));
        let tau = core::f64::consts::TAU;
        assert!(matches!(
            conic_of(&circle, (0.0, tau + 5.0 * eps), WALK_ROWS.conic(), band),
            Err(ConicArcError::Escalated(_))
        ));
        assert!(matches!(
            conic_of(&circle, (0.0, tau + 30.0 * eps), WALK_ROWS.conic(), band),
            Err(ConicArcError::WoundPastPeriod)
        ));
    }

    /// **The span rule tags what it can raise**: an elliptic window
    /// over-wound by an overlap in the band at both bounds over it
    /// escalates on its in-band margin — always negative, the refused side,
    /// so its ending is the lever alone; one whose inf over the overlap
    /// reads zero while the sup reads it definitely negative is a straddle
    /// of the two bounds, which also ends in the lever alone and carries no
    /// unreadable-margin note. The bounds over a short overlap are within
    /// the larger semi-axis times its width of each other, so a straddle
    /// needs an overlap of `≈ √(Kε/a)` at a vertex slow enough that the
    /// floor reads it zero: a needle ellipse at its slow vertex. Driven
    /// through `ConicArc::of`; the walk's `carrier_loop` site maps both to
    /// `LoopDecision::ArcSpan` unchanged.
    #[test]
    fn the_span_rule_tags_an_over_wound_margin_and_a_straddle() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let ellipse = |a: f64, b: f64| {
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            ))
        };
        let over = |at: f64, dt: f64| (at - 0.5 * dt, at - 0.5 * dt + core::f64::consts::TAU + dt);
        // Centred at the minor vertex, where the edge's speed is `a`, by an
        // overlap whose length there is mid-band.
        let m = 0.5 * (band.zero() + band.escalate());
        let lever = format!("Recourse: {}", LoopDecision::ArcSpan.lever());
        let fast = over(core::f64::consts::FRAC_PI_2, m / 100.0);
        match conic_of(&ellipse(100.0, 1.0), fast, WALK_ROWS.conic(), band) {
            Err(ConicArcError::Escalated(ReadEscalation {
                escalation: Escalation::Margin,
                diag,
            })) => {
                let v = diag
                    .margin
                    .diagnostic_f64_for_error_text()
                    .value()
                    .expect("an in-band margin");
                assert!(v < 0.0, "over-wound: {v:e}");
                assert_eq!(
                    LoopDecision::ArcSpan.ending(Escalation::Margin, &diag, Reading::AtRest),
                    lever
                );
            }
            _ => panic!("expected an in-band span"),
        }
        // A needle `a = 1`, `b = ε/(2h)` at its slow vertex `θ = 0`, by an
        // overlap `h`: the inf there is the floor `b`, reading `ε/2`, and
        // the sup `b + h/2` reads past `10ε` once `h² ≥ 20ε`.
        for k in [40.0, 80.0] {
            let h = (k * eps).sqrt();
            let carrier = ellipse(1.0, eps / (2.0 * h));
            let span = over(0.0, h);
            let bracket = geom_core::k_stats::Bracket::open();
            let got = conic_of(&carrier, span, WALK_ROWS.conic(), band);
            let recorded = bracket.finish();
            let Err(ConicArcError::Escalated(got)) = got else {
                panic!("overlap √({k}ε): expected a straddle");
            };
            // The window's signed gap to a period, at the sup and at the
            // inf over it, as `ConicArc::of` reads them.
            let extent = Extent::between(span.0, span.1);
            let gap = core::f64::consts::TAU - extent.get();
            let sup = geom::carrier_speed::turn_defect_speed_hi(&carrier, span.0, extent).get();
            let inf = geom::carrier_speed::turn_defect_speed_lo(&carrier, span.0, extent).get();
            assert_straddle(
                got,
                &recorded,
                (
                    LoopDecision::ArcSpan,
                    WALK_ROWS.conic().rows().straddle().erased(),
                    WALK_ROWS.conic().wound().erased(),
                ),
                (gap * sup, gap * inf),
                &format!("overlap √({k}ε)"),
            );
        }
    }

    /// **Which of the turn rule's two rates read an arc short is on no
    /// record.** An ellipse's arc with a gap at its slow vertex, read against
    /// a coarse band: as the gap grows the inf rate reads it zero, then in
    /// the band's gap, then short, while the sup reads it short throughout.
    /// Every one is an arc, as is a box of gaps over which the inf is
    /// undecided, and each records that answer and nothing else. Red where
    /// the rule's verdicts stay: one at a gap the inf reads short, two at one
    /// it reads zero.
    #[test]
    fn which_rate_reads_an_arc_short_is_on_no_record() {
        use geom_core::k_stats::Bracket;
        use geom_core::period::TurnUndecided;
        let band = Band::new(0.1, 0.25).expect("a coarse band");
        let tau = core::f64::consts::TAU;
        let ellipse = |x: f64| {
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(x),
                geom_core::Size::fixture(1.0),
            ))
        };
        let e = ellipse(64.0);
        let span = |gap: f64| (0.5 * gap, tau - 0.5 * gap);
        let recorded = |log: &geom_core::k_stats::Recorded| {
            assert!(log.escalations.is_empty(), "{log:?}");
            // The fixture's own extent is decided beside it.
            let fixture = geom_core::test_support::StandIn::Reading.erased();
            let said = log.verdicts.iter().filter(|v| v.predicate != fixture);
            let said: Vec<_> = said.map(|v| (v.predicate, v.sign)).collect();
            assert_eq!(said, [(LoopRead::ConicWound.erased(), Sign::Zero)]);
        };
        let mut inf = [0usize; 3];
        for gap in [0.095, 0.15, 0.2, 0.3, 0.5] {
            match conic_turn_of(&e, span(gap), WALK_ROWS.conic(), band) {
                Ok(Turn::Short(_)) => inf[2] += 1,
                Err(TurnUndecided {
                    on,
                    sup: Some(Sign::Positive),
                    ..
                }) => inf[usize::from(on == TurnRow::Turn)] += 1,
                other => panic!("gap {gap}: the sup reads it short: {other:?}"),
            }
            let bracket = Bracket::open();
            let got = conic_of(&e, span(gap), WALK_ROWS.conic(), band);
            let log = bracket.finish();
            assert!(matches!(got, Ok(Some(_))), "gap {gap}: an arc");
            recorded(&log);
        }
        assert!(inf.iter().all(|&n| n > 0), "every reading is met: {inf:?}");
        let boxed = {
            use geom_core::{Interval, Real};
            let i = Interval::from_f64;
            let e = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(i(0.0), i(0.0), i(0.0)),
                    Vec3::new(i(0.0), i(0.0), i(1.0)),
                    Vec3::new(i(1.0), i(0.0), i(0.0)),
                ),
                geom_core::Size::fixture(i(64.0)),
                geom_core::Size::fixture(i(1.0)),
            ));
            let half = Interval::from_bounds(0.12, 0.14);
            let span = (half, i(tau) - half);
            let undecided = conic_turn_of(&e, span, WALK_ROWS.conic(), band).is_err();
            assert!(undecided, "the premise: the rule settles no turn");
            let bracket = Bracket::open();
            let got = conic_of(&e, span, WALK_ROWS.conic(), band);
            assert!(matches!(got, Ok(Some(_))), "an arc over the box");
            bracket.finish()
        };
        recorded(&boxed);
    }

    /// **The same at the run's own ε**: an ellipse 100 m long and a fraction
    /// of a millimetre wide, short of a turn by a gap at its slow vertex that
    /// the least speed reads in the band and the greatest reads past it.
    /// The gap, one the least speed reads past the band too, and a box
    /// between them leave one record.
    #[test]
    fn an_arc_short_by_its_greatest_speed_alone_reads_alike_at_the_runs_band() {
        use geom_core::Interval;
        use geom_core::k_stats::Bracket;
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let long = 100.0;
        let wide = 0.9 * (tol.eps() * long).sqrt();
        // A gap the least speed reads `n` of the band's escalation wide.
        let gap = |n: f64| n * band.escalate() / wide;
        fn read<T: Decide>((long, wide): (f64, f64), half: T, band: Band) -> (bool, Vec<Sign>) {
            let at = T::from_f64;
            let (zero, one) = (T::zero(), T::one());
            let e = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(zero, zero, zero),
                    Vec3::new(zero, zero, one),
                    Vec3::new(one, zero, zero),
                ),
                geom_core::Size::fixture(at(long)),
                geom_core::Size::fixture(at(wide)),
            ));
            let span = (half, at(core::f64::consts::TAU) - half);
            let settled = conic_turn_of(&e, span, WALK_ROWS.conic(), band).is_ok();
            let bracket = Bracket::open();
            let got = conic_of(&e, span, WALK_ROWS.conic(), band);
            let log = bracket.finish();
            assert!(matches!(got, Ok(Some(_))), "an arc");
            assert!(log.escalations.is_empty(), "{log:?}");
            let wound = LoopRead::ConicWound.erased();
            let said = log.verdicts.iter().filter(|v| v.predicate == wound);
            let others = geom_core::test_support::StandIn::Reading.erased();
            let left = |p| p != wound && p != others;
            assert!(!log.verdicts.iter().any(|v| left(v.predicate)), "{log:?}");
            (settled, said.map(|v| v.sign).collect())
        }
        let sizes = (long, wide);
        let arc = vec![Sign::Zero];
        assert_eq!(read(sizes, 0.5 * gap(0.5), band), (false, arc.clone()));
        assert_eq!(read(sizes, 0.5 * gap(1.5), band), (true, arc.clone()));
        let boxed = Interval::from_bounds(0.5 * gap(0.7), 0.5 * gap(1.5));
        assert_eq!(read(sizes, boxed, band), (false, arc), "over the box");
    }

    /// **A straddle is one escalation on the frame, carrying the
    /// enclosure of its two bounds** (`k_stats::straddle`), under
    /// `on_frame`: the walk's straddle row, or the question's name where
    /// the reader door records it. The refusal carries `row` and the
    /// enclosure `bounds` the site's own lower
    /// and upper readings give, reaching from within the zero band to past
    /// the escalation band, never a poisoned margin. Its ending is the
    /// decision's lever alone, as before the enclosure was carried: the
    /// straddle's own arm gives it, whatever the margin.
    fn assert_straddle(
        got: ReadEscalation,
        recorded: &geom_core::k_stats::Recorded,
        (decision, row, on_frame): (LoopDecision, geom_core::Predicate, geom_core::Predicate),
        bounds: (f64, f64),
        label: &str,
    ) {
        let ReadEscalation {
            escalation: Escalation::Straddle,
            diag,
        } = got
        else {
            panic!("{label}: expected a straddle, got {got:?}");
        };
        assert_eq!(diag.predicate, row, "{label}");
        let geom_core::ErrorTextReading::Enclosure { lo, hi } =
            diag.margin.diagnostic_f64_for_error_text()
        else {
            panic!("{label}: expected an enclosure, got {:?}", diag.margin);
        };
        let close = |x: f64, y: f64| (x - y).abs() <= 1e-6 * y.abs();
        let band = diag.band;
        // The upper reading is the gap at the foot and, at a searched foot,
        // its reach along the carrier (`geom::one_foot`), well inside the
        // zero.
        let reaching = |x: f64, y: f64| close(x, y) || (y <= x && x <= y + 1e-2 * band.zero());
        assert!(
            close(lo, bounds.0) && reaching(hi, bounds.1),
            "{label}: [{lo:e}, {hi:e}] is the hull of the site's bounds {bounds:?}"
        );
        assert!(
            lo.abs().min(hi.abs()) <= band.zero() && lo.abs().max(hi.abs()) >= band.escalate(),
            "{label}: [{lo:e}, {hi:e}] straddles the band"
        );
        assert!(!diag.terminal_sliver, "{label}");
        assert_eq!(
            recorded.escalations.last().map(|e| e.source),
            Some(Indeterminate {
                predicate: on_frame,
                ..diag
            }),
            "{label}: on the frame"
        );
        assert_eq!(
            decision.ending(Escalation::Straddle, &diag, Reading::AtRest),
            format!("Recourse: {}", decision.lever()),
            "{label}: the lever alone"
        );
    }

    /// **The centre of an ellipse** is `b` from it, exactly the lower
    /// bound there, so it reads `Off` on that bound alone — the Newton
    /// foot, undefined where `∇F` vanishes, is never formed.
    #[test]
    fn an_ellipses_centre_reads_off_on_the_lower_bound() {
        let band = Band::linear(Tol::witness()).unwrap();
        let Ok(Some(k)) = steep(band, (0.0, core::f64::consts::PI)) else {
            panic!("the arc is read");
        };
        assert_eq!(k.hit(Point3::new(0.0, 0.0, 0.0), band), Ok(ConicHit::Off));
    }

    /// The same, in the telemetry: the centre records no `Invalid`
    /// sample, which a `0/0` Newton foot would.
    #[cfg(feature = "probe")]
    #[test]
    fn an_ellipses_centre_records_no_invalid_margin() {
        use geom_core::k_stats::{self, Probe, SampleOutcome};
        let band = Band::linear(Tol::witness()).unwrap();
        let p = |x: f64| <Probe as geom_core::Real>::from_f64(x);
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(p(0.0), p(0.0), p(0.0)),
                Vec3::new(p(0.0), p(0.0), p(1.0)),
                Vec3::new(p(1.0), p(0.0), p(0.0)),
            ),
            geom_core::Size::fixture(p(20.0)),
            geom_core::Size::fixture(p(1.0)),
        ));
        let Ok(Some(k)) = conic_of(
            &carrier,
            (p(0.0), p(core::f64::consts::PI)),
            WALK_ROWS.conic(),
            band,
        ) else {
            panic!("the arc is read");
        };
        k_stats::start_recording();
        let got = k.hit(Point3::new(p(0.0), p(0.0), p(0.0)), band);
        let samples = k_stats::take_samples();
        assert_eq!(got, Ok(ConicHit::Off));
        assert!(
            samples.iter().all(|s| s.outcome != SampleOutcome::Invalid),
            "{samples:?}"
        );
    }

    /// **A straddle, or an `Off` that rests on no undecided reading**: the
    /// reading of a point the carrier's two bounds straddle, `distance`
    /// off the whole carrier (known in closed form). Where the walk over
    /// the arc's span clears the point, an `Off` stands on that
    /// certificate: the point is truly off (`distance` past the band's
    /// zero), the reading's record holds no escalation (the
    /// carrier's straddle superseded), and the closed-form lower bound
    /// (`geom::CarrierRead::Clear`) is not what decided it. Otherwise the
    /// straddle stands
    /// ([`assert_straddle`]). Never `On`.
    fn assert_straddle_or_walked_off(
        got: Result<ConicHit, ReadEscalation>,
        recorded: &geom_core::k_stats::Recorded,
        (bounds, distance, band): ((f64, f64), f64, Band),
        label: &str,
    ) {
        match got {
            Err(got) => assert_straddle(
                got,
                recorded,
                (
                    LoopDecision::Boundary,
                    geom::CarrierRead::Straddle.erased(),
                    geom_brep::SpanRead::On.erased(),
                ),
                bounds,
                label,
            ),
            Ok(ConicHit::Off) => {
                assert!(
                    distance > band.zero(),
                    "{label}: an Off of a point {distance:e} off the carrier"
                );
                assert!(
                    recorded.escalations.is_empty(),
                    "{label}: an Off resting on an undecided reading: {:?}",
                    recorded.escalations
                );
                assert!(
                    bounds.0 < band.escalate(),
                    "{label}: an Off the closed-form lower bound decides: {bounds:?}"
                );
            }
            Ok(got) => panic!("{label}: expected a straddle or a walked Off, got {got:?}"),
        }
    }

    /// The lower bound and the upper bound `ConicArc::hit` reads on the
    /// distance from the ellipse of semi-axes `a` (along x) and `b` to the
    /// point `x` out along its major axis: the Hessian-bounded root of the
    /// implicit form, and the distance to the Newton foot, the vertex.
    fn major_vertex_bounds(a: f64, b: f64, x: f64) -> (f64, f64) {
        let u = x / a;
        let f = u.powi(2) - 1.0;
        let g = 2.0 * u / a;
        let small = a.min(b);
        let lower = 2.0 * f.abs() / (g + (g.powi(2) + 4.0 * f.abs() / small.powi(2)).sqrt());
        (lower, x - a)
    }

    /// **An ellipse bending tighter than the band** (`b²/a = ε/100`): at
    /// its major vertex the lower bound on a point `kε` out reads within
    /// the zero band while the upper bound — here the distance itself —
    /// reads definitely beyond it. The answer escalates as a straddle of
    /// the two ([`assert_straddle`]), or is `Off` where the walk over the
    /// arc's span `(0, τ)` clears the point, as `geom_brep`'s
    /// `Span::read` reads it before any place (its early clearance) at
    /// ε 1e-6 ([`assert_straddle_or_walked_off`]). It is never `On`,
    /// which reading ON off the lower bound would give.
    #[test]
    fn an_ellipse_tighter_than_the_band_straddles_or_is_walked_off() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        for a in [1.0, 4.0] {
            let b = (a * eps / 100.0).sqrt();
            let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            ));
            let Ok(Some(k)) = conic_of(
                &carrier,
                (0.0, core::f64::consts::TAU),
                WALK_ROWS.conic(),
                band,
            ) else {
                panic!("a {a}: the full ellipse is read");
            };
            for out in [15.0, 20.0, 40.0] {
                let bracket = geom_core::k_stats::Bracket::open();
                let q = Point3::new(a + out * eps, 0.0, 0.0);
                let got = k.hit(q, band);
                let recorded = bracket.finish();
                assert_straddle_or_walked_off(
                    got,
                    &recorded,
                    (major_vertex_bounds(a, b, a + out * eps), out * eps, band),
                    &format!("a {a}, {out}ε"),
                );
            }
        }
    }

    /// The ellipse of semi-axes `a` along x and `b` along y about the
    /// origin in `z = 0`, stored with `b` in `major` (`u_ref` along y),
    /// as STEP import may store it: `geom::Curve3::Ellipse` certifies the
    /// semi-axes positive, not ordered. Its parameter runs a quarter
    /// turn behind the `a`-in-`major` storage's.
    fn stored_minor_first(a: f64, b: f64) -> geom::Curve3<f64> {
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            geom_core::Size::fixture(b),
            geom_core::Size::fixture(a),
        ))
    }

    /// **[`an_ellipse_tighter_than_the_band_straddles_or_is_walked_off`],
    /// stored minor first.** The lower bound's Hessian term is the SMALLER semi-axis
    /// whichever field holds it; read off `b` (here the larger), it
    /// over-states the distance and reads the point `Off` on the
    /// closed-form bound, which an `Off` here never rests on: it stands
    /// only on the walk over the span ([`assert_straddle_or_walked_off`]).
    #[test]
    fn an_ellipse_stored_minor_first_tighter_than_the_band_straddles_or_is_walked_off() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let (a, b) = (1.0, (eps / 100.0).sqrt());
        let carrier = stored_minor_first(a, b);
        let Ok(Some(k)) = conic_of(
            &carrier,
            (0.0, core::f64::consts::TAU),
            WALK_ROWS.conic(),
            band,
        ) else {
            panic!("the full ellipse is read");
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let q = Point3::new(a + 20.0 * eps, 0.0, 0.0);
        let got = k.hit(q, band);
        let recorded = bracket.finish();
        assert_straddle_or_walked_off(
            got,
            &recorded,
            (major_vertex_bounds(a, b, a + 20.0 * eps), 20.0 * eps, band),
            "stored minor first",
        );
    }

    /// **[`an_over_wound_ellipse_window_is_not_an_arc`]'s population,
    /// stored minor first**: never an arc.
    #[test]
    fn an_over_wound_ellipse_window_stored_minor_first_is_not_an_arc() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        for a in [14.0f64, 20.0, 100.0] {
            for overlap in [30.0 * eps, 100.0 * eps] {
                for at in [
                    core::f64::consts::FRAC_PI_2,
                    0.0,
                    core::f64::consts::FRAC_PI_4,
                ] {
                    let speed = (a.powi(2) * at.sin().powi(2) + at.cos().powi(2)).sqrt();
                    let dt = overlap / speed;
                    let start = at - 0.5 * dt - core::f64::consts::FRAC_PI_2;
                    let span = (start, start + core::f64::consts::TAU + dt);
                    let got = conic_of(&stored_minor_first(a, 1.0), span, WALK_ROWS.conic(), band);
                    assert!(
                        matches!(
                            got,
                            Err(ConicArcError::Escalated(_) | ConicArcError::WoundPastPeriod)
                        ),
                        "a/b {a}, overlap {overlap} at {at}: read as an arc"
                    );
                }
            }
        }
    }

    /// What a conic span reads as, the question `ConicArc::of` asks
    /// ("not over"): wound past a period, escalated (on a margin or a
    /// straddle), or an arc with its turn — short (`Positive`), whole
    /// (`Zero`) or unsettled (`None`).
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum SpanRead {
        Wound,
        Escalated(Escalation),
        Arc(Option<Sign>),
    }

    /// **The oracle**: `ConicArc::of`'s span rule as it was spelled before
    /// the turn rule (`geom_core::period`), bit for bit — generic over the
    /// scalar as it was, so its trigonometry and arithmetic are `Real`'s —
    /// but for the arc it builds.
    fn old_span_rule<T: Decide>(
        carrier: &geom::Curve3<T>,
        (t0, t1): (T, T),
        band: Band,
    ) -> SpanRead {
        use geom_core::Decided;
        use geom_core::k_stats::decide_reported;
        let rows = WALK_ROWS.conic();
        let (ellipse, a, b) = match *carrier {
            geom::Curve3::Circle(circle) => {
                let radius = circle.radius();
                (false, radius, radius)
            }
            geom::Curve3::Ellipse(ellipse) => {
                let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                (true, semi_u, semi_v)
            }
            _ => unreachable!("a conic fixture"),
        };
        let lever = a.min(b);
        let gap = T::tau() - (t1 - t0);
        let low = decide_reported(
            rows.rows().turn(),
            Margin::metered(gap, geom_core::InfSpeed::new(lever)),
            band,
        );
        if let Ok(Decided {
            sign: Sign::Negative,
            ..
        }) = low
        {
            return SpanRead::Wound;
        }
        let (sm, cm) = (t0 - gap * T::from_f64(0.5)).sin_cos();
        let speed =
            ((a * sm).powi(2) + (b * cm).powi(2)).sqrt() + a.max(b) * gap.abs() * T::from_f64(0.5);
        if ellipse
            && let Ok(Decided {
                sign: Sign::Negative,
                ..
            }) = decide_reported(
                rows.rows().turn(),
                Margin::metered_sup(gap, geom_core::SupSpeed::new(speed)),
                band,
            )
        {
            return SpanRead::Escalated(match low {
                Err(_) => Escalation::Margin,
                Ok(_) => Escalation::Straddle,
            });
        }
        SpanRead::Arc(low.map(|d| d.sign).ok())
    }

    /// The span as `ConicArc::of` now reads it.
    fn new_span_rule(carrier: &geom::Curve3<f64>, span: (f64, f64), band: Band) -> SpanRead {
        match conic_of(carrier, span, WALK_ROWS.conic(), band) {
            Err(ConicArcError::WoundPastPeriod) => SpanRead::Wound,
            Err(ConicArcError::Escalated(e)) => SpanRead::Escalated(e.escalation),
            Ok(Some(_)) => {
                let turn = conic_turn_of(carrier, span, WALK_ROWS.conic(), band).ok();
                SpanRead::Arc(turn.and_then(Turn::within).map(|turn| match turn {
                    geom_core::period::Within::Short => Sign::Positive,
                    geom_core::period::Within::Whole => Sign::Zero,
                }))
            }
            Ok(None) => unreachable!("a conic fixture"),
        }
    }

    /// **The turn rule agrees with the span rule it replaced** (the
    /// charter's agreement test), on the cases the rule was written for:
    /// a full turn, and a period over-wound (`+`) or short (`−`) by
    /// `{0.5, 0.9, 3, 20}·ε` of the inf rate's and of the sup rate's
    /// length, on a circle of radius 1 and 0.01 and on an `a = 16, b = 1`
    /// ellipse with the defect centred at its fast (`π/2`) and its slow
    /// (`0`) side. (At `a/b = 16` no case lands on a band edge.)
    ///
    /// **The expected deltas**, each listed below and nowhere hidden:
    /// - on the ellipse's fast side, where the floor `1` reads the defect
    ///   sixteen times short of its length and the inf over the defect
    ///   reads it at about its length: an overlap of `0.9` and `3` of the
    ///   floor's length and `20` of the sup's, which escalated, is wound
    ///   past a period; a short span by as much, which read as a whole
    ///   turn or an unsettled one, reads as an arc short of a turn;
    /// - every span the sup does not read definitely positive while no
    ///   reading settles a turn — a headroom in the band on a circle
    ///   (`3` of either rate, either side) and on the ellipse's slow side,
    ///   or the ellipse's fast side with the inf `Zero` and the sup in the
    ///   band (`0.5` of the inf's, `3` of the sup's) — was an arc and now
    ///   escalates on its margin: "not over" admits an undecided reading
    ///   only where the sup reads the headroom definitely positive
    ///   ([`TurnUndecided::not_over_at_sup`]). A certified edge read at
    ///   its certification's band reaches none of these: check 2 reads
    ///   the same turn and would have escalated it.
    ///
    /// A reversed span no longer reaches the rule: the extent door
    /// refuses it, where the old rule read headroom `τ + |Δ|` and an arc.
    #[test]
    fn the_turn_rule_agrees_with_the_old_conic_span_rule() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let tau = core::f64::consts::TAU;
        let half_pi = core::f64::consts::FRAC_PI_2;
        let circle = |radius: f64| {
            geom::Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(radius),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(16.0),
            geom_core::Size::fixture(1.0),
        ));
        // (name, carrier, defect centre, inf rate, sup rate at the centre)
        let fixtures = [
            ("circle r=1", circle(1.0), 0.0, 1.0, 1.0),
            ("circle r=0.01", circle(0.01), 0.0, 0.01, 0.01),
            ("ellipse fast", ellipse.clone(), half_pi, 1.0, 16.0),
            ("ellipse slow", ellipse, 0.0, 1.0, 1.0),
        ];
        let arc_zero = SpanRead::Arc(Some(Sign::Zero));
        let arc_short = SpanRead::Arc(Some(Sign::Positive));
        let unsettled = SpanRead::Arc(None);
        let wound = SpanRead::Wound;
        // (fixture, rate, k, over) → (old, new)
        let escalated = SpanRead::Escalated(Escalation::Margin);
        let straddle = SpanRead::Escalated(Escalation::Straddle);
        let mut deltas = vec![
            (("ellipse fast", "inf", 0.5, true), (arc_zero, escalated)),
            (("ellipse fast", "inf", 0.5, false), (arc_zero, escalated)),
            (("ellipse fast", "inf", 0.9, true), (straddle, wound)),
            (("ellipse fast", "inf", 0.9, false), (arc_zero, arc_short)),
            (("ellipse fast", "inf", 3.0, true), (escalated, wound)),
            (("ellipse fast", "inf", 3.0, false), (unsettled, arc_short)),
            (("ellipse fast", "sup", 3.0, true), (arc_zero, escalated)),
            (("ellipse fast", "sup", 3.0, false), (arc_zero, escalated)),
            (("ellipse fast", "sup", 20.0, true), (escalated, wound)),
            (("ellipse fast", "sup", 20.0, false), (unsettled, arc_short)),
        ];
        for name in ["circle r=1", "circle r=0.01", "ellipse slow"] {
            for rate in ["inf", "sup"] {
                for over in [true, false] {
                    deltas.push(((name, rate, 3.0, over), (unsettled, escalated)));
                }
            }
        }
        let mut seen = 0;
        for (name, carrier, centre, inf, sup) in &fixtures {
            let full = (*centre, centre + tau);
            assert_eq!(
                new_span_rule(carrier, full, band),
                old_span_rule(carrier, full, band),
                "{name}: a full turn"
            );
            for (rate_name, rate) in [("inf", *inf), ("sup", *sup)] {
                for k in [0.5, 0.9, 3.0, 20.0] {
                    for over in [true, false] {
                        let defect = if over {
                            k * eps / rate
                        } else {
                            -k * eps / rate
                        };
                        let t0 = centre - 0.5 * defect;
                        let span = (t0, t0 + tau + defect);
                        let (old, new) = (
                            old_span_rule(carrier, span, band),
                            new_span_rule(carrier, span, band),
                        );
                        let case = (*name, rate_name, k, over);
                        match deltas.iter().find(|(c, _)| *c == case) {
                            Some((_, want)) => {
                                seen += 1;
                                assert_eq!((old, new), *want, "{case:?}: the listed delta");
                            }
                            None => assert_eq!(new, old, "{case:?}: unlisted"),
                        }
                    }
                }
            }
        }
        assert_eq!(seen, deltas.len(), "every listed delta is a case");
        let reversed = (1.0, 0.0);
        assert_eq!(
            old_span_rule(&circle(1.0), reversed, band),
            SpanRead::Arc(Some(Sign::Positive)),
            "the old rule read a reversed span as an arc"
        );
        assert!(
            matches!(
                Extent::forward(
                    geom_core::test_support::StandIn::Reading,
                    reversed.0,
                    reversed.1,
                    geom_core::InfSpeed::new(1.0),
                    band
                ),
                Err(geom_core::period::NotForward::Reversed(_))
            ),
            "the extent door refuses it"
        );
    }

    /// **A span moves class over a dense band-edge sweep only from an arc
    /// to a margin escalation** (review R1's row, against the real
    /// `ConicArc`): wound, escalated on a margin, escalated on a straddle,
    /// or an arc — the class the old rule gave every forward span, at three
    /// bands, on circles and on ellipses from `a/b = 1.5` to `1000` stored
    /// either way round, the defect centred around the carrier and sized
    /// in steps of `0.1ε` of three rates. The moves are the listed deltas'
    /// classes in `the_turn_rule_agrees_with_the_old_conic_span_rule`: an
    /// undecided turn the sup does not read definitely short, which the
    /// old rule kept as an arc, escalates on its margin; an overlap the
    /// inf over the defect reads definitely past, which the floor read in
    /// the band or `Zero`, is wound past a period rather than escalated;
    /// and an overlap the floor read `Zero` and the inf over the defect
    /// reads in the band escalates on its margin rather than a straddle.
    /// Each move occurs.
    #[test]
    fn no_conic_span_moves_class_over_a_band_edge_sweep() {
        let class = |read: SpanRead| match read {
            SpanRead::Arc(_) => SpanRead::Arc(None),
            other => other,
        };
        let tau = core::f64::consts::TAU;
        let mut moved = Vec::new();
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for (a, b, ellipse) in [
                (1.0, 1.0, false),
                (0.01, 0.01, false),
                (250.0, 250.0, false),
                (1.5, 1.0, true),
                (16.0, 1.0, true),
                (20.0, 1.0, true),
                (1.0, 20.0, true),
                (100.0, 1.0, true),
                (1000.0, 1.0, true),
            ] {
                let carrier = if ellipse {
                    geom::Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(
                            Point3::new(0.0, 0.0, 0.0),
                            Vec3::new(0.0, 0.0, 1.0),
                            Vec3::new(1.0, 0.0, 0.0),
                        ),
                        geom_core::Size::fixture(a),
                        geom_core::Size::fixture(b),
                    ))
                } else {
                    geom::Curve3::circle(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        geom_core::Size::fixture(a),
                        Vec3::new(1.0, 0.0, 0.0),
                    )
                };
                for centre in [0.0f64, 0.3, core::f64::consts::FRAC_PI_2, 2.5, -1.2] {
                    let at = ((a * centre.sin()).powi(2) + (b * centre.cos()).powi(2)).sqrt();
                    for rate in [a.min(b), at, a.max(b)] {
                        for i in 0..=240 {
                            for k in [f64::from(i) * 0.1, f64::from(i) * 0.1 + 0.0137] {
                                for sign in [1.0, -1.0] {
                                    let defect = sign * k * eps / rate;
                                    let t0 = centre - 0.5 * defect;
                                    let span = (t0, t0 + tau + defect);
                                    let old = class(old_span_rule(&carrier, span, band));
                                    let new = class(new_span_rule(&carrier, span, band));
                                    if old != new {
                                        moved.push((eps, a, b, centre, k, sign, old, new));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let (margin, straddle) = (
            SpanRead::Escalated(Escalation::Margin),
            SpanRead::Escalated(Escalation::Straddle),
        );
        let listed = [
            (SpanRead::Arc(None), margin),
            (margin, SpanRead::Wound),
            (straddle, SpanRead::Wound),
            (straddle, margin),
        ];
        let other: Vec<_> = moved
            .iter()
            .filter(|m| !listed.contains(&(m.6, m.7)))
            .collect();
        assert!(other.is_empty(), "{:#?}", &other[..other.len().min(20)]);
        for pair in listed {
            assert!(
                moved.iter().any(|m| (m.6, m.7) == pair),
                "the listed move {pair:?} occurs"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod spline_cap_rows {
    use super::*;
    use crate::contain::FaceContainment;
    use crate::entity::FaceKey;
    use crate::euler::{MefSite, MevSite};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};
    use geom_core::Tol;

    /// The cubic over `(0, 0), (1, 3), (3, 3), (4, 0)` in the `z = 0`
    /// plane — its top `(2, 2.25)` at `t = ½` — and the cap it closes
    /// with its chord, on a flat spline sheet that holds the cubic as
    /// an iso line. The control net's ball, about `(2, 1.5)` with
    /// radius `2.5`, holds every point the rows below ask.
    fn spline_cap() -> (Body<f64>, FaceKey, LoopKey, EdgeKey, geom::Curve3<f64>) {
        let p = |x, y| Point3::new(x, y, 0.0);
        let cubic =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3);
        cap_under(
            &cubic.unwrap(),
            &[p(0.0, 0.0), p(1.0, 3.0), p(3.0, 3.0), p(4.0, 0.0)],
        )
    }

    /// [`spline_cap`] over the spline of `knots`, on `[0, 1]`, and `ctrl`.
    pub(crate) fn cap_under<T: Decide + crate::props::AtRestPolicy + geom_core::SpanLocate>(
        knots: &geom_core::spline::KnotVector,
        ctrl: &[Point3<T>],
    ) -> (Body<T>, FaceKey, LoopKey, EdgeKey, geom::Curve3<T>) {
        let tol = Tol::witness();
        let at = |k: &geom_core::spline::KnotVector| {
            geom_core::spline::Knots::from(k.clone()).fixture_at(T::from_f64)
        };
        let (first, last) = (ctrl[0], ctrl[ctrl.len() - 1]);
        let spline = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(at(knots), ctrl.to_vec(), vec![T::one(); ctrl.len()]).unwrap(),
        ));
        let mut body = Body::<T>::new();
        let seed = body
            .mvfs(first, geom_brep::FaceSense::ALONG)
            .expect("a seed");
        let sheet = body.add_surface(geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(
                at(&geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()),
                at(knots),
                ctrl.iter()
                    .copied()
                    .chain(ctrl.iter().map(|c| *c - Vec3::unit_y() * T::from_f64(5.0)))
                    .collect(),
                vec![T::one(); 2 * ctrl.len()],
            )
            .unwrap(),
        )));
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                last,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::iso(
                        sheet,
                        T::zero(),
                        T::zero(),
                        T::one(),
                        T::zero(),
                        T::one(),
                    ),
                    carrier: geom_brep::StatedCurve::new(spline.clone()),
                    param_start: T::zero(),
                    param_end: T::one(),
                },
                tol,
            )
            .expect("the spline arc");
        let cap = body
            .mef(
                MefSite::Chords {
                    he1: arc.he_minus,
                    he2: arc.he_plus,
                },
                EdgeCurveSpec::line_between(last, first),
                crate::euler::FaceSurface::Shared {
                    key: sheet,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .expect("the chord closes the cap");
        let outer = body.get_face(cap.face).expect("the cap").outer;
        (body, cap.face, outer, arc.edge, spline)
    }

    /// Passes of [`to_and_fro`]'s spline that outrun its halving. A count of the
    /// form `4n + 2`, as ten is: its middle pass runs the way whose left is into
    /// the cap, so that the edge's own line is tried from there.
    pub(crate) const RUNS_OUT: u32 = 202;

    /// A plane cap under a spline that runs to and fro `spans` times over one
    /// segment, ten times the band's top over the origin: [`RUNS_OUT`]
    /// outruns the halving's budget there, and ten does not. The segment's
    /// length is a multiple of that height, so that the halving meets the band
    /// at no ε. The cap's chord is as far under the origin, or, where `deep`, as
    /// far as the segment is long.
    pub(crate) fn to_and_fro<T: Decide + crate::props::AtRestPolicy + geom_core::SpanLocate>(
        spans: u32,
        deep: bool,
    ) -> (Body<T>, FaceKey) {
        let height = 10.0 * Band::linear(Tol::witness()).unwrap().escalate();
        let long = 1e6 * height;
        let p = |x: f64, y| Point3::new(x * long, y, 0.0).map(T::from_f64);
        let fro = (0..=spans).map(|i| p(if i % 2 == 0 { -1.0 } else { 2.0 }, height));
        let under = if deep { -long } else { -height };
        let ctrl: Vec<_> = core::iter::once(p(-9.0, under))
            .chain(fro)
            .chain([p(9.0, under)])
            .collect();
        let last = (ctrl.len() - 1) as f64;
        let places = (0..ctrl.len()).map(|i| i as f64 / last);
        let knots = core::iter::once(0.0).chain(places).chain([1.0]).collect();
        let knots = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
        let (mut body, face, ..) = cap_under(&knots, &ctrl);
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x()),
        };
        let sense = geom_brep::FaceSense::ALONG;
        let plane = crate::euler::FaceSurface::New {
            surface: plane,
            sense,
        };
        body.set_face_surface_unvouched_for_tests(face, plane)
            .unwrap();
        (body, face)
    }

    /// **A planar face bounded by a spline edge is read inside its
    /// control net's ball**, by the walk and by the boolean's face
    /// containment (whose boundary pre-pass reads the edge through
    /// [`LoopEdge::contact`]): under the top and over the chord is in,
    /// over the top and under the chord out, a point of the arc on it.
    /// Each refused `Uncrossable { carrier: Spline }` before the spline
    /// had a row.
    #[test]
    fn a_spline_cap_is_read_inside_its_control_ball() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, face, outer, edge, spline) = spline_cap();
        let z = Vec3::unit_z();
        let on = spline.eval(0.3);
        for (name, q, walk, face_wise) in [
            (
                "under the top",
                Point3::new(2.0, 2.2, 0.0),
                LoopContainment::In,
                FaceContainment::In,
            ),
            (
                "near the chord",
                Point3::new(2.0, 0.1, 0.0),
                LoopContainment::In,
                FaceContainment::In,
            ),
            (
                "near an end",
                Point3::new(0.1, 0.1, 0.0),
                LoopContainment::In,
                FaceContainment::In,
            ),
            (
                "over the top",
                Point3::new(2.0, 2.3, 0.0),
                LoopContainment::Out,
                FaceContainment::Out,
            ),
            (
                "under the chord",
                Point3::new(2.0, -0.5, 0.0),
                LoopContainment::Out,
                FaceContainment::Out,
            ),
            (
                "beside the arc",
                Point3::new(0.2, 1.0, 0.0),
                LoopContainment::Out,
                FaceContainment::Out,
            ),
            (
                "on the arc",
                on,
                LoopContainment::OnBoundary,
                FaceContainment::OnEdge(edge),
            ),
        ] {
            assert_eq!(
                point_in_loop(
                    &body,
                    outer,
                    geom::Frame::new(Point3::origin(), z, Vec3::unit_x()),
                    q,
                    band
                ),
                Ok(walk),
                "{name}: the walk"
            );
            assert_eq!(
                crate::contain::contfp(&body, face, z, q, band),
                Ok(face_wise),
                "{name}: the face's containment"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod arc_ball_rows {
    use super::*;
    use geom::cover::ParamWindow;

    /// **A short arc at the end of a long ellipse's major axis has a ball
    /// of its own size.** A seam split `10⁻⁷` off a unit wall's tangent
    /// plane cuts an ellipse of semi-major `10⁷`, of which the side keeps
    /// the arc about `v` up to height 1. Its carrier's ball is `10⁷`
    /// across; its arc's cover's holds each of its points and is under
    /// 3 m.
    #[test]
    fn a_short_arc_of_a_long_ellipse_has_a_ball_of_its_own_size() {
        let (a, b) = (1e7, 1.0);
        let center = Point3::new(1.0, 0.0, 0.0) + Vec3::new(0.0, 0.0, a);
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(center, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0)),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        let span = (-4.5e-4, 4.5e-4);
        let (mid, radius) = carrier
            .cover_over(ParamWindow::new(span.0, span.1))
            .unwrap_or_else(|_| panic!("an ellipse's arc has a cover"))
            .ball();
        assert!(radius < 3.0, "the arc's ball is of its size: {radius}");
        for k in 0..=64 {
            let t = span.0 + (span.1 - span.0) * f64::from(k) / 64.0;
            let gap = (carrier.eval(t) - mid).norm();
            assert!(
                gap <= radius,
                "the arc's point at {t} lies {gap} out, past {radius}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod lone_loop_rows {
    use geom_core::Tol;

    use super::PointInLoopError;
    use crate::entity::LoopBoundary;

    /// **A lone-vertex loop is refused under its own name**, not as a
    /// loop that does not walk. Red where it read
    /// [`PointInLoopError::CorruptLoop`].
    #[test]
    fn a_lone_loop_is_no_polygon() {
        let (body, _, lone) = crate::test_support_fixtures::box_with_a_lone_ring(Tol::witness());
        let ring = body
            .loops
            .iter()
            .find(|(_, l)| l.boundary == LoopBoundary::Empty { vertex: lone })
            .map(|(k, _)| k)
            .expect("the ring");
        let band = geom_core::Band::linear(Tol::witness()).expect("a band");
        let q = geom_core::Point3::origin();
        let plane = geom::Frame::new(
            q,
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
        );
        assert_eq!(
            super::point_in_loop(&body, ring, plane, q, band).err(),
            Some(PointInLoopError::LoneLoop { r#loop: ring }),
            "the ring read as a loop"
        );
    }
}
