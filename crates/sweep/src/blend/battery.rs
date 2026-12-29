//! **The validity-predicate battery** — C8's binding order, run over
//! the INPUTS before a single surface is minted.
//!
//! Each predicate below is a named Q1 trilean through the crate's
//! [`decide`](crate::swept::decide) funnel, with a margin in METERS at a named lever
//! arm (never a raw dimensionless quantity — a sin or a determinant
//! only becomes classifiable once it is folded against a length the
//! user can reason about). `Positive` proceeds, `Zero` and `Negative`
//! refuse typed with the margin as payload, and an in-band or
//! poisoned margin escalates through [`super::BlendError::Escalated`]
//! carrying the SAME recourse sentence as the definite arm — the
//! two-tolerance shape (D4 ¶1 addendum), on every arm, including the
//! definite ones. Predicate 5, each requested edge's wedge, is the one
//! read through another door: the edge's wedge fold
//! (`topo::edge_wedge`), which decides each corner's sign as a choice
//! (`geom_brep::WedgeRead::Sign`), and whose in-band or mixed
//! reading refuses as [`super::BlendError::WedgeUnsettled`].
//!
//! The file holds:
//!
//! - the request ([`BlendRequest`]) and [`run_battery`] with the
//!   [`BatteryVerdict`] it returns;
//! - the predicates, with the arm dispatch each link resolves through
//!   ([`resolve_link`]), the turn readings predicate 6 decides on
//!   ([`TurnReading`], [`turn_verdict`]) and the junction verdict, one
//!   support pair or two, which every junction reader shares
//!   ([`SupportPairs`]);
//! - the refusal-payload helpers every predicate writes its margin
//!   through ([`measured`], [`classified`]);
//! - the geometry readers the predicates share with the reach and the
//!   planar plan ([`outward`], [`carrier_of`]), and
//!   the face-corner reading at a band's end vertex the surgery shares
//!   ([`cap_incidence`]);
//! - the [`Convexity`] re-export and the readers that turn a stored
//!   convexity into a sense, a signed radius or a side
//!   ([`blend_sense`], [`signed`], [`ball_side`], [`sided`]), read
//!   mostly by the arms and the planar plan.
//!
//! What the predicates read and hand on is modelled beside it: the
//! links and the chains walked from them in [`super::chain`], the band
//! ends predicate 6 decides in [`super::band_end`].
//!
//! # The ordering claim, stated so it can be attacked
//!
//! The claim this module makes is: **if [`run_battery`] returns
//! `Ok`, its bands exist, minted from the numbers every predicate
//! read.** It is kept honest structurally rather than by hope:
//!
//! - The battery resolves each link's analytic ARM first
//!   ([`super::arms`]) and refuses typed on any support pair the
//!   arms do not cover. So "the constructor met a case the battery
//!   did not consider" cannot happen: the battery enumerates the
//!   cases.
//! - The arm returns a record of numbers, and the battery holds only
//!   records: the setbacks predicate 2 refuses on are the record's,
//!   and the one post-battery mint states the band and its trimlines
//!   from that same record. There is no second copy of the geometry to
//!   drift, and no entity before the battery passes.
//! - The ring-torus condition (`s > r`) is predicate 3's margin, and a
//!   torus's ring is minted only from predicate 3's token for that
//!   link's own spine, tube and band — a fact
//!   `m5_pr12_battery::p3_spine_regularity_refuses_before_the_torus_is_minted`
//!   pins from the refusal's side.
//! - The mint's own refusals are the sizes no predicate decides: a
//!   trim circle's radius ([`BlendError::ComputedSize`]).

use geom::Surface;
use geom::cover::{Core, Cover};
use geom::{Curve3, EllipseInvalid};
use geom_brep::{Convexity, ExtentBall, SurfaceSide};
use geom_core::UnitVec3;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{
    Band, Bounds, Decide, Ends, Lever, Margin, MarginDiag, OrthonormalizeError, Point3, Real, Sign,
    Size, Vec3,
};
use topo::{Body, EdgeKey, EntityId, FaceKey, SolidKey, SurfaceKey, VertexKey};

use super::arms::{
    ArmRecord, BallSection, BandRecord, Banded, BlendArm, Branch, Meridian, RegularSpine,
    Regulated, RevolvedForm, RimStation, Ruling, Spine, SupportTrace, TrimRecord, TrimShape,
    Unminted, Unregulated, chamfer_setback_point, chamfer_strip, coaxial_chamfer,
    coaxial_chamfer_feet, inward_unit, line_meet, offset_room, plane_plane_blend,
    plane_sphere_blend, plane_sphere_room, refused_at, setback_room,
};
use super::band_end::{
    BandEnd, CutOffs, EndSection, MixedVertex, Overrun, RoundCorner, Turn, TurnMeet, TurnRunOut,
};
use super::build::fan_at;
use super::chain::{
    Chain, ChainClosure, ContactLink, EdgeSite, Link, LinkAt, LinkSite, Meet, break_at_turns,
    walk_chains,
};
use super::junction::JUNCTION_NO_HOST;
use super::open::end_face::CycleReading;
use super::seam::{Seam, SeamProfile, SeamRim};
use super::surgery::{
    certified_curve, disagrees, invariant_broken, scaffolding, strip_frame, strip_reading,
    strip_ring, surface_missed, unbuilt_chain, unbuilt_end, unbuilt_geometry, unresolved, unwalked,
};
use super::trihedron::{Misread, Trihedron, VALENCE, shared_face};
use super::{
    BlendDecision, BlendError, BlendKind, BlendSite, ClassifiedMargin, KnifeRefusal, OddEdge,
    PairMiss, UnbuiltEnd, UnsettledWedge, carrier_frame_refused, classify, classify_positive,
    classify_reported,
};

/// **Does this scalar hold nondegenerate brackets?** — which is the
/// same question as "which [`MarginDiag`] arm does its classifier
/// speak", asked without classifying anything.
///
/// `f64` and `Interval` present a thin reading identically (`lo ==
/// hi`) and spell it differently: `f64::sign_within` reports a reading
/// it cannot classify as [`MarginKind::Value`](geom_core::MarginKind::Value), `Interval`'s reports
/// one as [`MarginKind::Enclosure`](geom_core::MarginKind::Enclosure) even when the enclosure is a point
/// (`geom-core`'s interval suite pins the pair `Value(m)` /
/// `Enclosure { lo: m, hi: m }` for one margin at the two scalars). So
/// the shape cannot be read off the bracket, and the payload has to
/// know which kind of scalar it is on.
///
/// **Why this is arithmetic and not a trial classification.** The
/// obvious probe — classify a value the band cannot decide and read
/// the spelling off the `Indeterminate` — goes through
/// [`Decide::sign_within`], and at the probe scalar that path WRITES A
/// K-TELEMETRY SAMPLE against the ambient predicate name
/// (`k_stats::classify` sets the name, the probe scalar's
/// `sign_within` records under it). A payload constructor is not a
/// decision and must not appear in the K corpus: the first spelling of
/// this function put 1398 synthetic in-band samples into the
/// convexity sign's population, every one of them the band
/// midpoint it had just invented, and `k-lint`'s rule 1 failed the
/// run. Measuring the type instead of classifying a value keeps the
/// corpus a record of decisions the kernel actually made.
///
/// **The measurement.** One third is not a dyadic rational, so a
/// correctly-rounded enclosure of it is strictly wider than a point,
/// while an `f64` quotient is one number. Nothing else about the
/// constant matters, and no classifier, band or predicate name is
/// involved. The answer is a property of `T` alone — it is the same
/// for every value and every call — so the branch is on the TYPE, not
/// on any geometry, which is what evaluation code is forbidden to
/// branch on.
///
/// The bound is `Bounds` alone and deliberately: `Bounds: Real`, so
/// the constructor and the division come with it, and
/// `scripts/gates/no-extra-real-bounds.sh` forbids naming `Real`
/// again beside another bound.
// sole-bounds: selection — asks whether the SCALAR brackets anything, by dividing one by three and
// comparing the ends: wide at an enclosure scalar, a point at `f64`. The answer is a property of
// the TYPE — identical for every value, so locally constant in the strongest possible sense
// (DL5(b)) — and it selects which `MarginDiag` arm a payload speaks, never what a predicate
// decided. It is arithmetic rather than a trial classification precisely so that a payload
// constructor writes no K-telemetry sample
fn holds_enclosures<T: Bounds>() -> Spelling {
    let third = T::from_f64(1.0) / T::from_f64(3.0);
    if third.ends().is_some_and(|e| e.lo() < e.hi()) {
        Spelling::Enclosure
    } else {
        Spelling::Value
    }
}

/// Which [`MarginDiag`] arm a scalar's classifier speaks. A two-state
/// answer to a two-state question, so the question can be asked
/// without minting a `MarginDiag` that carries no reading yet.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Spelling {
    /// This scalar reports a reading as one number.
    Value,
    /// This scalar reports a reading as an enclosure, point or not.
    Enclosure,
}

/// A quantity a refusal reports, in the shape its own scalar's
/// classifier would have reported it.
///
/// Both ends are read, so an interval quantity arrives as the
/// enclosure it is rather than as one endpoint of it, and a thin
/// interval enclosure stays an enclosure — because that is what
/// `Interval::sign_within` calls it. The read is the M5 PR 12 seam's
/// own (a bracket read feeding an error payload, deciding nothing,
/// `Bounds`' delegation rule (a)); which VARIANT carries it is not
/// read off the bracket at all but asked of the scalar, by
/// [`holds_enclosures`].
// sole-bounds: payload — the one bracket read behind every blend refusal payload: both ends into a
// `MarginDiag` and stop, so a refusal reports the enclosure its scalar held rather than one
// endpoint of it. Nothing downstream branches on it
pub(crate) fn measured<T: Bounds>(value: T) -> MarginDiag {
    let Some((lo, hi)) = value.ends().map(Ends::pair) else {
        return MarginDiag::INVALID;
    };
    match holds_enclosures::<T>() {
        Spelling::Value => MarginDiag::value(lo),
        Spelling::Enclosure => MarginDiag::enclosure(lo, hi),
    }
}

/// The reading a definite decision saw on a `T` margin it classified
/// through [`classify`], as the payload shape that says what it is
/// ([`ClassifiedMargin::of`]); a decision through [`classify_reported`]
/// hands its own reading to that door instead.
///
/// The reading is [`measured`]'s; the predicate, band and sign are the
/// decision's. Poison is reported rather than asserted away: it is
/// unreachable behind a definite `Sign` (the classifier escalates
/// poison instead of deciding it), and a payload that cannot be
/// printed is worse than one that prints an impossibility.
// sole-bounds: payload — the edge-blend battery's margin-payload constructor. It reads no bracket
// itself — the reading is `measured`'s below — and exists to bind that reading to the predicate,
// band and sign the decision already carried
pub(crate) fn classified<T: Bounds>(
    decision: BlendDecision,
    margin: T,
    band: Band,
    sign: Sign,
) -> ClassifiedMargin {
    let decided = geom_core::Decided {
        sign,
        margin: measured(margin),
        predicate: decision.predicate(),
    };
    ClassifiedMargin::of(decided, band)
}

/// The number of samples, ends included, the chain predicates take
/// along each link: the certification schedule's, so the battery and
/// the certificate look at the same places.
// work-bound: unspendable — every sample is read, and which chains the predicates refuse turns on how many
pub const CHAIN_SAMPLES: u32 = geom_brep::CERT_SAMPLES;

/// The sense bit a blend face on a chain of this convexity mints with —
/// read off the STORED convexity verdict, never off a sampled normal
/// (S10/S11): on a convex chain the rolling ball is INSIDE the material,
/// the blend removes material, and the blend face's chart normal is
/// already the outward one; on a concave chain the ball rolls in the
/// void, the blend adds material, and the bit is `false`.
#[must_use]
pub fn blend_sense(convexity: Convexity) -> geom_brep::FaceSense {
    geom_brep::FaceSense::of_same_sense(matches!(convexity, Convexity::Convex))
}

/// **The ONE sign fold, homed.** `+radius` on a convex chain,
/// `−radius` on a concave one: the displacement of a rest ball's
/// FOOT from the ball's centre along its support's outward normal —
/// into the material on a convex chain, where the ball is inside the
/// material, out of it on a concave one, where the ball rolls in the
/// void. Every arm that displaces by `±r` spells its side through
/// this — [`super::arms::plane_plane_blend`]'s feet,
/// [`super::arms::plane_sphere_blend`]'s spine depth,
/// `open::planar::corner_plan`'s `toward` — and
/// [`super::arms::corner_ball`] alone needs the rest DEPTH, which is
/// this value's NEGATIVE by definition of tangency and is spelled
/// there as `-signed(..)`, the one negation the fold keeps.
#[must_use]
pub fn signed<T: Real>(convexity: Convexity, radius: T) -> T {
    sided(ball_side(convexity, geom_brep::FaceSense::ALONG), radius)
}

/// **The same fold as a SIDE.** A support's stored sense bit says
/// which side of its chart its material is on; the ball rests on
/// that side exactly when the chain is convex, on the far side when
/// it is concave — `sense == blend_sense(convexity)`, the identity on a
/// convex chain. The shared sheet reduction hands each trace this
/// bit (`curved_arm`), the curvature headroom predicate reads which
/// of a support's bends the ball is inside off it
/// ([`radius_headroom`]), and the plane–sphere arm reads it against the
/// sphere's sense to pick the offset sphere (the ball centre is
/// INSIDE the sphere exactly when it rests on the sphere's material
/// side).
#[must_use]
pub fn ball_side(convexity: Convexity, sense: geom_brep::FaceSense) -> SurfaceSide {
    if sense == blend_sense(convexity) {
        SurfaceSide::Inner
    } else {
        SurfaceSide::Outer
    }
}

/// **The conditional negation every `R ∓ r` selector and every foot
/// direction `±n` spells**: `x`
/// with the ball on the support's inner side, `−x` on its outer side —
/// exact in every backend. The sheet arms spell it on the side
/// [`ball_side`] derives from the chain's verdict, and
/// [`signed`] is it on a support whose chart normal is the
/// outward one, so the one home is beside the side's provenance rather
/// than inside either consumer.
pub(super) fn sided<X: core::ops::Neg<Output = X>>(side: SurfaceSide, x: X) -> X {
    match side {
        SurfaceSide::Inner => x,
        SurfaceSide::Outer => -x,
    }
}

/// The request the battery judges: a body, the edges to blend, and
/// the constant rolling-ball radius.
#[derive(Clone, Debug)]
pub struct BlendRequest<'a, T: Real> {
    /// The body whose edges are to be blended.
    pub body: &'a Body<T>,
    /// The body's contact records: a contact the request names is one
    /// of them, and its ends are read from the others.
    pub records: &'a topo::ContactRecords,
    /// Where the bands go, in any order: the battery walks the edges
    /// into chains, and lowers each contact to one link per void
    /// crescent at its line.
    pub meets: Vec<Meet>,
    /// The band's size, meters: the constant rolling-ball radius under
    /// [`BlendKind::Fillet`], the equal setback under
    /// [`BlendKind::Chamfer`]. Minted once, where the request is made
    /// (the doors mint the caller's number, [`Size::given`]).
    pub size: Size<T>,
}

/// A chain as the battery holds it before predicate 3: its bands the
/// arms' records.
pub(crate) type RecordChain<T> = Chain<T, ArmRecord<T>>;

/// The chains [`split_at_decided_turns`] broke at their turns, and the
/// tangent joints it read where they do not break.
pub(crate) type BrokenChains<T, B> = (Vec<Chain<T, B>>, Vec<topo::Coincidence>);

impl<T: Decide, S: LinkSite> Link<T, Regulated<T>, S> {
    /// **The link with its band minted** ([`Regulated::mint`]).
    fn minted(self) -> Result<Link<T, super::arms::EdgeBlend<T>, S>, BlendError> {
        let at = self.meet().entity();
        self.try_map_blend(|blend| {
            blend.mint().map_err(|miss| match miss {
                Unminted::Size(refusal) => refused_at(at)(refusal),
                Unminted::Slope(_) => invariant_broken(at, super::arms::FRUSTUM_DECIDED_A_CONE),
            })
        })
    }
}

/// **A link predicate 3 did not regulate**, at its meet on the run's
/// band ([`regulated`]), told as the request's refusal by
/// [`NotRegulated::refusal`].
#[derive(Debug)]
pub(crate) struct NotRegulated<T> {
    meet: Meet,
    band: Band,
    why: Unregulated<T>,
}

// sole-bounds: payload — a link predicate 3 did not regulate, told as the request's refusal:
// `refusal` reads the lower bracket of a radius already decided into the refusal's `radius` field,
// and stops
impl<T: Bounds> NotRegulated<T> {
    /// **The request's refusal**: [`spine_regularity`]'s on the spine,
    /// a kernel defect for a band handed the other constructor. Reads
    /// the brackets of numbers already decided into the payload; decides
    /// nothing.
    pub(crate) fn refusal(self) -> BlendError {
        let Self { meet, band, why } = self;
        let at = meet.entity();
        let decision = BlendDecision::SpineRegularity;
        let escalated = |source| BlendError::Escalated {
            site: BlendSite::Chain,
            decision,
            source,
        };
        let irregular = |margin: ClassifiedMargin, ball: Size<T>| BlendError::SpineIrregular {
            margin,
            radius: certified_lo(ball.get()),
        };
        match why {
            Unregulated::Escalated(source) => escalated(source),
            Unregulated::Straight { verdict, ball } => {
                irregular(ClassifiedMargin::of(verdict, band), ball)
            }
            Unregulated::Spine { miss, ball } => match miss {
                geom::SpineMiss::Spine(refusal) => BlendError::ComputedSize {
                    at,
                    size: super::arms::ArmSize::Spine,
                    refusal,
                },
                geom::SpineMiss::Folds { margin, verdict } => match verdict {
                    Err(source) => escalated(source),
                    Ok(sign) => irregular(classified(decision, margin, band, sign), ball),
                },
                // The margin cleared the band and the ring half `s − r`
                // did not: the torus would be no ring on the band its
                // mint reads, so the link escalates here, at its spine,
                // under the ring's own row. A ring half decided at or
                // below zero after a positive margin is the margin's
                // rounding past the band's width, and refuses as a spine
                // the tube swallows.
                geom::SpineMiss::Ring { margin, verdict } => match verdict {
                    Err(source) => escalated(source),
                    Ok(sign) => {
                        let decided = geom_core::Decided {
                            sign,
                            margin: measured(margin),
                            predicate: geom::RingConvention::Ring.erased(),
                        };
                        irregular(ClassifiedMargin::of(decided, band), ball)
                    }
                },
            },
            Unregulated::NoBall => invariant_broken(at, NO_BALL_ASKED),
            Unregulated::RollingBall => invariant_broken(at, A_BALL_NOT_ASKED),
        }
    }
}

/// [`NotRegulated::refusal`]'s defects.
const NO_BALL_ASKED: &str = "a fillet link's band is not a rolling ball's";
const A_BALL_NOT_ASKED: &str = "a chamfer link's band is a rolling ball's";

/// **Predicate 3 over every link of every chain of a `kind` request, on
/// `band`**, in walk order ([`ArmRecord::regulated_as`]); the chains as
/// the rest of the battery and the mint hold them.
///
/// # Errors
///
/// The first link in walk order that does not regulate.
pub(crate) fn regulated<T: Decide>(
    chains: Vec<RecordChain<T>>,
    kind: BlendKind,
    band: Band,
) -> Result<Vec<Chain<T, Regulated<T>>>, NotRegulated<T>> {
    chains
        .into_iter()
        .map(|chain| chain.try_map(|link| regulated_link(link, kind, band)))
        .collect()
}

/// **Predicate 3 on one link** ([`ArmRecord::regulated_as`]): an edge's,
/// or a contact crescent's.
fn regulated_link<T: Decide, S: LinkSite>(
    link: Link<T, ArmRecord<T>, S>,
    kind: BlendKind,
    band: Band,
) -> Result<Link<T, Regulated<T>, S>, NotRegulated<T>> {
    let meet = link.meet();
    link.try_map_blend(|record| {
        record
            .regulated_as(kind, band)
            .map_err(|why| NotRegulated { meet, band, why })
    })
}

/// **The one post-battery mint, over every chain** ([`Link::minted`]).
///
/// # Errors
///
/// [`Link::minted`]'s.
pub(crate) fn minted<T: Decide>(
    chains: Vec<Chain<T, Regulated<T>>>,
) -> Result<Vec<Chain<T>>, BlendError> {
    chains
        .into_iter()
        .map(|chain| chain.try_map(Link::minted))
        .collect()
}

/// The battery's verdict: every chain resolved, every predicate
/// definitely satisfied. Holding one of these is the licence to
/// construct.
#[derive(Clone, Debug)]
pub struct BatteryVerdict<T: Real> {
    /// The resolved chains.
    pub chains: Vec<Chain<T>>,
    /// The links the request's contacts lowered to, one per void
    /// crescent (the pair in the lowering's order), each joined to no
    /// other link.
    pub contacts: Vec<[ContactLink<T>; 2]>,
    /// The band size that was judged (the fillet's radius, or the
    /// chamfer's setback).
    pub size: Size<T>,
    /// Which band the request grafts — carried so the assembly reads
    /// it off the verdict instead of being told a second time.
    pub kind: BlendKind,
    /// The open-chain ends predicate 6 cut off ([`BandEnd::CutOff`]) —
    /// every end of every RULED link, and
    /// every plane–plane end where the request names the link's edge
    /// alone — each with the section its end face cuts. The open bands' plans read a link's
    /// cut-off ends and their kinds off this list rather than
    /// re-deciding them;
    /// an end missing from it is a verdict the body disagrees with. The
    /// corners the patch carves are not listed ([`corner_at`]).
    pub end_faces: CutOffs<T>,
    /// The junctions predicate 4 decided tangent, so one band runs
    /// through each: a [`topo::Relation::Tangent`] row between the two
    /// links' edges, in walk order.
    pub joints: Vec<topo::Coincidence>,
    /// The open-chain ends predicate 6 classified a turn
    /// ([`BandEnd::Turn`]), each decided once though two
    /// chains end there, sorted by vertex. The planar band's plan reads
    /// each turn off this list rather than re-reading the trihedron.
    pub turns: Vec<Turn<T>>,
    /// The mixed corners predicate 6 admitted with all three edges
    /// requested ([`mixed_corner_square`]), each once, sorted by vertex.
    /// The corner's plan reads which edge is odd and which face is `E`
    /// off this list rather than re-deriving them.
    pub(crate) mixed: Vec<MixedVertex>,
    /// The corners with a round rim predicate 6 admitted with all three
    /// edges requested ([`BandEnd::RoundPatch`]), each once, sorted by
    /// vertex.
    pub round_corners: Vec<RoundCorner<T>>,
    /// The closed runs of requested edges that no arm covers and that
    /// grow into a fillet ([`super::grown`]), each once, in request order:
    /// in no chain, and carved after every chain is ([`super::fitted`]).
    pub(crate) grown: Vec<super::grown::GrownRun>,
    /// The requested edges predicate 5 read as smooth seams
    /// ([`geom_brep::WedgeVerdict::Seam`]), each with the margin its
    /// class was decided smooth on (`None` where the fold read the seam
    /// by its faces' identity), in request order: in no chain, and left as they are. The
    /// verbs say nothing of them (a requested smooth edge is a silent
    /// no-op: the blend's limit there is the edge itself); the battery
    /// reads the rest of the request without them, and this row is
    /// what its readers check the margin on.
    pub smooth: Vec<(EdgeKey, Option<ClassifiedMargin>)>,
}

impl<T: Real> BatteryVerdict<T> {
    /// The coincidences the battery decided from values
    /// ([`topo::coincidence`]), predicate by predicate: each link's
    /// support coaxiality in walk order, each tangent junction, then
    /// each mitred turn in vertex order.
    pub fn coincidences(&self) -> impl Iterator<Item = &topo::Coincidence> {
        self.chains
            .iter()
            .flat_map(Chain::links)
            .filter_map(|l| l.support_axis.as_ref())
            .chain(&self.joints)
            .chain(self.turns.iter().filter_map(Turn::coincidence))
    }
}

/// A face's outward normal at `p`: the implicit gradient folded
/// through the STORED sense bit (`Face::sense`) at its one home,
/// [`geom_brep::implicit_outward_normal`] — never a sampled or
/// re-derived orientation (S10 category A). Unwrapped here because
/// both consumers read it as geometry (a dot, a mean).
pub(super) fn outward<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
) -> Result<Vec3<T>, topo::SurfaceMiss> {
    let f = body.get_face(face).ok_or(topo::SurfaceMiss::Stale)?;
    let s = body.face_surface(face)?;
    Ok(geom_brep::implicit_outward_normal(s, f.sense, p).vec())
}

/// The sample parameters of an edge, and its carrier
/// ([`certified_curve`]).
pub(super) fn carrier_of<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<(Curve3<T>, T, T), BlendError> {
    let c = certified_curve(body, edge)?;
    let (t0, t1) = c.params();
    Ok((c.carrier().clone(), t0, t1))
}

/// Sample `i` of the battery's per-link parameter schedule — the
/// [`CHAIN_SAMPLES`] places every chain predicate looks along
/// `[t0, t1]`, on the kernel's one uniform schedule
/// ([`geom_brep::schedule_param`]). Its ends are the interval bounds
/// exactly, so the lever arm's reduction to the endpoint chord on
/// straight edges is bit-exact.
fn chain_sample_at<T: Decide>(t0: T, t1: T, i: u32) -> T {
    geom_brep::schedule_param(t0, t1, i, CHAIN_SAMPLES)
}

