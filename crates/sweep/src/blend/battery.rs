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
//! (`dihedral_sign`), and whose in-band or mixed
//! reading refuses as [`super::BlendError::WedgeUnsettled`].
//!
//! # The ordering claim, stated so it can be attacked
//!
//! The claim this module makes is: **if [`run_battery`] returns
//! `Ok`, construction cannot fail for a geometric reason.** It is
//! kept honest structurally rather than by hope:
//!
//! - The battery resolves each link's analytic ARM first
//!   ([`super::arms`]) and refuses typed on any support pair the
//!   arms do not cover. So "the constructor met a case the battery
//!   did not consider" cannot happen: the battery enumerates the
//!   cases.
//! - The setbacks predicate 2 refuses on are returned BY THE ARM —
//!   the same function the constructor calls, not a first-order
//!   estimate of it. There is no second copy of the geometry to
//!   drift.
//! - The ring-torus condition (`s > r`) that would otherwise be an
//!   assertion inside the torus constructor is predicate 3's margin,
//!   and the constructor's `None` return for it is unreachable once
//!   predicate 3 has passed — a fact the fixture
//!   `spine_regularity_refuses_before_the_torus_is_minted` pins by
//!   showing the refusal arrives with no surface allocated.

use geom::Surface;
use geom::{Curve3, EllipseInvalid};
use geom_brep::SurfaceSide;
use geom_core::UnitVec3;
use geom_core::{Band, Bounds, Decide, Lever, Margin, MarginDiag, Point3, Real, Sign, Size, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, SurfaceKey, VertexKey};

use super::arms::{
    ArmRecord, ArmRefusal, BallSection, BandRecord, Banded, BlendArm, Branch, EdgeBlend, Meridian,
    Ruling, Spine, SupportTrace, TrimCurve, TrimRecord, chamfer_feet, chamfer_frustum,
    chamfer_setback_point, chamfer_strip, inward_unit, line_meet, offset_room, plane_plane_blend,
    plane_sphere_blend, plane_sphere_room, refused_at,
};
use super::build::fan_at;
use super::junction::JUNCTION_NO_HOST;
use super::open::end_face::CycleReading;
use super::surgery::{
    CORNER_SUPPORT_NOT_PLANAR, certified_curve, disagrees, invariant_broken, scaffolding,
    strip_frame, strip_reading, strip_ring, unbuilt_chain, unbuilt_end, unbuilt_geometry,
    unresolved, unwalked,
};
use super::{
    BlendDecision, BlendError, BlendKind, BlendSite, ClassifiedMargin, KnifeRefusal, OddEdge,
    UnbuiltEnd, UnsettledWedge, classify, classify_positive, classify_reported,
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
fn holds_enclosures<T: Bounds>() -> Spelling {
    let third = T::from_f64(1.0) / T::from_f64(3.0);
    if third.lo() < third.hi() {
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
pub(crate) fn measured<T: Bounds>(value: T) -> MarginDiag {
    let (lo, hi) = (value.lo(), value.hi());
    if lo.is_nan() || hi.is_nan() {
        return MarginDiag::INVALID;
    }
    match holds_enclosures::<T>() {
        Spelling::Value => MarginDiag::value(lo),
        Spelling::Enclosure => MarginDiag::enclosure(lo, hi),
    }
}

/// The reading a definite decision saw, as the payload shape that says
/// what it is — the one place this lane turns a classified `T` margin
/// into a refusal payload.
///
/// The reading is [`measured`]'s; the predicate, band and sign are the
/// decision's. Poison is reported rather than asserted away: it is
/// unreachable behind a definite `Sign` (the classifier escalates
/// poison instead of deciding it), and a payload that cannot be
/// printed is worse than one that prints an impossibility.
pub(crate) fn classified<T: Bounds>(
    decision: BlendDecision,
    margin: T,
    band: Band,
    sign: Sign,
) -> ClassifiedMargin {
    ClassifiedMargin {
        predicate: decision.predicate(),
        reading: measured(margin),
        band,
        sign,
    }
}

/// The number of samples, ends included, the chain predicates take
/// along each link: the certification schedule's, so the battery and
/// the certificate look at the same places.
pub const CHAIN_SAMPLES: u32 = geom_brep::CERT_SAMPLES;

/// Which way the material wedge turns along a chain: the fold's verdict
/// on each link ([`geom_brep::WedgeVerdict::Crease`], or the end of a
/// cusp or slit), whose convex side is the material's.
pub use geom_brep::Convexity;

/// The sense bit a blend face on a chain of this convexity mints with —
/// read off the STORED convexity verdict, never off a sampled normal
/// (S10/S11): on a convex chain the rolling ball is INSIDE the material,
/// the blend removes material, and the blend face's chart normal is
/// already the outward one; on a concave chain the ball rolls in the
/// void, the blend adds material, and the bit is `false`.
#[must_use]
pub fn blend_sense(convexity: Convexity) -> bool {
    matches!(convexity, Convexity::Convex)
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
    sided(ball_side(convexity, true), radius)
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
pub fn ball_side(convexity: Convexity, sense: bool) -> SurfaceSide {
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
    /// The edges, in any order — the battery walks them into chains.
    pub edges: Vec<EdgeKey>,
    /// The band's size, meters: the constant rolling-ball radius under
    /// [`BlendKind::Fillet`], the equal setback under
    /// [`BlendKind::Chamfer`].
    pub size: T,
}

/// One resolved link of a chain: its edge, its two supports (with
/// their outward normals already folded through the stored sense
/// bits), the analytic arm it takes, and the blend that arm derives.
///
/// **The band is a type parameter, so no entity exists before the
/// battery passes.** The battery holds `Link<T, ArmRecord<T>>`, the arm's
/// numbers ([`super::arms::ArmRecord`]); the verdict holds the default,
/// `Link<T>`, whose band the one post-battery mint stated
/// ([`super::arms::ArmRecord::mint`]).
#[derive(Clone, Debug)]
pub struct Link<T: Real, B = EdgeBlend<T>> {
    /// The edge being blended.
    pub edge: EdgeKey,
    /// The face on the `he_plus` side.
    pub face_a: FaceKey,
    /// The face on the `he_minus` side.
    pub face_b: FaceKey,
    /// The `he_plus` half-edge — the traversal whose direction the
    /// convexity margin is signed against.
    pub he_plus: HalfEdgeKey,
    /// The edge's start vertex (`he_plus`'s start).
    pub start: VertexKey,
    /// The edge's end vertex.
    pub end: VertexKey,
    /// Which analytic arm the support pair takes.
    pub arm: BlendArm,
    /// The blend the arm derives — its band, and the two trimlines with
    /// their EXACT setbacks: as numbers in the battery, as entities in
    /// the verdict.
    pub blend: B,
    /// The link's convexity verdict.
    pub convexity: Convexity,
    /// The margin that verdict was decided from, kept whole: the sign
    /// the edge's wedge fold decided at its first station
    /// (`dihedral_sign`) on a crease, and on a knife link, whose
    /// faces meet smoothly, the end its convexity came from
    /// (`material_cusp_side`).
    /// The chain's sign-consistency check refuses on a link whose
    /// verdict disagrees with the chain's, and the number that refusal
    /// owes its reader is THIS one — the reading the classifier
    /// actually judged — not a fresh quantity sampled at the refusal.
    pub convexity_margin: ClassifiedMargin,
    /// The folded lever arm used by this link's angular predicates.
    pub arm_len: Lever<T>,
    /// A curved arm's coaxiality, decided from values: the two supports
    /// read as sharing the axis ([`topo::Relation::Coaxial`]) or the
    /// ruling ([`topo::Relation::CoRuled`]) the band is minted on, the
    /// margin `fillet3_support_coaxiality` decided Zero. `None` on a
    /// planar row, which decides none.
    pub support_axis: Option<topo::Coincidence>,
}

impl<T: Real> Link<T> {
    /// **This link's trim on its support `face`** — the trimline there
    /// and the setback to it; `None` when `face` is neither support.
    pub(crate) fn trim_on(&self, face: FaceKey) -> Option<&super::arms::Trim<T>> {
        self.supports(face)
            .then(|| self.blend.trims(self.face_a == face).0)
    }
}

impl<T: Real, B: Banded<T>> Link<T, B> {
    /// **This link's trim on its support `face`, as numbers** — the
    /// one reading of [`Link::trim_on`] the battery has.
    pub(crate) fn trim_record(&self, face: FaceKey) -> Option<&TrimRecord<T>> {
        self.supports(face)
            .then(|| self.blend.record().trims(self.face_a == face).0)
    }

    /// The link's band as numbers.
    pub(crate) fn band(&self) -> &BandRecord<T> {
        &self.blend.record().band
    }
}

impl<T: Real> Link<T, ArmRecord<T>> {
    /// **The link with its band minted** ([`ArmRecord::mint`]).
    fn minted(self, regular: Option<geom::SpineRegular<T>>) -> Result<Link<T>, BlendError> {
        let blend = self.blend.mint(regular).map_err(|_| {
            invariant_broken(
                EntityId::Edge(self.edge),
                "a torus band reached the mint with no spine-regularity token",
            )
        })?;
        Ok(Link {
            edge: self.edge,
            face_a: self.face_a,
            face_b: self.face_b,
            he_plus: self.he_plus,
            start: self.start,
            end: self.end,
            arm: self.arm,
            blend,
            convexity: self.convexity,
            convexity_margin: self.convexity_margin,
            arm_len: self.arm_len,
            support_axis: self.support_axis,
        })
    }
}

impl<T: Real, B> Link<T, B> {
    /// Whether `face` is one of this link's two supports.
    fn supports(&self, face: FaceKey) -> bool {
        self.face_a == face || self.face_b == face
    }

    /// **This link's support across from `face`**: the other of its two
    /// supports when `face` is one, `face_a` otherwise.
    pub(crate) fn across(&self, face: FaceKey) -> FaceKey {
        if self.face_a == face {
            self.face_b
        } else {
            self.face_a
        }
    }
}

/// How a chain terminates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainClosure {
    /// The chain closes on itself: predicate 4 is the G1 closure test
    /// at every junction, wrap-around included.
    Closed,
    /// The chain has two ends: predicate 4 is the termination
    /// classification, and predicate 6 judges each end's corner.
    Open {
        /// The first end.
        head: VertexKey,
        /// The last end.
        tail: VertexKey,
    },
}

/// A junction of a chain: the vertex at which two consecutive links
/// meet, with the two links that meet there.
///
/// The links are carried BY POSITION in [`Chain::links`]' order, read
/// off the walk that found them incident to the vertex — so the check
/// that judges the junction is handed the two carriers that actually
/// arrive there, and no reader reconstructs the pair from where the
/// junction sits in a list. On a closed chain the wrap-around junction
/// pairs the last link with the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Junction {
    /// The vertex the two links meet at.
    pub vertex: VertexKey,
    /// The link arriving at the vertex, as a position in walk order.
    /// Crate-private with [`Junction::arriving`] as its reader: the
    /// positions index [`Chain`]'s private links, so a consumer can
    /// read a junction's pair but not spell one the chain does not have.
    pub(crate) arriving: usize,
    /// The link leaving it: the position after `arriving` in walk
    /// order, or `0` for a closed chain's wrap-around. Read through
    /// [`Junction::leaving`], for the reason `arriving` is private.
    pub(crate) leaving: usize,
}

impl Junction {
    /// The link arriving at the vertex, as a position in
    /// [`Chain::links`]' order.
    #[must_use]
    pub fn arriving(&self) -> usize {
        self.arriving
    }

    /// The link leaving the vertex, as a position in
    /// [`Chain::links`]' order.
    #[must_use]
    pub fn leaving(&self) -> usize {
        self.leaving
    }
}

/// One resolved chain.
///
/// **A chain has a first link.** [`walk_chains`] mints one from a seed
/// link and only ever grows it, so "no links" is not a state this type
/// can hold — which is why [`Chain::first`] hands one back without an
/// `Option`, and why nothing downstream carries an empty-chain
/// refusal. The two link fields are private for exactly that reason: a
/// public `Vec` would re-admit the state the walk cannot produce.
#[derive(Clone, Debug)]
pub struct Chain<T: Real, B = EdgeBlend<T>> {
    /// The chain's first link, in walk order.
    first: Link<T, B>,
    /// The links after [`Chain::first`], in walk order.
    rest: Vec<Link<T, B>>,
    /// The vertices at which consecutive links meet — the junctions
    /// predicate 4 judges — each with the two links that meet there.
    /// One per adjacent pair, plus the wrap-around on a closed chain,
    /// in walk order: `junctions[i]` sits between links `i` and
    /// `i + 1`. The check reads each junction's OWN pair and not this
    /// order; the order is kept so the record is the same chain from
    /// any seed, which is what a row that names "the first junction"
    /// of an open chain reads (`junctions[0]`) whichever link seeded
    /// the walk. The closed-chain pairing rows compare sets and read
    /// no order.
    pub junctions: Vec<Junction>,
    /// How it terminates.
    pub closure: ChainClosure,
}

impl<T: Real, B> Chain<T, B> {
    /// Assemble a chain from its first link and the rest.
    ///
    /// The signature is the invariant: there is no way to spell a chain
    /// with no links, here or anywhere else.
    #[must_use]
    pub(crate) fn new(
        first: Link<T, B>,
        rest: Vec<Link<T, B>>,
        junctions: Vec<Junction>,
        closure: ChainClosure,
    ) -> Self {
        Self {
            first,
            rest,
            junctions,
            closure,
        }
    }

    /// The chain's first link in walk order — always present.
    pub fn first(&self) -> &Link<T, B> {
        &self.first
    }

    /// The links after [`Chain::first`], in walk order.
    pub fn rest(&self) -> &[Link<T, B>] {
        &self.rest
    }

    /// Every link, in walk order. Never empty.
    pub fn links(&self) -> impl Iterator<Item = &Link<T, B>> + Clone {
        core::iter::once(&self.first).chain(self.rest.iter())
    }

    /// How many links the chain has — at least one.
    ///
    /// Not `len`, so that no `is_empty` is owed: a constant `false`
    /// would be an accessor whose only effect is to suggest the
    /// question is open.
    pub fn link_count(&self) -> usize {
        1 + self.rest.len()
    }
}

/// **Predicate 3 over every link of `chains`**
/// ([`spine_regularity`]), on each band's own spine and ball: the
/// tokens its circular spines were decided regular by, keyed by the
/// link's edge.
///
/// # Errors
///
/// [`spine_regularity`]'s; a fillet link whose band has no ball breaks
/// an invariant.
pub(crate) fn spine_tokens<T: Decide + Bounds>(
    chains: &[Chain<T, ArmRecord<T>>],
    band: Band,
) -> Result<Vec<(EdgeKey, geom::SpineRegular<T>)>, BlendError> {
    let mut regular = Vec::new();
    for link in chains.iter().flat_map(Chain::links) {
        let tube = link.band().ball().ok_or_else(|| {
            invariant_broken(
                EntityId::Edge(link.edge),
                "a fillet link's band is not a rolling ball's",
            )
        })?;
        if let Some(token) = spine_regularity(link.band().spine(), tube, band)? {
            regular.push((link.edge, token));
        }
    }
    Ok(regular)
}

/// **The one post-battery mint, over every chain** ([`Chain::minted`]).
///
/// # Errors
///
/// A torus link with no token breaks an invariant.
pub(crate) fn minted<T: Real>(
    chains: Vec<Chain<T, ArmRecord<T>>>,
    mut regular: Vec<(EdgeKey, geom::SpineRegular<T>)>,
) -> Result<Vec<Chain<T>>, BlendError> {
    chains
        .into_iter()
        .map(|chain| chain.minted(&mut regular))
        .collect()
}

impl<T: Real> Chain<T, ArmRecord<T>> {
    /// **The chain with every band minted** ([`Link::minted`]), each
    /// torus link taking its own token out of `regular`.
    fn minted(
        self,
        regular: &mut Vec<(EdgeKey, geom::SpineRegular<T>)>,
    ) -> Result<Chain<T>, BlendError> {
        let mut mint = |link: Link<T, ArmRecord<T>>| {
            let token = regular
                .iter()
                .position(|(e, _)| *e == link.edge)
                .map(|i| regular.swap_remove(i).1);
            link.minted(token)
        };
        let first = mint(self.first)?;
        let rest = self
            .rest
            .into_iter()
            .map(&mut mint)
            .collect::<Result<_, _>>()?;
        Ok(Chain {
            first,
            rest,
            junctions: self.junctions,
            closure: self.closure,
        })
    }
}

/// The battery's verdict: every chain resolved, every predicate
/// definitely satisfied. Holding one of these is the licence to
/// construct.
#[derive(Clone, Debug)]
pub struct BatteryVerdict<T: Real> {
    /// The resolved chains.
    pub chains: Vec<Chain<T>>,
    /// The band size that was judged (the fillet's radius, or the
    /// chamfer's setback).
    pub size: T,
    /// Which band the request grafts — carried so the assembly reads
    /// it off the verdict instead of being told a second time.
    pub kind: BlendKind,
    /// The open-chain ends predicate 6 cut off ([`BandEnd::CutOff`]) —
    /// every end of every RULED link, and
    /// every plane–plane end where the request names the link's edge
    /// alone — each with the section its end face cuts, sorted by
    /// vertex and deduplicated. The open bands' plans read a link's
    /// cut-off ends and their kinds off this list rather than
    /// re-deciding them;
    /// an end missing from it is a verdict the body disagrees with. The
    /// corners the patch carves are not listed ([`corner_at`]).
    pub end_faces: Vec<(VertexKey, EndSection<T>)>,
    /// The junctions predicate 4 decided tangent, so one band runs
    /// through each: a [`topo::Relation::Tangent`] row between the two
    /// links' edges, in walk order.
    pub joints: Vec<topo::Coincidence>,
    /// The open-chain ends predicate 6 classified a turn
    /// ([`BandEnd::Mitre`], [`BandEnd::Overrun`]), each decided once though two
    /// chains end there, sorted by vertex. The planar band's plan reads
    /// each turn off this list rather than re-reading the trihedron.
    pub turns: Vec<Turn<T>>,
    /// The mixed corners predicate 6 admitted with all three edges
    /// requested ([`mixed_corner_square`]), each once, sorted by vertex.
    /// The corner's plan reads which edge is odd and which face is `E`
    /// off this list rather than re-deriving them.
    pub(crate) mixed: Vec<MixedVertex>,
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

/// **How a band ends**: predicate 6's verdict at each end of an open
/// chain, which the plans read rather than re-deciding it. The pair's
/// chain through a mixed corner is a link, not an end, so that corner
/// rides on the patch its three requested edges close.
enum BandEnd<T: Real> {
    /// All three edges of a trivalent vertex requested: the corner
    /// patch, and at a vertex whose edges round both ways the mixed
    /// corner, the odd band cut off in `E` and the pair's link through
    /// it.
    Patch(Option<MixedVertex>),
    /// One edge requested: cut off in the section its end face cuts.
    CutOff(EndSection<T>),
    /// Two edges requested, their bands' feet on the third one point.
    Mitre(Box<Turn<T>>),
    /// Two edges requested, their bands' feet on the third apart.
    Overrun(Box<Turn<T>>),
}

/// **A mixed corner predicate 6 admitted with all three edges
/// requested** ([`mixed_corner_square`]): the odd edge, whose convexity
/// differs from the other two, and `E`, the face it does not lie in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MixedVertex {
    /// The corner's vertex.
    pub(crate) vertex: VertexKey,
    /// The odd edge.
    pub(crate) odd: EdgeKey,
    /// The face the pair shares, `E`.
    pub(crate) host: FaceKey,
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
fn extent_of<T: Decide>(carrier: &Curve3<T>, t0: T, t1: T) -> Lever<T> {
    let pts: Vec<Point3<T>> = (0..CHAIN_SAMPLES)
        .map(|i| carrier.eval(chain_sample_at(t0, t1, i)))
        .collect();
    geom_brep::points_diameter(&pts)
}

// ---------------------------------------------------------------
// Predicate 1 — radius vs curvature headroom.
// ---------------------------------------------------------------

/// **`fillet3_radius_headroom`** — is the rolling ball definitely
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
/// (`blend::reach`) meters every band against every face that is not a
/// support of its chain.
///
/// A torus support never reaches it: no arm takes one ([`arm_roster`]),
/// and the link refuses when its arm is classified, before predicate 1.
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
            radius: radius.lo(),
        }),
    }
}