/// The lever arm of a link's edge — the curvature-free straight
/// extent every angular predicate folds against: the **maximum
/// pairwise chord** over the battery's own per-link schedule
/// ([`chain_sample_at`], all [`CHAIN_SAMPLES`] samples) — the same
/// places the other chain predicates look, on purpose.
///
/// Every chord lower-bounds arc length, so the lever never
/// over-reports the edge's extent — a margin in meters folded
/// against it stays conservative. On a collinear carrier the
/// endpoint pair dominates every other pair and the schedule's ends
/// are `t0`/`t1` exactly, so a straight edge meters bit-identically
/// to its endpoint chord. On a CLOSED edge, where that endpoint
/// chord is structurally zero, the interior pairs meter the rim —
/// the schedule spans diametral pairs, so a full circular rim meters
/// its diameter — and the dihedral is judged at an honest lever
/// rather than a collapsed one.
pub(super) fn extent_of<T: Decide>(carrier: &Curve3<T>, t0: T, t1: T) -> Lever<T> {
    let pts: Vec<Point3<T>> = (0..CHAIN_SAMPLES)
        .map(|i| carrier.eval(chain_sample_at(t0, t1, i)))
        .collect();
    geom_brep::points_diameter(&pts)
}

// ---------------------------------------------------------------
// Predicate 1 — radius vs curvature headroom.
// ---------------------------------------------------------------

/// **`BlendDecision::RadiusHeadroom`** — is the rolling ball definitely
/// small enough for both supports' normal curvature along the link?
///
/// Margin: `(1 − r·κ)·r` in METERS, at lever arm `r`, where `κ` is the
/// hardest bend of the support TOWARD the ball's side of it — the
/// reciprocal of [`geom_brep::min_radius_of_curvature_toward`]. A support
/// whose material curves toward the ball (the ball inside its curvature:
/// a rod, the ball's centre at `R − r`) limits `r` at `1/κ`; a bend that
/// turns away from the ball (a hole's wall, the centre at `R + r`) cannot
/// meet the ball near its foot at any `r` and sets no limit, so such a
/// support contributes the saturated margin `r`, as a plane does. The
/// quantity is C8's "r vs 1/κ_max of each support along the edge": the
/// ball must not curve more gently than the surface it rolls on, or the
/// blend interferes with its own support near the contact (the survey's
/// local-interference case). It is evaluated at every sample, not only
/// at the midpoint. A band that reaches past its supports, out through
/// a thin support's far wall say, is predicate 2's: its reach meter
/// (`blend::reach`) meters every band against every face of its piece that
/// is not a support of its chain.
///
/// A torus support's bend toward a ball outside its tube is read as the
/// hardest on its ring, `1/(R − r_tube)` at the inner equator, wherever
/// the link lies, so a large ball beside a torus of small hole refuses
/// here though its foot stands clear of that equator.
///
/// The side is `ball_side(convexity, sense)` — the link's decided
/// convexity verdict read against the face's stored sense bit, the same
/// side every arm's `R ∓ r` fold reads — so it is never re-derived from a
/// sampled normal: a dihedral too near flat to decide escalated or
/// refused when the link resolved, before any side was read.
///
/// # Errors
///
/// [`BlendError::RadiusHeadroom`] on a definite `Zero`/`Negative`;
/// [`BlendError::Escalated`] in band or on poison;
/// [`BlendError::BodyNotIntact`] when the face or its stored surface
/// does not resolve.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn radius_headroom<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    convexity: Convexity,
    p: Point3<T>,
    radius: T,
    band: Band,
) -> Result<(), BlendError> {
    let Some(f) = body.get_face(face) else {
        return Err(unresolved(
            EntityId::Face(face),
            "a link's support face, for the curvature headroom predicate",
        ));
    };
    let s = body.face_surface(face).map_err(|miss| {
        super::surgery::surface_missed(
            face,
            "a link's support face, for the curvature headroom predicate",
            miss,
        )
    })?;
    let arm = geom_brep::min_radius_of_curvature_toward(s, p, ball_side(convexity, f.sense));
    // An unbounded arm saturates at `r` rather than dividing by an
    // infinity.
    let margin = radius * (T::one() - radius / arm);
    match classify(
        BlendSite::Chain,
        BlendDecision::RadiusHeadroom,
        Margin::of(margin),
        band,
    )? {
        Sign::Positive => Ok(()),
        sign => Err(BlendError::RadiusHeadroom {
            face,
            margin: classified(BlendDecision::RadiusHeadroom, margin, band, sign),
            radius: certified_lo(radius),
        }),
    }
}

// ---------------------------------------------------------------
// Predicate 2 — face consumption.
// ---------------------------------------------------------------

/// **`BlendDecision::FaceClearance`** — a conservative screen on whether
/// every support face survives the blend.
///
/// Margin: `gap − setback_here − setback_there` in METERS, where
/// `gap` is the Euclidean distance between two boundary features of
/// one support face and each `setback` is that feature's trimline
/// displacement — zero for a boundary the request does not blend.
/// The screen runs over every PAIR of boundary edges of every support
/// face, so a face with four blended edges (every planar face of the
/// die) is judged against all six pairs, not only against the nearest
/// non-blended neighbour. That is what stops the obvious hole: a
/// single-edge test happily passes `r < L` on a face that two opposite
/// blends at `r > L/2` erase between them.
///
/// # What this arm does NOT claim (fix pass F1)
///
/// It is a **screen**, and its name and its error say so. The two
/// setbacks are subtracted from ONE straight-line gap, which is exact
/// when the two boundary edges face each other (parallel, opposed
/// inward normals — the box, and every prism's opposite cap edges) and
/// CONSERVATIVE when they meet at an angle, because each blend then
/// eats along its own inward normal rather than along the gap. The
/// reviewer's witness is a unit hexagonal prism: this builds up to
/// `r = 0.499` and refuses from `r = 0.51` against a gap of exactly
/// `1.0`, the hexagon's SIDE
/// (`m5_pr12_fix_pass::f1_the_clearance_screen_is_conservative_by_direction_on_the_hexagon`).
/// That the cap survives to the apothem `0.866` is the witness's
/// premise, derived from the hexagon and asserted by no row.
///
/// The screen is kept in that shape deliberately. Its error is worded
/// as "cannot certify" rather than "consumes", so no false fact is
/// asserted as a definite verdict; and it is conservative in the ONE
/// direction the ordering claim depends on — it cannot pass a request
/// whose support face really is consumed. Tightening it needs the
/// inward-offset polygon's feasibility (a linear program over the
/// face's own boundary, not the same setback algebra), which is
/// recorded as a numbered deviation rather than guessed at here.
///
/// The setbacks come from [`super::arms`] — the same functions the
/// constructor calls.
///
/// # Errors
///
/// [`BlendError::FaceClearanceUncertified`] /
/// [`BlendError::Escalated`].
///
/// `cross_chain` says whether the two setbacks belong to two DIFFERENT
/// requested chains — the caller knows, this screen does not — and
/// rides into the refusal, where the blend door then tries the SPLIT
/// that re-meters each chain against the face the previous carve
/// actually left (#935's boundary).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn face_clearance<T: Decide + Bounds>(
    face: FaceKey,
    gap: T,
    setback_here: T,
    setback_there: T,
    cross_chain: bool,
    band: Band,
) -> Result<(), BlendError> {
    let setback = setback_here + setback_there;
    let claim = ClearanceClaim {
        size: None,
        setback: certified_hi(setback),
        room: certified_lo(gap),
        room_kind: super::Room::BetweenEdges,
    };
    face_clearance_margin(face, gap - setback, gap, Some(claim), cross_chain, band)
}

/// **The size of a link whose setbacks scale with it**: a plane–plane
/// link's setback on each planar support is its size times a factor of
/// the dihedral alone, the fillet's radius for its cylinder and the
/// chamfer's setback itself for its strip. `None` for any other arm.
pub(crate) fn scaling_size<T: Real>(arm: BlendArm, record: &ArmRecord<T>) -> Option<T> {
    match (arm, record.band) {
        (BlendArm::PlanePlaneCylinder, BandRecord::Cylinder { radius, .. }) => Some(radius.get()),
        (BlendArm::PlanePlaneStrip, _) => Some(record.trim_a.setback),
        _ => None,
    }
}

/// [`face_clearance`] with its margin already formed: the door the
/// surgery's planar strip meter decides through, whose margin is the
/// closed form of the screen's `gap − setback` over a strip's bounding
/// rectangle rather than one subtraction (`surgery::strip_clearance`),
/// and the reach's, whose margin is a support vertex's depth inside the
/// strip its band replaces (`reach::screened`). `gap` is the
/// measurement the refusal reports beside it, and `claim` what the pair
/// says in the blend's own terms where the caller can state it: the
/// refusal's size, setback and room, and the pair's share of the size, which
/// the screen it is metered through ([`ClearanceScreen`]) states.
///
/// # Errors
///
/// As [`face_clearance`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub(crate) fn face_clearance_margin<T: Decide + Bounds>(
    face: FaceKey,
    margin: T,
    gap: T,
    claim: Option<ClearanceClaim>,
    cross_chain: bool,
    band: Band,
) -> Result<(), BlendError> {
    match classify(
        BlendSite::Chain,
        BlendDecision::FaceClearance,
        Margin::of(margin),
        band,
    )? {
        Sign::Positive => Ok(()),
        sign => Err(BlendError::FaceClearanceUncertified {
            face,
            margin: classified(BlendDecision::FaceClearance, margin, band, sign),
            gap: measured(gap),
            fit: claim.map(|claim| Box::new(claim.fit())),
            cross_chain,
        }),
    }
}

/// **What a clearance pair can say in the blend's own terms**, where
/// its caller's margin is the room less the setback: the size the
/// request set where the setback scales with it, the setback, and the
/// room. The setback is read off its enclosure's high end and the size
/// and room off their low ends, so the bound their ratio forms errs
/// small; they are readings for a sentence and a bound the blend door
/// then tries ([`super::build`]), never a decision.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClearanceClaim {
    /// The blend size, where the setback is it times a factor of the
    /// dihedral alone ([`scaling_size`]).
    pub(crate) size: Option<f64>,
    /// What the blend takes from the face.
    pub(crate) setback: f64,
    /// The room the face has for it.
    pub(crate) room: f64,
    /// What the room is measured to.
    pub(crate) room_kind: super::Room,
}

impl ClearanceClaim {
    /// **The share of the request's size under which this pair clears
    /// `band`**, were its setback to scale with the size: the room the
    /// margin may take over the setback. A margin decides positive only
    /// from the band's escalation threshold up, so the room it may take
    /// is the room less that threshold: a size just under the share
    /// leaves the margin past it, not inside the band. On a pair whose
    /// setback does not scale ([`scaling_size`]) it is an estimate, which
    /// is all the door needs of a place to start. `None` where no room is
    /// left.
    pub(crate) fn share(self, band: Band) -> Option<f64> {
        let room = self.room - band.escalate();
        (room > 0.0 && self.setback > 0.0).then(|| room / self.setback)
    }

    /// The refusal's fit, its numbers at four significant figures: the
    /// whole screen's share is set when the screen ends
    /// ([`ClearanceScreen::finish`]).
    fn fit(self) -> super::ClearanceFit {
        let about = |x: f64| geom_core::Told::about(&x, geom_core::Dimension::Length, 4);
        super::ClearanceFit {
            size: self.size.map(about),
            // Less than nothing is how far two shadows overlap, and no
            // room to state.
            measured: (self.room >= 0.0).then(|| {
                (
                    about(self.setback).beside(&about(self.room)),
                    self.room_kind,
                )
            }),
            share: None,
            search: None,
        }
    }
}

/// **A clearance screen run whole**: every pair is metered, and the
/// refusal it ends with is the binding pair's, the one whose share of
/// the size is least ([`ClearanceClaim::share`]), with that share on it
/// as the place a search for what builds starts from. The screen
/// promises nothing of it: what a refusal states of the sizes that pass
/// is the search's, which keeps a number only where a size it built
/// shows it (`build::answered`).
#[derive(Default)]
pub(crate) struct ClearanceScreen {
    failed: Vec<(BlendError, Option<f64>)>,
}

impl ClearanceScreen {
    /// Meters one pair's `result`, whose own share is `share`: a
    /// clearance failure is kept and the screen goes on; another
    /// refusal ends it.
    ///
    /// # Errors
    ///
    /// Another kind of refusal, or, after a kept failure, the binding one.
    pub(crate) fn meter(
        &mut self,
        result: Result<(), BlendError>,
        share: Option<f64>,
    ) -> Result<(), BlendError> {
        match result {
            Ok(()) => Ok(()),
            Err(failure @ BlendError::FaceClearanceUncertified { .. }) => {
                self.failed.push((failure, share));
                Ok(())
            }
            Err(other) => Err(self.stopped(other)),
        }
    }

    /// The refusal a screen stopped on: its binding failure so far,
    /// where it kept one, else `other`.
    pub(crate) fn stopped(&mut self, other: BlendError) -> BlendError {
        self.binding().unwrap_or(other)
    }

    /// **The screen's answer**: the binding failure.
    ///
    /// # Errors
    ///
    /// The binding failure.
    pub(crate) fn finish(mut self) -> Result<(), BlendError> {
        self.binding().map_or(Ok(()), Err)
    }

    /// The failure kept whose share is least, the first where several
    /// tie, carrying that share. A pair with no room at all states none
    /// and binds before any that does.
    fn binding(&mut self) -> Option<BlendError> {
        let (mut failure, share) =
            core::mem::take(&mut self.failed)
                .into_iter()
                .reduce(|held, next| {
                    // `None` sorts below every share.
                    if next.1 < held.1 { next } else { held }
                })?;
        if let BlendError::FaceClearanceUncertified { fit: Some(fit), .. } = &mut failure {
            fit.share = share;
        }
        Some(failure)
    }
}

// ---------------------------------------------------------------
// Predicate 3 — spine regularity.
// ---------------------------------------------------------------

/// **`BlendDecision::SpineRegularity`** — does the rolling ball's own
/// centre locus stay regular at this radius?
///
/// Margin: `(1 − r·κ_spine)·r` in METERS at lever arm `r`. The spine
/// is an OFFSET locus, and an offset of radius `r` folds exactly
/// where the locus it offsets curves at `1/r`; past that the blend
/// envelope self-intersects and the "surface" is not one. For a
/// straight spine `κ_spine = 0` and the margin saturates at `r`; for
/// the pip rims' circular spine of radius `s` it is `(1 − r/s)·r`,
/// the ring-torus condition `s > r` levered by `r/s`. That lever can
/// carry the margin past the band where the ring half `s − r` itself
/// is in it, so on a circular spine the ring half is decided too, under
/// `geom::RingConvention::Ring` on the same band, after this margin decides
/// `Positive`; a ring half left undecided escalates at the chain under
/// this predicate, naming the ring's row. Both are decided HERE, before
/// any torus exists. A spine's curvature is its radius's reciprocal,
/// never negative: the coaxial arm mints its spine at `|s|` whichever
/// side of the axis the ball centre lies ([`crate::blend::arms::Meridian::blend`]),
/// so a spine the tube swallows is refused on either side.
///
/// Note this is a different curvature from predicate 1's: predicate 1
/// asks about the SUPPORTS' curvature (can the ball sit on them),
/// predicate 3 about the SPINE's (does sweeping the ball along its
/// own centre locus fold). C8 lists both because they are both real.
///
/// # Errors
///
/// [`BlendError::SpineIrregular`] / [`BlendError::Escalated`].
///
/// Returns, on a circular spine whose margin and ring half both decide
/// `Positive`, the token a torus's ring is minted from
/// ([`geom::RingTorus::of_regular_spine`]), and nothing on a straight
/// one. This door asks it of bare numbers and the battery of each
/// link's own record ([`ArmRecord::regulated`]); both are
/// [`super::arms::regular_spine`], told by [`NotRegulated::refusal`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn spine_regularity<T: Decide + Bounds>(
    spine: Spine<T>,
    radius: Size<T>,
    (meet, band): (Meet, Band),
) -> Result<Option<geom::SpineRegular<T>>, BlendError> {
    let refused = |why| NotRegulated { meet, band, why }.refusal();
    match super::arms::regular_spine(spine, radius, band).map_err(refused)? {
        RegularSpine::Straight(_) => Ok(None),
        RegularSpine::Circle(ring) => Ok(Some(ring)),
    }
}

// ---------------------------------------------------------------
// The link's ball — does it exist at the radius (knife and rim room).
// ---------------------------------------------------------------

/// **`BlendDecision::KnifeRoom` / `BlendDecision::BallRoom`** — does the ball of
/// this radius exist at this link? The margin is the offset traces'
/// room in METERS ([`super::arms::offset_room`] in a sheet,
/// [`super::arms::plane_sphere_room`] on the plane–sphere arm),
/// positive exactly where they cross, so where the ball's centre is a
/// point and not a root of a negative number.
///
/// **One question, two refusals.** Both branches ask whether the
/// offsets cross, on one margin; what differs is the user's situation,
/// so the decision keeps two names and the refusal two shapes. At a
/// knife the faces are tangent along the edge and the ball rests in
/// the crescent they open into: `BlendDecision::KnifeRoom` refuses
/// [`BlendError::KnifeEdge`] beside that variant's other refusal (faces
/// that never open), and its recourse names the crescent. At a rim the
/// faces meet at an angle and a small enough ball always rolls in the
/// wedge: `BlendDecision::BallRoom` refuses [`BlendError::BallDoesNotFit`].
/// The names stay apart because a predicate name is a K-corpus bucket.
///
/// Two straight traces carry no margin (`room` is `None`): at a rim
/// they cross at every radius, so the ball exists and nothing is
/// decided; at a knife they are one line and never open, which reads
/// as a room of exactly zero.
///
/// # Errors
///
/// [`BlendError::KnifeEdge`] at a knife and
/// [`BlendError::BallDoesNotFit`] at a rim, on a definite
/// `Zero`/`Negative`; [`BlendError::Escalated`] in band or on poison.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn room_at<T: Decide + Bounds>(
    at: LinkAt,
    branch: &Branch<T>,
    room: Option<T>,
    radius: T,
    band: Band,
) -> Result<BallRoom, BlendError> {
    let (decision, room) = match (branch, room) {
        (Branch::Rim, None) => return Ok(BallRoom(())),
        (Branch::Rim, Some(room)) => (BlendDecision::BallRoom, room),
        (Branch::Knife(_), room) => (BlendDecision::KnifeRoom, room.unwrap_or_else(T::zero)),
    };
    match classify(at.site(), decision, Margin::of(room), band)? {
        Sign::Positive => Ok(BallRoom(())),
        sign => {
            let margin = classified(decision, room, band, sign);
            let radius = certified_lo(radius);
            Err(match branch {
                Branch::Knife(_) => BlendError::KnifeEdge {
                    meet: at.meet,
                    margin,
                    refusal: KnifeRefusal::NoRoom { radius },
                },
                Branch::Rim => BlendError::BallDoesNotFit {
                    meet: at.meet,
                    margin,
                    radius,
                },
            })
        }
    }
}

/// **The verdict that a link's ball exists at its radius**, minted by
/// [`room_at`] alone. The arms that root the offsets' crossing — the
/// plane–sphere arm and the sheet reduction — are reached from the
/// battery only through its methods, so a resolution that skips the
/// decision has no token to call them with, and does not compile. The
/// arms themselves stay public and callable bare; each returns its
/// record or the size it could not mint.
struct BallRoom(());

impl BallRoom {
    /// [`plane_sphere_blend`], on a ball decided to exist.
    #[allow(clippy::too_many_arguments)]
    fn plane_sphere<T: Decide>(
        self,
        origin: Point3<T>,
        n: UnitVec3<T>,
        plane_u_ref: Vec3<T>,
        sphere_c: Point3<T>,
        sphere_r: T,
        size: Size<T>,
        (sphere_convex, convexity): (geom_brep::FaceSense, Convexity),
        band: Band,
    ) -> Result<ArmRecord<T>, OrthonormalizeError> {
        plane_sphere_blend(
            origin,
            n,
            plane_u_ref,
            sphere_c,
            sphere_r,
            size,
            sphere_convex,
            convexity,
            band,
        )
    }

    /// [`Meridian::blend`], on a ball decided to exist.
    fn meridian<T: Real>(
        self,
        sheet: &Meridian<T>,
        traces: (SupportTrace<T>, SupportTrace<T>),
        size: Size<T>,
        branch: Branch<T>,
    ) -> ArmRecord<T> {
        sheet.blend(traces.0, traces.1, size, branch)
    }

    /// [`Ruling::blend`], on a ball decided to exist.
    fn ruling<T: Decide>(
        self,
        sheet: &Ruling<T>,
        traces: (SupportTrace<T>, SupportTrace<T>),
        size: Size<T>,
        branch: Branch<T>,
        band: Band,
    ) -> Result<ArmRecord<T>, OrthonormalizeError> {
        sheet.blend(traces.0, traces.1, size, branch, band)
    }
}

/// **An arm's miss at `edge`**: a frame it decided undecided
/// (`carrier_frame_refused`).
fn arm_missed(at: LinkAt) -> impl Fn(OrthonormalizeError) -> BlendError {
    carrier_frame_refused(at.site(), at.entity())
}

// ---------------------------------------------------------------
// Predicate 4 — chain G1 closure / termination.
// ---------------------------------------------------------------

/// **The arm a junction's G1 is levered at**: the nearer of the links'
/// reaches from the junction's point, each from above, its cover's far
/// distance from that point ([`geom_brep::span_reach_bounds`]). The
/// two tangents are read at the junction, and [`chain_g1`] acts on its
/// Zero (the junction accepted as smooth), so the arm is the reach from
/// there read from above: an arm short of it reads a Zero the link's
/// own turn would read Positive. Where the junction's point does not
/// resolve, each link's extent from above ([`geom_brep::edge_extent_sup`]),
/// which bounds its reach from any of its points.
fn junction_arm<T: Decide>(links: &[(&Curve3<T>, (T, T))], at: Option<Point3<T>>) -> Lever<T> {
    links
        .iter()
        .map(|&(carrier, (t0, t1))| match at {
            // cover-reader: refuses — each link's reach from the junction, from above, levers the chain's G1, whose Zero is acted on (the junction accepted as smooth): a looser cover lengthens the arm and reads a kink sooner, which refuses
            Some(p) => geom_brep::span_reach_bounds(carrier, (t0, t1), p).above(),
            None => geom_brep::edge_extent_sup(carrier, t0, t1),
        })
        .reduce(Lever::min)
        .unwrap_or_else(|| unreachable!("a junction joins at least one link"))
}

/// **`BlendDecision::ChainG1`** — do two consecutive links meet
/// tangentially at their shared vertex?
///
/// Margin: `sin θ · arm` in METERS — the same shape the dihedral
/// classifier uses one dimension up, with `θ` the angle between the
/// two carriers' unit tangents at the junction and `arm` the nearer
/// of the two links' reaches from it, from above ([`junction_arm`]).
/// It is gated by `BlendDecision::ChainArm`
/// exactly as the dihedral is: an angle at an arm not definitely
/// positive is not a question, so such an arm refuses as that gate
/// ([`classify_positive`]), carrying the arm it read, rather than
/// classifying.
///
/// A closed chain must be G1 at EVERY junction (including the
/// wrap-around) for a constant-radius spine to exist through it;
/// C8's edge-chain-smoothness predicate is exactly this.
///
/// Returns the margin it decided Zero: a tangency decided from values,
/// which the caller records where two links meet.
///
/// # Errors
///
/// [`BlendError::ChainNotG1`] / [`BlendError::Escalated`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn chain_g1<T: Decide + Bounds>(
    tau_in: Vec3<T>,
    tau_out: Vec3<T>,
    arm: Lever<T>,
    vertex: VertexKey,
    band: Band,
) -> Result<MarginDiag, BlendError> {
    let site = BlendSite::Joint { vertex };
    classify_positive(
        site,
        BlendDecision::ChainArm,
        Margin::of(arm.length()),
        band,
    )?;
    let sin_theta = tau_in.normalize().cross(tau_out.normalize()).norm();
    let margin = Margin::levered(sin_theta, arm);
    let decided = classify_reported(site, BlendDecision::ChainG1, margin, band)?;
    match decided.sign {
        // A POSITIVE margin is the failure here (a corner), and a
        // ZERO one the success (tangent continuity) — the inverted
        // polarity of a coincidence predicate, stated so no reader
        // has to infer it.
        Sign::Zero => Ok(decided.margin),
        sign => Err(BlendError::ChainNotG1 {
            vertex,
            margin: classified(BlendDecision::ChainG1, margin.value(), band, sign),
            arm: measured(arm.length()),
        }),
    }
}

// ---------------------------------------------------------------
// Predicate 6 — corner configuration.
// ---------------------------------------------------------------