// ---------------------------------------------------------------
// Predicate 2 — face consumption.
// ---------------------------------------------------------------

/// **`fillet3_face_clearance`** — a conservative screen on whether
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
/// rides into the refusal, whose recourse then names the SPLIT that
/// re-meters each chain against the face the previous carve actually
/// left (#935's boundary).
pub fn face_clearance<T: Decide + Bounds>(
    face: FaceKey,
    gap: T,
    setback_here: T,
    setback_there: T,
    cross_chain: bool,
    band: Band,
) -> Result<(), BlendError> {
    face_clearance_margin(
        face,
        gap - setback_here - setback_there,
        gap,
        cross_chain,
        band,
    )
}

/// [`face_clearance`] with its margin already formed: the door the
/// surgery's planar strip meter decides through, whose margin is the
/// closed form of the screen's `gap − setback` over a strip's bounding
/// rectangle rather than one subtraction (`surgery::strip_clearance`),
/// and the reach's, whose margin is a support vertex's depth inside the
/// strip its band replaces (`reach::screened`). `gap` is the
/// measurement the refusal reports beside it.
///
/// # Errors
///
/// As [`face_clearance`].
pub(crate) fn face_clearance_margin<T: Decide + Bounds>(
    face: FaceKey,
    margin: T,
    gap: T,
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
            cross_chain,
        }),
    }
}

// ---------------------------------------------------------------
// Predicate 3 — spine regularity.
// ---------------------------------------------------------------

/// **`fillet3_spine_regularity`** — does the rolling ball's own
/// centre locus stay regular at this radius?
///
/// Margin: `(1 − r·κ_spine)·r` in METERS at lever arm `r`. The spine
/// is an OFFSET locus, and an offset of radius `r` folds exactly
/// where the locus it offsets curves at `1/r`; past that the blend
/// envelope self-intersects and the "surface" is not one. For a
/// straight spine `κ_spine = 0` and the margin saturates at `r`; for
/// the pip rims' circular spine of radius `s` it is `(1 − r/s)·r`,
/// which is the ring-torus condition `s > r` in meters — so the
/// torus constructor's degenerate case is REFUSED HERE, before any
/// torus exists. A spine's curvature is its radius's reciprocal,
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
/// Returns, on a circular spine decided `Positive`, the token its torus's
/// ring is minted from ([`geom::RingTorus::of_regular_spine`]): the
/// decision is [`geom::SpineRegular::regular_as`] under this predicate's
/// name, so the token's only mint is this predicate's `Positive`.
pub fn spine_regularity<T: Decide + Bounds>(
    spine: Spine<T>,
    radius: Size<T>,
    band: Band,
) -> Result<Option<geom::SpineRegular<T>>, BlendError> {
    let decision = BlendDecision::SpineRegularity;
    let r = radius.get();
    let (margin, sign) = match spine {
        Spine::Straight => {
            let margin = r - r.powi(2) * spine.curvature();
            let sign = classify(BlendSite::Chain, decision, Margin::of(margin), band)?;
            (margin, sign)
        }
        Spine::Circle(s) => {
            match geom::SpineRegular::regular_as(decision.predicate(), s, radius, band) {
                Ok(regular) => return Ok(Some(regular)),
                Err(geom::SpineFolds { margin, verdict }) => {
                    let sign = verdict.map_err(|source| BlendError::Escalated {
                        site: BlendSite::Chain,
                        decision,
                        source,
                    })?;
                    (margin, sign)
                }
            }
        }
    };
    match sign {
        Sign::Positive => Ok(None),
        sign => Err(BlendError::SpineIrregular {
            margin: classified(decision, margin, band, sign),
            radius: r.lo(),
        }),
    }
}

// ---------------------------------------------------------------
// The link's ball — does it exist at the radius (knife and rim room).
// ---------------------------------------------------------------