/// **`BlendDecision::CornerIndependence`** — are a trivalent chain end's
/// three face normals definitely independent?
///
/// Margin: `|det(n₁, n₂, n₃)|·r` in METERS at lever arm `r`, the blend's
/// radius. The determinant is what makes the corner ball's centre a
/// well-posed solve (`c` is the unique point at distance `r` inside all
/// three planes); at a dependent trihedron the three distance conditions
/// do not determine a centre and no sphere octant exists. A ruled cap at
/// an oblique end face reads it too ([`corner_at`]), where dependent
/// normals are the cap nearly containing the ruling.
///
/// It reads the CORNER and nothing about the request or its verb. A
/// UNIFORM trihedron is one configuration whichever side of the material
/// it is on, and the patch carves it on both, for both verbs. Which
/// requests a MIXED corner builds is [`corner_at`]'s reading, and the
/// valence is decided there before any margin.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::DependentNormals`]) on a
/// non-positive margin; [`BlendError::Escalated`] in band.
pub fn corner_independence<T: Decide>(
    vertex: VertexKey,
    normals: [Vec3<T>; 3],
    radius: T,
    band: Band,
) -> Result<(), BlendError> {
    let det = normals[0].dot(normals[1].cross(normals[2]));
    let margin = Margin::levered(det.abs(), corner_arm(radius));
    let decision = BlendDecision::CornerIndependence;
    let decided = classify_reported(BlendSite::Joint { vertex }, decision, margin, band)?;
    match decided.sign {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(unbuilt_end(UnbuiltEnd::DependentNormals {
            vertex,
            margin: Some(ClassifiedMargin::of(decided, band)),
        })),
    }
}

/// **A corner's lever arm**: the ball's radius, which
/// [`corner_independence`] levers the normals' determinant by and the
/// corner chart levers its pole and seam by
/// ([`super::arms::corner_chart`]), so the two decide one margin.
pub(crate) fn corner_arm<T: Real>(radius: T) -> Lever<T> {
    Lever::curvature_radius(radius)
}

/// The fold's decided sign as a link's [`ClassifiedMargin`]: the
/// reading `predicate` decided, positive on a convex link.
pub(super) fn decided_as(
    predicate: geom_core::Predicate,
    convexity: Convexity,
    reading: MarginDiag,
    band: Band,
) -> ClassifiedMargin {
    let sign = match convexity {
        Convexity::Convex => Sign::Positive,
        Convexity::Concave => Sign::Negative,
    };
    ClassifiedMargin::of(
        geom_core::Decided {
            sign,
            margin: reading,
            predicate,
        },
        band,
    )
}

/// One requested edge, resolved: a link the blend builds, or a smooth
/// seam it leaves as it is.
#[derive(Clone, Debug)]
pub(crate) enum Resolved<T: Real> {
    /// A link with a definite wedge side, its band as the arm's numbers.
    Link(Link<T, ArmRecord<T>>),
    /// The smooth seam at this edge, with the margin its class was
    /// decided smooth on: `None` where the fold read it by the faces'
    /// identity (`topo::edge_wedge`).
    Smooth(EdgeKey, Option<ClassifiedMargin>),
}

/// Resolve one link: supports, arm, blend, convexity. Refuses typed
/// on any support pair the analytic arms do not cover.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub(crate) fn resolve_link<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    edge: EdgeKey,
    size: Size<T>,
    band: Band,
    kind: BlendKind,
) -> Result<Resolved<T>, BlendError> {
    let broken = || BlendError::ChainNotConnected { edge };
    let sides = topo::readback::edge_sides(body, edge).map_err(|_| broken())?;
    let he_plus = sides.plus.half_edge;
    let (face_a, face_b) = sides.faces();
    let (start, end) = body.edge_vertices(edge).ok_or_else(broken)?;
    let (carrier, t0, t1) = carrier_of(body, edge)?;
    // The edge's own extent levers what is read ALONG the edge: an end
    // cap's departure ([`Link::arm_len`]) and a ruled pair's co-ruling.
    // The chain's G1 reads each link's reach from the junction instead
    // ([`junction_arm`]).
    let extent = extent_of(&carrier, t0, t1);
    let mid = geom::mid_param(t0, t1);
    let (p, tau) = carrier.ders1(mid);
    let surface = |face: FaceKey| {
        body.face_surface(face).cloned().map_err(|miss| match miss {
            topo::SurfaceMiss::Stale => broken(),
            topo::SurfaceMiss::Pending => {
                super::surgery::surface_missed(face, "a link's support face", miss)
            }
        })
    };
    let (sa, sb) = (surface(face_a)?, surface(face_b)?);
    // Predicate 5 first at the link level: the arm's side depends on
    // the convexity, so the sign is established before any geometry.
    // It is the edge's wedge read whole, as tier 3 reads it: every
    // station's class, every corner's sign, and on a tangency its
    // pairing and end, levered at the faces' extent. The sign and the
    // end pick the side the ball rests on, so the blend reads them as
    // choices (`topo::edge_wedge` reads its side as one).
    let wedge = topo::edge_wedge(body, edge, band).ok_or_else(broken)?;
    let unsettled = |wedge| BlendError::WedgeUnsettled { edge, wedge };
    // A face's stored sense bit read STRUCTURALLY, never re-derived
    // from a normal: for a sphere the chart normal is the outward
    // radial, so `sense` says on which side of that sphere the material
    // lies, which is which offset sphere the rolling ball's centre
    // rides (`plane_sphere_blend`).
    let sense = |f: FaceKey| body.get_face(f).map(|d| d.sense).ok_or_else(broken);
    let senses = (sense(face_a)?, sense(face_b)?);
    let n_a = geom_brep::implicit_outward_normal(&sa, senses.0, p).vec();
    let n_b = geom_brep::implicit_outward_normal(&sb, senses.1, p).vec();
    let (convexity, convexity_margin, branch) = match wedge {
        geom_brep::WedgeVerdict::Crease {
            convexity, margin, ..
        } => (
            convexity,
            decided_as(geom_brep::WedgeRead::Sign.erased(), convexity, margin, band),
            Branch::Rim,
        ),
        geom_brep::WedgeVerdict::Seam { margin, .. } => {
            let margin = margin.map(|reading| {
                let decided = geom_core::Decided {
                    sign: Sign::Zero,
                    margin: reading,
                    predicate: geom_brep::WedgeRead::Wedge.erased(),
                };
                ClassifiedMargin::of(decided, band)
            });
            return Ok(Resolved::Smooth(edge, margin));
        }
        // A cusp or slit: a cusp's ball rests in the material, as a
        // convex edge's does, a slit's in the void, as a concave edge's
        // does. Its crossing is the one on the side both faces leave
        // the edge by, the `he_plus` face's inward unit
        // (`arms::Branch`); a chamfer's feet leave it on that side too,
        // each along its own face. The link records the end's reading as its
        // convexity margin: that is the decision its convexity came
        // from.
        geom_brep::WedgeVerdict::End { end, margin, .. } => {
            let convexity = end.side();
            let toward = inward_unit(n_a, tau.normalize());
            (
                convexity,
                decided_as(
                    geom_brep::WedgeRead::CuspSide.erased(),
                    convexity,
                    margin,
                    band,
                ),
                Branch::Knife(toward),
            )
        }
        geom_brep::WedgeVerdict::Lamina => return Err(unsettled(UnsettledWedge::Lamina)),
        geom_brep::WedgeVerdict::Mixed(stations) => {
            return Err(unsettled(UnsettledWedge::Mixed(stations)));
        }
        geom_brep::WedgeVerdict::InBand(escalation) => {
            return Err(unsettled(UnsettledWedge::InBand(escalation)));
        }
    };
    let (arm, blend, axis) = classify_arm(
        &sa,
        n_a,
        &sb,
        n_b,
        senses,
        &carrier,
        p,
        tau,
        extent,
        size,
        convexity,
        branch,
        (LinkAt::edge(edge), (face_a, face_b)),
        kind,
        band,
    )?;
    let site = EdgeSite {
        edge,
        he_plus,
        start,
        end,
    };
    Ok(Resolved::Link(arm_link(
        site,
        (face_a, face_b),
        (arm, blend, axis),
        (convexity, convexity_margin),
        extent,
    )))
}

/// **A resolved link**: its site and supports, the arm
/// [`classify_arm`] read for them, and the convexity its arm's side was
/// picked by — an edge's ([`resolve_link`]) and a contact crescent's
/// alike.
fn arm_link<T: Real, S>(
    site: S,
    (face_a, face_b): (FaceKey, FaceKey),
    (arm, blend, axis): (BlendArm, ArmRecord<T>, Option<SupportAxis>),
    (convexity, convexity_margin): (Convexity, ClassifiedMargin),
    arm_len: Lever<T>,
) -> Link<T, ArmRecord<T>, S> {
    Link {
        site,
        face_a,
        face_b,
        arm,
        blend,
        convexity,
        convexity_margin,
        arm_len,
        support_axis: axis
            .map(|(relation, margin)| support_axis_row(face_a, face_b, relation, margin)),
    }
}

/// **The row a curved arm's coaxiality decision makes** between a
/// link's two supports.
pub(super) fn support_axis_row(
    face_a: FaceKey,
    face_b: FaceKey,
    relation: topo::Relation,
    margin: MarginDiag,
) -> topo::Coincidence {
    row(
        [face_a, face_b].map(|f| topo::RowCell::face(topo::Operand::A, f)),
        relation,
        topo::DecisionSite::BatterySupportAxis,
        margin,
    )
}

/// A plane's stored in-plane seam reference — the deterministic,
/// isometry-equivariant `u_ref` seed the rim blend's torus chart
/// inherits (never a coordinate-axis tie-break).
fn plane_u<T: Real>(s: &Surface<T>) -> Vec3<T> {
    match s {
        Surface::Plane { frame, .. } => frame.u_ref(),
        _ => Vec3::new(T::zero(), T::zero(), T::zero()),
    }
}

/// The roster [`BlendError::SpineUnsupported`] advertises — every
/// [`BlendArm`] the fillet table carries, hand-formatted because the
/// payload is a `&'static str`. `arms::the_refusal_roster_names_every_arm`
/// checks it against [`BlendArm::name`], so an arm that grows without
/// its roster row goes red rather than shipping a stale refusal.
pub(super) const ARM_ROSTER: &str = "non-(plane–plane / plane–sphere / coaxial surfaces of revolution / \
     cylinder–plane(∥) / cylinder–cylinder)";

/// What the chamfer's one refusal for an uncovered pair names: its arms
/// are plane–plane and a coaxial pair.
const CHAMFER_SUPPORTS: &str = "non-(plane–plane / coaxial surfaces of revolution)";

/// What either verb's refusal names where a support is one sheet of a
/// spindle torus: a surface of revolution, about the pair's own axis even,
/// that no arm traces ([`super::arms::Meridian::trace`]), so the table's
/// own words would not say what is wrong.
const SPINDLE_SUPPORT: &str =
    "a support is a sheet of a spindle torus, whose tube reaches its axis";

/// What a refusal on kind names: `table`, the verb's arms, unless a
/// spindle sheet is the reason.
fn missed_on_kind<T: Real>(
    (sa, sb): (&Surface<T>, &Surface<T>),
    table: &'static str,
) -> &'static str {
    if [sa, sb]
        .iter()
        .any(|s| s.kind() == geom::SurfaceKind::Spindle)
    {
        SPINDLE_SUPPORT
    } else {
        table
    }
}

/// The roster as data, for the arm-coverage row that keeps it honest.
#[must_use]
pub fn arm_roster() -> &'static str {
    ARM_ROSTER
}

/// The refusal a pair takes when its supports ARE an arm's kinds but do
/// not share the axis (or the ruling) that arm's spine is derived from.
pub(super) const NOT_COAXIAL: &str =
    "a curved support pair whose supports do not share one axis of revolution or one ruling";

/// What a curved arm decided its two supports share, and the margin it
/// was decided on.
type SupportAxis = (topo::Relation, MarginDiag);

/// A row the battery decided from values, its cells in the source
/// body's keys.
fn row(
    cells: [topo::RowCell; 2],
    relation: topo::Relation,
    site: topo::DecisionSite,
    margin: MarginDiag,
) -> topo::Coincidence {
    topo::Coincidence {
        cells,
        more: [None; 3],
        relation,
        site,
        margin,
        discharge: topo::Discharge::of(margin),
    }
}

/// **`BlendDecision::SupportCoaxiality`** — do a curved pair's two supports
/// really share the axis (or the ruling) its arm's spine is derived
/// from?
///
/// Margin: the configuration's **departure** from that hypothesis in
/// METERS, at the link's own lever arm — the rim radius for a coaxial
/// pair, the link extent for a ruled one. An angular misalignment
/// enters as `|n̂ × k̂|` times that arm; a sphere's centre enters as its
/// own distance off the axis. `Sign::Zero` is the hypothesis holding.
///
/// This is the one metric fact a curved arm needs and cannot read
/// structurally: the surface KINDS are matched on stored variants, the
/// nappe on a sign, the material side on a stored bit — but "these two
/// stored axes are the same axis" is a comparison of placed geometry,
/// and placement round-off makes exact equality the wrong question.
/// Deciding it here is what keeps a NON-coaxial pair — whose spine is
/// neither line nor circle, i.e. the canal family — from being minted
/// as an exact torus that is not one.
///
/// On a body whose edge carriers are certified the margin is Zero by
/// implication and not by luck: a circle lying wholly on a sphere has
/// its own axis through that sphere's centre, and a circle lying wholly
/// on a coaxial cylinder or cone is a latitude of it, so the carrier
/// already witnesses the shared axis. This predicate is what makes that
/// implication a CHECKED premise rather than an unstated chain through
/// somebody else's certificate. The Zero is still a coaxiality decided
/// from values, so the margin it was decided on is returned for the
/// link to record; a nonzero one is handed to `refuse`, the verb's own
/// refusal for a pair its table does not cover.
fn support_coaxiality<T: Decide>(
    departure: T,
    band: Band,
    refuse: impl FnOnce(PairMiss) -> BlendError,
) -> Result<MarginDiag, BlendError> {
    let decision = BlendDecision::SupportCoaxiality;
    let decided = classify_reported(BlendSite::Chain, decision, Margin::of(departure), band)?;
    match decided.sign {
        Sign::Zero => Ok(decided.margin),
        Sign::Positive | Sign::Negative => Err(refuse(PairMiss::NotCoaxial(ClassifiedMargin::of(
            decided, band,
        )))),
    }
}

/// The support-pair → analytic-arm table (C8's list, restricted to
/// the arms this unit implements). Anything else refuses typed.
///
/// The two plane-support rows keep their own closed forms; every curved
/// pair goes through the shared sheet reduction
/// ([`super::arms::Meridian`] / [`super::arms::Ruling`]), whose family
/// is chosen by the RIM CARRIER's own stored shape — a coaxial pair
/// meets in a circle, a ruled pair in a line.
///
/// The chamfer's table is two rows wide — the strip over two planes,
/// and the band through the two foot circles over a pair meeting in a
/// circle, decided coaxial as the fillet's curved rows are — and refuses
/// everything else, with the same shape and the same honesty: another
/// curved pair is a real chamfer whose arm is not built, not a geometry
/// this kernel will approximate.
///
/// A curved row also returns the margin its coaxiality was decided on
/// ([`support_coaxiality`]); the planar rows decide none.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
#[allow(clippy::too_many_arguments)]
pub(super) fn classify_arm<T: Decide + Bounds>(
    sa: &Surface<T>,
    n_a: Vec3<T>,
    sb: &Surface<T>,
    n_b: Vec3<T>,
    // The two supports' stored sense bits, in `(sa, sb)` order.
    senses: (geom_brep::FaceSense, geom_brep::FaceSense),
    carrier: &Curve3<T>,
    p: Point3<T>,
    tau: Vec3<T>,
    extent: Lever<T>,
    size: Size<T>,
    convexity: Convexity,
    branch: Branch<T>,
    // The link and its two support faces, in `(sa, sb)` order.
    (at, faces): (LinkAt, (FaceKey, FaceKey)),
    kind: BlendKind,
    band: Band,
) -> Result<(BlendArm, ArmRecord<T>, Option<SupportAxis>), BlendError> {
    let radius = size.get();
    if matches!(kind, BlendKind::Chamfer) {
        let refuse = |miss| BlendError::ChamferArmUnsupported {
            meet: at.meet,
            supports: missed_on_kind((sa, sb), CHAMFER_SUPPORTS),
            miss,
        };
        return match (sa, sb, carrier.as_circle()) {
            (Surface::Plane { .. }, Surface::Plane { .. }, _) => Ok((
                BlendArm::PlanePlaneStrip,
                chamfer_strip(p, UnitVec3::along(tau), n_a, n_b, radius, band)
                    .map_err(carrier_frame_refused(at.site(), at.entity()))?,
                None,
            )),
            // Two supports meeting in a circle, once each is decided to
            // share its axis, as the fillet's coaxial rows decide it.
            (_, _, Some(circle)) => chamfer_arm(
                (sa, sb),
                (n_a, n_b),
                senses,
                circle,
                (p, tau),
                size,
                convexity,
                refuse,
                (at, faces),
                band,
            ),
            _ => Err(refuse(PairMiss::Kinds)),
        };
    }
    // A knife's ball is read in a sheet, whichever its supports: two
    // planes or a plane and a sphere meet at no knife on a valid body
    // (coplanar faces are a lamina, a sphere touches a plane at a
    // point), and if one were asked the sheet reduction traces a plane
    // all the same, so `BlendDecision::KnifeRoom` refuses it there, where
    // every other knife's room is decided ([`super::arms::offset_room`]).
    if let Branch::Knife(_) = branch {
        return curved_arm(
            sa, sb, senses, convexity, branch, carrier, p, extent, size, at, band,
        )
        .map(|(arm, blend, axis)| (arm, blend, Some(axis)));
    }
    // The plane–sphere rows' ball exists where the offset plane meets
    // the offset sphere, decided before the arm reads `√s²`.
    let ball_room = |origin, n, center, r, sense| {
        let room = plane_sphere_room(origin, n, center, r, radius, sense, convexity);
        room_at(at, &branch, Some(room), radius, band)
    };
    match (sa, sb) {
        (Surface::Plane { .. }, Surface::Plane { .. }) => Ok((
            BlendArm::PlanePlaneCylinder,
            plane_plane_blend(p, UnitVec3::along(tau), n_a, n_b, size, convexity, band)
                .map_err(arm_missed(at))?,
            None,
        )),
        (
            Surface::Plane {
                frame: plane_frame, ..
            },
            Surface::Sphere {
                frame: sphere_frame,
                radius: r,
                ..
            },
        ) => {
            let origin = plane_frame.origin();
            let center = sphere_frame.origin();
            let room = ball_room(origin, n_a, center, r.get(), senses.1)?;
            Ok((
                BlendArm::PlaneSphereTorus,
                room.plane_sphere(
                    origin,
                    plane_normal(plane_frame, senses.0),
                    plane_u(sa),
                    center,
                    r.get(),
                    size,
                    (senses.1, convexity),
                    band,
                )
                .map_err(arm_missed(at))?,
                None,
            ))
        }
        (
            Surface::Sphere {
                frame: sphere_frame,
                radius: r,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let center = sphere_frame.origin();
            let origin = plane_frame.origin();
            let room = ball_room(origin, n_b, center, r.get(), senses.0)?;
            let mut b = room
                .plane_sphere(
                    origin,
                    plane_normal(plane_frame, senses.1),
                    plane_u(sb),
                    center,
                    r.get(),
                    size,
                    (senses.0, convexity),
                    band,
                )
                .map_err(arm_missed(at))?;
            core::mem::swap(&mut b.trim_a, &mut b.trim_b);
            Ok((BlendArm::PlaneSphereTorus, b, None))
        }
        _ => curved_arm(
            sa, sb, senses, convexity, branch, carrier, p, extent, size, at, band,
        )
        .map(|(arm, blend, axis)| (arm, blend, Some(axis))),
    }
}

/// **A plane support's outward unit normal**: its frame's minted axis,
/// flipped where the face is reversed, the direction
/// [`geom_brep::implicit_outward_normal`] reads off the plane's
/// gradient, held as a direction.
fn plane_normal<T: Real>(frame: &geom::Frame<T>, sense: geom_brep::FaceSense) -> UnitVec3<T> {
    let axis = frame.axis_unit();
    if sense.same_sense() { axis } else { -axis }
}

/// **The chamfer's coaxial row**: a circle two surfaces of revolution
/// about its axis meet in, read in the meridian sheet through `p`.
///
/// In order, each on its own margin: the two supports' departures from
/// the circle's axis (`BlendDecision::SupportCoaxiality`, as the
/// fillet's coaxial rows decide theirs); the room the traces leave the
/// band (`BlendDecision::ChamferRoom`, [`setback_room`]), before a foot is
/// read past where its trace runs; each trim circle off the axis; and
/// which surface runs through the two circles ([`revolved_form`]). A
/// support the sheet does not trace is a pair the chamfer's table does
/// not cover.
///
/// **A trim off the axis**: a support that runs in to the axis (a post's
/// flat top, a dome) may end before the setback does, so its foot's
/// signed distance from the axis along the sheet's radial is the margin
/// of `BlendDecision::FaceClearance` on that face. Only a definitely
/// positive one is a circle; zero is a cap consumed to a point and a
/// negative one consumed past the axis, and both refuse typed.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn chamfer_arm<T: Decide + Bounds>(
    (sa, sb): (&Surface<T>, &Surface<T>),
    (n_a, n_b): (Vec3<T>, Vec3<T>),
    senses: (geom_brep::FaceSense, geom_brep::FaceSense),
    circle: &geom::Circle<T>,
    (p, tau): (Point3<T>, Vec3<T>),
    size: Size<T>,
    convexity: Convexity,
    refuse: impl Fn(PairMiss) -> BlendError,
    (at, faces): (LinkAt, (FaceKey, FaceKey)),
    band: Band,
) -> Result<(BlendArm, ArmRecord<T>, Option<SupportAxis>), BlendError> {
    let setback = size.get();
    let sheet = Meridian::new(circle.frame().axis_line(), p, band)
        .map_err(carrier_frame_refused(at.site(), at.entity()))?;
    let (Some((ta, da)), Some((tb, db))) = (
        sheet.trace(sa, ball_side(convexity, senses.0)),
        sheet.trace(sb, ball_side(convexity, senses.1)),
    ) else {
        return Err(refuse(PairMiss::Kinds));
    };
    let margin = support_coaxiality(da.max(db), band, refuse)?;
    let tau = tau.normalize();
    let supports = [(ta, inward_unit(n_a, tau)), (tb, -inward_unit(n_b, tau))];
    let feet = coaxial_chamfer_feet(p, supports, setback);
    let room = setback_room(p, supports, setback);
    match classify(
        at.site(),
        BlendDecision::ChamferRoom,
        Margin::of(room),
        band,
    )? {
        Sign::Positive => {}
        sign => {
            return Err(BlendError::SetbackDoesNotFit {
                meet: at.meet,
                margin: classified(BlendDecision::ChamferRoom, room, band, sign),
                setback: certified_lo(setback),
            });
        }
    }
    for (face, foot) in [(faces.0, feet[0]), (faces.1, feet[1])] {
        let reach = (foot - sheet.axis().origin).dot(sheet.radial());
        // The rim is no room a setback fits in, so the refusal claims
        // none.
        face_clearance_margin(face, reach, circle.radius(), None, false, band)?;
    }
    let form = revolved_form(&sheet, feet, (at, band))?;
    Ok((
        BlendArm::CoaxialChamfer,
        coaxial_chamfer(&sheet, feet, setback, form),
        Some((topo::Relation::Coaxial, margin)),
    ))
}

/// **`BlendDecision::ChamferForm`** — which surface of revolution runs
/// through a coaxial chamfer's two foot circles. Two margins in METERS:
/// how far apart the feet stand along the axis, and how far off it. The
/// first at `Sign::Zero` is the plane square to the axis, the second the
/// cylinder about it, and both definite the cone; in band, the band is
/// neither certainly flat nor certainly a cone, and it escalates.
///
/// Both zero would put the feet at one point, which
/// `BlendDecision::ChamferRoom` has decided they are not: the room is no
/// more than their distance.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn revolved_form<T: Decide + Bounds>(
    sheet: &Meridian<T>,
    [foot_a, foot_b]: [Point3<T>; 2],
    (at, band): (LinkAt, Band),
) -> Result<RevolvedForm<T>, BlendError> {
    let run = foot_b - foot_a;
    let apart = |x: T| classify(at.site(), BlendDecision::ChamferForm, Margin::of(x), band);
    let along = apart(run.dot(sheet.axis().dir.get()))?;
    let off = apart(run.dot(sheet.radial()))?;
    match (along, off) {
        (Sign::Zero, Sign::Zero) => Err(invariant_broken(
            at.entity(),
            "a coaxial chamfer's two feet are one point, past a room decided between them",
        )),
        (Sign::Zero, _) => Ok(RevolvedForm::Plane),
        (_, Sign::Zero) => {
            let radius = (foot_a.mid(foot_b) - sheet.axis().origin).dot(sheet.radial());
            match geom::Radius::new(radius, band) {
                Ok(radius) => Ok(RevolvedForm::Cylinder(radius)),
                Err(_) => Err(invariant_broken(
                    at.entity(),
                    "a chamfer cylinder's radius, midway between two feet decided off the \
                     axis, is none",
                )),
            }
        }
        _ => Ok(RevolvedForm::Cone),
    }
}

/// Which ruled arm a support pair takes, by stored surface KIND alone,
/// keyed so `trim_a` stays the FIRST support's trimline in every row (the
/// pair is reduced in the caller's own order, so nothing is swapped).
fn ruling_arm<T: Real>(sa: &Surface<T>, sb: &Surface<T>) -> Option<BlendArm> {
    use Surface::{Cylinder, Plane};
    match (sa, sb) {
        (Cylinder { .. }, Cylinder { .. }) => Some(BlendArm::CylinderCylinderCylinder),
        (Cylinder { .. }, Plane { .. }) | (Plane { .. }, Cylinder { .. }) => {
            Some(BlendArm::CylinderPlaneCylinder)
        }
        _ => None,
    }
}

/// **The curved-support rows**, all of them: reduce both supports to
/// their traces in the pair's own sheet, decide the shared-axis
/// hypothesis, and mint the torus or the cylinder the crossing implies.
///
/// The family is read off the rim's stored carrier — a circle puts the
/// pair in a meridian, a line in a cross-section — so a
/// `(Cylinder, Plane)` pair takes the torus row when it meets in a
/// latitude circle and the cylinder row when it meets along a ruling,
/// with no orientation guessed anywhere.
///
/// **The side each trace rests the ball on folds the chain's stored
/// convexity verdict** (S10/S11): a support's stored sense bit says
/// which side of its chart its material is on, and the ball sits on
/// that side exactly when the chain is CONVEX — on a concave chain it
/// rolls in the void, the far side of every support — so the side
/// handed to the trace is [`ball_side`] of that bit, the
/// identity on a convex chain. ONE fold with ONE home, the chain's
/// convexity verdict read by the functions beside it in this module:
/// `signed` for the arms that displace by `±r` ([`plane_plane_blend`],
/// [`super::arms::plane_sphere_blend`], `open::planar::corner_plan`),
/// `ball_side` for the ones that pick a side, and
/// [`super::arms::corner_ball`]'s rest depth its one negation. The
/// `Ruling` row folds it too, on both sides: the convex side carves the
/// rod with a flat milled along it, the CONCAVE side carves a rod's
/// section standing on a block's top edge (the sunk rod, built through
/// the extrude door —
/// `review_fillet_h7_r1_probes::a_sunk_rod_has_concave_ruled_creases_that_add_material`
/// pins its material-adding band at `ΔV = +2·A·L`), and the
/// cylinder–cylinder row carves a parallel rod pair on both sides, the
/// waist's concave creases and the lens's convex ones
/// (`a_rod_pair_fillets_its_cylinder_cylinder_creases`).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn curved_arm<T: Decide + Bounds>(
    sa: &Surface<T>,
    sb: &Surface<T>,
    senses: (geom_brep::FaceSense, geom_brep::FaceSense),
    convexity: Convexity,
    branch: Branch<T>,
    carrier: &Curve3<T>,
    p: Point3<T>,
    extent: Lever<T>,
    size: Size<T>,
    at: LinkAt,
    band: Band,
) -> Result<(BlendArm, ArmRecord<T>, SupportAxis), BlendError> {
    let radius = size.get();
    // The ball exists only where the offset traces cross
    // (`BlendDecision::KnifeRoom` at a knife, away from the rim;
    // `BlendDecision::BallRoom` at a rim), decided once the pair is known to be
    // coaxial or co-ruled and before any centre is read, and before the
    // arm table is asked: a knife on a pair the table does not cover
    // (two planes) has no room, and says so there.
    let room = |ta, tb| room_at(at, &branch, offset_room(p, ta, tb, radius), radius, band);
    let unsupported = || BlendError::SpineUnsupported {
        meet: at.meet,
        supports: missed_on_kind((sa, sb), ARM_ROSTER),
        miss: PairMiss::Kinds,
    };
    let not_coaxial = |miss| BlendError::SpineUnsupported {
        meet: at.meet,
        supports: NOT_COAXIAL,
        miss,
    };
    let framed = carrier_frame_refused(at.site(), at.entity());
    match *carrier {
        Curve3::Circle(the_circle @ geom::Circle { .. }) => {
            let frame = the_circle.frame();
            let sheet = Meridian::new(frame.axis_line(), p, band).map_err(framed)?;
            let (Some((ta, da)), Some((tb, db))) = (
                sheet.trace(sa, ball_side(convexity, senses.0)),
                sheet.trace(sb, ball_side(convexity, senses.1)),
            ) else {
                return Err(unsupported());
            };
            let margin = support_coaxiality(da.max(db), band, not_coaxial)?;
            let axis = (topo::Relation::Coaxial, margin);
            let room = room(ta, tb)?;
            let record = room.meridian(&sheet, (ta, tb), size, branch);
            Ok((BlendArm::CoaxialTorus, record, axis))
        }
        Curve3::Line(geom::Line { dir, .. }) => {
            let arm = ruling_arm(sa, sb);
            if arm.is_none() && matches!(branch, Branch::Rim) {
                return Err(unsupported());
            }
            let sheet = Ruling {
                tau: dir,
                rim: p,
                lever: extent.length(),
            };
            let (Some((ta, da)), Some((tb, db))) = (
                sheet.trace(sa, ball_side(convexity, senses.0)),
                sheet.trace(sb, ball_side(convexity, senses.1)),
            ) else {
                return Err(unsupported());
            };
            let margin = support_coaxiality(da.max(db), band, not_coaxial)?;
            let axis = (topo::Relation::CoRuled, margin);
            let room = room(ta, tb)?;
            let arm = arm.ok_or_else(unsupported)?;
            let record = room
                .ruling(&sheet, (ta, tb), size, branch, band)
                .map_err(arm_missed(at))?;
            Ok((arm, record, axis))
        }
        _ => Err(unsupported()),
    }
}

/// **Predicate 4 over one walked chain**: every junction judged by
/// [`chain_g1`] at its own two carriers, returning the junctions (as
/// positions in [`Chain::junctions`]) where two plane–plane links turn
/// a DEFINITE corner, and a row for each junction decided tangent, in
/// junction order. A definite turn at a junction involving a curved
/// link refuses; an in-band reading escalates at either.
///
/// # Errors
///
/// [`BlendError::ChainNotG1`] at a curved junction,
/// [`BlendError::Escalated`], and [`BlendError::ChainNotConnected`]
/// when a link has no carrier.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn chain_turns<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    chain: &Chain<T, B>,
    band: Band,
) -> Result<(Vec<usize>, Vec<topo::Coincidence>), BlendError> {
    let ring: Vec<&Link<T, B>> = chain.links().collect();
    let mut turns = Vec::new();
    let mut tangent = Vec::new();
    for (at, j) in chain.junctions.iter().enumerate() {
        let v = &j.vertex;
        // The junction's two links are the ones the walk found
        // incident to it; a record that names any other link is a
        // walk defect, and this tripwire makes it loud in every
        // build that keeps debug assertions rather than a verdict
        // taken on a far-end tangent. The pin is the suites' rows,
        // which read the record and the carve, not this line.
        let (a, b) = (ring[j.arriving], ring[j.leaving]);
        debug_assert!(
            [a, b].iter().all(|l| l.start() == *v || l.end() == *v),
            "a junction's two links both touch it: {j:?}"
        );
        let (ca, ta0, ta1) = carrier_of(body, a.edge())?;
        let (cb, tb0, tb1) = carrier_of(body, b.edge())?;
        let tv = body
            .get_vertex(*v)
            .and_then(|x| body.get_point(x.point))
            .copied();
        // Each link's tangent at its end on the junction's vertex, heading
        // INTO the junction, so a smooth joint reads the two opposed. A
        // link's carrier runs from its start vertex to its end.
        let into = |l: &Link<T, B>, c: &Curve3<T>, t0: T, t1: T| -> Vec3<T> {
            if l.start() == *v {
                -c.deriv(t0)
            } else {
                c.deriv(t1)
            }
        };
        let (tau_a, tau_b) = (into(a, &ca, ta0, ta1), into(b, &cb, tb0, tb1));
        let arm = junction_arm(&[(&ca, (ta0, ta1)), (&cb, (tb0, tb1))], tv);
        let g1 = chain_g1(tau_a, tau_b, arm, *v, band);
        if g1.is_ok() && junction_pairs(body, a, b)? == SupportPairs::Two {
            band_g1(body, a, b, *v, band)?;
        }
        match g1 {
            // At a Zero `sin θ` over a definitely positive arm the two
            // unit tangents are within the band of `±1` apart, so the
            // dot's sign is certain on any enclosure; it is read, not
            // metered.
            Ok(margin) => tangent.push(row(
                [a.edge(), b.edge()].map(|e| topo::RowCell::edge(topo::Operand::A, e)),
                topo::Relation::Tangent {
                    aligned: certified_hi(tau_a.dot(tau_b)) < 0.0,
                },
                topo::DecisionSite::BatteryJoint,
                margin,
            )),
            Err(BlendError::ChainNotG1 { .. }) if turns_built(body, a, b)? => {
                turns.push(at);
            }
            Err(e) => return Err(e),
        }
    }
    // A SELF-CLOSED single link registers no junction: its vertex
    // holds only its own two ends, so the walk finds no unused link
    // there and the loop above has nothing to walk, and the chain's
    // own closure would go unmetered. The
    // wrap-around is still a junction of the spine — the link's
    // carrier arrives at its start vertex and leaves it again — so
    // it is metered here, on the one link's own carrier endpoints:
    // the tangent arriving at `t1` against the tangent leaving at
    // `t0`, under the SAME predicate as every other junction. It is
    // vacuously satisfied by a `Curve3::Circle` (the closed carrier
    // this kernel mints today), and is the live check the day a
    // closed NURBS carrier arrives with a kink at its seam.
    if matches!(chain.closure, ChainClosure::Closed) && chain.junctions.is_empty() {
        let l = chain.first();
        if l.start() == l.end() {
            let (c, t0, t1) = carrier_of(body, l.edge())?;
            let at = body
                .get_vertex(l.start())
                .and_then(|x| body.get_point(x.point))
                .copied();
            // One cell meeting itself is not a coincidence of two, so
            // its Zero records no row.
            chain_g1(
                c.deriv(t1),
                c.deriv(t0),
                junction_arm(&[(&c, (t0, t1))], at),
                l.start(),
                band,
            )?;
        }
    }
    Ok((turns, tangent))
}

/// **The junction verdict**: whether the two links meeting at a
/// chain's junction lie on ONE support pair or TWO, and on one, how. A
/// blend support is its stored surface record (DESIGN
/// `[coincidence.door]`: two distinct records at rest are two surfaces),
/// so the verdict reads the links' four supports as records, in either
/// slot order. On one pair one arm blends both links and their bands are
/// one surface through the junction; on two, the band passes from one
/// link's surface to the next one's along a section
/// ([`super::junction`]).
///
/// Every reader of a junction takes this verdict and no other reading:
/// predicate 4's band reading, the open-chain door and the closed rim's
/// routing and mixed door ([`super::junction::admit`]), the half-band
/// walls' seam routing, and the reach meter's sections. Which FACE the
/// links share on two pairs is the carve's question, read as the
/// vertex's edge fan ([`super::trihedron::Trihedron`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SupportPairs {
    /// The links lie on different support pairs.
    Two,
    /// One pair, across the cut between two faces of one surface record:
    /// at rest, a curved record's period cut, since tier 3 leaves no two
    /// faces of one plane record meeting.
    AcrossCut,
    /// One pair, on the same two faces: a pinch.
    SameFaces,
}

impl SupportPairs {
    /// Whether the two links lie on one support pair.
    pub(crate) fn one(self) -> bool {
        !matches!(self, Self::Two)
    }
}

/// Judge the junction between `a` and `b` ([`SupportPairs`]).
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when a link's support face does not
/// resolve.
pub(crate) fn junction_pairs<T: Real, B>(
    body: &Body<T>,
    a: &Link<T, B>,
    b: &Link<T, B>,
) -> Result<SupportPairs, BlendError> {
    let surface = |f: FaceKey| -> Result<SurfaceKey, BlendError> {
        body.get_face(f)
            .map(|fd| fd.surface)
            .ok_or_else(|| unresolved(EntityId::Face(f), "a link's support"))
    };
    let (a0, a1) = (surface(a.face_a)?, surface(a.face_b)?);
    let (b0, b1) = (surface(b.face_a)?, surface(b.face_b)?);
    if !((a0, a1) == (b0, b1) || (a0, a1) == (b1, b0)) {
        return Ok(SupportPairs::Two);
    }
    let faces = |l: &Link<T, B>| {
        let mut f = [l.face_a, l.face_b];
        f.sort_unstable();
        f
    };
    Ok(if faces(a) == faces(b) {
        SupportPairs::SameFaces
    } else {
        SupportPairs::AcrossCut
    })
}

/// **`BlendDecision::ChainG1` over the BANDS at a junction between links on
/// different supports**: the two links' bands at the junction share one
/// section. Two balls' margin is the distance between their section
/// centres; two chamfers' the larger distance between their feet on one
/// support, on the face they share and on their two others, in meters.
/// Zero is the shared section along which the two bands meet G1 (the
/// ball's circle, or the generator between the feet); a definite
/// distance is supports creasing at the junction, where the two bands
/// share no section.
///
/// # Errors
///
/// [`BlendError::UnsupportedChain`] on a definite distance, a band with
/// no section, or chamfer links sharing no one face;
/// [`BlendError::Escalated`] in band.
fn band_g1<T: Decide, B: Banded<T>>(
    body: &Body<T>,
    a: &Link<T, B>,
    b: &Link<T, B>,
    vertex: VertexKey,
    band: Band,
) -> Result<(), BlendError> {
    let p = body
        .get_vertex(vertex)
        .and_then(|x| body.get_point(x.point))
        .copied()
        .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a junction"))?;
    let margin = match (BallSection::of(&a.band(), p), BallSection::of(&b.band(), p)) {
        (Some(ca), Some(cb)) => ca.centre.distance(cb.centre),
        _ if a.arm.is_chamfer() && b.arm.is_chamfer() => feet_apart(a, b, p)?,
        _ => {
            return Err(unbuilt_chain(
                a.edge(),
                "a chain's links meet on different supports where a band has no section",
            ));
        }
    };
    let site = BlendSite::Joint { vertex };
    match classify(site, BlendDecision::ChainG1, Margin::of(margin), band)? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(unbuilt_chain(
            a.edge(),
            "the supports crease at a junction, so its two bands share no section",
        )),
    }
}

/// Two chamfer links' feet through the junction point `p`, apart: the
/// larger of the distance between their feet on the face they share and
/// that between their feet on their two others ([`chamfer_setback_point`]).
fn feet_apart<T: Real, B: Banded<T>>(
    a: &Link<T, B>,
    b: &Link<T, B>,
    p: Point3<T>,
) -> Result<T, BlendError> {
    let shared = shared_face(a.supports(), b.supports())
        .map_err(|_| unbuilt_chain(a.edge(), JUNCTION_NO_HOST))?;
    let foot = |l: &Link<T, B>, f: FaceKey| {
        l.trim_record(f)
            .map(|trim| chamfer_setback_point(&trim.curve, p))
            .ok_or_else(|| {
                invariant_broken(
                    EntityId::Edge(l.edge()),
                    "a junction reads a link's trim on a face it does not stand on",
                )
            })
    };
    let host = foot(a, shared)?.distance(foot(b, shared)?);
    let mate = foot(a, a.across(shared))?.distance(foot(b, b.across(shared))?);
    Ok(host.max(mate))
}

/// **Predicate 4 over every walked chain**, and the chains the verdict
/// carries: each chain's junctions decided ([`chain_turns`]) and the
/// chain broken at every turn
/// ([`break_at_turns`]), so a multi-link chain spans only junctions one
/// band runs through; with the rows of those junctions, in walk order.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub(crate) fn split_at_decided_turns<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    chains: Vec<Chain<T, B>>,
    band: Band,
) -> Result<BrokenChains<T, B>, BlendError> {
    let mut broken: Vec<Chain<T, B>> = Vec::with_capacity(chains.len());
    let mut joints = Vec::new();
    for chain in chains {
        let (turns, tangent) = chain_turns(body, &chain, band)?;
        joints.extend(tangent);
        broken.extend(break_at_turns(chain, &turns));
    }
    Ok((broken, joints))
}

/// **Run the battery** — C8's six predicates over the request's
/// inputs, in C8's order, before any construction — all but predicate
/// 2's reach arm, which needs the plan's feet and runs in the surgery
/// before any mutation. So an `Ok` here does not yet say that no band
/// reaches a face it does not blend; `fillet_edges` asks that too.
///
/// # Errors
///
/// Any of [`BlendError`]'s predicate arms, or
/// [`BlendError::Escalated`] with the offending margin as payload.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn run_battery<T: topo::AtRestPolicy + Bounds>(
    req: &BlendRequest<'_, T>,
    band: Band,
) -> Result<BatteryVerdict<T>, BlendError> {
    run_battery_for(req, band, BlendKind::Fillet)
}

/// **Run the battery for one band kind** — the same predicates in the
/// same order, over the predicates that are FACTS ABOUT THE REQUEST.
///
/// Two of C8's six are rolling-ball facts and a chamfer has no ball:
/// predicate 1 asks whether the ball is small enough for the supports'
/// normal curvature, and predicate 3 whether the ball's own centre
/// locus folds. A ruled strip has neither quantity, so a chamfer run
/// does not meter them — a vacuous predicate reaching the funnel would
/// be a saturated row in the K corpus asserting a check that was never
/// a question. The four that DO transfer (clearance, chain G1,
/// convexity sign, corner configuration) are metered under their
/// existing [`BlendDecision`]s: they measure the same quantities over
/// the same inputs, with the ball radius replaced by the setback, and
/// a second name for the same margin would split one corpus in two.
///
/// # Errors
///
/// Any of [`BlendError`]'s predicate arms, or
/// [`BlendError::Escalated`] with the offending margin as payload.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn run_battery_for<T: topo::AtRestPolicy + Bounds>(
    req: &BlendRequest<'_, T>,
    band: Band,
    kind: BlendKind,
) -> Result<BatteryVerdict<T>, BlendError> {
    let body = req.body;
    let size = req.size;
    let r = size.get();
    let rolling_ball = matches!(kind, BlendKind::Fillet);
    // Resolve first, in request order, each link whole before the next
    // is read: its wedge (predicate 5's per-link sign), its pair's row
    // in the arm table, then a fillet's ball room or a chamfer
    // frustum's plane-trim clearance (predicate 2's), and its arm with
    // the band's frame. So a pair no arm covers refuses before
    // predicate 1, 3 or 4 is asked of any link, and after whatever an
    // earlier link's own resolution refuses. Predicate 6 resolves a
    // corner's unrequested neighbours later (`corner_at`).
    // A smooth seam is left as it is: it joins no chain, and every
    // later predicate reads the request without it.
    // A contact lowers to one link per void crescent at its line, each
    // joined to no other link ([`super::contact`]).
    let mut links = Vec::with_capacity(req.meets.len());
    let mut contacts = Vec::new();
    let mut smooth = Vec::new();
    let mut grown: Vec<super::grown::GrownRun> = Vec::new();
    for meet in &req.meets {
        match *meet {
            // An edge of a run already grown was judged with it.
            Meet::Edge(edge) if grown.iter().any(|run| run.holds(edge)) => {}
            Meet::Edge(edge) => match resolve_link(body, edge, size, band, kind) {
                Ok(Resolved::Link(link)) => links.push(link),
                Ok(Resolved::Smooth(edge, margin)) => smooth.push((edge, margin)),
                Err(unbuilt) => grown.push(super::grown::told(
                    body,
                    &req.meets,
                    edge,
                    unbuilt,
                    (size, kind, band),
                )?),
            },
            Meet::Contact(contact) => {
                // Each crescent's arm: the knife's, between its two
                // supports, toward the void (`super::contact`). The
                // material lies beyond each sheet, so the crescent is a
                // slit's: concave, read off the opposed normals.
                let missed = |f: FaceKey, miss| surface_missed(f, "a contact's support face", miss);
                let lower = |c: super::contact::CrescentRead<T>| {
                    let (face_a, face_b) = c.faces;
                    let read =
                        |f: FaceKey| -> Result<(Surface<T>, geom_brep::FaceSense), BlendError> {
                            let s = body.face_surface(f).cloned().map_err(|m| missed(f, m))?;
                            let sense = body.get_face(f).map(|d| d.sense).ok_or_else(|| {
                                invariant_broken(EntityId::Face(f), "a contact's support face")
                            })?;
                            Ok((s, sense))
                        };
                    let ((sa, sense_a), (sb, sense_b)) = (read(face_a)?, read(face_b)?);
                    let tau = c.carrier.ders1(T::zero()).1;
                    let p = c.carrier.eval(c.length * T::from_f64(0.5));
                    let normals = [(&sa, sense_a), (&sb, sense_b)]
                        .map(|(s, sense)| geom_brep::implicit_outward_normal(s, sense, p).vec());
                    let [n_a, n_b] = normals;
                    let t = n_a.cross(tau).normalize();
                    let toward = match c.site.crescent {
                        super::Crescent::First => t,
                        super::Crescent::Second => -t,
                    };
                    let convexity = Convexity::Concave;
                    let convexity_margin = decided_as(
                        geom_brep::WedgeRead::CuspSide.erased(),
                        convexity,
                        measured(n_a.dot(n_b)),
                        band,
                    );
                    let extent = extent_of(&c.carrier, T::zero(), c.length);
                    let at = LinkAt {
                        meet: Meet::Contact(contact),
                        crescent: c.site.crescent,
                    };
                    let (arm, blend, axis) = classify_arm(
                        &sa,
                        n_a,
                        &sb,
                        n_b,
                        (sense_a, sense_b),
                        &c.carrier,
                        p,
                        tau,
                        extent,
                        size,
                        convexity,
                        Branch::Knife(toward),
                        (at, (face_a, face_b)),
                        kind,
                        band,
                    )?;
                    Ok::<_, BlendError>(arm_link(
                        c.site,
                        (face_a, face_b),
                        (arm, blend, axis),
                        (convexity, convexity_margin),
                        extent,
                    ))
                };
                let [first, second] = super::contact::crescents(body, req.records, contact)?;
                let first = lower(first)?;
                contacts.push([first, lower(second)?]);
            }
        }
    }
    shared_pieces(body, &links, &contacts)?;
    let blended: Vec<EdgeKey> = req
        .meets
        .iter()
        .filter_map(|m| match *m {
            Meet::Edge(e) => Some(e),
            Meet::Contact(_) => None,
        })
        .filter(|e| !smooth.iter().any(|(s, _)| s == e))
        .collect();
    let chains = walk_chains(links);
    // --- 1. radius vs curvature headroom, at every sample of every
    // link, on BOTH supports. A ball fact: not metered for a chamfer.
    let headroom_along = |faces: [FaceKey; 2], convexity, at: &dyn Fn(u32) -> Point3<T>| {
        for i in 0..CHAIN_SAMPLES {
            for f in faces {
                radius_headroom(body, f, convexity, at(i), r, band)?;
            }
        }
        Ok::<_, BlendError>(())
    };
    if rolling_ball {
        for chain in &chains {
            for link in chain.links() {
                let (carrier, t0, t1) = carrier_of(body, link.edge())?;
                let at = |i| carrier.eval(chain_sample_at(t0, t1, i));
                headroom_along([link.face_a, link.face_b], link.convexity, &at)?;
            }
        }
    }

    if rolling_ball {
        for link in contacts.iter().flatten() {
            let [start, end] = link.site.ends.map(|e| e.point);
            let at = |i| start + (end - start) * chain_sample_at(T::zero(), T::one(), i);
            headroom_along([link.face_a, link.face_b], link.convexity, &at)?;
        }
    }

    // --- 2. face clearance (the conservative screen — see
    // `face_clearance`), over every pair of boundary edges of every
    // support face the request touches. The setbacks are the ARM's, so
    // the chamfer's screen runs on the chamfer's own setbacks. A
    // coaxial chamfer's trims are screened against the axis earlier,
    // when its arm is classified (`chamfer_arm`), before its band is
    // minted.
    consumption_sweep(body, &chains, band)?;

    // --- 3. spine regularity, per link. A ball fact: not metered for
    // a chamfer. A circular spine decided regular hands back the token
    // its torus's ring is minted from, and the token takes the place of
    // the link's spine and tube: from here the battery holds each link
    // as predicate 3 decided it (`Regulated`), and the post-battery mint
    // makes its ring from nothing else.
    let chains = match regulated(chains.clone(), kind, band) {
        Ok(chains) => chains,
        Err(folded) => {
            return Err(match apart_before_it_folds(body, &chains, r, kind, band)? {
                Some(apart) => {
                    let (broken, _) = split_at_decided_turns(body, chains, band)?;
                    closing_first(apart, body, &broken, r, band)?
                }
                None => folded.refusal(),
            });
        }
    };
    let contacts = contacts
        .into_iter()
        .map(|[first, second]| {
            Ok([
                regulated_link(first, kind, band)?,
                regulated_link(second, kind, band)?,
            ])
        })
        .collect::<Result<Vec<_>, NotRegulated<T>>>()
        .map_err(NotRegulated::refusal)?;

    // --- 4. chain G1 closure (closed) / termination (open). The
    // junctions the walk recorded are exactly the vertices where two
    // requested links meet. Between two plane–plane links the predicate
    // CLASSIFIES: Zero, one band runs through; definite, the chain
    // breaks there into two ends, which predicate 6 judges with every
    // other chain end; in band, it escalates. At a junction involving a
    // curved link a definite turn refuses.
    let (chains, joints) = split_at_decided_turns(body, chains, band)?;

    // --- 5. convexity-sign consistency along each chain (the
    // per-link sign was decided during resolution; here it must AGREE
    // across the chain, C8's escalate-on-flip).
    for chain in &chains {
        let first = chain.first().convexity;
        for link in chain.links() {
            if link.convexity != first {
                // The number this refusal owes its reader is the
                // margin whose SIGN is the disagreement, and the link
                // already carries it: the edge's wedge fold decided
                // it, at this link's own lever, when the link
                // resolved. Re-deriving one here read the supports'
                // normals a second time and reported `‖n_a × n_b‖` —
                // unsigned, unlevered, and therefore not the quantity
                // the variant documents — with `NaN` standing in for
                // "the normals would not resolve", a structural
                // absence in a measurement's costume. Both go: the
                // decision is the record.
                return Err(BlendError::ConvexitySignFlip {
                    edge: link.edge(),
                    margin: link.convexity_margin,
                    chain: first,
                });
            }
        }
    }

    // --- 6. corner configuration at every OPEN chain's two ends. Each
    // end is judged beside the link that reaches it and against the
    // request, whose count of the vertex's edges decides the end.
    let mut end_faces = CutOffs::none();
    let mut turns: Vec<Turn<T>> = Vec::new();
    let mut mixed: Vec<MixedVertex> = Vec::new();
    let mut round_corners: Vec<RoundCorner<T>> = Vec::new();
    for chain in &chains {
        if let ChainClosure::Open { head, tail } = chain.closure {
            let last = chain.rest().last().unwrap_or(chain.first());
            for (v, link) in [(head, chain.first()), (tail, last)] {
                let end = corner_at(body, v, link, (&blended, &turns), size, band, kind)
                    .or_else(|e| Err(closing_first(e, body, &chains, r, band)?))?;
                match end {
                    Some(BandEnd::CutOff(section)) => end_faces.push(link.edge(), v, section),
                    // Both chains a turn ends reach it; it is one turn,
                    // decided once.
                    Some(BandEnd::Turn(turn)) if !turns.iter().any(|t| t.vertex == v) => {
                        turns.push(*turn);
                    }
                    Some(BandEnd::Patch(Some(m))) if !mixed.contains(&m) => mixed.push(m),
                    Some(BandEnd::RoundPatch(c))
                        if !round_corners.iter().any(|r| r.vertex == v) =>
                    {
                        round_corners.push(*c);
                    }
                    Some(BandEnd::Turn(_) | BandEnd::Patch(_) | BandEnd::RoundPatch(_)) | None => {}
                }
            }
        }
    }
    // A contact's band is cut off where its line ends, its two caps
    // there decided one plane square to the line through the touch.
    for link in contacts.iter().flatten() {
        contact_caps_square(body, link, band)?;
    }
    turns.sort_by_key(|t| t.vertex);
    mixed.sort_by_key(|m| m.vertex);
    round_corners.sort_by_key(|c| c.vertex);

    // --- The one post-battery mint: every predicate has passed, so each
    // link's band and trimlines are stated from its record, a torus's
    // ring from predicate 3's token for that link.
    let contacts = contacts
        .into_iter()
        .map(|[first, second]| Ok::<_, BlendError>([first.minted()?, second.minted()?]))
        .collect::<Result<_, _>>()?;
    let chains = minted(chains)?;
    Ok(BatteryVerdict {
        chains,
        contacts,
        size: req.size,
        kind,
        end_faces,
        joints,
        turns,
        mixed,
        round_corners,
        grown,
        smooth,
    })
}