/// **`fillet3_knife_room` / `fillet3_ball_room`** — does the ball of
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
/// the crescent they open into: `fillet3_knife_room` refuses
/// [`BlendError::KnifeEdge`] beside that variant's other refusal (faces
/// that never open), and its recourse names the crescent. At a rim the
/// faces meet at an angle and a small enough ball always rolls in the
/// wedge: `fillet3_ball_room` refuses [`BlendError::BallDoesNotFit`].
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
fn room_at<T: Decide + Bounds>(
    edge: EdgeKey,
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
    match classify(BlendSite::Link { edge }, decision, Margin::of(room), band)? {
        Sign::Positive => Ok(BallRoom(())),
        sign => {
            let margin = classified(decision, room, band, sign);
            let radius = radius.lo();
            Err(match branch {
                Branch::Knife(_) => BlendError::KnifeEdge {
                    edge,
                    margin,
                    refusal: KnifeRefusal::NoRoom { radius },
                },
                Branch::Rim => BlendError::BallDoesNotFit {
                    edge,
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
    fn plane_sphere<T: Real>(
        self,
        origin: Point3<T>,
        n: Vec3<T>,
        plane_u_ref: Vec3<T>,
        sphere_c: Point3<T>,
        sphere_r: T,
        radius: T,
        sphere_convex: bool,
        convexity: Convexity,
    ) -> Result<ArmRecord<T>, ArmRefusal> {
        plane_sphere_blend(
            origin,
            n,
            plane_u_ref,
            sphere_c,
            sphere_r,
            radius,
            sphere_convex,
            convexity,
        )
    }

    /// [`Meridian::blend`], on a ball decided to exist.
    fn meridian<T: Real>(
        self,
        sheet: &Meridian<T>,
        traces: (SupportTrace<T>, SupportTrace<T>),
        radius: T,
        branch: Branch<T>,
    ) -> Result<ArmRecord<T>, ArmRefusal> {
        sheet.blend(traces.0, traces.1, radius, branch)
    }

    /// [`Ruling::blend`], on a ball decided to exist.
    fn ruling<T: Real>(
        self,
        sheet: &Ruling<T>,
        traces: (SupportTrace<T>, SupportTrace<T>),
        radius: T,
        branch: Branch<T>,
    ) -> Result<ArmRecord<T>, ArmRefusal> {
        sheet.blend(traces.0, traces.1, radius, branch)
    }
}

/// **An arm's refusal at `edge`**: a size it computed that is not one.
fn arm_refused(edge: EdgeKey) -> impl Fn(ArmRefusal) -> BlendError {
    refused_at(EntityId::Edge(edge))
}

// ---------------------------------------------------------------
// Predicate 4 — chain G1 closure / termination.
// ---------------------------------------------------------------

/// **`fillet3_chain_g1`** — do two consecutive links meet
/// tangentially at their shared vertex?
///
/// Margin: `sin θ · arm` in METERS — the same shape the dihedral
/// classifier uses one dimension up, with `θ` the angle between the
/// two carriers' unit tangents at the junction and `arm` the smaller
/// of the two links' extents. It is gated by `fillet3_chain_arm`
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

/// **`fillet3_corner_independence`** — are a trivalent chain end's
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
    let margin = Margin::levered(det.abs(), Lever::curvature_radius(radius));
    match classify(
        BlendSite::Joint { vertex },
        BlendDecision::CornerIndependence,
        margin,
        band,
    )? {
        Sign::Positive => Ok(()),
        Sign::Zero | Sign::Negative => Err(unbuilt_end(UnbuiltEnd::DependentNormals { vertex })),
    }
}

/// The fold's decided sign as a link's [`ClassifiedMargin`]: the
/// reading `predicate` decided, positive on a convex link.
fn decided_as(
    predicate: &'static str,
    convexity: Convexity,
    reading: MarginDiag,
    band: Band,
) -> ClassifiedMargin {
    ClassifiedMargin {
        predicate,
        reading,
        band,
        sign: match convexity {
            Convexity::Convex => Sign::Positive,
            Convexity::Concave => Sign::Negative,
        },
    }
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
/// on any support pair the analytic arms do not cover — naming the
/// canal-surface unit as the missing front door.
pub(crate) fn resolve_link<T: Decide + Bounds>(
    body: &Body<T>,
    edge: EdgeKey,
    radius: T,
    band: Band,
    kind: BlendKind,
) -> Result<Resolved<T>, BlendError> {
    let broken = || BlendError::ChainNotConnected { edge };
    let sides = topo::readback::edge_sides(body, edge).map_err(|_| broken())?;
    let he_plus = sides.plus.half_edge;
    let (face_a, face_b) = sides.faces();
    let (start, end) = body.edge_vertices(edge).ok_or_else(broken)?;
    let (carrier, t0, t1) = carrier_of(body, edge)?;
    // The edge's own extent levers what is read ALONG the edge: the
    // chain's G1 at a shared vertex ([`Link::arm_len`]) and a ruled
    // pair's co-ruling.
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
        geom_brep::WedgeVerdict::Crease { convexity, margin } => (
            convexity,
            decided_as(geom_brep::DIHEDRAL_SIGN, convexity, margin, band),
            Branch::Rim,
        ),
        geom_brep::WedgeVerdict::Seam { margin, .. } => {
            let margin = margin.map(|reading| ClassifiedMargin {
                predicate: geom_brep::DIHEDRAL_WEDGE,
                reading,
                band,
                sign: Sign::Zero,
            });
            return Ok(Resolved::Smooth(edge, margin));
        }
        // The chamfer's arms are plane–plane and a cylinder meeting a
        // plane square to its axis, and a knife's supports are neither
        // on any valid body (two planes tangent along a line are
        // coplanar, a lamina tier 3 refuses; a plane tangent to a
        // cylinder touches it along a ruling, not a circle), so a knife
        // reaches the chamfer's refusal for a pair its arms do not
        // cover, as any other curved pair does.
        geom_brep::WedgeVerdict::End { .. } if matches!(kind, BlendKind::Chamfer) => {
            return Err(BlendError::ChamferArmUnsupported {
                edge,
                supports: CHAMFER_SUPPORTS,
            });
        }
        // A cusp or slit: a cusp's ball rests in the material, as a
        // convex edge's does, a slit's in the void, as a concave edge's
        // does. Its crossing is the one on the side both faces leave
        // the edge by, the `he_plus` face's inward unit
        // (`arms::Branch`). The link records the end's reading as its
        // convexity margin: that is the decision its convexity came
        // from.
        geom_brep::WedgeVerdict::End { end, margin, .. } => {
            let convexity = match end {
                geom_brep::WedgeEnd::Cusp => Convexity::Convex,
                geom_brep::WedgeEnd::Slit => Convexity::Concave,
            };
            let toward = inward_unit(n_a, tau.normalize());
            (
                convexity,
                decided_as(geom_brep::MATERIAL_CUSP_SIDE, convexity, margin, band),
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
        radius,
        convexity,
        branch,
        (edge, (face_a, face_b)),
        kind,
        band,
    )?;
    let support_axis = axis.map(|(relation, margin)| {
        row(
            [face_a, face_b].map(|f| topo::RowCell::face(topo::Operand::A, f)),
            relation,
            topo::DecisionSite::BatterySupportAxis,
            margin,
        )
    });
    Ok(Resolved::Link(Link {
        edge,
        face_a,
        face_b,
        he_plus,
        start,
        end,
        arm,
        blend,
        convexity,
        convexity_margin,
        arm_len: extent,
        support_axis,
    }))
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
pub(super) const ARM_ROSTER: &str = "non-(plane–plane / plane–sphere / sphere–cone / sphere–sphere / cone–plane / \
     cone–cone / cylinder–cone / cylinder–sphere / cylinder–plane / cylinder–plane(∥) / \
     cylinder–cylinder)";

/// What the chamfer's one refusal for an uncovered pair names: its arms
/// are plane–plane and cylinder–plane square to the axis.
const CHAMFER_SUPPORTS: &str = "non-(plane–plane / cylinder–plane)";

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

/// **`fillet3_support_coaxiality`** — do a curved pair's two supports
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
/// link to record.
fn support_coaxiality<T: Decide + Bounds>(
    edge: EdgeKey,
    departure: T,
    band: Band,
    supports: &'static str,
) -> Result<MarginDiag, BlendError> {
    let decided = classify_reported(
        BlendSite::Chain,
        BlendDecision::SupportCoaxiality,
        Margin::of(departure),
        band,
    )?;
    match decided.sign {
        Sign::Zero => Ok(decided.margin),
        _ => Err(BlendError::SpineUnsupported { edge, supports }),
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
/// the frustum over a cylinder and a plane square to its axis, decided
/// coaxial as the fillet's curved rows are — and refuses everything
/// else, with the same shape and the same honesty: another curved
/// support is a real chamfer whose arm is not built, not a geometry this
/// kernel will approximate.
///
/// A curved row also returns the margin its coaxiality was decided on
/// ([`support_coaxiality`]); the planar rows decide none.
#[allow(clippy::too_many_arguments)]
fn classify_arm<T: Decide + Bounds>(
    sa: &Surface<T>,
    n_a: Vec3<T>,
    sb: &Surface<T>,
    n_b: Vec3<T>,
    // The two supports' stored sense bits, in `(sa, sb)` order.
    senses: (bool, bool),
    carrier: &Curve3<T>,
    p: Point3<T>,
    tau: Vec3<T>,
    extent: Lever<T>,
    radius: T,
    convexity: Convexity,
    branch: Branch<T>,
    // The edge and its two support faces, in `(sa, sb)` order.
    (edge, faces): (EdgeKey, (FaceKey, FaceKey)),
    kind: BlendKind,
    band: Band,
) -> Result<(BlendArm, ArmRecord<T>, Option<SupportAxis>), BlendError> {
    if matches!(kind, BlendKind::Chamfer) {
        let unsupported = || BlendError::ChamferArmUnsupported {
            edge,
            supports: CHAMFER_SUPPORTS,
        };
        use geom::SurfaceKind::{Cylinder, Plane};
        let coaxial = |departure: T| {
            support_coaxiality(edge, departure, band, CHAMFER_SUPPORTS).map_err(|e| match e {
                BlendError::SpineUnsupported { .. } => unsupported(),
                other => other,
            })
        };
        // The frustum's plane trim against the rim (`frustum_arm`), on
        // whichever support is the plane.
        let plane = if sa.kind() == Plane { faces.0 } else { faces.1 };
        let room = |trim: T, rim: T| face_clearance_margin(plane, trim, rim, false, band);
        return match (sa.kind(), sb.kind(), carrier.as_circle()) {
            (Plane, Plane, _) => Ok((
                BlendArm::PlanePlaneStrip,
                chamfer_strip(p, UnitVec3::squared(tau), n_a, n_b, radius),
                None,
            )),
            // A circle where a cylinder meets a plane: the frustum, once
            // the two are decided to share the circle's axis (the plane
            // square to it), as the fillet's coaxial rows decide it.
            (Plane, Cylinder, Some(circle)) | (Cylinder, Plane, Some(circle)) => frustum_arm(
                (sa, sb),
                (n_a, n_b),
                senses,
                circle,
                (p, tau),
                radius,
                convexity,
                (coaxial, room),
                (unsupported, arm_refused(edge)),
            ),
            _ => Err(unsupported()),
        };
    }
    // A knife's ball is read in a sheet, whichever its supports: two
    // planes or a plane and a sphere meet at no knife on a valid body
    // (coplanar faces are a lamina, a sphere touches a plane at a
    // point), and if one were asked the sheet reduction traces a plane
    // all the same, so `fillet3_knife_room` refuses it there, where
    // every other knife's room is decided ([`super::arms::offset_room`]).
    if let Branch::Knife(_) = branch {
        return curved_arm(
            sa, sb, senses, convexity, branch, carrier, p, extent, radius, edge, band,
        )
        .map(|(arm, blend, axis)| (arm, blend, Some(axis)));
    }
    // The plane–sphere rows' ball exists where the offset plane meets
    // the offset sphere, decided before the arm reads `√s²`.
    let ball_room = |origin, n, center, r, sense| {
        let room = plane_sphere_room(origin, n, center, r, radius, sense, convexity);
        room_at(edge, &branch, Some(room), radius, band)
    };
    match (sa, sb) {
        (Surface::Plane { .. }, Surface::Plane { .. }) => Ok((
            BlendArm::PlanePlaneCylinder,
            plane_plane_blend(p, UnitVec3::squared(tau), n_a, n_b, radius, convexity)
                .map_err(arm_refused(edge))?,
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
            let room = ball_room(origin, n_a, center, *r, senses.1)?;
            Ok((
                BlendArm::PlaneSphereTorus,
                room.plane_sphere(
                    origin,
                    n_a,
                    plane_u(sa),
                    center,
                    *r,
                    radius,
                    senses.1,
                    convexity,
                )
                .map_err(arm_refused(edge))?,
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
            let room = ball_room(origin, n_b, center, *r, senses.0)?;
            let mut b = room
                .plane_sphere(
                    origin,
                    n_b,
                    plane_u(sb),
                    center,
                    *r,
                    radius,
                    senses.0,
                    convexity,
                )
                .map_err(arm_refused(edge))?;
            core::mem::swap(&mut b.trim_a, &mut b.trim_b);
            Ok((BlendArm::PlaneSphereTorus, b, None))
        }
        _ => curved_arm(
            sa, sb, senses, convexity, branch, carrier, p, extent, radius, edge, band,
        )
        .map(|(arm, blend, axis)| (arm, blend, Some(axis))),
    }
}

/// **The chamfer's frustum row**: a circle where a cylinder meets a
/// plane, read in the meridian sheet through `p`; the two supports'
/// departures from the circle's axis decided by `coaxial` (the caller's
/// `fillet3_support_coaxiality`, as the fillet's coaxial rows decide
/// theirs), and the frustum through the strip's feet minted
/// ([`chamfer_frustum`]). A support the sheet does not trace is a pair
/// the chamfer's table does not cover (`unsupported`).
///
/// **The plane trim stays off the axis, decided before the band is
/// minted**: the plane support is a face reaching from the rim to the
/// axis at most where it runs inward (a post's or a boss's top), so its
/// trim circle's radius, the foot's distance from the axis along the
/// sheet's radial (`R − s` inward, `R + s` outward), is the margin
/// `room` decides (`fillet3_face_clearance` against the rim's radius
/// `R`). Only a definitely positive one is a circle; zero is a cap
/// consumed to a point and negative one consumed past the axis, and
/// both refuse typed.
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn frustum_arm<T: Real>(
    (sa, sb): (&Surface<T>, &Surface<T>),
    (n_a, n_b): (Vec3<T>, Vec3<T>),
    senses: (bool, bool),
    circle: &geom::Circle<T>,
    (p, tau): (Point3<T>, Vec3<T>),
    radius: T,
    convexity: Convexity,
    // The supports' coaxiality, and the plane trim's room (the
    // caller's `fillet3_face_clearance` on the plane face).
    (coaxial, room): (
        impl FnOnce(T) -> Result<MarginDiag, BlendError>,
        impl FnOnce(T, T) -> Result<(), BlendError>,
    ),
    (unsupported, refused): (impl Fn() -> BlendError, impl Fn(ArmRefusal) -> BlendError),
) -> Result<(BlendArm, ArmRecord<T>, Option<SupportAxis>), BlendError> {
    let sheet = Meridian {
        axis: circle.frame().axis_line(),
        rim: p,
    };
    let (Some((_, da)), Some((_, db))) = (
        sheet.trace(sa, ball_side(convexity, senses.0)),
        sheet.trace(sb, ball_side(convexity, senses.1)),
    ) else {
        return Err(unsupported());
    };
    let margin = coaxial(da.max(db))?;
    let tau = tau.normalize();
    let (foot_a, foot_b) = chamfer_feet(p, tau, n_a, n_b, radius);
    let foot = if sa.kind() == geom::SurfaceKind::Plane {
        foot_a
    } else {
        foot_b
    };
    room(
        (foot - sheet.axis.origin).dot(sheet.radial()),
        circle.radius(),
    )?;
    Ok((
        BlendArm::CylinderPlaneCone,
        chamfer_frustum(&sheet, tau, n_a, n_b, radius).map_err(refused)?,
        Some((topo::Relation::Coaxial, margin)),
    ))
}

/// Which curved arm a support pair takes in each family, by stored
/// surface KIND alone — the classification half of the table, keyed so
/// `trim_a` stays the FIRST support's trimline in every row (the pair
/// is reduced in the caller's own order, so nothing is swapped).
fn coaxial_arm<T: Real>(sa: &Surface<T>, sb: &Surface<T>) -> Option<BlendArm> {
    use Surface::{Cone, Cylinder, Plane, Sphere};
    match (sa, sb) {
        // Two spheres on distinct centres ALWAYS meet in a circle whose
        // axis is the line through those centres, so this row's coaxiality
        // hypothesis is free — the only arm in the table with no
        // configuration condition on its supports.
        (Sphere { .. }, Sphere { .. }) => Some(BlendArm::SphereSphereTorus),
        (Sphere { .. }, Cone { .. }) | (Cone { .. }, Sphere { .. }) => {
            Some(BlendArm::SphereConeTorus)
        }
        (Cone { .. }, Plane { .. }) | (Plane { .. }, Cone { .. }) => Some(BlendArm::ConePlaneTorus),
        (Cone { .. }, Cone { .. }) => Some(BlendArm::ConeConeTorus),
        (Cylinder { .. }, Cone { .. }) | (Cone { .. }, Cylinder { .. }) => {
            Some(BlendArm::CylinderConeTorus)
        }
        (Cylinder { .. }, Sphere { .. }) | (Sphere { .. }, Cylinder { .. }) => {
            Some(BlendArm::CylinderSphereTorus)
        }
        (Cylinder { .. }, Plane { .. }) | (Plane { .. }, Cylinder { .. }) => {
            Some(BlendArm::CylinderPlaneTorus)
        }
        _ => None,
    }
}

/// The ruled family's two rows, likewise.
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
/// pins its material-adding band at `ΔV = +2·A·L`). The boolean
/// cannot build either concave fixture (two parallel cylinders unioned
/// refuse at the curved-pierce door; a block ∪ cylinder at the join
/// lane), which is the boolean's ground, not this fold's.
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn curved_arm<T: Decide + Bounds>(
    sa: &Surface<T>,
    sb: &Surface<T>,
    senses: (bool, bool),
    convexity: Convexity,
    branch: Branch<T>,
    carrier: &Curve3<T>,
    p: Point3<T>,
    extent: Lever<T>,
    radius: T,
    edge: EdgeKey,
    band: Band,
) -> Result<(BlendArm, ArmRecord<T>, SupportAxis), BlendError> {
    // The ball exists only where the offset traces cross
    // (`fillet3_knife_room` at a knife, away from the rim;
    // `fillet3_ball_room` at a rim), decided once the pair is known to be
    // coaxial or co-ruled and before any centre is read, and before the
    // arm table is asked: a knife on a pair the table does not cover
    // (two planes) has no room, and says so there.
    let room = |ta, tb| room_at(edge, &branch, offset_room(p, ta, tb, radius), radius, band);
    let unsupported = |supports| BlendError::SpineUnsupported { edge, supports };
    match *carrier {
        Curve3::Circle(the_circle @ geom::Circle { .. }) => {
            let frame = the_circle.frame();
            let arm = coaxial_arm(sa, sb);
            if arm.is_none() && matches!(branch, Branch::Rim) {
                return Err(unsupported(ARM_ROSTER));
            }
            let sheet = Meridian {
                axis: frame.axis_line(),
                rim: p,
            };
            let (Some((ta, da)), Some((tb, db))) = (
                sheet.trace(sa, ball_side(convexity, senses.0)),
                sheet.trace(sb, ball_side(convexity, senses.1)),
            ) else {
                return Err(unsupported(ARM_ROSTER));
            };
            let margin = support_coaxiality(edge, da.max(db), band, NOT_COAXIAL)?;
            let axis = (topo::Relation::Coaxial, margin);
            let room = room(ta, tb)?;
            let arm = arm.ok_or_else(|| unsupported(ARM_ROSTER))?;
            let record = room
                .meridian(&sheet, (ta, tb), radius, branch)
                .map_err(arm_refused(edge))?;
            Ok((arm, record, axis))
        }
        Curve3::Line(geom::Line { dir, .. }) => {
            let arm = ruling_arm(sa, sb);
            if arm.is_none() && matches!(branch, Branch::Rim) {
                return Err(unsupported(ARM_ROSTER));
            }
            let sheet = Ruling {
                tau: UnitVec3::squared(dir.get()),
                rim: p,
                lever: extent.length(),
            };
            let (Some((ta, da)), Some((tb, db))) = (
                sheet.trace(sa, ball_side(convexity, senses.0)),
                sheet.trace(sb, ball_side(convexity, senses.1)),
            ) else {
                return Err(unsupported(ARM_ROSTER));
            };
            let margin = support_coaxiality(edge, da.max(db), band, NOT_COAXIAL)?;
            let axis = (topo::Relation::CoRuled, margin);
            let room = room(ta, tb)?;
            let arm = arm.ok_or_else(|| unsupported(ARM_ROSTER))?;
            let record = room
                .ruling(&sheet, (ta, tb), radius, branch)
                .map_err(arm_refused(edge))?;
            Ok((arm, record, axis))
        }
        _ => Err(unsupported(ARM_ROSTER)),
    }
}

/// Walk the requested links into maximal chains.
///
/// The rule is structural and it is the one that makes predicates 4
/// and 6 disjoint. It counts link ENDS — a self-closed link has two,
/// both at its one vertex. At a vertex holding **exactly two**
/// requested link ends of two distinct links, the chain CONTINUES and
/// the vertex is a junction, judged by predicate 4 (G1). At a vertex
/// holding any other number — one (a free end) or three or more (a
/// corner) — the chain TERMINATES and the vertex is judged by
/// predicate 6 (corner configuration). A self-closed link's vertex
/// holds its own two ends, so the link walks alone: with nothing else
/// there its chain closes on itself, and beside anything else the
/// vertex is a corner.
///
/// That is why filleting all twelve edges of a box yields twelve
/// one-link OPEN chains terminating in eight trihedral corners
/// (three links meet at every box vertex), while filleting a pip rim
/// yields one CLOSED chain (two links meet at every rim vertex) —
/// with no geometric decision taken anywhere in the walk.
pub(crate) fn walk_chains<T: Decide>(
    links: Vec<Link<T, ArmRecord<T>>>,
) -> Vec<Chain<T, ArmRecord<T>>> {
    let mut inc: Vec<(VertexKey, Vec<usize>)> = Vec::new();
    let bump = |v: VertexKey, i: usize, inc: &mut Vec<(VertexKey, Vec<usize>)>| match inc
        .iter_mut()
        .find(|(k, _)| *k == v)
    {
        Some((_, xs)) => xs.push(i),
        None => inc.push((v, vec![i])),
    };
    // Every link counts at both its ends, a self-closed link's one
    // vertex included (the header's rule).
    for (i, l) in links.iter().enumerate() {
        bump(l.start, i, &mut inc);
        bump(l.end, i, &mut inc);
    }
    let junction = |v: VertexKey, inc: &[(VertexKey, Vec<usize>)]| -> Option<Vec<usize>> {
        inc.iter()
            .find(|(k, _)| *k == v)
            .filter(|(_, xs)| xs.len() == 2)
            .map(|(_, xs)| xs.clone())
    };
    let ends = |i: usize| (links[i].start, links[i].end);
    let mut used = vec![false; links.len()];
    let mut chains: Vec<Chain<T, ArmRecord<T>>> = Vec::new();
    for seed in 0..links.len() {
        if used[seed] {
            continue;
        }
        used[seed] = true;
        let (mut head, mut tail) = ends(seed);
        // The run is held as its SEED plus the two directions it grew
        // in, rather than as one `Vec` that happens never to be empty.
        // Non-emptiness is then the shape — there is always a seed —
        // and "the walk produced no links" is a state this loop does
        // not spell.
        let mut before: Vec<usize> = Vec::new();
        let mut after: Vec<usize> = Vec::new();
        // The run's two end links, by input index: the link whose far
        // end is `head` and the one whose far end is `tail`.
        let (mut head_link, mut tail_link) = (seed, seed);
        // Every junction met, as `(vertex, arriving, leaving)` in INPUT
        // indices — the two links the walk found incident there, the
        // arriving one earlier in walk order. Remapped to chain
        // positions once the run's order is fixed, below.
        let mut joints: Vec<(VertexKey, usize, usize)> = Vec::new();
        let mut closed = head == tail;
        // Forward, then backward, through junction vertices only.
        for forward in [true, false] {
            loop {
                let at = if forward { tail } else { head };
                let Some(pair) = junction(at, &inc) else {
                    break;
                };
                let own = if forward { tail_link } else { head_link };
                let Some(&next) = pair.iter().find(|&&j| !used[j]) else {
                    // Both links at this junction are already in the
                    // run: the chain has closed on itself, and the
                    // junction is between the run's own end link and
                    // the other link at this vertex.
                    let grew = !before.is_empty() || !after.is_empty();
                    if pair.iter().all(|&j| used[j]) && grew {
                        closed = true;
                        // The junction holds exactly two links and one
                        // of them is the run's own end link; a pair
                        // that does not contain `own` is a walk that
                        // arrived here along a link the vertex does
                        // not carry, and that is loud rather than a
                        // pairing taken on the wrong link.
                        let other = match pair[..] {
                            [a, b] if a == own => b,
                            [a, b] if b == own => a,
                            _ => unreachable!(
                                "chain walk: the run arrived at this junction along its own \
                                 end link, so that link is one of the two incident here"
                            ),
                        };
                        joints.push(if forward {
                            (at, own, other)
                        } else {
                            (at, other, own)
                        });
                    }
                    break;
                };
                used[next] = true;
                let (a, b) = ends(next);
                let other = if a == at { b } else { a };
                if forward {
                    joints.push((at, own, next));
                    after.push(next);
                    tail = other;
                    tail_link = next;
                } else {
                    joints.push((at, next, own));
                    before.push(next);
                    head = other;
                    head_link = next;
                }
                if head == tail {
                    closed = true;
                    break;
                }
            }
        }
        let closure = if closed {
            ChainClosure::Closed
        } else {
            ChainClosure::Open { head, tail }
        };
        // Head-first order: the backward run reversed, then the seed,
        // then the forward run. Both arms are ordinary — a run that
        // never extended backwards heads at its own seed.
        before.reverse();
        let (first, rest) = match before.split_first() {
            Some((&far, between)) => {
                let mut rest: Vec<usize> = between.to_vec();
                rest.push(seed);
                rest.extend(after);
                (far, rest)
            }
            None => (seed, after),
        };
        // A junction's links as POSITIONS in the chain's walk order,
        // which is what the check indexes. Every link a junction names
        // was pushed into this run by the step that recorded it.
        let position = |i: usize| -> usize {
            if i == first {
                return 0;
            }
            match rest.iter().position(|&j| j == i) {
                Some(p) => p + 1,
                None => unreachable!(
                    "chain walk: a junction names a link the run it was recorded in \
                     does not carry"
                ),
            }
        };
        let mut junctions: Vec<Junction> = joints
            .into_iter()
            .map(|(vertex, arriving, leaving)| Junction {
                vertex,
                arriving: position(arriving),
                leaving: position(leaving),
            })
            .collect();
        // Walk order along the chain, so `junctions[i]` sits between
        // links `i` and `i + 1` — the wrap-around, recorded last by the
        // backward pass, sorts to the end by its arriving link. Nothing
        // in the battery reads the order (`Chain::junctions`' doc says
        // who does).
        junctions.sort_by_key(|j| j.arriving);
        chains.push(Chain::new(
            links[first].clone(),
            rest.into_iter().map(|i| links[i].clone()).collect(),
            junctions,
            closure,
        ));
    }
    chains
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
fn chain_turns<T: Decide + Bounds>(
    body: &Body<T>,
    chain: &Chain<T, ArmRecord<T>>,
    band: Band,
) -> Result<(Vec<usize>, Vec<topo::Coincidence>), BlendError> {
    let ring: Vec<&Link<T, ArmRecord<T>>> = chain.links().collect();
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
            [a, b].iter().all(|l| l.start == *v || l.end == *v),
            "a junction's two links both touch it: {j:?}"
        );
        let (ca, ta0, ta1) = carrier_of(body, a.edge)?;
        let (cb, tb0, tb1) = carrier_of(body, b.edge)?;
        // Tangents taken at the junction END of each carrier, so
        // "not G1" means a genuine kink and not a parameterization
        // artefact: on each side pick the parameter whose point is
        // the junction vertex.
        let tv = body
            .get_vertex(*v)
            .and_then(|x| body.get_point(x.point))
            .copied();
        let pick = |c: &Curve3<T>, t0: T, t1: T| -> Vec3<T> {
            match tv {
                Some(pt) => {
                    let d0 = (c.eval(t0) - pt).norm();
                    let d1 = (c.eval(t1) - pt).norm();
                    // `min` is a total lattice op: no comparison
                    // operator, no branch on a scalar the interval
                    // lane cannot answer.
                    if d0.min(d1).lo() == d0.lo() {
                        -c.deriv(t0)
                    } else {
                        c.deriv(t1)
                    }
                }
                None => c.deriv(t1),
            }
        };
        // Each tangent heads INTO the junction, so a smooth joint reads
        // them opposed.
        let (tau_a, tau_b) = (pick(&ca, ta0, ta1), pick(&cb, tb0, tb1));
        let g1 = chain_g1(tau_a, tau_b, a.arm_len.min(b.arm_len), *v, band);
        if g1.is_ok() && !same_supports(body, a, b)? {
            band_g1(body, a, b, *v, band)?;
        }
        match g1 {
            // At a Zero `sin θ` over a definitely positive arm the two
            // unit tangents are within the band of `±1` apart, so the
            // dot's sign is certain on any enclosure; it is read, not
            // metered.
            Ok(margin) => tangent.push(row(
                [a.edge, b.edge].map(|e| topo::RowCell::edge(topo::Operand::A, e)),
                topo::Relation::Tangent {
                    aligned: tau_a.dot(tau_b).hi() < 0.0,
                },
                topo::DecisionSite::BatteryJoint,
                margin,
            )),
            Err(BlendError::ChainNotG1 { .. })
                if a.arm.is_plane_plane() && b.arm.is_plane_plane() =>
            {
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
        if l.start == l.end {
            let (c, t0, t1) = carrier_of(body, l.edge)?;
            // One cell meeting itself is not a coincidence of two, so
            // its Zero records no row.
            chain_g1(c.deriv(t1), c.deriv(t0), l.arm_len, l.start, band)?;
        }
    }
    Ok((turns, tangent))
}

/// Whether two links lie between the same two support SURFACES, in
/// either slot order: then one arm of one pair blends both, and their
/// bands are one surface through the junction. Surfaces and not faces,
/// because the band is a function of the surfaces: two faces of one
/// surface (a seam-split wall's half-bands) give one band. Which FACE a
/// mixed rim's links share is the carve's question, and
/// `surgery::resolve_mixed_rim` asks it of faces.
pub(crate) fn same_supports<T: Real, B>(
    body: &Body<T>,
    a: &Link<T, B>,
    b: &Link<T, B>,
) -> Result<bool, BlendError> {
    let surface = |f: FaceKey| -> Result<SurfaceKey, BlendError> {
        body.get_face(f)
            .map(|fd| fd.surface)
            .ok_or_else(|| unresolved(EntityId::Face(f), "a link's support"))
    };
    let (a0, a1) = (surface(a.face_a)?, surface(a.face_b)?);
    let (b0, b1) = (surface(b.face_a)?, surface(b.face_b)?);
    Ok((a0, a1) == (b0, b1) || (a0, a1) == (b1, b0))
}

/// **`fillet3_chain_g1` over the BANDS at a junction between links on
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
fn band_g1<T: Decide>(
    body: &Body<T>,
    a: &Link<T, ArmRecord<T>>,
    b: &Link<T, ArmRecord<T>>,
    vertex: VertexKey,
    band: Band,
) -> Result<(), BlendError> {
    let p = body
        .get_vertex(vertex)
        .and_then(|x| body.get_point(x.point))
        .copied()
        .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a junction"))?;
    let margin = match (BallSection::of(a.band(), p), BallSection::of(b.band(), p)) {
        (Some(ca), Some(cb)) => ca.centre.distance(cb.centre),
        _ if a.arm.is_chamfer() && b.arm.is_chamfer() => feet_apart(a, b, p)?,
        _ => {
            return Err(unbuilt_chain(
                a.edge,
                "a chain's links meet on different supports where a band has no section",
            ));
        }
    };
    let site = BlendSite::Joint { vertex };
    match classify(site, BlendDecision::ChainG1, Margin::of(margin), band)? {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(unbuilt_chain(
            a.edge,
            "the supports crease at a junction, so its two bands share no section",
        )),
    }
}

/// Two chamfer links' feet through the junction point `p`, apart: the
/// larger of the distance between their feet on the face they share and
/// that between their feet on their two others ([`chamfer_setback_point`]).
fn feet_apart<T: Real>(
    a: &Link<T, ArmRecord<T>>,
    b: &Link<T, ArmRecord<T>>,
    p: Point3<T>,
) -> Result<T, BlendError> {
    let shared = [a.face_a, a.face_b]
        .into_iter()
        .find(|&f| f == b.face_a || f == b.face_b)
        .ok_or_else(|| unbuilt_chain(a.edge, JUNCTION_NO_HOST))?;
    let other = |l: &Link<T, ArmRecord<T>>| {
        if l.face_a == shared {
            l.face_b
        } else {
            l.face_a
        }
    };
    let foot = |l: &Link<T, ArmRecord<T>>, f: FaceKey| {
        l.trim_record(f)
            .map(|trim| chamfer_setback_point(&trim.curve, p))
            .ok_or_else(|| {
                invariant_broken(
                    EntityId::Edge(l.edge),
                    "a junction reads a link's trim on a face it does not stand on",
                )
            })
    };
    let host = foot(a, shared)?.distance(foot(b, shared)?);
    let mate = foot(a, other(a))?.distance(foot(b, other(b))?);
    Ok(host.max(mate))
}

/// **The chains the verdict carries**: each walked chain classified at
/// its junctions ([`chain_turns`]) and broken at every turn
/// ([`break_at_turns`]), so a multi-link chain spans only junctions one
/// band runs through; with the rows of those junctions, in walk order.
pub(crate) fn broken_at_turns<T: Decide + Bounds>(
    body: &Body<T>,
    chains: Vec<Chain<T, ArmRecord<T>>>,
    band: Band,
) -> Result<(Vec<Chain<T, ArmRecord<T>>>, Vec<topo::Coincidence>), BlendError> {
    let mut broken: Vec<Chain<T, ArmRecord<T>>> = Vec::with_capacity(chains.len());
    let mut joints = Vec::new();
    for chain in chains {
        let (turns, tangent) = chain_turns(body, &chain, band)?;
        joints.extend(tangent);
        broken.extend(break_at_turns(chain, &turns));
    }
    Ok((broken, joints))
}

/// **Break a chain at its turns** — `turns` indexes
/// [`Chain::junctions`] — into the runs between them, each an OPEN
/// chain whose ends are the turn vertices (or the chain's own ends).
/// The junctions inside a run keep their pairing, re-indexed to the
/// run's own walk order. A closed chain with a turn opens there: its
/// runs are read starting after its first turn, so the wrap-around
/// junction, if it is not a turn, falls inside a run like any other.
fn break_at_turns<T: Real>(
    chain: Chain<T, ArmRecord<T>>,
    turns: &[usize],
) -> Vec<Chain<T, ArmRecord<T>>> {
    if turns.is_empty() {
        return vec![chain];
    }
    let n = chain.link_count();
    let links: Vec<Link<T, ArmRecord<T>>> = chain.links().cloned().collect();
    // Each turn ends the run its arriving link belongs to.
    let turn_at = |arriving: usize| -> Option<VertexKey> {
        turns
            .iter()
            .map(|&t| chain.junctions[t])
            .find(|j| j.arriving == arriving)
            .map(|j| j.vertex)
    };
    let (start, mut head) = match chain.closure {
        ChainClosure::Open { head, .. } => (0, head),
        ChainClosure::Closed => {
            let first = chain.junctions[turns[0]];
            (first.leaving, first.vertex)
        }
    };
    let mut runs: Vec<(Vec<usize>, VertexKey, VertexKey)> = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    for step in 0..n {
        let i = (start + step) % n;
        run.push(i);
        if let Some(v) = turn_at(i) {
            runs.push((core::mem::take(&mut run), head, v));
            head = v;
        }
    }
    if let ChainClosure::Open { tail, .. } = chain.closure {
        runs.push((run, head, tail));
    } else {
        // A closed chain's walk starts after a turn and so ends on one.
        // One turn is enough: a rim of straight links closes only by
        // turning at three junctions or more, but a teardrop's two
        // lines meet at one corner and are closed by an arc tangent to
        // both, so its one run starts and ends at that corner, where the
        // end names two of three edges, the turn
        // (`band_planar_cut_off::a_closed_rim_with_one_turn_breaks_there_into_one_open_mixed_chain`).
        debug_assert!(run.is_empty(), "a closed chain's runs end at turns");
    }
    runs.into_iter()
        .filter_map(|(run, head, tail)| {
            let (&first, rest) = run.split_first()?;
            let position = |i: usize| run.iter().position(|&k| k == i);
            let mut junctions: Vec<Junction> = chain
                .junctions
                .iter()
                .filter_map(|j| {
                    Some(Junction {
                        vertex: j.vertex,
                        arriving: position(j.arriving)?,
                        leaving: position(j.leaving)?,
                    })
                })
                .filter(|j| j.leaving == j.arriving + 1)
                .collect();
            junctions.sort_by_key(|j| j.arriving);
            Some(Chain::new(
                links[first].clone(),
                rest.iter().map(|&i| links[i].clone()).collect(),
                junctions,
                ChainClosure::Open { head, tail },
            ))
        })
        .collect()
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
pub fn run_battery<T: Decide + Bounds>(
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
/// existing `fillet3_*` names: they measure the same quantities over
/// the same inputs, with the ball radius replaced by the setback, and
/// a second name for the same margin would split one corpus in two.
///
/// # Errors
///
/// Any of [`BlendError`]'s predicate arms, or
/// [`BlendError::Escalated`] with the offending margin as payload.
pub fn run_battery_for<T: Decide + Bounds>(
    req: &BlendRequest<'_, T>,
    band: Band,
    kind: BlendKind,
) -> Result<BatteryVerdict<T>, BlendError> {
    let body = req.body;
    let r = req.size;
    let rolling_ball = matches!(kind, BlendKind::Fillet);
    // Resolve first: this is where the support pairs are enumerated,
    // so an out-of-scope pair refuses before any margin is taken.
    // A smooth seam is left as it is: it joins no chain, and every
    // later predicate reads the request without it.
    let mut links = Vec::with_capacity(req.edges.len());
    let mut smooth = Vec::new();
    for edge in &req.edges {
        match resolve_link(body, *edge, r, band, kind)? {
            Resolved::Link(link) => links.push(link),
            Resolved::Smooth(edge, margin) => smooth.push((edge, margin)),
        }
    }
    let blended: Vec<EdgeKey> = req
        .edges
        .iter()
        .copied()
        .filter(|e| !smooth.iter().any(|(s, _)| s == e))
        .collect();
    let chains = walk_chains(links);
    // --- 1. radius vs curvature headroom, at every sample of every
    // link, on BOTH supports. A ball fact: not metered for a chamfer.
    if rolling_ball {
        for chain in &chains {
            for link in chain.links() {
                let (carrier, t0, t1) = carrier_of(body, link.edge)?;
                for i in 0..CHAIN_SAMPLES {
                    let p = carrier.eval(chain_sample_at(t0, t1, i));
                    radius_headroom(body, link.face_a, link.convexity, p, r, band)?;
                    radius_headroom(body, link.face_b, link.convexity, p, r, band)?;
                }
            }
        }
    }

    // --- 2. face clearance (the conservative screen — see
    // `face_clearance`), over every pair of boundary edges of every
    // support face the request touches. The setbacks are the ARM's, so
    // the chamfer's screen runs on the chamfer's own setbacks. A
    // frustum's plane trim is screened earlier, when its arm is
    // classified (`frustum_arm`), before its band is minted.
    consumption_sweep(body, &chains, band)?;

    // --- 3. spine regularity, per link. A ball fact: not metered for
    // a chamfer. A circular spine decided regular hands back the token
    // its torus's ring is minted from, kept by the link's edge for the
    // post-battery mint.
    let regular = if rolling_ball {
        spine_tokens(&chains, band)?
    } else {
        Vec::new()
    };

    // --- 4. chain G1 closure (closed) / termination (open). The
    // junctions the walk recorded are exactly the vertices where two
    // requested links meet. Between two plane–plane links the predicate
    // CLASSIFIES: Zero, one band runs through; definite, the chain
    // breaks there into two ends, which predicate 6 judges with every
    // other chain end; in band, it escalates. At a junction involving a
    // curved link a definite turn refuses.
    let (chains, joints) = broken_at_turns(body, chains, band)?;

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
                    edge: link.edge,
                    margin: link.convexity_margin,
                    chain: first,
                });
            }
        }
    }

    // --- 6. corner configuration at every OPEN chain's two ends. Each
    // end is judged beside the link that reaches it and against the
    // request, whose count of the vertex's edges decides the end.
    let mut end_faces = Vec::new();
    let mut turns: Vec<Turn<T>> = Vec::new();
    let mut mixed: Vec<MixedVertex> = Vec::new();
    for chain in &chains {
        if let ChainClosure::Open { head, tail } = chain.closure {
            let last = chain.rest().last().unwrap_or(chain.first());
            for (v, link) in [(head, chain.first()), (tail, last)] {
                match corner_at(body, v, link, (&blended, &turns), r, band, kind)? {
                    Some(BandEnd::CutOff(section)) => end_faces.push((v, section)),
                    // Both chains a turn ends reach it; it is one turn,
                    // decided once.
                    Some(BandEnd::Mitre(turn) | BandEnd::Overrun(turn))
                        if !turns.iter().any(|t| t.vertex == v) =>
                    {
                        turns.push(*turn);
                    }
                    Some(BandEnd::Patch(Some(m))) if !mixed.contains(&m) => mixed.push(m),
                    Some(BandEnd::Mitre(_) | BandEnd::Overrun(_) | BandEnd::Patch(_)) | None => {}
                }
            }
        }
    }
    end_faces.sort_by_key(|(v, _)| *v);
    end_faces.dedup_by_key(|(v, _)| *v);
    turns.sort_by_key(|t| t.vertex);
    mixed.sort_by_key(|m| m.vertex);

    // --- The one post-battery mint: every predicate has passed, so each
    // link's band and trimlines are stated from its record, a torus's
    // ring from predicate 3's token for that link.
    let chains = minted(chains, regular)?;
    Ok(BatteryVerdict {
        chains,
        size: req.size,
        kind,
        end_faces,
        joints,
        turns,
        mixed,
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
fn is_seam_vertex<T: Decide>(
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

/// **What a band's plane end face cuts from it**: a chord from a plane
/// band, and from a cylinder band the kind [`cap_transverse`] picked —
/// one kind per configuration (D3).
#[derive(Clone, Debug)]
pub enum EndSection<T: Real> {
    /// A plane band's (the chamfer's) section, at any angle: the
    /// straight chord between the feet.
    Chord,
    /// The end face is perpendicular to the spine: the section is the
    /// circle of the band's radius about the spine's crossing.
    Circle,
    /// The end face is oblique: the section is this ellipse, as
    /// [`geom::Curve3::ellipse`] admitted it — about the origin, its
    /// axis the end face's unit normal, its minor semi-axis the band's
    /// radius across the tilt and its major the radius over the
    /// cosine of the tilt, along the tilt's trace. The plan carries it
    /// to the spine's crossing.
    Ellipse(Curve3<T>),
}

/// **A turn predicate 6 admitted**: two of a trivalent vertex's three
/// edges requested, the third, `edge`, not, and the two bands' feet on
/// it decided one point or definitely apart ([`turn_at`]). The two
/// bands meet along their intersection, from `crossing` on the face
/// they share down to `edge`'s face that the nearer foot lies on; where
/// the feet stand apart, the band reaching further is cut off past the
/// mitre by that face ([`Overrun`]). `edge` ends at `foot`. The
/// battery's reading of the turn is the only one: the planar band's
/// plan carves from these fields.
#[derive(Clone, Debug)]
pub struct Turn<T: Real> {
    /// The vertex the two bands end at.
    pub vertex: VertexKey,
    /// The two requested edges, in key order; `others` and `out` are
    /// in the same order.
    pub requested: [EdgeKey; 2],
    /// The unrequested edge.
    pub edge: EdgeKey,
    /// The face both requested edges bound.
    pub shared: FaceKey,
    /// Each requested edge's other support: a face of `edge`.
    pub others: [FaceKey; 2],
    /// Each requested edge's unit direction out of `vertex`.
    pub out: [Vec3<T>; 2],
    /// Where the two bands' trimlines on `shared` cross.
    pub crossing: Point3<T>,
    /// Where `edge` ends: at a mitre the midpoint of the two bands'
    /// feet on it, which the verdict put within its zero band of each
    /// other; at an overrun the far band's foot.
    pub foot: Point3<T>,
    /// What the verdict decided of the feet.
    pub run_out: TurnRunOut<T>,
}

/// **How a turn's mitre meets its third edge** ([`Turn::run_out`]).
#[derive(Clone, Debug)]
pub enum TurnRunOut<T: Real> {
    /// The two bands' feet on the third edge are one point, so the mitre
    /// lands on it and four edges meet there: the coincidence the
    /// verdict decided ([`topo::Relation::CommonFoot`], the gap and the
    /// chord both decided Zero).
    Mitre(topo::Coincidence),
    /// The feet stand definitely apart, both readings on one side: the
    /// OVERRUN.
    Overrun(Overrun<T>),
}

/// **A turn's overrun**: the mitre lands first on the near band's face
/// of the third edge, at `end` on that band's trimline, and the far band
/// `far` is cut off past it by that face, from `end` down to its own
/// foot ([`Turn::foot`]) — band `far`'s cut-off at that face, clipped at
/// `end`. A fillet's cut-off arc is tangent to the mitre at `end` and to
/// the third edge at the far foot (the crate README's turn clause). A
/// just-definite overrun leaves an edge from `end` to the far foot, a
/// chord or an arc, barely longer than the band's `escalate` width.
#[derive(Clone, Debug)]
pub struct Overrun<T: Real> {
    /// The far band, as an index into [`Turn::requested`].
    pub far: usize,
    /// The mitre's end `q`, on the near band's trimline on its face of
    /// the third edge: the mitre's plane met with that trimline.
    pub end: Point3<T>,
    /// The far band's section by the near band's face of the third
    /// edge: a chamfer's chord, a fillet's circle or ellipse as
    /// `fillet3_cap_transverse` picks it for any cut-off.
    pub section: EndSection<T>,
}

impl<T: Real> Overrun<T> {
    /// The near band, as an index into [`Turn::requested`]: the one the
    /// mitre is cut across, whose face of the third edge the far band's
    /// cut-off runs on.
    pub fn near(&self) -> usize {
        1 - self.far
    }
}

impl<T: Real> Turn<T> {
    /// The coincidence a mitred turn recorded; an overrun records none.
    pub fn coincidence(&self) -> Option<&topo::Coincidence> {
        match &self.run_out {
            TurnRunOut::Mitre(row) => Some(row),
            TurnRunOut::Overrun(_) => None,
        }
    }

    /// The overrun, where the feet stand apart.
    pub fn overrun(&self) -> Option<&Overrun<T>> {
        match &self.run_out {
            TurnRunOut::Mitre(_) => None,
            TurnRunOut::Overrun(o) => Some(o),
        }
    }

    /// The band's foot on `face`, where its trimline there starts: the
    /// turn foot, but on the near band's face at an overrun, the mitre's
    /// end. `None` for a face not in [`Turn::others`].
    pub fn foot_on(&self, face: FaceKey) -> Option<Point3<T>> {
        let i = self.others.iter().position(|f| *f == face)?;
        Some(match self.overrun() {
            Some(o) if o.near() == i => o.end,
            _ => self.foot,
        })
    }
}

/// **A turn's two readings** — do the two bands' feet on the
/// unrequested edge `third` coincide, or stand clearly apart?
///
/// Each band's foot is where its trimline on its own face of `third`
/// crosses it. Two readings, both lengths and both signed positive
/// where the first requested edge's foot is further from the vertex:
/// - `fillet3_turn_feet_gap`, the distance between the feet;
/// - `fillet3_turn_overrun_chord`, the chord of the overrun the band
///   reaching further, `k`, would build: from the mitre's end on the
///   other band's trimline on its face of `third` to `k`'s foot. The
///   mitre lies in band `k`'s plane for a chamfer, and for a fillet in
///   the plane through the two axes' crossing whose normal is the
///   difference of the requested edges' directions. Where the gap
///   reads Zero no band is `k`, and the chord is the larger of the two
///   bands' readings.
///
/// A chamfer's chord is the gap times `sin φ_j / sin θ`, `φ_j` the near
/// band's face angle and `θ` the angle on its face of `third` between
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
/// share no support or a vertex or a face does not read;
/// [`BlendError::UnsupportedGeometry`] when a trimline is not a line or
/// a band is neither a plane nor a cylinder.
fn turn_at<T: Decide + Bounds>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, ArmRecord<T>>; 2],
    third: EdgeKey,
    radius: T,
    band: Band,
    kind: BlendKind,
) -> Result<Turn<T>, BlendError> {
    let [l1, l2] = links;
    let TurnReading {
        shared,
        others,
        out,
        crossing,
        feet,
        gap,
        chords,
        ends,
    } = turn_reading(body, vertex, links, third)?;
    let requested = [l1.edge, l2.edge];
    let (foot, run_out) = match turn_verdict(vertex, gap, chords, band)? {
        TurnVerdict::Mitre(margin) => (
            feet[0].mid(feet[1]),
            TurnRunOut::Mitre(row(
                requested.map(|e| topo::RowCell::edge(topo::Operand::A, e)),
                topo::Relation::CommonFoot,
                topo::DecisionSite::BatteryTurn,
                margin,
            )),
        ),
        TurnVerdict::Overrun { far } => {
            // The far band's cut-off at the near band's face of `third`.
            let near = others[1 - far];
            let normal = outward(body, near, point_at(body, vertex)?).map_err(|miss| {
                super::surgery::surface_missed(near, "an overrun's end face's stored plane", miss)
            })?;
            let section = cut_off_section(vertex, links[far], normal, radius, kind, band)?;
            (
                feet[far],
                TurnRunOut::Overrun(Overrun {
                    far,
                    end: ends[far],
                    section,
                }),
            )
        }
    };
    Ok(Turn {
        vertex,
        requested,
        edge: third,
        shared,
        others,
        out,
        crossing,
        foot,
        run_out,
    })
}

/// What a turn's two readings decide ([`turn_verdict`]).
#[derive(Debug, PartialEq)]
pub(crate) enum TurnVerdict {
    /// Both Zero: the feet are one point, and the coincidence records
    /// this margin.
    Mitre(MarginDiag),
    /// Both definite on one side: band `far`'s foot is further.
    Overrun { far: usize },
}

/// **The turn's verdict on its two readings** ([`turn_at`]), escalating
/// where they do not decide one outcome.
///
/// # Errors
///
/// [`BlendError::Escalated`] on a reading in band, or on two readings
/// decided on different sides of it (`fillet3_turn_feet`).
pub(crate) fn turn_verdict<T: Decide>(
    vertex: VertexKey,
    gap: T,
    chords: [T; 2],
    band: Band,
) -> Result<TurnVerdict, BlendError> {
    let site = BlendSite::Joint { vertex };
    let feet = classify_reported(site, BlendDecision::TurnFeetGap, Margin::of(gap), band)?;
    let reach = match feet.sign {
        Sign::Positive => chords[0],
        Sign::Negative => -chords[1],
        Sign::Zero => chords[0].max(chords[1]),
    };
    let overrun = classify_reported(
        site,
        BlendDecision::TurnOverrunChord,
        Margin::of(reach),
        band,
    )?;
    // Two lengths on one scale, read for one fact (the feet one point or
    // apart): the straddle hulls their margins under the pair's name.
    if feet.sign != overrun.sign {
        let (lower, upper) = if feet.sign < overrun.sign {
            (feet, overrun)
        } else {
            (overrun, feet)
        };
        return Err(super::straddle(
            site,
            BlendDecision::TurnFeet,
            lower,
            upper,
            band,
        ));
    }
    Ok(match feet.sign {
        Sign::Zero => TurnVerdict::Mitre(feet.margin.jointly(overrun.margin)),
        Sign::Positive => TurnVerdict::Overrun { far: 0 },
        Sign::Negative => TurnVerdict::Overrun { far: 1 },
    })
}

/// A turn's geometry and its two readings ([`turn_reading`]).
pub(crate) struct TurnReading<T: Real> {
    pub(crate) shared: FaceKey,
    pub(crate) others: [FaceKey; 2],
    pub(crate) out: [Vec3<T>; 2],
    pub(crate) crossing: Point3<T>,
    pub(crate) feet: [Point3<T>; 2],
    /// `fillet3_turn_feet_gap`'s reading.
    pub(crate) gap: T,
    /// `fillet3_turn_overrun_chord`'s reading with band `k` the further.
    pub(crate) chords: [T; 2],
    /// The mitre's end with band `k` the further: on the other band's
    /// trimline on its face of the third edge.
    pub(crate) ends: [Point3<T>; 2],
}

/// **What a turn's verdict reads**, from the two links alone: the face
/// they share and each one's other support, each requested edge's unit
/// direction out of `vertex`, the trimlines' crossing on the shared
/// face, each band's foot on `third`, the gap between the feet (signed
/// positive where the first link's is further from `vertex`), and each
/// band's overrun chord were it the further ([`turn_at`]).
///
/// # Errors
///
/// As [`turn_at`]'s, less its verdicts.
pub(crate) fn turn_reading<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    links: [&Link<T, ArmRecord<T>>; 2],
    third: EdgeKey,
) -> Result<TurnReading<T>, BlendError> {
    let [l1, l2] = links;
    let shared = [l1.face_a, l1.face_b]
        .into_iter()
        .find(|f| *f == l2.face_a || *f == l2.face_b)
        .ok_or_else(|| {
            disagrees(
                EntityId::Vertex(vertex),
                "a turn's two requested edges share no face",
            )
        })?;
    let p = point_at(body, vertex)?;
    // Each edge's unit direction out of the vertex: its chord, squared.
    let out = |e: EdgeKey| {
        let far = body
            .edge_vertices(e)
            .map(|(start, end)| if start == vertex { end } else { start });
        far.and_then(|v| body.get_vertex(v))
            .and_then(|v| body.get_point(v.point))
            .map(|q| UnitVec3::squared(*q - p))
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a turning edge's far end"))
    };
    let along_unit = out(third)?;
    let along = along_unit.get();
    let dirs = [out(l1.edge)?.get(), out(l2.edge)?.get()];
    let other = |l: &Link<T, ArmRecord<T>>| {
        if l.face_a == shared {
            l.face_b
        } else {
            l.face_a
        }
    };
    let others = [other(l1), other(l2)];
    let trimline = |l: &Link<T, ArmRecord<T>>, f: FaceKey| match l.trim_record(f) {
        Some(TrimRecord {
            curve: TrimCurve::Line(line),
            ..
        }) => Ok(*line),
        _ => Err(unbuilt_geometry(
            EntityId::Edge(l.edge),
            "a turning band's trimline is not a line",
        )),
    };
    // Each band's trimline on its face of the third edge, crossed with
    // that edge's line; and the two on the shared face, crossed.
    let foot_of = |l: &Link<T, ArmRecord<T>>, f: FaceKey| {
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
            EntityId::Edge(links[k].edge),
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
        shared,
        others,
        out: dirs,
        crossing,
        feet,
        gap: (y1 - y2).dot(along),
        chords: [(feet[0] - ends[0]).norm(), (feet[1] - ends[1]).norm()],
        ends,
    })
}

/// **`fillet3_cap_transverse`** — the kind-picker for a cylinder band's
/// plane end face (a ruled link's cap, a plane–plane fillet's cut-off):
/// is the face perpendicular to the band's spine, so its section of
/// the band is a circle, or oblique, so it is an ellipse?
///
/// Margin: the cap normal's **departure** from the ruling, `|n̂ × τ̂|`
/// in METERS at the link's own lever arm — [`Link::arm_len`], the
/// extent [`super::arms::Ruling::lever`] already meters the
/// shared-ruling hypothesis at, so the two decisions about one link's
/// ruling are levered alike. `Sign::Zero` is the circle; a definite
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
/// `fillet3_corner_independence` refuses with its margin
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
/// if the ellipse door refuses the semi-axes, which are the radius
/// `fillet3_radius_headroom` decided definitely positive (its margin
/// `(1 − r·κ)·r` is) and that radius over a cosine.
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
    let site = BlendSite::Joint { vertex };
    let margin = Margin::levered(tilt.norm(), lever);
    match classify(site, BlendDecision::CapTransverse, margin, band)? {
        Sign::Zero => Ok(EndSection::Circle),
        // The margin is a norm: Negative is unreachable, and both
        // definite verdicts are the departure.
        Sign::Positive | Sign::Negative => {
            let u_major = geom_brep::tilted_section_major(n, tilt);
            let major = radius / n.dot(tau).abs();
            let origin = Point3::new(T::zero(), T::zero(), T::zero());
            Curve3::ellipse(origin, n, major, radius, u_major, band)
                .map(EndSection::Ellipse)
                .map_err(|_: EllipseInvalid| BlendError::SurgeryInvariant {
                    at: EntityId::Vertex(vertex),
                    detail: "an oblique end face's ellipse came out with a semi-axis not \
                             definitely positive or not finite, though it is the radius \
                             fillet3_radius_headroom decided positive, over a cosine the \
                             tilt gate read definite",
                })
        }
    }
}

/// **The cap incidence at a ruled link's end**, read structurally — the
/// ONE home of the rule the battery classifies by and the surgery
/// carves by: at a trivalent vertex the two edges other than the
/// crease each join one of the link's supports (`face_a`, `face_b`) to
/// a third face, and that third face — one face, shared by both — is
/// the cap. Returned as `(rim on face_a, rim on face_b, cap)`.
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
    let incident = fan_at(body.edges_of_vertex(vertex))?;
    let [_, _, _] = incident[..] else {
        return None;
    };
    let mut rim_a: Option<(EdgeKey, FaceKey)> = None;
    let mut rim_b: Option<(EdgeKey, FaceKey)> = None;
    for e in incident.into_iter().filter(|e| *e != crease) {
        let (f1, f2) = topo::readback::edge_sides(body, e).ok()?.faces();
        let on = |f: FaceKey| f == face_a || f == face_b;
        let (support, third) = match (on(f1), on(f2)) {
            (true, false) => (f1, f2),
            (false, true) => (f2, f1),
            _ => return None,
        };
        let slot = if support == face_a {
            &mut rim_a
        } else {
            &mut rim_b
        };
        if slot.replace((e, third)).is_some() {
            return None;
        }
    }
    let (Some((rim_a, cap)), Some((rim_b, cap_b))) = (rim_a, rim_b) else {
        return None;
    };
    (cap == cap_b).then_some((rim_a, rim_b, cap))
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

/// Predicate 6 at one termination vertex, beside the link that reaches
/// it and against the `requested` edges: the [`BandEnd`] it classified,
/// or `None` at a curved link's end, which is judged as a corner alone
/// and left to its open-chain door. A RULED link's end must be a plane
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
fn corner_at<T: Decide + Bounds>(
    body: &Body<T>,
    vertex: VertexKey,
    link: &Link<T, ArmRecord<T>>,
    (requested, turns): (&[EdgeKey], &[Turn<T>]),
    radius: T,
    band: Band,
    kind: BlendKind,
) -> Result<Option<BandEnd<T>>, BlendError> {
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
    let rim_lists = |seed: EdgeKey, arcs: &[EdgeKey]| {
        topo::query::rim_of(body, seed).is_ok_and(|listed| arcs.iter().all(|e| listed.contains(e)))
    };
    if is_seam_vertex(body, &edges, rim_lists) {
        return refuse(UnbuiltEnd::Seam { vertex });
    }
    // A ruled band terminates where its supports do, in a cap, not in
    // a corner: the classification is the cap's, and it is made before
    // any neighbour is resolved as a link — the cap's rim edges are
    // not blended and need no arm.
    if link.arm.is_ruled() && valence == 3 {
        // `None` only at a non-manifold vertex or a stale key
        // (`cap_incidence`).
        let Some((_, _, cap)) = cap_incidence(body, vertex, link.edge, link.face_a, link.face_b)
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
        let BandRecord::Cylinder { frame, .. } = *link.band() else {
            return Err(invariant_broken(
                EntityId::Edge(link.edge),
                "a ruled link's band is not the cylinder about its ruling",
            ));
        };
        let axis = frame.axis();
        let section = cap_transverse(vertex, normal, axis, radius, link.arm_len, band)?;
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
        if let Ok(Resolved::Smooth(..)) = resolve_link(body, *e, radius, band, kind) {
            let sides = topo::readback::edge_sides(body, *e).map_err(|_| {
                unresolved(
                    EntityId::Edge(*e),
                    "a smooth edge's two faces at a chain end",
                )
            })?;
            let (f, g) = sides.faces();
            if [f, g].iter().any(|&x| x == link.face_a || x == link.face_b) {
                let Some(&next) = edges.iter().find(|&&x| x != link.edge && x != *e) else {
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
                return refuse(UnbuiltEnd::RunOut {
                    vertex,
                    unrequested: next,
                    odd: None,
                });
            }
        }
    }
    // Between planes, how many of the three edges the request names
    // decides the end; the link's own edge is one of them. Any other
    // band's end is judged as a corner alone, and the open-chain door
    // says what it builds.
    let plane_plane = link.arm.is_plane_plane();
    let named = edges.iter().filter(|e| requested.contains(e)).count();
    // One: the cut-off. Its end face's SHAPE is the end's own fact, read
    // before the neighbours are resolved as links — a curved end face's
    // rims need not have an arm, and the refusal is the end's, not a
    // neighbour's.
    let end_normal = if plane_plane && named == 1 {
        // `None` only at a non-manifold vertex or a stale key
        // (`cap_incidence`).
        let Some((_, _, end)) = cap_incidence(body, vertex, link.edge, link.face_a, link.face_b)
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
    let mut convex = 0usize;
    let mut normals = [Vec3::new(T::zero(), T::zero(), T::zero()); 3];
    let mut faces: Vec<FaceKey> = Vec::new();
    let mut resolved: Vec<Link<T, ArmRecord<T>>> = Vec::with_capacity(edges.len());
    for e in &edges {
        match resolve_link(body, *e, radius, band, kind) {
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
                    && !mixed_end_is_built(&resolved, requested, odd.edge)) =>
        {
            let host = mixed_corner_square(vertex, odd, &resolved, &faces, normals, radius, band)?;
            corner_independence(vertex, normals, radius, band)?;
            if named == 3 {
                mixed = Some(MixedVertex {
                    vertex,
                    odd: odd.edge,
                    host,
                });
            }
        }
        // A curved link's end is judged as at a uniform vertex: its
        // open-chain door says what it builds.
        Some(_) if !plane_plane => corner_independence(vertex, normals, radius, band)?,
        // The fillet's odd edge with one other: the other band would have
        // to stop where its edge runs smoothly into the odd band's
        // cut-off arc, short of the pair edge it does not name.
        Some(odd) if !mixed_end_is_built(&resolved, requested, odd.edge) => {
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
                    edge: odd.edge,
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
            let mut requested_links = resolved.iter().filter(|l| requested.contains(&l.edge));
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
            let Some(third) = edges.iter().find(|e| !requested.contains(e)) else {
                return Err(invariant_broken(
                    EntityId::Vertex(vertex),
                    "a turn's vertex has no unrequested edge though two of three are named",
                ));
            };
            let turn = match turns.iter().find(|t| t.vertex == vertex) {
                Some(decided) => decided.clone(),
                None => turn_at(body, vertex, [l1, l2], *third, radius, band, kind)?,
            };
            Ok(Some(match turn.run_out {
                TurnRunOut::Mitre(_) => BandEnd::Mitre(Box::new(turn)),
                TurnRunOut::Overrun(_) => BandEnd::Overrun(Box::new(turn)),
            }))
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
/// plane–plane and `E` is square to the odd edge ([`cap_transverse`]'s
/// circle), and returns `E`. The chamfer of the odd edge with one other
/// is admitted, and refused, by the same reading.
///
/// # Errors
///
/// [`BlendError::UnsupportedChain`] on the corner's link that is not
/// between two planes, the open-chain door's own refusal of it
/// ([`super::admit::open_link`]); [`BlendError::ObliqueMixedCorner`]
/// where `E` leans off square to the odd edge; [`BlendError::Escalated`]
/// on an in-band tilt.
fn mixed_corner_square<T: Decide + Bounds>(
    vertex: VertexKey,
    odd: &Link<T, ArmRecord<T>>,
    links: &[Link<T, ArmRecord<T>>],
    faces: &[FaceKey],
    normals: [Vec3<T>; 3],
    radius: T,
    band: Band,
) -> Result<FaceKey, BlendError> {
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
    let Some(slot) = faces
        .iter()
        .position(|f| *f != odd.face_a && *f != odd.face_b)
    else {
        return Err(invariant_broken(
            EntityId::Vertex(vertex),
            "a mixed corner's three faces include none the odd edge does not lie in",
        ));
    };
    let TrimCurve::Line(spine) = &odd.blend.trim_a.curve else {
        return Err(invariant_broken(
            EntityId::Edge(odd.edge),
            "a plane–plane link's trimline is not a line",
        ));
    };
    match cap_transverse(
        vertex,
        normals[slot],
        spine.dir.get(),
        radius,
        odd.arm_len,
        band,
    )? {
        EndSection::Circle => Ok(faces[slot]),
        _ => Err(BlendError::ObliqueMixedCorner {
            vertex,
            odd: odd.edge,
        }),
    }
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
    let mut named = links.iter().filter(|l| requested.contains(&l.edge));
    match (named.next(), named.next(), named.next()) {
        (Some(_), None, None) => true,
        (Some(a), Some(b), None) => a.edge != odd && b.edge != odd,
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
fn cut_off_section<T: Decide + Bounds>(
    vertex: VertexKey,
    link: &Link<T, ArmRecord<T>>,
    normal: Vec3<T>,
    radius: T,
    kind: BlendKind,
    band: Band,
) -> Result<EndSection<T>, BlendError> {
    match kind {
        BlendKind::Chamfer => Ok(EndSection::Chord),
        BlendKind::Fillet => {
            let BandRecord::Cylinder { frame, .. } = *link.band() else {
                return Err(invariant_broken(
                    EntityId::Edge(link.edge),
                    "a plane–plane fillet link's band is not a cylinder",
                ));
            };
            let axis = frame.axis();
            cap_transverse(vertex, normal, axis, radius, link.arm_len, band)
        }
    }
}

/// **What a junction of an open chain is**, read once for every reader:
/// the open-chain door (`admit::Joint::admit`) refuses each non-joint
/// arm by name, and predicate 2 groups exactly the [`JointVerdict::Joint`]
/// junctions into one feature — so the two cannot disagree on which
/// junctions are joints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum JointVerdict {
    /// Both links plane–plane, on the same two support faces, at a
    /// valence-2 vertex: one band the vertex only splits.
    Joint,
    /// A link's supports are not two planes.
    NotPlanar,
    /// The links lie on different support faces.
    OtherFaces,
    /// The vertex carries edges other than the two links.
    Valence,
    /// The vertex's edge orbit does not walk.
    OrbitBroken,
}

/// Judge the junction at `vertex` between `arriving` and `leaving`.
pub(super) fn joint_verdict<T: Decide, B>(
    body: &Body<T>,
    vertex: VertexKey,
    arriving: &Link<T, B>,
    leaving: &Link<T, B>,
) -> JointVerdict {
    if !(arriving.arm.is_plane_plane() && leaving.arm.is_plane_plane()) {
        return JointVerdict::NotPlanar;
    }
    let mut pa = [arriving.face_a, arriving.face_b];
    let mut pb = [leaving.face_a, leaving.face_b];
    pa.sort_unstable();
    pb.sort_unstable();
    if pa != pb {
        return JointVerdict::OtherFaces;
    }
    // Two edges between the same two faces close a manifold vertex's
    // fan, so the valence is two; checked, not inherited.
    match fan_at(body.edges_of_vertex(vertex)) {
        None => JointVerdict::OrbitBroken,
        Some(es) if es.len() != 2 => JointVerdict::Valence,
        Some(_) => JointVerdict::Joint,
    }
}

/// Predicate 2's sweep: for each support face, every pair of its
/// boundary edges, with the blended ones carrying their setbacks.
///
/// **A joined run is one feature.** Consecutive links of one chain on
/// the same two support faces (a joint, `admit::Joint`) are one band
/// whose setback on each support is ONE trimline, so two links of one
/// run are never a pair, and the run's adjacency is the run's: an edge
/// touching either end of the run is its neighbour, as a plain edge's
/// neighbours are. What a joint itself needs is metered instead: its
/// foot on each support must lie beyond the trimline of the edge that
/// meets the run at each end — the corner's own foot is on that
/// trimline, so a joint short of it would put the band's foot inside
/// the corner patch.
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
    let mut chain_of: Vec<(EdgeKey, usize)> = Vec::new();
    let mut faces: Vec<FaceKey> = Vec::new();
    for (ci, chain) in chains.iter().enumerate() {
        for l in chain.links() {
            setback.push((l.edge, l.face_a, l.blend.trim_a.setback));
            setback.push((l.edge, l.face_b, l.blend.trim_b.setback));
            chain_of.push((l.edge, ci));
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
    // The joined runs: each requested edge's run id, a junction of an
    // open chain whose two links share both support faces joining the
    // leaving link's run to the arriving one's.
    let mut run_of: Vec<(EdgeKey, usize)> = Vec::new();
    // Per joint: (vertex, the arriving link) — what its feet are read
    // off.
    let mut joints: Vec<(VertexKey, &Link<T, ArmRecord<T>>)> = Vec::new();
    for chain in chains {
        let ring: Vec<&Link<T, ArmRecord<T>>> = chain.links().collect();
        let mut ids: Vec<usize> = (0..ring.len()).map(|i| run_of.len() + i).collect();
        // Joints are an OPEN chain's: a closed rim is carved by the rim
        // phases, whose arcs this screen meters edge by edge.
        let open = matches!(chain.closure, ChainClosure::Open { .. });
        for j in chain.junctions.iter().filter(|_| open) {
            let (a, b) = (ring[j.arriving], ring[j.leaving]);
            if joint_verdict(body, j.vertex, a, b) == JointVerdict::Joint {
                let (from, to) = (ids[j.leaving], ids[j.arriving]);
                for id in &mut ids {
                    if *id == from {
                        *id = to;
                    }
                }
                joints.push((j.vertex, a));
            }
        }
        for (i, l) in ring.iter().enumerate() {
            run_of.push((l.edge, ids[i]));
        }
    }
    // Links of one chain whose bands cannot meet: those joined along the
    // chain (either way round on a closed one) by links turning less
    // than a half turn in all. Each link's band lies within its own window (the
    // slab between a straight link's end normals, the wedge of an arc's),
    // and the windows of two links joined by such a run lie on either side
    // of it, so the pair is not a question; their sampled gap against
    // both setbacks would refuse two arcs flanking a short flat whatever
    // the flat's own length. A turning read near the half turn screens.
    let apart = chain_apart(body, chains)?;
    let run =
        |e: EdgeKey| -> Option<usize> { run_of.iter().find(|(ee, _)| *ee == e).map(|(_, r)| *r) };
    let members = |e: EdgeKey| -> Vec<EdgeKey> {
        match run(e) {
            Some(r) => run_of
                .iter()
                .filter(|(_, rr)| *rr == r)
                .map(|(ee, _)| *ee)
                .collect(),
            None => vec![e],
        }
    };
    let touches = |a: EdgeKey, b: EdgeKey| -> Result<bool, BlendError> {
        touches_any(body, &members(a), &members(b))
    };
    for face in faces {
        let fa = body.face(face).ok_or_else(|| {
            unresolved(
                EntityId::Face(face),
                "a support face, for its boundary pairs",
            )
        })?;
        let mut boundary: Vec<ScreenedEdge<T>> = Vec::new();
        for (lp, _, _) in fa.loops() {
            boundary.extend(screened_loop(body, lp)?);
        }
        let rings: Vec<topo::LoopKey> = fa
            .loops()
            .filter(|(_, _, role)| !role.is_outer())
            .map(|(lk, _, _)| lk)
            .collect();
        let decided = strip_decided(body, chains, face, &rings, band)?;
        for i in 0..boundary.len() {
            for j in (i + 1)..boundary.len() {
                let (ei, pi) = (&boundary[i].0, &boundary[i].2);
                let (ej, pj) = (&boundary[j].0, &boundary[j].2);
                // Adjacent boundary features TOUCH (gap 0 at the shared
                // vertex) — their setbacks are judged by the corner
                // and G1 predicates, not by this one, so the pair is
                // skipped exactly when the features share a vertex. Two
                // links of one joined run are one feature, and skipped.
                if run(*ei).is_some() && run(*ei) == run(*ej) {
                    continue;
                }
                if touches(*ei, *ej)? {
                    continue;
                }
                if decided.contains(&(*ei, *ej)) || decided.contains(&(*ej, *ei)) {
                    continue;
                }
                if apart.contains(&(*ei, *ej)) || apart.contains(&(*ej, *ei)) {
                    continue;
                }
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
                let cross_chain = match (chain_ix(*ei), chain_ix(*ej)) {
                    (Some(a), Some(b)) => a != b,
                    _ => false,
                };
                face_clearance(
                    face,
                    gap,
                    look(*ei, face),
                    look(*ej, face),
                    cross_chain,
                    band,
                )?;
            }
        }
        // Each joint on this face: its foot against the trimline of
        // every boundary edge that meets its run at an end.
        for (v, link) in &joints {
            let Some(trim) = link.trim_record(face) else {
                continue;
            };
            // A joint is plane–plane by its verdict, and
            // `arms::plane_plane_blend` records its trimlines as lines.
            let Some(line) = trim.curve.as_line() else {
                return Err(BlendError::SurgeryInvariant {
                    at: EntityId::Edge(link.edge),
                    detail: "a plane–plane joint's trimline is not a line",
                });
            };
            let p = body
                .get_vertex(*v)
                .and_then(|x| body.get_point(x.point))
                .ok_or_else(|| unresolved(EntityId::Vertex(*v), "a joint's stored point"))?;
            let foot = line.foot(*p);
            let run_edges = members(link.edge);
            for (e, carrier, _) in &boundary {
                if run_edges.contains(e) || !touches_any(body, &run_edges, &[*e])? {
                    continue;
                }
                // The run ends at a corner on this PLANE support, so the
                // end edge is straight unless the corner's third support
                // is curved — which no corner carves, and which refuses
                // here as that rather than being sampled.
                let Some(geom::Line { origin: o, dir: d }) = carrier.as_line() else {
                    return Err(unbuilt_geometry(
                        EntityId::Edge(*e),
                        CORNER_SUPPORT_NOT_PLANAR,
                    ));
                };
                let gap = geom::Line { origin: o, dir: d }.distance(foot);
                face_clearance(face, gap, T::zero(), look(*e, face), false, band)?;
            }
        }
    }
    Ok(())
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
            let (c, t0, t1) = carrier_of(body, l.edge)?;
            turning.push(match c {
                Curve3::Line(_) => T::zero(),
                Curve3::Circle(_) => (t1 - t0).abs(),
                _ => T::pi(),
            });
        }
        // Walk order along the chain, so links `i` and `i + 1` meet.
        let half = T::pi();
        let below = |sum: T| (sum - half).hi() < 0.0;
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
                    apart.push((links[i].edge, links[j].edge));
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
            let chain_edges: Vec<EdgeKey> = links.iter().map(|l| l.edge).collect();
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
                        apart.extend(others.iter().map(|&e| (links[i].edge, e)));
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
fn strip_decided<T: Decide + Bounds>(
    body: &Body<T>,
    chains: &[Chain<T, ArmRecord<T>>],
    face: FaceKey,
    rings: &[topo::LoopKey],
    band: Band,
) -> Result<Vec<(EdgeKey, EdgeKey)>, BlendError> {
    let requested: Vec<EdgeKey> = chains
        .iter()
        .flat_map(|c| c.links().map(|l| l.edge))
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
        for v in [l.start, l.end] {
            let fan = body
                .edges_of_vertex(v)
                .ok_or_else(|| unwalked(EntityId::Vertex(v), "a requested edge's end"))?;
            alone &= fan.iter().all(|e| *e == l.edge || !requested.contains(e));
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
                decided.extend(edges.iter().map(|&e| (e, l.edge)));
            }
        }
    }
    Ok(decided)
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
/// every scalar, refuses every `Empty` loop and `NullScaffold` curve.
/// They stand for direct [`run_battery`] callers, which read a raw body.
fn screened_loop<T: Decide>(
    body: &Body<T>,
    lp: topo::LoopKey,
) -> Result<Vec<ScreenedEdge<T>>, BlendError> {
    let l = body
        .get_loop(lp)
        .ok_or_else(|| unresolved(EntityId::Loop(lp), "a support face's loop"))?;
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

/// Whether any edge of `xs` shares an end vertex with any edge of
/// `ys`. An edge whose ends do not resolve refuses rather than reading
/// as "apart": apart is what puts a pair INTO the screen, but it is
/// also what keeps a joint's neighbour OUT of the joint's meter.
fn touches_any<T: Decide>(
    body: &Body<T>,
    xs: &[EdgeKey],
    ys: &[EdgeKey],
) -> Result<bool, BlendError> {
    let ends = |e: EdgeKey| -> Result<[VertexKey; 2], BlendError> {
        body.edge_vertices(e)
            .map(|(s, t)| [s, t])
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a boundary edge's ends"))
    };
    for x in xs {
        let ex = ends(*x)?;
        for y in ys {
            if ends(*y)?.iter().any(|v| ex.contains(v)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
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
        assert!(matches!(
            turn_verdict(v, z, [z, 0.0], band),
            Ok(TurnVerdict::Mitre(_))
        ));
        assert_eq!(
            turn_verdict(v, d, [d, 1.0], band).unwrap(),
            TurnVerdict::Overrun { far: 0 }
        );
        assert_eq!(
            turn_verdict(v, -d, [1.0, d], band).unwrap(),
            TurnVerdict::Overrun { far: 1 }
        );
        for (gap, chords, decision) in [
            (5e-9, [d, d], BlendDecision::TurnFeetGap),
            (d, [5e-9, d], BlendDecision::TurnOverrunChord),
            (z, [d, z], BlendDecision::TurnFeet),
            (z, [z, d], BlendDecision::TurnFeet),
            (-d, [d, z], BlendDecision::TurnFeet),
        ] {
            match turn_verdict(v, gap, chords, band) {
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
    use crate::test_support::{corners, finished, revolved_about_y, rim_arcs_at};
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
        let body = finished(
            "body",
            revolved_about_y(
                corners(&[(0.1, 0.0), (1.0, 0.0), (0.2, 0.8 * t30), (0.1, 0.8 * t30)]),
                crate::Revolution::Full,
                tol,
            ),
            tol,
        );
        let edges = rim_arcs_at(&body, 1.0, 0.0);
        assert!(!edges.is_empty(), "the base rim");
        for (r, swallowed) in [(0.3, true), (0.5, false)] {
            for &edge in &edges {
                let Resolved::Link(link) = resolve_link(&body, edge, r, band, BlendKind::Fillet)
                    .unwrap_or_else(|e| panic!("r = {r}: the link resolves, got {e:?}"))
                else {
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
                let (major_radius, minor_radius) = (spine.get(), tube.get());
                let surface = Surface::Torus {
                    frame: carrier_frame,
                    major_radius,
                    minor_radius,
                };
                let circle = |t: &TrimRecord<f64>| match t.curve {
                    TrimCurve::Circle { frame, radius } => geom::Circle::new(frame, radius.get()),
                    TrimCurve::Line(_) => panic!("r = {r}: a coaxial trimline is a circle"),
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
                let sheet = Meridian {
                    axis: rim.frame().axis_line(),
                    rim: p,
                };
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
                let s = (ball - sheet.axis.origin).dot(radial);
                assert!(
                    s < 0.0,
                    "r = {r}: the premise, a centre past the axis (s = {s})"
                );
                assert!(
                    (major_radius + s).abs() < 1e-12,
                    "r = {r}: the spine at |s|"
                );
                // The signed form's surface, chart for chart.
                let signed = Surface::Torus {
                    frame: geom::Frame::new(center, axis, radial),
                    major_radius: s,
                    minor_radius,
                };
                for (i, j) in (0..6).flat_map(|i| (0..6).map(move |j| (i, j))) {
                    let (u, v) = (f64::from(i) * 1.1, f64::from(j) * 1.1);
                    let gap =
                        (surface.eval(u, core::f64::consts::PI - v) - signed.eval(u, v)).norm();
                    assert!(
                        gap < 1e-12,
                        "r = {r}: the chart at ({u}, {v}) moved by {gap}"
                    );
                }
                // Each trimline, the signed circle's parametrisation at a
                // positive radius.
                for trim in [&link.blend.trim_a, &link.blend.trim_b] {
                    let c = circle(trim);
                    let trim = Curve3::Circle(c);
                    assert!(
                        c.radius() > 0.0,
                        "r = {r}: a trimline's radius, {}",
                        c.radius()
                    );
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
                        Curve3::circle(c.frame().origin(), axis, rho, radial)
                    } else {
                        Curve3::circle(c.frame().origin(), axis, -rho, -radial)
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
                        spine_regularity(link.band().spine(), tube, band),
                        Err(BlendError::SpineIrregular { .. })
                    ),
                    swallowed,
                    "r = {r}: predicate 3 refuses exactly the swallowed spine (|s| = {major_radius})"
                );
            }
        }
    }
}