/// The unordered pair of SURFACES an edge's two supports carry — the
/// stored arena keys, so a co-surface seam is recognized by identity
/// rather than by comparing two placed surfaces for equality.
fn edge_surfaces<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Option<(SurfaceKey, SurfaceKey)> {
    let (a, b) = topo::readback::edge_sides(body, edge).ok()?.surfaces();
    Some(if a <= b { (a, b) } else { (b, a) })
}

/// **A chart-seam vertex, recognized structurally** — the point where a
/// CLOSED rim was cut by the chart seams of its own two supports.
///
/// Its shape, and the whole of it: two incident edges carrying ONE
/// support pair between them, i.e. the same rim arriving and leaving,
/// and beside them one or two CO-SURFACE seams (one surface on both
/// sides, so the dihedral there is zero by construction and not by
/// measurement — the same structural reading S10/S11 require of every
/// sense question). Two where both supports are periodic walls cut at
/// their seams; one where a support is a whole face carrying both arcs —
/// a full revolve's plane disc or annulus, which has no seam to cut it.
/// The one-seam reading also needs `topo::query::rim_of` to list the
/// rim through this vertex: an open run of cocircular arcs whose walls
/// a sweep keeps apart, beside a whole face (a partial revolve's arc
/// run, one meridian piece on its wedge cap), has the same orbit at its
/// station, and there the recourse's "request the rim whole, `rim_of`
/// lists it" would be false — so the reading asks that door itself:
/// `rim_lists(seed, arcs)` is the caller's `rim_of` read, true iff the
/// rim it lists from `seed` holds every one of `arcs` (passed in, since
/// that door wants `Bounds` and this classifier is generic over
/// [`Decide`] alone).
///
/// The two families must be the SAME geometry, not merely the right
/// counts: each seam's surface has to be one of the rim's own two
/// supports. That is what makes this the rim's own charts cut — a
/// co-surface edge on some unrelated third surface is somebody else's
/// seam passing through, and the vertex it makes is not this one.
///
/// The surface is smooth through such a point: nothing about the
/// geometry changes across a seam, only which chart names it. So it is
/// not a corner, no end rule addresses it, and the door that does
/// is the closed-rim one — which is what [`UnbuiltEnd::Seam`]
/// says.
///
/// # One rule, three readings, and which is the weakest
///
/// The same incidence is spelled at three sites, deliberately not
/// shared, because each answers a different question and two of them
/// run against a body the third has already mutated:
///
/// - **here** — a REFUSAL classifier over a chain end's edge orbit. It
///   reads incidence and nothing else: no convexity, no arm, no
///   support-face resolution (the one-seam arm adds `rim_of`'s answer,
///   itself a read of stored incidence and carrier bits). It is the WEAKEST of the three, and that
///   is load-bearing rather than incidental — a tag that fired only
///   where the carve succeeds could not name a door in its recourse at
///   all, and the price is that the recourse must be TRUE ON BOTH
///   material sides, since this predicate is blind to convexity — which
///   `FILLET3_SEAM_VERTEX_RECOURSE` is: the closed-rim band carves a
///   concave rim through the same walk as a convex one;
/// - `surgery::resolve_seam_split_rim` — the multi-arc ADMISSION,
///   which adds everything this one omits (one support pair for the
///   whole rim, ring-free half-band supports each carrying one arc, the
///   arcs walking one cycle) and so is strictly stronger;
/// - `surgery::resolve_annulus` / `wall_seam` — the ONE-EDGE admission,
///   whose set-equality on the rim vertex's orbit is the same shape
///   read against a single self-closed edge, its mate wall's
///   doubly-traversed seam, and its host's where the host is a wall (a
///   plane host carries none).
///
/// The intended relation is: this one ADMITS every site the other two
/// do, and more. Anything that narrows it must narrow the recourse with
/// it; anything that widens the other two must not silently assume this
/// one already screened it.
pub(super) fn is_seam_vertex<T: Decide>(
    body: &Body<T>,
    edges: &[EdgeKey],
    rim_lists: impl FnOnce(EdgeKey, &[EdgeKey]) -> bool,
) -> bool {
    let mut seams: Vec<SurfaceKey> = Vec::new();
    let mut rim: Vec<(EdgeKey, (SurfaceKey, SurfaceKey))> = Vec::new();
    for e in edges {
        let Some((a, b)) = edge_surfaces(body, *e) else {
            return false;
        };
        if a == b {
            seams.push(a);
        } else {
            rim.push((*e, (a, b)));
        }
    }
    let [(arrive, (p, q)), (_, second)] = rim[..] else {
        return false;
    };
    if (p, q) != second || !seams.iter().all(|s| *s == p || *s == q) {
        return false;
    }
    match seams.len() {
        2 => true,
        // One seam: a whole face carries the rim on one side, so
        // nothing about this vertex alone says the rim is CLOSED — one
        // arc of an open cocircular run (a partially revolved D's
        // meridian pieces) has
        // the same orbit, and so do arcs that close on shared vertices
        // but sit on circles `rim_of` does not read as one (the same
        // point set stored on bits of its own per arc). The recourse
        // promises `rim_of` lists the rim, so the reading is THAT
        // door's answer: both rim arcs here are in the rim it lists.
        1 => rim_lists(arrive, &rim.iter().map(|(e, _)| *e).collect::<Vec<_>>()),
        _ => false,
    }
}

/// **A turn's two readings** — do the two bands' feet on the
/// unrequested third edge coincide, or stand clearly apart?
///
/// Each band's foot is where its trimline on its own face of the third edge
/// crosses it. Two readings, both lengths and both signed positive
/// where the first requested edge's foot is further from the vertex:
/// - `BlendDecision::TurnFeetGap`, the distance between the feet;
/// - `BlendDecision::TurnOverrunChord`, the chord of the overrun the band
///   reaching further, `k`, would build: from the mitre's end on the
///   other band's trimline on its face of the third edge to `k`'s foot. The
///   mitre lies in band `k`'s plane for a chamfer, and for a fillet in
///   the plane through the two axes' crossing whose normal is the
///   difference of the requested edges' directions. Where the gap
///   reads Zero no band is `k`, and the chord is the larger of the two
///   bands' readings.
///
/// A chamfer's chord is the gap times `sin φ_j / sin θ`, `φ_j` the near
/// band's face angle and `θ` the angle on its face of the third edge between
/// its edge and band `k`'s plane: at least `sin φ_j`, unbounded toward
/// a T, so neither reading alone decides (the turn clause in
/// `crates/sweep/README.md`). Both Zero builds the mitre and records
/// the coincidence; both definite is the overrun on the side the sign
/// picks, the far band's section by the near face picked as any
/// cut-off's ([`cap_transverse`]); anything else escalates.
///
/// # Errors
///
/// [`BlendError::Escalated`] in band, or from [`cap_transverse`] at a
/// fillet's overrun; [`BlendError::BodyNotIntact`] when the two links
/// share other than one support, the third edge does not bound their
/// other two, or a vertex or a face does not read;
/// [`BlendError::UnsupportedGeometry`] when a trimline is not a line or
/// a band is neither a plane nor a cylinder.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn turn_at<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, B>; 2],
    radius: T,
    band: Band,
    kind: BlendKind,
) -> Result<Turn<T>, BlendError> {
    let TurnReading {
        meet,
        feet,
        gap,
        chords,
        ends,
    } = turn_reading(body, vertex, links)?;
    let run_out = turn_verdict(vertex, meet.trihedron.edges, gap, chords, band, |far| {
        // The far band's cut-off at the near band's face of the third edge.
        let near = meet.trihedron.others[1 - far];
        let normal = outward(body, near, point_at(body, vertex)?).map_err(|miss| {
            super::surgery::surface_missed(near, "an overrun's end face's stored plane", miss)
        })?;
        let section = cut_off_section(vertex, links[far], normal, radius, kind, band)?;
        Ok(Overrun {
            far,
            end: ends[far],
            section,
        })
    })?;
    let foot = match &run_out {
        TurnRunOut::Mitre(_) => feet[0].mid(feet[1]),
        TurnRunOut::Overrun(o) => feet[o.far],
    };
    Ok(Turn {
        vertex,
        meet,
        foot,
        run_out,
    })
}

/// **Whether a definite turn between two links is one the plans build**:
/// both between planes; or both rounding one way, their one shared face a
/// plane, and each link between planes or about a circular rim, whose
/// axis its arm has decided square to that plane ([`round_turn_at`]).
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the shared face's surface does not
/// resolve.
fn turns_built<T: Decide, B>(
    body: &Body<T>,
    a: &Link<T, B>,
    b: &Link<T, B>,
) -> Result<bool, BlendError> {
    let straight = |l: &Link<T, B>| l.arm.is_plane_plane();
    if straight(a) && straight(b) {
        return Ok(true);
    }
    if a.convexity != b.convexity || ![a, b].iter().all(|l| straight(l) || l.arm.is_coaxial()) {
        return Ok(false);
    }
    let Ok(shared) = shared_face(a.supports(), b.supports()) else {
        return Ok(false);
    };
    let surface = body
        .face_surface(shared)
        .map_err(|miss| surface_missed(shared, "a turn's shared face", miss))?;
    Ok(matches!(surface, Surface::Plane { .. }))
}

/// **Two bands that come apart, told by the size at which the face closes**
/// where that is less: at a corner of three sides or more another end of one
/// of them passes this one first ([`super::closing::largest`]). Any other
/// refusal is returned as it is.
///
/// # Errors
///
/// [`super::closing::largest`]'s.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn closing_first<T: Decide + Bounds, B: Banded<T>>(
    refused: BlendError,
    body: &Body<T>,
    chains: &[Chain<T, B>],
    size: T,
    band: Band,
) -> Result<BlendError, BlendError> {
    let BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart {
        vertex,
        below,
        margin,
    }) = refused
    else {
        return Ok(refused);
    };
    Ok(unbuilt_end(UnbuiltEnd::BandsApart {
        vertex,
        below: super::closing::largest(body, chains, (size, below), band)?,
        margin,
    }))
}

/// **The corner whose bands come apart no later than the ball's centre
/// circle folds**, where a fillet's spine has folded (predicate 3): that
/// refusal names the size to go below, and the fold's does not. `None`
/// where no turn onto a round link has come apart, or only past a size at
/// which the spine folds already, so that no size is named that refuses.
///
/// # Errors
///
/// [`chain_turns`]' and [`round_turn_at`]'s but [`UnbuiltEnd::BandsApart`],
/// which is the answer: a turn in band says nothing of the fold.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn apart_before_it_folds<T: Decide + Bounds>(
    body: &Body<T>,
    chains: &[Chain<T, ArmRecord<T>>],
    size: T,
    kind: BlendKind,
    band: Band,
) -> Result<Option<BlendError>, BlendError> {
    // The size at which a round link's spine folds: the ball's radius grows
    // with it and the circle's shrinks, so where the two meet.
    let folds = chains
        .iter()
        .flat_map(Chain::links)
        .filter_map(|l| match l.band() {
            BandRecord::Torus { spine, tube, .. } => {
                Some(certified_hi((spine + tube.get()) / T::from_f64(2.0)))
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    let mut first: Option<(f64, BlendError)> = None;
    for chain in chains {
        let Ok((turns, _)) = chain_turns(body, chain, band) else {
            return Ok(None);
        };
        let ring: Vec<_> = chain.links().collect();
        for j in turns.iter().map(|&at| &chain.junctions[at]) {
            let links = [ring[j.arriving], ring[j.leaving]];
            if !links.iter().any(|l| l.arm.is_coaxial()) {
                continue;
            }
            match round_turn_at(body, j.vertex, links, size, band, kind) {
                Err(e @ BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart { below, .. }))
                    if below <= folds * (1.0 + 1e-12)
                        && first.as_ref().is_none_or(|(least, _)| below < *least) =>
                {
                    first = Some((below, e));
                }
                _ => {}
            }
        }
    }
    Ok(first.map(|(_, e)| e))
}

/// **A corner with a round rim, all three of its edges requested**
/// ([`RoundCorner`]): the two rims read as the turn that they make without
/// the third ([`round_turn_at`]), whose trims' crossing is where the ball at
/// rest touches the face they share. The third edge is ruled, so it is
/// square to that face, and so are both walls.
///
/// `None` where the vertex is no such corner: no rim is circular, the third
/// edge is not ruled, or the rims make no turn that is built
/// ([`turns_built`]).
///
/// # Errors
///
/// [`round_turn_at`]'s; [`BlendError::UnbuiltEnd`]
/// ([`UnbuiltEnd::RoundMixedCorner`]) where the third edge does not round as
/// the rims do.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn round_corner_at<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    vertex: VertexKey,
    edges: &[EdgeKey],
    size: Size<T>,
    band: Band,
    kind: BlendKind,
) -> Result<Option<RoundCorner<T>>, BlendError> {
    // Read before any link is: a corner of straight edges is none of these.
    let mut circular = false;
    for &e in edges {
        circular |= matches!(carrier_of(body, e)?.0, Curve3::Circle(_));
    }
    if !circular {
        return Ok(None);
    }
    let mut links = Vec::with_capacity(3);
    for &e in edges {
        // question-mark: not-a-search — the corner's three edges are each
        // read, and a refusal of any is the corner's.
        match resolve_link(body, e, size, band, kind)? {
            Resolved::Link(l) => links.push(l),
            Resolved::Smooth(..) => return Ok(None),
        }
    }
    let (third, rims): (Vec<_>, Vec<_>) = links.iter().partition(|l| l.arm.is_ruled());
    let ([third], [a, b]) = (&third[..], &rims[..]) else {
        return Ok(None);
    };
    let rims = [*a, *b];
    if !rims.iter().any(|l| l.arm.is_coaxial()) || !turns_built(body, a, b)? {
        return Ok(None);
    }
    // The rims round alike ([`turns_built`]), so the odd one is the third.
    if third.convexity != rims[0].convexity {
        return Err(unbuilt_end(UnbuiltEnd::RoundMixedCorner {
            vertex,
            odd: OddEdge {
                edge: third.edge(),
                convexity: third.convexity,
            },
        }));
    }
    let radius = size.get();
    let turn = round_turn_at(body, vertex, rims, radius, band, kind)?;
    let Some(seam) = turn.meet.seam else {
        return Err(invariant_broken(
            EntityId::Vertex(vertex),
            "a round turn carries no seam",
        ));
    };
    let centre = turn.meet.crossing + seam.down * radius;
    // The ball stands one radius off each wall, inside the solid where the
    // band takes and outside it where the band fills: its foot is that far
    // along the wall's normal, which is the same all the way to the centre.
    let toward = match rims[0].convexity {
        Convexity::Convex => radius,
        Convexity::Concave => -radius,
    };
    let foot = |wall: FaceKey| {
        outward(body, wall, centre)
            .map(|n| (wall, centre + n * toward))
            .map_err(|miss| surface_missed(wall, "a round corner's wall", miss))
    };
    let [a, b] = turn.meet.trihedron.others;
    Ok(Some(RoundCorner {
        vertex,
        shared: turn.meet.trihedron.shared,
        foot: turn.meet.crossing,
        walls: [foot(a)?, foot(b)?],
        centre,
        turn,
    }))
}

/// **The trihedron of a turn between two requested links.**
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the vertex makes none of them.
fn turn_trihedron<T: Decide, B>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, B>; 2],
) -> Result<Trihedron, BlendError> {
    let at = EntityId::Vertex(vertex);
    Trihedron::read(body, vertex, links)?.map_err(|m| match m {
        Misread::NoShared => disagrees(at, "a turn's two requested edges share no face"),
        Misread::BothShared => {
            disagrees(at, "a turn's two requested edges lie on one pair of faces")
        }
        Misread::Valence => disagrees(at, VALENCE),
        Misread::Astray => disagrees(
            at,
            "a turn's third edge does not bound its two requested edges' other faces",
        ),
    })
}

/// **A turn onto a band about a circular rim**, on a plane face both links
/// share ([`turns_built`]): the two bands meet along their seam
/// ([`super::seam`]), from their trims' crossing on that face to where the
/// bands end, on the third edge.
///
/// - **The trims have to cross** (`BlendDecision::TurnTrims`), read on each
///   length that says so ([`Seam::overlaps`]). Each is affine in the size,
///   the trims standing off their rims in proportion to it, so where one
///   does not pass, the size at which it would is known, and the refusal
///   names it. The rims have to cross by the same lengths first, or the
///   corner is as good as tangent, which no size changes
///   ([`UnbuiltEnd::NearlyTangent`]).
/// - **The bands have to end at one point** (`BlendDecision::TurnWallsLean`),
///   which walls at one angle to the shared face give: the same section
///   under both rims. Then the point lies on both walls, so on the third
///   edge, and the coincidence is recorded.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::BandsApart`],
/// [`UnbuiltEnd::NearlyTangent`], [`UnbuiltEnd::WallsLeanApart`]);
/// [`BlendError::Escalated`] in band;
/// [`BlendError::BodyNotIntact`] when the vertex makes no trihedron of the
/// links or a face does not read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn round_turn_at<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, B>; 2],
    size: T,
    band: Band,
    kind: BlendKind,
) -> Result<Turn<T>, BlendError> {
    let site = BlendSite::Joint { vertex };
    let trihedron = turn_trihedron(body, vertex, links)?;
    let p = point_at(body, vertex)?;
    let shared = trihedron.shared;
    let normal = outward(body, shared, p)
        .map_err(|miss| surface_missed(shared, "a turn's shared face", miss))?;
    // A convex band stands under the shared face, a concave one over it.
    let down = match links[0].convexity {
        Convexity::Convex => -normal,
        Convexity::Concave => normal,
    };
    let read = |l: &Link<T, B>| {
        let (Some(on), Some(off)) = (l.trim_record(shared), l.trim_record(l.across(shared))) else {
            return Err(disagrees(
                EntityId::Edge(l.edge()),
                "a turning band's trims do not stand on its two supports",
            ));
        };
        let (rim, end) = SeamRim::of(&on.curve, &off.curve, down).ok_or_else(|| {
            invariant_broken(
                EntityId::Edge(l.edge()),
                "a turning band's two trims are a line and a circle",
            )
        })?;
        Ok((rim, end, on.setback))
    };
    let ((r1, e1, setback), (r2, e2, _)) = (read(links[0])?, read(links[1])?);
    let profile = match kind {
        BlendKind::Fillet => SeamProfile::Ball(size),
        BlendKind::Chamfer => SeamProfile::Straight,
    };
    let seam = Seam::new([r1, r2], [e1, e2], profile, down, p);
    // Each length at the trims and at the rims, and the size that it closes at,
    // where it shrinks as the trims move in.
    let overlaps: Vec<(T, T, Option<f64>)> = seam
        .overlaps(T::zero())
        .into_iter()
        .zip(seam.overlaps(setback))
        .map(|((trim, rate), (rim, _))| {
            let closes =
                (certified_lo(rate) > 0.0).then(|| certified_lo(size * rim / (rate * setback)));
            (trim, rim, closes)
        })
        .collect();
    let decision = BlendDecision::TurnTrims;
    // Rims that do not cross definitely are as good as tangent, at every size.
    for &(_, rim, _) in &overlaps {
        if !classify_reported(site, decision, Margin::of(rim), band)
            .is_ok_and(|decided| decided.sign == Sign::Positive)
        {
            return Err(unbuilt_end(UnbuiltEnd::NearlyTangent { vertex }));
        }
    }
    for &(trim, ..) in &overlaps {
        let decided = classify_reported(site, decision, Margin::of(trim), band)?;
        if decided.sign != Sign::Positive {
            let below = overlaps
                .iter()
                .filter_map(|(_, _, closes)| *closes)
                .fold(f64::INFINITY, f64::min);
            return Err(unbuilt_end(UnbuiltEnd::BandsApart {
                vertex,
                below,
                margin: ClassifiedMargin::of(decided, band),
            }));
        }
    }
    // Each edge's way out of the vertex: its carrier's, from whichever end.
    let leaves = |l: &Link<T, B>| {
        let (start, _) = body
            .edge_vertices(l.edge())
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a requested edge"))?;
        let (carrier, t0, t1) = carrier_of(body, l.edge())?;
        let way = if start == vertex {
            carrier.ders1(t0).1
        } else {
            -carrier.ders1(t1).1
        };
        Ok::<_, BlendError>(way.normalize())
    };
    let out = [leaves(links[0])?, leaves(links[1])?];
    let ends = [seam.end(e1), seam.end(e2)];
    let decision = BlendDecision::TurnWallsLean;
    let decided = classify_reported(site, decision, Margin::of(ends[0].distance(ends[1])), band)?;
    if decided.sign != Sign::Zero {
        return Err(unbuilt_end(UnbuiltEnd::WallsLeanApart {
            vertex,
            margin: ClassifiedMargin::of(decided, band),
        }));
    }
    Ok(Turn {
        vertex,
        meet: TurnMeet {
            trihedron,
            out,
            crossing: seam.start(),
            seam: Some(seam),
        },
        foot: ends[0].mid(ends[1]),
        run_out: TurnRunOut::Mitre(row(
            trihedron
                .edges
                .map(|e| topo::RowCell::edge(topo::Operand::A, e)),
            topo::Relation::CommonFoot,
            topo::DecisionSite::BatteryTurn,
            decided.margin,
        )),
    })
}

/// **The turn's verdict on its two readings** ([`turn_at`]): the mitre,
/// its coincidence between the `requested` edges recorded on the two
/// readings' joint margin, where both decide Zero; the overrun `overrun`
/// mints for the far band where both decide the feet apart on one side.
/// Escalates where they do not decide one outcome.
///
/// # Errors
///
/// [`BlendError::Escalated`] on a reading in band, or on two readings
/// decided on different sides of it (`BlendDecision::TurnFeet`).
pub(crate) fn turn_verdict<T: Decide>(
    vertex: VertexKey,
    requested: [EdgeKey; 2],
    gap: T,
    chords: [T; 2],
    band: Band,
    overrun: impl FnOnce(usize) -> Result<Overrun<T>, BlendError>,
) -> Result<TurnRunOut<T>, BlendError> {
    let site = BlendSite::Joint { vertex };
    let feet = classify_reported(site, BlendDecision::TurnFeetGap, Margin::of(gap), band)?;
    // The gap is positive where band 0's foot is further: the one place
    // its sign is read as a band.
    let far = match feet.sign {
        Sign::Zero => None,
        Sign::Positive => Some(0),
        Sign::Negative => Some(1),
    };
    // The far band's chord, signed as the gap is, so the two readings
    // answer the same question.
    let reach = match far {
        None => chords[0].max(chords[1]),
        Some(0) => chords[0],
        Some(k) => -chords[k],
    };
    let chord = classify_reported(
        site,
        BlendDecision::TurnOverrunChord,
        Margin::of(reach),
        band,
    )?;
    // Two lengths on one scale, read for one fact (the feet one point or
    // apart): the straddle hulls their margins under the pair's name.
    if feet.sign != chord.sign {
        let (lower, upper) = if feet.sign < chord.sign {
            (feet, chord)
        } else {
            (chord, feet)
        };
        return Err(super::straddle(
            site,
            BlendDecision::TurnFeet,
            lower,
            upper,
            band,
        ));
    }
    Ok(match far {
        None => TurnRunOut::Mitre(row(
            requested.map(|e| topo::RowCell::edge(topo::Operand::A, e)),
            topo::Relation::CommonFoot,
            topo::DecisionSite::BatteryTurn,
            feet.margin.jointly(chord.margin),
        )),
        Some(far) => TurnRunOut::Overrun(overrun(far)?),
    })
}

/// A turn's geometry and its two readings ([`turn_reading`]).
pub(crate) struct TurnReading<T: Real> {
    /// Where the two bands meet, which the turn keeps.
    pub(crate) meet: TurnMeet<T>,
    /// Each band's foot on the third edge.
    pub(crate) feet: [Point3<T>; 2],
    /// `BlendDecision::TurnFeetGap`'s reading, positive where band 0's foot
    /// is further from the vertex.
    pub(crate) gap: T,
    /// `BlendDecision::TurnOverrunChord`'s reading with band `k` the further.
    pub(crate) chords: [T; 2],
    /// The mitre's end with band `k` the further: on the other band's
    /// trimline on its face of the third edge.
    pub(crate) ends: [Point3<T>; 2],
}

/// **What a turn's verdict reads**, from the two links and the
/// trihedron they make at `vertex` ([`Trihedron::read`]): each
/// requested edge's unit direction out of `vertex`, the trimlines'
/// crossing on the shared face, each band's foot on the third edge, the
/// gap between the feet, and each band's overrun chord were it the
/// further ([`turn_at`]).
///
/// # Errors
///
/// As [`turn_at`]'s, less its verdicts.
pub(crate) fn turn_reading<T: Decide, B: Banded<T>>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, B>; 2],
) -> Result<TurnReading<T>, BlendError> {
    let [l1, l2] = links;
    let trihedron = turn_trihedron(body, vertex, links)?;
    let Trihedron {
        shared,
        others,
        third,
        ..
    } = trihedron;
    let p = point_at(body, vertex)?;
    // Each edge's unit direction out of the vertex: its chord, squared.
    let out = |e: EdgeKey| {
        let far = body
            .edge_vertices(e)
            .map(|(start, end)| if start == vertex { end } else { start });
        far.and_then(|v| body.get_vertex(v))
            .and_then(|v| body.get_point(v.point))
            .map(|q| UnitVec3::along(*q - p))
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a turning edge's far end"))
    };
    let along_unit = out(third)?;
    let along = along_unit.get();
    let dirs = [out(l1.edge())?.get(), out(l2.edge())?.get()];
    let trimline = |l: &Link<T, B>, f: FaceKey| match l.trim_record(f) {
        Some(TrimRecord {
            curve: TrimShape::Line(line),
            ..
        }) => Ok(*line),
        _ => Err(unbuilt_geometry(
            EntityId::Edge(l.edge()),
            "a turning band's trimline is not a line",
        )),
    };
    // Each band's trimline on its face of the third edge, crossed with
    // that edge's line; and the two on the shared face, crossed.
    let foot_of = |l: &Link<T, B>, f: FaceKey| {
        trimline(l, f).map(|t| {
            line_meet(
                t,
                geom::Line {
                    origin: p,
                    dir: along_unit,
                },
                t.dir.get().cross(along),
            )
        })
    };
    let (y1, y2) = (foot_of(l1, others[0])?, foot_of(l2, others[1])?);
    let (t1, t2) = (trimline(l1, shared)?, trimline(l2, shared)?);
    let crossing = line_meet(t1, t2, t1.dir.get().cross(t2.dir.get()));
    // The plane the mitre lies in, for the far band `k`: a chamfer's
    // is that band's plane; a fillet's is one for both, through the
    // axes' crossing, normal to `e₁ − e₂`.
    let mitre_plane = |k: usize| match (links[k].band(), links[1 - k].band()) {
        (
            BandRecord::Strip {
                frame: plane_frame, ..
            },
            _,
        ) => {
            let (origin, normal) = (plane_frame.origin(), plane_frame.axis());
            Ok((origin, normal))
        }
        (
            BandRecord::Cylinder {
                frame: cylinder_frame_2,
                ..
            },
            BandRecord::Cylinder {
                frame: cylinder_frame,
                ..
            },
        ) => {
            let (c1, a1) = (cylinder_frame_2.origin(), cylinder_frame_2.axis_unit());
            let (c2, a2) = (cylinder_frame.origin(), cylinder_frame.axis_unit());
            Ok((
                line_meet(
                    geom::Line {
                        origin: c1,
                        dir: a1,
                    },
                    geom::Line {
                        origin: c2,
                        dir: a2,
                    },
                    a1.get().cross(a2.get()),
                ),
                dirs[0] - dirs[1],
            ))
        }
        _ => Err(unbuilt_geometry(
            EntityId::Edge(links[k].edge()),
            "a turning band is neither a plane nor a cylinder",
        )),
    };
    // The overrun's chord with band `k` the further: from the mitre's
    // end on band `j`'s trimline on its face of `third`, to `k`'s foot.
    let feet = [y1, y2];
    let end = |k: usize| -> Result<Point3<T>, BlendError> {
        let j = 1 - k;
        let t = trimline(links[j], others[j])?;
        let (at, n) = mitre_plane(k)?;
        Ok(t.origin + t.dir.get() * ((at - t.origin).dot(n) / t.dir.get().dot(n)))
    };
    let ends = [end(0)?, end(1)?];
    Ok(TurnReading {
        meet: TurnMeet {
            trihedron,
            out: dirs,
            crossing,
            seam: None,
        },
        feet,
        gap: (y1 - y2).dot(along),
        chords: [(feet[0] - ends[0]).norm(), (feet[1] - ends[1]).norm()],
        ends,
    })
}

/// **`BlendDecision::CapTransverse`** — the kind-picker for a cylinder band's
/// plane end face (a ruled link's cap, a plane–plane fillet's cut-off):
/// is the face perpendicular to the band's spine, so its section of
/// the band is a circle, or oblique, so it is an ellipse?
///
/// Margin: the cap normal's **departure** from the ruling, `|n̂ × τ̂|`
/// in METERS at `lever` ([`cap_lever`]). `Sign::Zero` is the circle; a definite
/// departure is the ellipse; an in-band reading escalates
/// (two-tolerance, D4 ¶1 addendum). Nothing here reads a sampled
/// normal: the cap plane's normal is the stored surface's, the ruling
/// the arm's own cylinder axis.
///
/// This departure is the one decision of circle against ellipse: a
/// definite one builds the exact ellipse through
/// [`geom::Curve3::ellipse`], however near-circular (its semi-axes
/// differ by `radius·(sec θ − 1)`, second order in the tilt).
///
/// An end face that nearly contains the spine — a tilt near a right
/// angle, whose ellipse runs off to infinity — is not this decision's:
/// its three face normals at the vertex are dependent, which
/// `BlendDecision::CornerIndependence` refuses with its margin
/// ([`corner_independence`]).
///
/// **Both directions are normalised HERE**, so the margin is the sine
/// of the angle between them whatever a caller passes: the stored
/// plane normal and cylinder axis are unit vectors already (the
/// normalisation is exact on them and moves no bit of any carve), and
/// a pin that hands in a non-unit direction still meters the angle it
/// meant.
///
/// # Errors
///
/// [`BlendError::Escalated`] on an in-band departure
/// ([`BlendDecision::CapTransverse`]); [`BlendError::SurgeryInvariant`]
/// where a semi-axis is no size or the ellipse has no frame. The minor
/// semi-axis is the radius `BlendDecision::RadiusHeadroom` decided definitely
/// positive (its margin `(1 − r·κ)·r` is), and the major that radius
/// over the cosine `BlendDecision::CornerIndependence` keeps off zero.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub fn cap_transverse<T: Decide + Bounds>(
    vertex: VertexKey,
    cap_normal: Vec3<T>,
    ruling: Vec3<T>,
    radius: T,
    lever: Lever<T>,
    band: Band,
) -> Result<EndSection<T>, BlendError> {
    let (n, tau) = (cap_normal.normalize(), ruling.normalize());
    let tilt = tau.cross(n);
    let departure = cap_departure(vertex, tilt, lever, band)?;
    match departure.sign {
        Sign::Zero => Ok(EndSection::Circle(departure.margin)),
        // The margin is a norm: Negative is unreachable, and both
        // definite verdicts are the departure.
        Sign::Positive | Sign::Negative => {
            let u_major = geom_brep::tilted_section_major(n, tilt);
            let surgery = |detail| BlendError::SurgeryInvariant {
                at: EntityId::Vertex(vertex),
                detail,
            };
            let minor = geom_core::Size::new(radius).map_err(|_| {
                surgery(
                    "an oblique end face's minor semi-axis is no size, though it is the \
                     radius the headroom decided positive",
                )
            })?;
            let major = geom_core::Size::new(radius / n.dot(tau).abs()).map_err(|_| {
                surgery(
                    "an oblique end face's major semi-axis is no size, though it is the \
                     radius over a cosine the corner independence keeps off zero",
                )
            })?;
            let origin = Point3::new(T::zero(), T::zero(), T::zero());
            Curve3::ellipse(origin, n, major, minor, u_major)
                .map(EndSection::Ellipse)
                .map_err(|_: EllipseInvalid| {
                    surgery(
                        "an oblique end face's ellipse has no frame, though its normal and \
                         its major direction are unit and square",
                    )
                })
        }
    }
}

/// **The arm an end face's tilt off square is levered at**: the longer
/// of the link's own extent ([`Link::arm_len`], which
/// [`super::arms::Ruling::lever`] meters the shared-ruling hypothesis at)
/// and the ball's radius. The volume reads the circle this decides
/// against the band's cylinder at the circle's radius, so on an edge
/// shorter than the ball is wide the edge's extent would call square a
/// circle the finished body then does not decide.
fn cap_lever<T: Real, B>(link: &Link<T, B>, radius: T) -> Lever<T> {
    link.arm_len.max(corner_arm(radius))
}

/// [`cap_transverse`]'s decision, on the cross product `tilt` of the
/// unit ruling and cap normal, at `lever`: `Sign::Zero` is the circle.
fn cap_departure<T: Decide>(
    vertex: VertexKey,
    tilt: Vec3<T>,
    lever: Lever<T>,
    band: Band,
) -> Result<geom_core::Decided, BlendError> {
    let margin = Margin::levered(tilt.norm(), lever);
    classify_reported(
        BlendSite::Joint { vertex },
        BlendDecision::CapTransverse,
        margin,
        band,
    )
}

/// **The cap incidence at a ruled link's end**, read structurally — the
/// ONE home of the rule the battery classifies by and the surgery
/// carves by: at a trivalent vertex the two edges other than the
/// crease each join one of the link's supports (`face_a`, `face_b`) to
/// a third face, and that third face — one face, shared by both — is
/// the cap: the trihedron about the crease ([`Trihedron::about`]), its
/// shared face the cap and its edges the rims. Returned as
/// `(rim on face_a, rim on face_b, cap)`.
///
/// `None` where the incidence does not have that shape. At a vertex
/// of degree three the three face-corners are its three faces, so its
/// edges separate `A|B`, `B|C`, `C|A` — one crease and two rims each
/// joining one support to the same third face, by construction. The
/// three DISTINCT edges `Body::edges_of_vertex` lists are not that
/// degree where one of them is self-closed: a manifold vertex carrying
/// a self-closed rim `s` and two other edges has degree four (edges
/// `{s, o, x}`, faces `{F1, P, Q}`), and there a `None` arm (an edge on
/// both supports, on neither, or two distinct third faces) is
/// reachable on an intact body. Otherwise only a non-manifold vertex
/// or a stale key reaches one; the battery reports it as an
/// unclassifiable end and the surgery as a body that does not hold
/// together (`corner-valence-reads-a-self-closed-edge-once`).
pub(super) fn cap_incidence<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    crease: EdgeKey,
    face_a: FaceKey,
    face_b: FaceKey,
) -> Option<(EdgeKey, EdgeKey, FaceKey)> {
    let Ok(Ok(t)) = Trihedron::about(body, vertex, (crease, [face_a, face_b])) else {
        return None;
    };
    let rim_on = |f: FaceKey| t.edges.into_iter().find(|e| t.other_of(*e) == Some(f));
    Some((rim_on(face_a)?, rim_on(face_b)?, t.shared))
}

/// **A contact carves alone on its pieces.** A contact's carve is
/// planned on the source body and run on the body the request's other
/// carves have already changed, so a contact whose solids meet the
/// solids of any other requested meet (another contact, or an edge's
/// link) refuses before construction.
///
/// # Errors
/// [`BlendError::ContactUnbuilt`] ([`super::ContactUnbuilt::Shared`]),
/// on the first contact in request order that shares a solid.
fn shared_pieces<T: Decide, B>(
    body: &Body<T>,
    links: &[Link<T, B>],
    contacts: &[[ContactLink<T, B>; 2]],
) -> Result<(), BlendError> {
    let solids = |faces: [FaceKey; 2]| faces.map(|f| body.solid_of_face(f));
    let contacts = || contacts.iter().flatten();
    for c in contacts() {
        let mine = solids([c.face_a, c.face_b]);
        let meets = |s: [Option<SolidKey>; 2]| s.iter().flatten().any(|k| mine.contains(&Some(*k)));
        let edge = links.iter().any(|l| meets(solids([l.face_a, l.face_b])));
        let contact = contacts()
            .any(|o| o.site.contact != c.site.contact && meets(solids([o.face_a, o.face_b])));
        if edge || contact {
            return Err(BlendError::ContactUnbuilt {
                contact: c.site.contact,
                why: super::ContactUnbuilt::Shared,
            });
        }
    }
    Ok(())
}

/// **Predicate 6 at a contact's ends**: each cap (one per side at an end
/// both pieces stop at, the one cap of the piece that stops where the
/// other runs on) is a plane square to the band's ruling
/// (`BlendDecision::CapTransverse` decided Zero at the link's arm), so the band
/// is cut off in the circle of its radius there; and the caps of each end
/// are one plane square to the line through the touch over the end's
/// extent (`BlendDecision::ContactCapsOnePlane` decided Zero).
///
/// That decision is one reading per end. Let `Π` be the plane square to
/// the line through the touch, and `R` the end's reach from the touch:
/// the larger of its caps' reaches, and, where a side runs on past the
/// end, of that side's whole wall face. Every foot and every point of the
/// end arcs lies on a cap, and the trim across the running wall lies on
/// that wall, so no point the carve states on `Π` is farther from the
/// touch than `R`. The wall's term is a conservative bound: only the
/// trim's reach on the wall, from foot to foot through the touch, needs
/// bounding, and the whole face reaches at least as far. Cap `k`'s plane stands off `Π` by at
/// most `|d_k| + sin θ_k · R` within `R` of the touch, `d_k` the touch's
/// distance from that plane and `θ_k` its tilt off square. The reading is
/// the one cap's term at an end with one cap, the sum of the two caps'
/// terms where they lie on two stored surfaces, and the larger term where
/// they lie on one (one stored surface is one plane exactly, so each cap
/// stands off the plane the other wears by its own term alone). So where
/// it is decided Zero, every point of either cap lies within the band's
/// zero width of the other cap's plane, whichever cap the carve keeps
/// when it fuses them (`open::contact::fuse`, which restates the other's
/// rims on it); and at an end with one cap, every point of the end face
/// the carve leaves there, the trim across the wall that runs on
/// included, which it states on `Π`, lies within that width of the cap's
/// plane. The carve also reads the touch where the line leaves an end
/// cell off any point of the cell (`contact::end_point`), and at an end
/// with one cap off the cell of the side that stops.
///
/// # Errors
///
/// [`BlendError::ContactUnbuilt`] ([`super::ContactUnbuilt::Caps`]) where a cap
/// is not a plane, is definitely oblique, or the two caps are definitely
/// not one plane; [`BlendError::UnsupportedGeometry`] where a cap's
/// boundary reads no cover (an edge whose carrier bounds no region), so
/// no reach levers its tilt; [`BlendError::Escalated`] in band.
fn contact_caps_square<T: geom_brep::ScalarLanes, B: Banded<T>>(
    body: &Body<T>,
    link: &ContactLink<T, B>,
    band: Band,
) -> Result<(), BlendError> {
    let (ends, contact) = (&link.site.ends, link.site.contact);
    let caps_refused = || BlendError::ContactUnbuilt {
        contact,
        why: super::ContactUnbuilt::Caps,
    };
    let BandRecord::Cylinder { frame, .. } = link.band() else {
        return Err(invariant_broken(
            link.meet().entity(),
            "a contact link's band is not a cylinder about its line",
        ));
    };
    let line = frame.axis().normalize();
    let zero = |decision, margin| -> Result<(), BlendError> {
        let decided = classify_reported(link.blend_site(), decision, margin, band)?;
        if decided.sign == Sign::Zero {
            Ok(())
        } else {
            Err(caps_refused())
        }
    };
    for (j, end) in ends.iter().enumerate() {
        // An end both pieces stop at has a cap per side; one where a side
        // runs on, the one cap of the side that stops.
        let caps: Vec<FaceKey> = (0..2)
            .filter(|&k| !link.site.runs_on(j, k))
            .map(|k| end.caps[k])
            .collect();
        let mut planes = Vec::with_capacity(2);
        for &cap in &caps {
            let Ok(Surface::Plane { frame: plane }) = body.face_surface(cap) else {
                return Err(caps_refused());
            };
            let normal = plane.axis().normalize();
            let tilt = line.cross(normal).norm();
            zero(
                BlendDecision::CapTransverse,
                Margin::levered(tilt, link.arm_len),
            )?;
            let arm = cap_arm(body, cap, end.point, band).ok_or_else(|| {
                unbuilt_geometry(
                    EntityId::Face(cap),
                    "a line contact's cap whose boundary reads no cover, so no reach \
                     levers its tilt",
                )
            })?;
            planes.push(((end.point - plane.origin()).dot(normal).abs(), tilt, arm));
        }
        // The wall of a side that runs on past the end, whole: a
        // conservative bound on the trim's reach across it.
        let mut walls = Vec::with_capacity(1);
        for k in 0..2 {
            if !link.site.runs_on(j, k) {
                continue;
            }
            let topo::Cell::Face(wall) = end.cells[k] else {
                return Err(invariant_broken(
                    link.meet().entity(),
                    "a contact side that runs on past an end is a face, as the lowering \
                     reads it",
                ));
            };
            walls.push(cap_arm(body, wall, end.point, band).ok_or_else(|| {
                unbuilt_geometry(
                    EntityId::Face(wall),
                    "a line contact's wall running on past an end whose boundary reads no \
                     cover, so no reach levers its cap's tilt",
                )
            })?);
        }
        let reach = planes
            .iter()
            .map(|&(_, _, arm)| arm)
            .chain(walls)
            .reduce(Lever::max)
            .ok_or_else(caps_refused)?;
        let terms = planes
            .iter()
            .map(|&(off, tilt, _)| off + Margin::levered(tilt, reach).value());
        // One stored surface is one plane exactly: the cap that dies sits
        // on the plane that stays, so only its own term bounds it there.
        // One cap (a side running on) is one surface too, its term alone.
        let one_surface = match caps[..] {
            [a, b] => body.get_face(a).map(|f| f.surface) == body.get_face(b).map(|f| f.surface),
            _ => true,
        };
        let apart = if one_surface {
            terms.fold(T::zero(), T::max)
        } else {
            terms.fold(T::zero(), |sum, term| sum + term)
        };
        zero(BlendDecision::ContactCapsOnePlane, Margin::of(apart))?;
    }
    Ok(())
}

/// **A contact cap's arm about the touch `at`**: the farthest its face
/// cover's ball reaches from `at`, the lever a tilt of the cap's plane
/// about the touch moves its farthest point by. `None` where the cap has
/// no cover.
fn cap_arm<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    cap: FaceKey,
    at: Point3<T>,
    band: Band,
) -> Option<Lever<T>> {
    // cover-reader: refuses — a contact cap's cover ball, read from the touch, levers the tilt of its plane off square, and BlendDecision::ContactCapsOnePlane builds only on Zero: a looser cover lengthens the arm and leaves Zero sooner, which escalates in band or refuses Caps beyond it, never fuses two caps that are not one plane; a cap with no cover refuses UnsupportedGeometry
    let cover = topo::face_cover(body, cap, band).ok()?;
    Some(geom_brep::ExtentBall::of_cover(&cover).lever_from(at))
}

/// A chain end's vertex point, for the face normals read there.
fn point_at<T: Decide>(body: &Body<T>, vertex: VertexKey) -> Result<Point3<T>, BlendError> {
    body.get_vertex(vertex)
        .and_then(|v| body.get_point(v.point))
        .copied()
        .ok_or_else(|| {
            unresolved(
                EntityId::Vertex(vertex),
                "a chain end's vertex point, for its face normals",
            )
        })
}

/// Whether `topo::query::rim_of` lists every one of `arcs` from `seed`:
/// [`is_seam_vertex`]'s question of that door.
pub(super) fn rim_lists<T: Decide>(body: &Body<T>, seed: EdgeKey, arcs: &[EdgeKey]) -> bool {
    topo::query::rim_of(body, seed).is_ok_and(|listed| arcs.iter().all(|e| listed.contains(e)))
}

/// Whether a band along `edge`, between the faces `supports`, would stop at
/// the trivalent `vertex` where its edge runs on smoothly
/// ([`UnbuiltEnd::RunOut`]); `edges` are the vertex's.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the link resolution that does
pub(super) fn smooth_run_out<T: topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    (vertex, edges): (VertexKey, &[EdgeKey]),
    (edge, supports): (EdgeKey, [FaceKey; 2]),
    requested: &[EdgeKey],
    (size, kind, band): (Size<T>, BlendKind, Band),
) -> Result<Option<UnbuiltEnd>, BlendError> {
    // A request that stops where its edge runs on smoothly: a smooth
    // edge at the end (a tangency seam, which no request carries) meets
    // one of the link's supports, so the outline runs on past the end,
    // tangentially, and the band would stop against a face tangent to its
    // own support. The edge the run goes on into is the vertex's third,
    // between the link's other support and the tangent face, and that is
    // the edge the refusal names: the one whose request carries the band
    // on. That is the end's situation whatever the link's arm, and it is
    // read before anything a cut-off or a corner would read.
    for e in edges.iter().filter(|e| !requested.contains(e)) {
        if let Ok(Resolved::Smooth(..)) = resolve_link(body, *e, size, band, kind) {
            let sides = topo::readback::edge_sides(body, *e).map_err(|_| {
                unresolved(
                    EntityId::Edge(*e),
                    "a smooth edge's two faces at a chain end",
                )
            })?;
            let (f, g) = sides.faces();
            if [f, g].iter().any(|&x| supports.contains(&x)) {
                let Some(&next) = edges.iter().find(|&&x| x != edge && x != *e) else {
                    return Err(invariant_broken(
                        EntityId::Vertex(vertex),
                        "a trivalent chain end carries no third edge beside its link and seam",
                    ));
                };
                if requested.contains(&next) {
                    return Err(invariant_broken(
                        EntityId::Edge(next),
                        "a chain ends where its run goes on smoothly into a requested edge",
                    ));
                }
                return Ok(Some(UnbuiltEnd::RunOut {
                    vertex,
                    unrequested: next,
                    odd: None,
                }));
            }
        }
    }
    Ok(None)
}

/// Predicate 6 at one termination vertex, beside the link that reaches
/// it and against the `requested` edges: the [`BandEnd`] it classified,
/// or `None` at the end of a band about a circular rim whose vertex
/// another requested edge shares, which is judged as a corner alone and
/// left to its open-chain door. Such a rim requested alone is cut off by
/// a plane end face square to it ([`revolved_section`]). A RULED link's end must be a plane
/// cap, cut off in the section [`cap_transverse`] picks — and where that
/// is the ellipse, the cap's three face normals independent
/// ([`corner_independence`]). A plane–plane link's end is a trivalent
/// vertex with independent support normals, classified by how many of
/// its three edges the request names: all three, the corner patch; two, the turn,
/// whose two bands' feet on the third edge [`turn_at`] decides one point
/// (the mitre) or apart (the overrun), once per vertex, `turns` holding
/// those already decided; one, the cut-off — its end face a plane,
/// cutting a chord from a chamfer and from a fillet the section
/// [`cap_transverse`] picks.
///
/// Where the three edges mix convexity, one edge and the two that round
/// alike end as they do at a uniform vertex; all three build the mixed
/// corner where [`mixed_corner_square`] admits it, carried on the patch;
/// the odd edge with one other chamfers there as a turn whose overrun
/// cuts the other strip off in the odd strip's plane; and the fillet's
/// odd edge with one other refuses the run-out ([`mixed_end_is_built`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn corner_at<T: topo::AtRestPolicy + Bounds, B: Banded<T>>(
    body: &Body<T>,
    vertex: VertexKey,
    link: &Link<T, B>,
    (requested, turns): (&[EdgeKey], &[Turn<T>]),
    size: Size<T>,
    band: Band,
    kind: BlendKind,
) -> Result<Option<BandEnd<T>>, BlendError> {
    let radius = size.get();
    let refuse = |end: UnbuiltEnd| Err(unbuilt_end(end));
    // In key order, so the supports below are gathered — and their
    // normals reach the independence determinant — in an order that
    // does not depend on where the vertex's orbit starts.
    let mut edges = fan_at(body.edges_of_vertex(vertex)).ok_or_else(|| {
        unwalked(
            EntityId::Vertex(vertex),
            "a chain end's edge fan, for its corner configuration",
        )
    })?;
    edges.sort_unstable();
    let valence = edges.len();
    // A chart seam crossing a smooth rim is NOT a corner, so it is
    // recognized before the valence is read as a corner configuration —
    // otherwise the refusal describes a wedge that is not there.
    if is_seam_vertex(body, &edges, |seed, arcs| rim_lists(body, seed, arcs)) {
        return refuse(UnbuiltEnd::Seam { vertex });
    }
    // All three edges at a corner with a round rim: one patch, whichever of
    // the three bands ends here.
    if valence == 3
        && edges.iter().all(|e| requested.contains(e))
        && let Some(corner) = round_corner_at(body, vertex, &edges, size, band, kind)?
    {
        return Ok(Some(BandEnd::RoundPatch(Box::new(corner))));
    }
    // A ruled band terminates where its supports do, in a cap, not in
    // a corner: the classification is the cap's, and it is made before
    // any neighbour is resolved as a link — the cap's rim edges are
    // not blended and need no arm.
    if link.arm.is_ruled() && valence == 3 {
        // `None` only at a non-manifold vertex or a stale key
        // (`cap_incidence`).
        let Some((_, _, cap)) = cap_incidence(body, vertex, link.edge(), link.face_a, link.face_b)
        else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a ruled link's end, whose three faces do not meet as a cap",
            ));
        };
        let cap_surface = body
            .face_surface(cap)
            .map_err(|miss| super::surgery::surface_missed(cap, "a ruled link's end face", miss))?;
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = cap_surface
        else {
            return refuse(UnbuiltEnd::CurvedEndFace { vertex });
        };
        let normal = carrier_frame.axis();
        // The ruling is the arm's own: a ruled arm's band is the
        // cylinder about it (`Ruling::blend`).
        let BandRecord::Cylinder { frame, .. } = link.band() else {
            return Err(invariant_broken(
                EntityId::Edge(link.edge()),
                "a ruled link's band is not the cylinder about its ruling",
            ));
        };
        let axis = frame.axis();
        let section = cap_transverse(vertex, normal, axis, radius, cap_lever(link, radius), band)?;
        if let EndSection::Ellipse(_) = section {
            let p = point_at(body, vertex)?;
            let mut normals = [Vec3::new(T::zero(), T::zero(), T::zero()); 3];
            for (slot, f) in normals.iter_mut().zip([link.face_a, link.face_b, cap]) {
                *slot = outward(body, f, p).map_err(|miss| {
                    super::surgery::surface_missed(
                        f,
                        "a ruled cap's face or its stored surface, for its outward normal",
                        miss,
                    )
                })?;
            }
            corner_independence(vertex, normals, radius, band)?;
        }
        return Ok(Some(BandEnd::CutOff(section)));
    }
    if valence != 3 {
        return refuse(UnbuiltEnd::Valence { vertex, valence });
    }
    let supports = [link.face_a, link.face_b];
    if let Some(end) = smooth_run_out(
        body,
        (vertex, &edges),
        (link.edge(), supports),
        requested,
        (size, kind, band),
    )? {
        return refuse(end);
    }
    // Two of the three, one of them a band about a circular rim: the turn,
    // read before the neighbours are resolved, since the third edge is not
    // blended and need not have an arm.
    let two: Vec<EdgeKey> = edges
        .iter()
        .copied()
        .filter(|e| requested.contains(e))
        .collect();
    if let [e1, e2] = two[..] {
        let resolve = |e: EdgeKey| match resolve_link(body, e, size, band, kind)? {
            Resolved::Link(l) => Ok(l),
            Resolved::Smooth(..) => Err(invariant_broken(
                EntityId::Edge(e),
                "a smooth edge stayed in the request",
            )),
        };
        let (l1, l2) = (resolve(e1)?, resolve(e2)?);
        if (l1.arm.is_coaxial() || l2.arm.is_coaxial()) && turns_built(body, &l1, &l2)? {
            let turn = match turns.iter().find(|t| t.vertex == vertex) {
                Some(decided) => decided.clone(),
                None => round_turn_at(body, vertex, [&l1, &l2], radius, band, kind)?,
            };
            return Ok(Some(BandEnd::Turn(Box::new(turn))));
        }
    }
    // Between planes, how many of the three edges the request names
    // decides the end; the link's own edge is one of them. A band about
    // a circular rim is built at the cut-off alone, and any other of its
    // ends is judged as a corner, whose open-chain door refuses it.
    let plane_plane = link.arm.is_plane_plane();
    let coaxial = link.arm.is_coaxial();
    let named = edges.iter().filter(|e| requested.contains(e)).count();
    // One: the cut-off. Its end face's SHAPE is the end's own fact, read
    // before the neighbours are resolved as links — a curved end face's
    // rims need not have an arm, and the refusal is the end's, not a
    // neighbour's.
    let end_normal = if (plane_plane || coaxial) && named == 1 {
        // `None` only at a non-manifold vertex or a stale key
        // (`cap_incidence`).
        let Some((_, _, end)) = cap_incidence(body, vertex, link.edge(), link.face_a, link.face_b)
        else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a chain end's three faces do not meet as two supports and an end face",
            ));
        };
        let end_surface = body
            .face_surface(end)
            .map_err(|miss| super::surgery::surface_missed(end, "a chain end's end face", miss))?;
        let Surface::Plane { frame, .. } = end_surface else {
            return refuse(UnbuiltEnd::CurvedEndFace { vertex });
        };
        let normal = frame.axis();
        Some(normal)
    } else {
        None
    };
    if let Some(normal) = end_normal.filter(|_| coaxial) {
        let p = point_at(body, vertex)?;
        return revolved_section((vertex, p), link, normal, kind, band)
            .map(|section| Some(BandEnd::CutOff(section)));
    }
    let mut convex = 0usize;
    let mut normals = [Vec3::new(T::zero(), T::zero(), T::zero()); 3];
    let mut faces: Vec<FaceKey> = Vec::new();
    let mut resolved: Vec<Link<T, ArmRecord<T>>> = Vec::with_capacity(edges.len());
    for e in &edges {
        match resolve_link(body, *e, size, band, kind) {
            Ok(Resolved::Link(l)) => {
                if matches!(l.convexity, Convexity::Convex) {
                    convex += 1;
                }
                for f in [l.face_a, l.face_b] {
                    if !faces.contains(&f) {
                        faces.push(f);
                    }
                }
                resolved.push(l);
            }
            // An edge at the end whose own supports are out of the arms'
            // scope makes the end's configuration unreadable — reported
            // as the end's situation, not as that edge's. A neighbour
            // that refused definitely and one that escalated in band
            // land here alike: the situation and its recourse are the
            // same, and what is lost is the neighbour's own margin. A
            // smooth neighbour is no wedge to count, and folds the same
            // way. A link the open-chain door refuses wherever it ends
            // is refused in the door's words instead, since no reading
            // of this end would build it.
            Ok(Resolved::Smooth(..)) | Err(_) => {
                super::admit::open_link(link, false)?;
                return refuse(UnbuiltEnd::Indeterminate { vertex });
            }
        }
    }
    let p = point_at(body, vertex)?;
    // Three edges at a manifold vertex bound exactly three faces.
    if faces.len() != 3 {
        return Err(disagrees(
            EntityId::Vertex(vertex),
            "a trivalent chain end's three edges do not bound three faces",
        ));
    }
    for (i, f) in faces.iter().enumerate() {
        normals[i] = outward(body, *f, p).map_err(|miss| {
            super::surgery::surface_missed(
                *f,
                "a corner's support face or its stored surface, for its outward normal",
                miss,
            )
        })?;
    }
    // A mixed vertex wants the patch's uniformity only where the request
    // asks for the patch or for the mixed corner's own rule. All three
    // named is the mixed corner's own rule, built where `E` is square to
    // the odd edge; the chamfer's odd edge with one other cuts the other
    // strip off in the odd strip's plane, which is the turn's overrun
    // with the odd band the far one, built by the same reading of `E`.
    let odd_is_convex = convex == 1;
    let odd = resolved.iter().find(|l| {
        !matches!(convex, 0 | 3) && matches!(l.convexity, Convexity::Convex) == odd_is_convex
    });
    let mut mixed = None;
    match odd {
        Some(odd)
            if named == 3
                || (matches!(kind, BlendKind::Chamfer)
                    && plane_plane
                    && !mixed_end_is_built(&resolved, requested, odd.edge())) =>
        {
            let pair = mixed_pair(body, vertex, odd, &resolved)?;
            let e_normal = outward(body, pair.shared, p).map_err(|miss| {
                super::surgery::surface_missed(
                    pair.shared,
                    "a mixed corner's face `E` or its stored surface, for its outward normal",
                    miss,
                )
            })?;
            mixed_corner_square(vertex, odd, &resolved, (e_normal, radius), band)?;
            corner_independence(vertex, normals, radius, band)?;
            if named == 3 {
                mixed = Some(MixedVertex { vertex, pair });
            }
        }
        // A curved link's end is judged as at a uniform vertex: its
        // open-chain door says what it builds.
        Some(_) if !plane_plane => corner_independence(vertex, normals, radius, band)?,
        // The fillet's odd edge with one other: the other band would have
        // to stop where its edge runs smoothly into the odd band's
        // cut-off arc, short of the pair edge it does not name.
        Some(odd) if !mixed_end_is_built(&resolved, requested, odd.edge()) => {
            let Some(unrequested) = edges.iter().find(|e| !requested.contains(e)) else {
                return Err(invariant_broken(
                    EntityId::Vertex(vertex),
                    "an odd edge with one other names every edge of its vertex",
                ));
            };
            return refuse(UnbuiltEnd::RunOut {
                vertex,
                unrequested: *unrequested,
                odd: Some(OddEdge {
                    edge: odd.edge(),
                    convexity: odd.convexity,
                }),
            });
        }
        _ => corner_independence(vertex, normals, radius, band)?,
    }
    if !plane_plane {
        return Ok(None);
    }
    match (named, end_normal) {
        (3, _) => Ok(Some(BandEnd::Patch(mixed))),
        (2, _) => {
            let mut requested_links = resolved.iter().filter(|l| requested.contains(&l.edge()));
            let (Some(l1), Some(l2), None) = (
                requested_links.next(),
                requested_links.next(),
                requested_links.next(),
            ) else {
                return Err(invariant_broken(
                    EntityId::Vertex(vertex),
                    "a turn's vertex does not resolve exactly the two requested links counted there",
                ));
            };
            let turn = match turns.iter().find(|t| t.vertex == vertex) {
                Some(decided) => decided.clone(),
                None => turn_at(body, vertex, [l1, l2], radius, band, kind)?,
            };
            Ok(Some(BandEnd::Turn(Box::new(turn))))
        }
        // A plane band's section by the end face is a chord at any
        // angle; a cylinder band's is the kind the picker decides.
        (1, Some(normal)) => cut_off_section(vertex, link, normal, radius, kind, band)
            .map(|section| Some(BandEnd::CutOff(section))),
        _ => Err(disagrees(
            EntityId::Vertex(vertex),
            "a chain end's edge fan does not carry the requested link that reaches it",
        )),
    }
}

/// **The mixed corner the pair's chain runs through** (a vertex whose
/// three edges mix convexity): the odd band is cut off in `E`, the face
/// the odd edge does not lie in, and the pair runs on through a link
/// resting on `E` and on the odd band. Built where every link is
/// plane–plane and `E` is square to the odd edge (`BlendDecision::CapTransverse`
/// decides the circle), `e_normal` being `E`'s outward normal. The chamfer of the odd edge with one other
/// is admitted, and refused, by the same reading.
///
/// # Errors
///
/// [`BlendError::UnsupportedChain`] on the corner's link that is not
/// between two planes, the open-chain door's own refusal of it
/// ([`super::admit::open_link`]); [`BlendError::ObliqueMixedCorner`],
/// with the tilt's margin, where `E` leans off square to the odd edge;
/// [`BlendError::Escalated`] on an in-band tilt.
fn mixed_corner_square<T: Decide>(
    vertex: VertexKey,
    odd: &Link<T, ArmRecord<T>>,
    links: &[Link<T, ArmRecord<T>>],
    (e_normal, radius): (Vec3<T>, T),
    band: Band,
) -> Result<(), BlendError> {
    if !links.iter().all(|l| l.arm.is_plane_plane()) {
        // A curved face bounds two of the corner's three edges, and at
        // most one of them lies on a ruling, so the door refuses one.
        for l in links {
            super::admit::open_link(l, false)?;
        }
        return Err(disagrees(
            EntityId::Vertex(vertex),
            "a mixed corner has a link not between two planes, yet the open-chain door admits \
             each of its links",
        ));
    }
    let TrimShape::Line(spine) = &odd.blend.trim_a.curve else {
        return Err(invariant_broken(
            EntityId::Edge(odd.edge()),
            "a plane–plane link's trimline is not a line",
        ));
    };
    let tilt = spine.dir.get().normalize().cross(e_normal.normalize());
    let decided = cap_departure(vertex, tilt, cap_lever(odd, radius), band)?;
    match decided.sign {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(BlendError::ObliqueMixedCorner {
            vertex,
            odd: odd.edge(),
            margin: ClassifiedMargin::of(decided, band),
        }),
    }
}

/// **The trihedron of a mixed corner's PAIR**, the two of `links`
/// other than `odd`: its shared face is `E`, the face the odd edge does
/// not lie in, and its third edge the odd one.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] where the corner's three distinct
/// faces do not read as the pair's trihedron;
/// [`BlendError::SurgeryInvariant`] where `links` are not `odd`'s and
/// two others.
fn mixed_pair<T: Real, B>(
    body: &Body<T>,
    vertex: VertexKey,
    odd: &Link<T, B>,
    links: &[Link<T, B>],
) -> Result<Trihedron, BlendError> {
    let at = EntityId::Vertex(vertex);
    let pair: Vec<&Link<T, B>> = links.iter().filter(|l| l.edge() != odd.edge()).collect();
    let [a, b] = pair[..] else {
        return Err(invariant_broken(
            at,
            "a mixed corner's links are not its odd edge's and two others",
        ));
    };
    Trihedron::read(body, vertex, [a, b])?.map_err(|m| match m {
        Misread::NoShared => disagrees(at, "a mixed corner's pair shares no face"),
        Misread::BothShared => disagrees(at, "a mixed corner's pair lies on one pair of faces"),
        Misread::Valence => disagrees(at, VALENCE),
        Misread::Astray => disagrees(
            at,
            "a mixed corner's odd edge does not bound the faces its pair does not share",
        ),
    })
}

/// **Whether a plane–plane end at a vertex whose three edges mix
/// convexity is one the uniform rules already build.** The ODD edge is
/// the one whose convexity differs from the other two, the PAIR. One
/// requested edge, odd or of the pair, ends in the cut-off; the pair
/// alone meets in the mitre, which at the reflex sector of their shared
/// face is a join over the corner's wedge. All three is the mixed
/// corner ([`mixed_corner_square`]). The odd edge with one other is not
/// built here: the chamfer's is the turn's overrun where
/// [`mixed_corner_square`] admits its corner, and the fillet's refuses
/// for good, its partner's band having to stop where that edge runs
/// smoothly into the cut-off arc.
fn mixed_end_is_built<T: Real>(
    links: &[Link<T, ArmRecord<T>>],
    requested: &[EdgeKey],
    odd: EdgeKey,
) -> bool {
    let mut named = links.iter().filter(|l| requested.contains(&l.edge()));
    match (named.next(), named.next(), named.next()) {
        (Some(_), None, None) => true,
        (Some(a), Some(b), None) => a.edge() != odd && b.edge() != odd,
        _ => false,
    }
}

/// **A plane–plane band's section by a plane end face** of normal
/// `normal`, at a chain's cut-off and at a turn's overrun alike: a
/// chamfer's chord at any angle, a fillet's circle or ellipse as
/// [`cap_transverse`] picks it about the band's axis, levered at the
/// link's arm.
///
/// # Errors
///
/// [`cap_transverse`]'s; [`BlendError::SurgeryInvariant`] where a
/// fillet's band is not a cylinder, the verdict disagreeing with itself.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn cut_off_section<T: Decide + Bounds, B: Banded<T>>(
    vertex: VertexKey,
    link: &Link<T, B>,
    normal: Vec3<T>,
    radius: T,
    kind: BlendKind,
    band: Band,
) -> Result<EndSection<T>, BlendError> {
    match kind {
        BlendKind::Chamfer => Ok(EndSection::Chord),
        BlendKind::Fillet => {
            let BandRecord::Cylinder { frame, .. } = link.band() else {
                return Err(invariant_broken(
                    EntityId::Edge(link.edge()),
                    "a plane–plane fillet link's band is not a cylinder",
                ));
            };
            let axis = frame.axis();
            cap_transverse(vertex, normal, axis, radius, cap_lever(link, radius), band)
        }
    }
}

/// **The section of a band about a circular rim by its plane end
/// face**, of normal `normal`, at the rim's end `p`: the plane square to
/// the rim there holds the rim's axis, so it cuts a torus in the ball's
/// own circle and a chamfer's band in a generator. Any other plane cuts neither
/// in a curve this end holds, and refuses.
///
/// The tilt turns the plane about `p`, so it is levered at the farthest
/// the section stands from `p`, the ball's far side or a chamfer's farther
/// foot, and at no less than the section's own width.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::ObliqueEndFace`]) where the
/// plane is definitely not square to the rim; [`BlendError::Escalated`]
/// on an in-band tilt; [`BlendError::SurgeryInvariant`] where the link's
/// band is about no axis.
fn revolved_section<T: Decide, B: Banded<T>>(
    (vertex, p): (VertexKey, Point3<T>),
    link: &Link<T, B>,
    normal: Vec3<T>,
    kind: BlendKind,
    band: Band,
) -> Result<EndSection<T>, BlendError> {
    let Some(RimStation { tangent, ball }) = RimStation::of(&link.blend, p) else {
        return Err(invariant_broken(
            EntityId::Edge(link.edge()),
            "a band about a circular rim has a trim that is no circle",
        ));
    };
    // Both read exactly. The chord's length counts too: its generator holds
    // one foot and misses the other by the tilt over that length. A circle
    // is never wider than its far side stands from `p`. A section with no
    // cover reads a poison lever, which escalates.
    let section = match ball {
        Some(ball) => Cover::circle(Core {
            axis: geom::Line {
                origin: ball.centre,
                dir: ball.normal,
            },
            radius: ball.radius,
        }),
        None => {
            let (a, b) = link.blend.trims(true);
            Cover::segment(
                chamfer_setback_point(&a.curve, p),
                chamfer_setback_point(&b.curve, p),
            )
        }
    };
    let section = section.as_ref();
    let from_the_end = ExtentBall::of_cover_from(section, p).lever();
    let lever = from_the_end.max(ExtentBall::of_covered(section).diameter());
    let departure = cap_departure(vertex, tangent.get().cross(normal.normalize()), lever, band)?;
    match departure.sign {
        Sign::Zero => Ok(match kind {
            BlendKind::Fillet => EndSection::Circle(departure.margin),
            BlendKind::Chamfer => EndSection::Chord,
        }),
        Sign::Positive | Sign::Negative => Err(unbuilt_end(UnbuiltEnd::ObliqueEndFace {
            vertex,
            margin: ClassifiedMargin::of(departure, band),
        })),
    }
}

/// Predicate 2's sweep: for each support face, every pair of its
/// boundary edges, with the blended ones carrying their setbacks.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn consumption_sweep<T: Decide + Bounds>(
    body: &Body<T>,
    chains: &[Chain<T, ArmRecord<T>>],
    band: Band,
) -> Result<(), BlendError> {
    // Setback of each blended edge on each of its two support faces,
    // and which CHAIN each blended edge belongs to — two requested
    // boundary features from two different chains make a failing pair
    // SPLITTABLE, and the refusal says so.
    let mut setback: Vec<(EdgeKey, FaceKey, T)> = Vec::new();
    // The blend size of each link whose setbacks scale with it.
    let mut sized: Vec<(EdgeKey, T)> = Vec::new();
    let mut chain_of: Vec<(EdgeKey, usize)> = Vec::new();
    let mut faces: Vec<FaceKey> = Vec::new();
    for (ci, chain) in chains.iter().enumerate() {
        for l in chain.links() {
            setback.push((l.edge(), l.face_a, l.blend.trim_a.setback));
            setback.push((l.edge(), l.face_b, l.blend.trim_b.setback));
            if let Some(size) = scaling_size(l.arm, &l.blend) {
                sized.push((l.edge(), size));
            }
            chain_of.push((l.edge(), ci));
            for f in [l.face_a, l.face_b] {
                if !faces.contains(&f) {
                    faces.push(f);
                }
            }
        }
    }
    let look = |e: EdgeKey, f: FaceKey| -> T {
        setback
            .iter()
            .find(|(ee, ff, _)| *ee == e && *ff == f)
            .map_or(T::zero(), |(_, _, s)| *s)
    };
    let chain_ix = |e: EdgeKey| -> Option<usize> {
        chain_of.iter().find(|(ee, _)| *ee == e).map(|(_, ci)| *ci)
    };
    // Links of one chain whose bands cannot meet: those joined along the
    // chain (either way round on a closed one) by links turning less
    // than a half turn in all. Each link's band lies within its own window (the
    // slab between a straight link's end normals, the wedge of an arc's),
    // and the windows of two links joined by such a run lie on either side
    // of it, so the pair is not a question; their sampled gap against
    // both setbacks would refuse two arcs flanking a short flat whatever
    // the flat's own length. A turning read near the half turn screens.
    let apart = chain_apart(body, chains)?;
    let mut screen = ClearanceScreen::default();
    for face in faces {
        let fa = body
            .face(face)
            .ok_or_else(|| {
                unresolved(
                    EntityId::Face(face),
                    "a support face, for its boundary pairs",
                )
            })
            .map_err(|e| screen.stopped(e))?;
        let mut boundary: Vec<ScreenedEdge<T>> = Vec::new();
        for (lp, _, _) in fa.loops() {
            boundary.extend(screened_loop(body, lp).map_err(|e| screen.stopped(e))?);
        }
        let rings: Vec<topo::LoopKey> = fa
            .loops()
            .filter(|(_, _, role)| !role.is_outer())
            .map(|(lk, _, _)| lk)
            .collect();
        // question-mark: not-a-search — consumption_sweep strips every face.
        let decided =
            strip_decided(body, chains, face, &rings, band).map_err(|e| screen.stopped(e))?;
        let edges: Vec<EdgeKey> = boundary.iter().map(|b| b.0).collect();
        let wide = |e: EdgeKey| chain_ix(e).map(|_| look(e, face));
        for i in 0..boundary.len() {
            for j in (i + 1)..boundary.len() {
                let (ei, pi) = (&boundary[i].0, &boundary[i].2);
                let (ej, pj) = (&boundary[j].0, &boundary[j].2);
                // Adjacent boundary features TOUCH (gap 0 at the shared
                // vertex) — their setbacks are judged by the corner
                // and G1 predicates, not by this one, so the pair is
                // skipped exactly when the features share a vertex.
                if touches(body, *ei, *ej).map_err(|e| screen.stopped(e))? {
                    continue;
                }
                if decided.contains(&(*ei, *ej)) || decided.contains(&(*ej, *ei)) {
                    continue;
                }
                if apart.contains(&(*ei, *ej)) || apart.contains(&(*ej, *ei)) {
                    continue;
                }
                let link = |e: EdgeKey| {
                    let of = chain_ix(e)?;
                    Some((of, chains[of].links().find(|l| l.edge() == e)?))
                };
                let linked = link(*ei).zip(link(*ej));
                // Two links of one chain past that: a slot's two sides, joined
                // by a half turn. They are no question where their strips run
                // away from each other ([`super::strips`]).
                let one_chain = linked.and_then(|((a, i), (b, j))| (a == b).then_some((a, [i, j])));
                if let Some((a, pair)) = one_chain
                    && super::strips::run_apart(body, face, &chains[a], pair, (&edges, &wide))
                        .map_err(|e| screen.stopped(e))?
                {
                    continue;
                }
                let facing = match linked {
                    Some(((_, i), (_, j))) => super::strips::round_ends_gap(body, face, [i, j])
                        .map_err(|e| screen.stopped(e))?,
                    None => None,
                };
                // The closest approach of the two sampled boundaries,
                // seeded from a real pair (`CHAIN_SAMPLES` ≥ 1, asserted
                // at compile time), never from an infinite sentinel: at
                // the certified scalar an infinity is the ill-formed
                // interval, which absorbs through `min` and would
                // escalate every margin downstream of it.
                let gap = pi
                    .iter()
                    .flat_map(|a| pj.iter().map(move |b| (*b - *a).norm()))
                    .fold((pj[0] - pi[0]).norm(), T::min);
                // Two round ends that face each other come closer between the
                // samples, by a closed form.
                let gap = facing.map_or(gap, |facing| gap.min(facing));
                let cross_chain = match (chain_ix(*ei), chain_ix(*ej)) {
                    (Some(a), Some(b)) => a != b,
                    _ => false,
                };
                let (here, there) = (look(*ei, face), look(*ej, face));
                // A band that ends over the open face builds at no size, so
                // where either edge's chain has one it is told before the
                // room between the two.
                if certified_lo(gap - here - there) <= 0.0 {
                    let ends = [*ei, *ej].into_iter().filter_map(chain_ix);
                    for of in ends.collect::<std::collections::BTreeSet<_>>() {
                        if let Some(vertex) = super::strips::foot_off_the_face(
                            body,
                            face,
                            chains,
                            of,
                            (&edges, &wide),
                        )
                        .map_err(|e| screen.stopped(e))?
                        {
                            return Err(unbuilt_end(UnbuiltEnd::FootInsideAFace { vertex }));
                        }
                    }
                }
                // The request's one size, where each blended feature's
                // setback scales with it (a feature the request does not
                // blend sets back nothing); a refusal of two chains is
                // told by their setbacks together, not by one size.
                let size = [*ei, *ej]
                    .into_iter()
                    .filter(|e| chain_ix(*e).is_some())
                    .map(|e| sized.iter().find(|(s, _)| *s == e).map(|(_, size)| *size))
                    .collect::<Option<Vec<T>>>()
                    .and_then(|sizes| sizes.first().copied())
                    .filter(|_| !cross_chain);
                let claim = ClearanceClaim {
                    size: size.map(certified_lo),
                    setback: certified_hi(here + there),
                    room: certified_lo(gap),
                    room_kind: super::Room::BetweenEdges,
                };
                screen.meter(
                    face_clearance_margin(
                        face,
                        gap - here - there,
                        gap,
                        Some(claim),
                        cross_chain,
                        band,
                    ),
                    claim.share(band),
                )?;
            }
        }
    }
    screen.finish()
}

/// **The pairs of one chain's links that are not a clearance question**
/// ([`consumption_sweep`]): two links joined along the chain — on a
/// closed chain one way round or the other, on an open one along it —
/// by links whose turnings sum to less than a half turn; and on an open
/// chain, an edge at either end that the chain does not hold against
/// each link the run to that end turns less than a half turn from, which
/// the plan meters in closed form (below). A link's turning is its arc's sweep, a line's zero; a
/// carrier of another kind turns a half turn, so it joins nothing. The
/// sum is read for selection only: a sum not certainly below the half
/// turn leaves the pair to the screen.
///
/// **What it rests on: the spine bound `r < ρ/2`** that predicate 3
/// (spine regularity) enforces on every arc of radius `ρ`, so no spindle
/// torus is built. A
/// link's band then lies within its own window, the slab between a
/// straight link's end normals or the wedge of an arc's, and windows of
/// links joined by a run turning less than a half turn lie on either
/// side of it. A spindle torus's band would reach back across its own
/// wedge's planes, and two such windows could meet; admitting spindle
/// tori would take this argument's margin away. The argument reads only
/// the links between the pair, so it holds on an open chain as on a
/// closed one: where the chain ends is no part of it.
// Premise, enforced upstream: every arc of radius `ρ` carries a ball of
// radius `r < ρ/2` (predicate 3, spine regularity), so each link's band
// stays inside its own window and no spindle torus reaches back across
// its wedge's planes.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn chain_apart<T: Decide + Bounds>(
    body: &Body<T>,
    chains: &[Chain<T, ArmRecord<T>>],
) -> Result<Vec<(EdgeKey, EdgeKey)>, BlendError> {
    let mut apart = Vec::new();
    for chain in chains {
        let closed = matches!(chain.closure, ChainClosure::Closed);
        let links: Vec<&Link<T, ArmRecord<T>>> = chain.links().collect();
        let n = links.len();
        let mut turning = Vec::with_capacity(n);
        for l in &links {
            let (c, t0, t1) = carrier_of(body, l.edge())?;
            turning.push(match c {
                Curve3::Line(_) => T::zero(),
                Curve3::Circle(_) => (t1 - t0).abs(),
                _ => T::pi(),
            });
        }
        // Walk order along the chain, so links `i` and `i + 1` meet.
        let half = T::pi();
        let below = |sum: T| certified_hi(sum - half) < 0.0;
        // A closed chain's pair `(i, i + k)` is joined one way round by
        // the links between; an open chain's only by those before `n`.
        for i in 0..n {
            let reach = if closed { n.saturating_sub(1) } else { n - i };
            for k in 2..reach {
                let j = (i + k) % n;
                let ahead = (1..k)
                    .map(|m| turning[(i + m) % n])
                    .fold(T::zero(), |a, b| a + b);
                if below(ahead) {
                    apart.push((links[i].edge(), links[j].edge()));
                }
            }
        }
        // An open chain's END: an edge the chain does not hold at its
        // first or last vertex (an end face's rim) against each other
        // link the run to that end turns less than a half turn from.
        // The link at the end meets that edge, and the chain's other
        // links' strips on their supports are metered against it in
        // closed form by the plan (`surgery::ring_clearance_pass`, arms
        // (d) and (e)), each within its own window, so the screen's
        // sampled gap against a setback is no question there.
        if let ChainClosure::Open { head, tail } = chain.closure {
            let chain_edges: Vec<EdgeKey> = links.iter().map(|l| l.edge()).collect();
            for (v, end) in [(head, 0), (tail, n - 1)] {
                let at = fan_at(body.edges_of_vertex(v)).ok_or_else(|| {
                    unwalked(EntityId::Vertex(v), "an open chain's end, for its edges")
                })?;
                let others: Vec<EdgeKey> = at
                    .into_iter()
                    .filter(|e| !chain_edges.contains(e))
                    .collect();
                for i in (0..n).filter(|&i| i != end) {
                    let between = if i < end { i + 1..end + 1 } else { end..i };
                    let turned = between.map(|m| turning[m]).fold(T::zero(), |a, b| a + b);
                    if below(turned) {
                        apart.extend(others.iter().map(|&e| (links[i].edge(), e)));
                    }
                }
            }
        }
    }
    Ok(apart)
}

/// **The rings of a support `face` that the strip meter decides**, each
/// edge paired with the requested edge whose strip it is read against:
/// a ring carrying no requested edge, read through the pieces arm (a)
/// reads it through ([`strip_ring`]) wholly inside, or crossing, the
/// strip a plane–plane band takes off `face` ([`strip_reading`]), where
/// that band is a whole open chain of one link and no other requested
/// edge meets either end, so predicate 6 cuts it off at both ends or
/// refuses. The screen stands down on those pairs alone: the strip
/// meter reads a ring inside as a cup's mouth the band may take, and
/// refuses one crossing, measured (`surgery::ring_clearance_pass`, arm
/// (a)); a ring it reads neither way, or one beside a band of another
/// shape, is screened as before.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn strip_decided<T: Decide + Bounds>(
    body: &Body<T>,
    chains: &[Chain<T, ArmRecord<T>>],
    face: FaceKey,
    rings: &[topo::LoopKey],
    band: Band,
) -> Result<Vec<(EdgeKey, EdgeKey)>, BlendError> {
    let requested: Vec<EdgeKey> = chains
        .iter()
        .flat_map(|c| c.links().map(|l| l.edge()))
        .collect();
    let mut decided = Vec::new();
    for chain in chains {
        let mut links = chain.links();
        let (Some(l), None) = (links.next(), links.next()) else {
            continue;
        };
        let open = matches!(chain.closure, ChainClosure::Open { .. });
        if !(open && l.arm.is_plane_plane() && (l.face_a == face || l.face_b == face)) {
            continue;
        }
        let mut alone = true;
        for v in [l.start(), l.end()] {
            let fan = body
                .edges_of_vertex(v)
                .ok_or_else(|| unwalked(EntityId::Vertex(v), "a requested edge's end"))?;
            alone &= fan.iter().all(|e| *e == l.edge() || !requested.contains(e));
        }
        if !alone {
            continue;
        }
        let frame = strip_frame(body, l, face)?;
        for &lp in rings {
            let (edges, pieces, witnesses) = strip_ring(body, lp)?;
            // Arm (a) reads a ring carrying no requested edge alone.
            if edges.iter().any(|e| requested.contains(e)) {
                continue;
            }
            if let Some(CycleReading::Inside(_) | CycleReading::Crossing(_)) =
                strip_reading(&pieces, &witnesses, frame, band)
            {
                decided.extend(edges.iter().map(|&e| (e, l.edge())));
            }
        }
    }
    Ok(decided)
}

/// **The extent of the least face a request sits on**: over the two
/// faces of each edge asked for, the least of their boundaries' farthest
/// two samples. A place to start a search of sizes from, which decides
/// nothing. `None` where no face of the request reads.
pub(super) fn least_support_across<T: Decide>(body: &Body<T>, meets: &[super::Meet]) -> Option<T> {
    let mut faces: Vec<FaceKey> = Vec::new();
    for meet in meets {
        if let super::Meet::Edge(edge) = *meet
            && let Ok(sides) = topo::readback::edge_sides(body, edge)
        {
            let (a, b) = sides.faces();
            faces.extend([a, b]);
        }
    }
    faces.sort_unstable();
    faces.dedup();
    faces
        .into_iter()
        .filter_map(|face| {
            let outer = body.get_face(face)?.outer;
            let edges = screened_loop(body, outer).ok()?;
            let points: Vec<Point3<T>> = edges.into_iter().flat_map(|(_, _, at)| at).collect();
            points
                .iter()
                .enumerate()
                .flat_map(|(i, a)| points[i + 1..].iter().map(move |b| (*b - *a).norm()))
                .reduce(T::max)
        })
        .reduce(T::min)
}

/// One boundary edge as predicate 2 reads it: its key, its certified
/// carrier, and the [`CHAIN_SAMPLES`] points along its window.
type ScreenedEdge<T> = (EdgeKey, Curve3<T>, [Point3<T>; CHAIN_SAMPLES as usize]);

const _: () = assert!(
    CHAIN_SAMPLES >= 1,
    "predicate 2 seeds its gap from a real pair"
);

/// **One loop of a support face, read whole for predicate 2**: each
/// boundary edge, in cycle order. Whatever the screen cannot read
/// refuses here, typed — a feature left out of the pair sweep would
/// let the screen report a face clear having metered nothing for it.
///
/// The lone-vertex and uncertified-carrier arms are unreachable through
/// the blend doors: tier 2 (check 1, check 4), which both doors run at
/// every scalar, refuses every `Empty` loop and carrier-less curve.
/// They stand for direct [`run_battery`] callers, which read a raw body.
fn screened_loop<T: Decide>(
    body: &Body<T>,
    lp: topo::LoopKey,
) -> Result<Vec<ScreenedEdge<T>>, BlendError> {
    let l = body
        .get_loop(lp)
        .ok_or_else(|| unresolved(EntityId::Loop(lp), "a support face's loop"))?;
    // loop-discard: audited — the discarded variant is refused by name, not passed over — a lone-
    // vertex loop on a support face returns UnsupportedGeometry naming the loop, so predicate 2
    // never reports a face clear without having read it
    let topo::LoopBoundary::Cycle { first } = l.boundary else {
        return Err(scaffolding(
            EntityId::Loop(lp),
            "a support face carries a lone-vertex cycle",
        ));
    };
    let cycle = body
        .loop_cycle(first)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a support face's cycle"))?;
    cycle
        .into_iter()
        .map(|he| {
            let edge = body
                .get_half_edge(he)
                .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a support face's boundary"))?
                .edge;
            let c = certified_curve(body, edge)?;
            let (t0, t1) = c.params();
            let pts = core::array::from_fn(|i| c.carrier().eval(chain_sample_at(t0, t1, i as u32)));
            Ok((edge, c.carrier().clone(), pts))
        })
        .collect()
}

/// Whether edges `x` and `y` share an end vertex. An edge whose ends do
/// not resolve refuses rather than reading as "apart", which is what
/// puts a pair INTO the screen.
fn touches<T: Decide>(body: &Body<T>, x: EdgeKey, y: EdgeKey) -> Result<bool, BlendError> {
    let ends = |e: EdgeKey| -> Result<[VertexKey; 2], BlendError> {
        body.edge_vertices(e)
            .map(|(s, t)| [s, t])
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a boundary edge's ends"))
    };
    let ex = ends(x)?;
    Ok(ends(y)?.iter().any(|v| ex.contains(v)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod turn_verdict_rows {
    use super::*;

    /// **Both readings decide, or the turn escalates.** On readings
    /// written down: both Zero is the mitre; both definite the overrun,
    /// its far band the sign's; a reading in band escalates as itself;
    /// the two decided on different sides of the band escalate as their
    /// straddle — the gap Zero under a definite chord (the needle the gap
    /// alone would build as a mitre), and the gap definite over a Zero
    /// chord (an overrun edge inside the band).
    #[test]
    fn a_turn_builds_only_where_its_gap_and_chord_agree() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let v = VertexKey::default();
        let (z, d) = (1e-10, 1e-6);
        let verdict = |gap: f64, chords: [f64; 2]| {
            turn_verdict(v, [EdgeKey::default(); 2], gap, chords, band, |far| {
                Ok(Overrun {
                    far,
                    end: Point3::new(0.0, 0.0, 0.0),
                    section: EndSection::Chord,
                })
            })
        };
        assert!(
            matches!(verdict(z, [z, 0.0]), Ok(TurnRunOut::Mitre(_))),
            "the mitre"
        );
        assert!(
            matches!(verdict(d, [d, 1.0]), Ok(TurnRunOut::Overrun(o)) if o.far == 0),
            "the first band far"
        );
        assert!(
            matches!(verdict(-d, [1.0, d]), Ok(TurnRunOut::Overrun(o)) if o.far == 1),
            "the second band far"
        );
        for (gap, chords, decision) in [
            (5e-9, [d, d], BlendDecision::TurnFeetGap),
            (d, [5e-9, d], BlendDecision::TurnOverrunChord),
            (z, [d, z], BlendDecision::TurnFeet),
            (z, [z, d], BlendDecision::TurnFeet),
            (-d, [d, z], BlendDecision::TurnFeet),
        ] {
            match verdict(gap, chords) {
                Err(BlendError::Escalated { decision: got, .. }) => {
                    assert_eq!(got, decision, "gap {gap:e}, chords {chords:?}");
                }
                other => panic!("gap {gap:e}, chords {chords:?}: escalates, got {other:?}"),
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod coaxial_spine_rows {
    use super::*;
    use crate::blend::arms::{Branch, Meridian, sheet_center};
    use crate::test_support::{corners, finished, keyed};
    use geom_core::Tol;

    /// **A ball centre past the axis mints its spine at its distance from
    /// the axis** ([`super::super::arms::Meridian::blend`]): a flat
    /// frustum's base rim, whose ball sits up the cone where the centre
    /// crosses the axis (`s ≈ −0.12` at `r = 0.3`, `s ≈ −0.87` at
    /// `r = 0.5`). The band surface is the ring-convention torus of major
    /// `|s|`, every point of both trimlines lies on it, and predicate 3
    /// refuses the spine the tube swallows (`|s| < r`) and passes the
    /// other. The centre is read again here, off the rim's own sheet
    /// ([`sheet_center`]), so the premise `s < 0` is the fixture's. The
    /// torus is the signed form's surface chart for chart (its point at
    /// `(u, π − v)` the signed form's at `(u, v)`), which reads the seam's
    /// turn, and each trimline is the signed circle's parametrisation at
    /// a positive radius. Red against the signed mint (negative major,
    /// passing predicate 3 on either), an unturned seam, and the signed
    /// trimlines.
    #[test]
    fn a_ball_centre_past_the_axis_mints_its_spine_at_its_distance() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let t30 = (core::f64::consts::PI / 6.0).tan();
        let frustum = keyed::revolved_about_y(
            corners(&[(0.1, 0.0), (1.0, 0.0), (0.2, 0.8 * t30), (0.1, 0.8 * t30)]),
            crate::Revolution::Full,
            tol,
        );
        let body = finished("body", frustum.body.clone(), tol);
        // The surface of revolution of radii `(R, r)`, as a chart to read
        // points off: a torus where they are a ring (`geom::RingTorus`),
        // the sheet's form otherwise, whose chart is the same formula.
        let revolved = |frame: geom::Frame<f64>, major: f64, minor: f64| {
            if minor > 0.0 && major > 1.01 * minor {
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
                }
            } else {
                Surface::Spindle {
                    frame,
                    sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
                }
            }
        };
        // The base rim: profile vertex `(1, 0)`.
        let edges = frustum.rim_in(&body, 0, 1);
        assert!(!edges.is_empty(), "the base rim");
        for (r, swallowed) in [(0.3, true), (0.5, false)] {
            for &edge in &edges {
                let Resolved::Link(link) = resolve_link(
                    &body,
                    edge,
                    geom_core::Size::fixture(r),
                    band,
                    BlendKind::Fillet,
                )
                .unwrap_or_else(|e| panic!("r = {r}: the link resolves, got {e:?}")) else {
                    panic!("r = {r}: the rim is a wedge, not a smooth seam");
                };
                let BandRecord::Torus {
                    frame: carrier_frame,
                    spine,
                    tube,
                } = link.blend.band
                else {
                    panic!("r = {r}: the coaxial arm's band is a torus");
                };
                let (major_radius, minor_radius) = (spine, tube.get());
                let surface = revolved(carrier_frame, major_radius, minor_radius);
                let circle = |t: &TrimRecord<f64>| match t.curve {
                    TrimShape::Circle { frame, radius } => {
                        geom::Circle::new(frame, geom_core::Size::fixture(radius))
                    }
                    TrimShape::Line(_) => panic!("r = {r}: a coaxial trimline is a circle"),
                };
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                assert!(
                    major_radius > 0.0,
                    "r = {r}: the spine's radius, {major_radius}"
                );
                // The centre, read off the rim's sheet as the arm reads it.
                let (carrier, t0, t1) = carrier_of(&body, edge).unwrap();
                let Curve3::Circle(rim) = carrier else {
                    panic!("the base rim is a circle");
                };
                let p = carrier.eval(geom::mid_param(t0, t1));
                let sheet = Meridian::new(
                    rim.frame().axis_line(),
                    p,
                    geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
                )
                .expect("the sheet's frame mints");
                let radial = sheet.radial();
                let side = |f: FaceKey| {
                    let sense = body.get_face(f).unwrap().sense;
                    let surface = body.face_surface(f).unwrap().clone();
                    sheet
                        .trace(&surface, ball_side(link.convexity, sense))
                        .unwrap()
                        .0
                };
                let (ta, tb) = (side(link.face_a), side(link.face_b));
                let ball = sheet_center(p, sheet.sheet_normal(), ta, tb, r, Branch::Rim);
                let s = (ball - sheet.axis().origin).dot(radial);
                assert!(
                    s < 0.0,
                    "r = {r}: the premise, a centre past the axis (s = {s})"
                );
                assert!(
                    (major_radius + s).abs() < 1e-12,
                    "r = {r}: the spine at |s|"
                );
                // The signed form's chart, point for point: the revolved
                // circle's formula at the signed major `s`, which at
                // `r = 0.5` (`s < −r`) is no surface a face holds.
                let signed = |u: f64, v: f64| {
                    let out = radial * u.cos() + axis.cross(radial) * u.sin();
                    center + out * (s + minor_radius * v.cos()) + axis * (minor_radius * v.sin())
                };
                for (i, j) in (0..6).flat_map(|i| (0..6).map(move |j| (i, j))) {
                    let (u, v) = (f64::from(i) * 1.1, f64::from(j) * 1.1);
                    let gap = (surface.eval(u, core::f64::consts::PI - v) - signed(u, v)).norm();
                    assert!(
                        gap < 1e-12,
                        "r = {r}: the chart at ({u}, {v}) moved by {gap}"
                    );
                }
                // Each trimline, the signed circle's parametrisation (its
                // radius a size by type).
                for trim in [&link.blend.trim_a, &link.blend.trim_b] {
                    let c = circle(trim);
                    let trim = Curve3::Circle(c);
                    // The contact: where the circle crosses the rim's
                    // sheet, at the ball's radius from its centre.
                    let at = |x: f64| ((c.frame().origin() + radial * x) - ball).norm() - r;
                    let rho = if at(c.radius()).abs() < at(-c.radius()).abs() {
                        c.radius()
                    } else {
                        -c.radius()
                    };
                    assert!(
                        at(rho).abs() < 1e-9,
                        "r = {r}: the trimline holds the contact"
                    );
                    // The signed circle at `rho` is the circle of `|rho|`
                    // seamed a half turn on: `(u·cos θ + v·sin θ)·(−r)` is
                    // `((−u)·cos θ + (axis × −u)·sin θ)·r`.
                    let signed = if rho > 0.0 {
                        Curve3::circle(
                            c.frame().origin(),
                            axis,
                            geom_core::Size::fixture(rho),
                            radial,
                        )
                    } else {
                        Curve3::circle(
                            c.frame().origin(),
                            axis,
                            geom_core::Size::fixture(-rho),
                            -radial,
                        )
                    };
                    for k in 0..8 {
                        let t = f64::from(k) * 0.8;
                        let gap = (trim.eval(t) - signed.eval(t)).norm();
                        assert!(gap < 1e-12, "r = {r}: a trimline at {t} moved by {gap}");
                    }
                }
                assert!(
                    (link.band().spine().curvature() - 1.0 / major_radius).abs() < 1e-12,
                    "r = {r}: the spine's curvature is its radius's reciprocal"
                );
                // On the band: at the tube's radius from the spine circle's
                // point in its own meridian half-plane, or, where the tube
                // crosses the axis (a swallowed spine), in the other.
                let on_torus = |p: Point3<f64>| {
                    let w = p - center;
                    let along = w.dot(axis);
                    let rho = (w - axis * along).norm();
                    let off = |s: f64| ((rho - s).powi(2) + along.powi(2)).sqrt() - minor_radius;
                    let (near, far) = (off(major_radius), off(-major_radius));
                    if near.abs() < far.abs() { near } else { far }
                };
                for trim in [&link.blend.trim_a, &link.blend.trim_b] {
                    let trim = Curve3::Circle(circle(trim));
                    for k in 0..8 {
                        let p = trim.eval(f64::from(k) * core::f64::consts::FRAC_PI_4);
                        assert!(
                            on_torus(p).abs() < 1e-9,
                            "r = {r}: a trimline point off the band, by {}",
                            on_torus(p)
                        );
                    }
                }
                assert_eq!(
                    matches!(
                        spine_regularity(link.band().spine(), tube, (link.meet(), band)),
                        Err(BlendError::SpineIrregular { .. })
                    ),
                    swallowed,
                    "r = {r}: predicate 3 refuses exactly the swallowed spine (|s| = {major_radius})"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod junction_arm_rows {
    use super::*;
    use geom_core::spline::KnotVector;
    use std::sync::Arc;

    /// **A junction's G1 is levered at the nearer link's reach from the
    /// junction, from above.** One link is the quadratic spline whose
    /// net is `(0, 0)`, `(4, 4)`, `(0.3, 1)`: it runs out from the
    /// junction at `(0, 0)` and back, its farthest point from it about
    /// `3.0821` away at `t ≈ 0.545`, between the battery's samples and
    /// the extent home's. Its sampled diameter (the arm this read took
    /// before) is about `3.061` and its samples' reach from the
    /// junction about `3.079`, both short of the reach, so each would
    /// read a Zero over less than the link turns across. The other link
    /// is a line 10 long, which the nearer reach is not.
    #[test]
    fn a_junction_reads_the_nearer_links_reach_from_it_from_above() {
        let net = [(0.0, 0.0), (4.0, 4.0), (0.3, 1.0)];
        let hook = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let line = Curve3::line(Point3::origin(), UnitVec3::along(Vec3::new(-1.0, 0.0, 0.0)));
        let junction = Point3::origin();
        let reach = (0..=100_000)
            .map(|k| hook.eval(f64::from(k) / 1e5).distance(junction))
            .fold(0.0, f64::max);
        let sampled = extent_of(&hook, 0.0, 1.0).length();
        assert!(
            sampled < reach - 1e-3,
            "the sampled diameter {sampled} against {reach}"
        );
        let arm =
            junction_arm(&[(&hook, (0.0, 1.0)), (&line, (0.0, 10.0))], Some(junction)).length();
        assert!(
            arm >= reach - 1e-9 && arm <= 32.0_f64.sqrt() + 1e-9,
            "the arm {arm}: the spline's reach {reach} from the junction, from above, within \
             its net's far distance, and not the line's 10"
        );
    }
}
