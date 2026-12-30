//! **The kernel query seat** (VERB-SEAT-DESIGN §1, `crates/verbs/README.md`) — the
//! geometric half of the selection vocabulary as pure functions of a
//! [`Body`], at the layer whose types they serve.
//!
//! The document layer's `select_where` speaks stable names and
//! delegates its per-entity geometric tests HERE; a caller holding a
//! body and arena keys — a kernel-direct consumer, a demo, a test —
//! asks the same questions through the same one implementation. Names
//! at the document door, keys at the body door, one predicate under
//! both (the layering precedent: defined lowest,
//! re-exported upward).
//!
//! # The load-bearing split: EXACT, KEPT, DECIDED
//!
//! - **EXACT** — [`edge_carrier_matches`], [`face_surface_matches`],
//!   [`edge_adjacent_matches`] (and the kind reads under them) read a
//!   carrier's enum TAG. Post-#256 (always-promote; "exact analytic
//!   geometry has exactly one native representation") the tag IS the
//!   semantic kind. These predicates are total, deterministic,
//!   trivially equivariant (kinds are motion-invariant) and
//!   scalar-independent. They go through NO funnel and carry NO
//!   margin, deliberately: minting a fake margin for a tag match would
//!   be dimension-laundering in the other direction. A null carrier,
//!   a stale key or an unreadable adjacency is an honest NO — which is
//!   what makes a purely-exact filter total over a caller's keys; a
//!   link a resolved record holds that does not resolve (an edge's
//!   curve, a face's surface) panics, as every link does (D2 row 4).
//!
//!   **[`rim_of`] is a fourth EXACT door and it does NOT answer NO.**
//!   It reads stored data the same way the three predicates do — the
//!   seed carrier's tag, then side surface KEYS and shared vertex
//!   KEYS, never a carrier's values — with no funnel, no margin and
//!   nothing decided. What it does differently is its answer
//!   shape: a predicate returns a `bool`, so "the key dangles" and
//!   "the kind is wrong" can both honestly be NO; a door that returns
//!   a SET has no such spelling, because an empty set and a partial
//!   set are both answers a caller would act on. So it refuses typed
//!   ([`RimError`]) at every point a predicate would answer NO, and
//!   the totality is in the refusals rather than in the `false`.
//! - **KEPT** — [`edge_turn`] reads what the kernel decided when it
//!   accepted the body, so it takes a finished body
//!   ([`crate::FinishedBody`]). It decides nothing and has no margin, and
//!   it refuses ([`TurnUnread`]) where the body keeps no answer: silence
//!   either way would be a claim about the edge.
//! - **The decided position predicate is the document layer's.** A
//!   selector measuring an entity against a pose decides through
//!   `editor-core`'s pose module, because the pose value is a value
//!   that layer owns. The entity → point convention it reads is
//!   [`crate::readback`]'s: a vertex's stored position
//!   ([`readback::vertex_point`](crate::readback::vertex_point)), an
//!   edge's certified carrier frame origin
//!   ([`readback::edge_pose`](crate::readback::edge_pose)), a face's
//!   carrier frame origin
//!   ([`readback::face_pose`](crate::readback::face_pose)).
//!
//!   **This module names one decision that is not a selector site.**
//!   A pose direction is decided by [`UnitVec3::new`](geom_core::UnitVec3::new) under
//!   `PoseQueryRead::UnitNorm` (no `sel_` prefix): it decides that a
//!   direction has a finite, nonzero length before normalizing it, a
//!   constructor refusing a value the type cannot hold, not a margin a
//!   candidate is judged by. The body is `geom-core`'s
//!   ([`geom_core::decide_unit_direction`]); the name is this seat's,
//!   and the evaluation layer passes it.
//!
//! Stable names themselves never appear below the G1 line, which is
//! the point.

use geom::Curve3;
use geom_brep::SurfaceKey;
use geom_core::Real;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};

/// The kinds, re-exported where their sets and predicates live.
///
/// [`CurveKind`] and [`SurfaceKind`] are `geom`'s, beside the enums
/// they mirror ([`Curve3::kind`], [`geom::Surface::kind`]), and every
/// crate above reuses them. What this seat owns is the SETS over them
/// ([`SetOf`]) and the EXACT predicates that read them.
pub use geom::{CurveKind, SurfaceKind};

/// Which way an edge turns, which [`edge_turn`] reads.
pub use crate::EdgeTurn;

/// How a face leans against a pull direction, measured and not decided.
pub use crate::lean::{Bracket, FaceLean, LeanRun, LeanUnread, face_lean};
geom_core::decisions! {
    /// What a query of a placed body reads of its datum.
    pub enum PoseQueryRead {
        /// A datum's direction has a length.
        ///
        /// A datum direction's length decision — the name this
        /// crate passes to
        /// [`UnitVec3::new`](geom_core::UnitVec3::new) when a
        /// datum's normal or axis direction is decided, because a
        /// datum is a value this layer owns. Its comparand is a
        /// genuine length (the vector's norm), so it goes through
        /// the plain [`Margin::norm3`](geom_core::Margin::norm3)
        /// door and owes NO `docs/predicate-dimension-audit.md`
        /// row.
        UnitNorm,
    }
}

/// **A small closed enum a [`SetOf`] can hold.**
pub trait Listed: Copy + 'static {
    /// Every member, in declaration order.
    const ALL: &'static [Self];

    /// This one's place in [`Self::ALL`].
    fn place(self) -> usize;
}

/// **A set of a small enum's members**: a predicate's comparand, so "a
/// line or an arc" is one predicate rather than a union of two
/// selections.
///
/// A bitset, not a `Vec`: the enum is closed and tiny, so the value is
/// `Copy`, `Ord` and canonical (no ordering or duplicate freedom to
/// disagree about between two equal sets).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SetOf<E>(u16, core::marker::PhantomData<E>);

/// A set of [`CurveKind`]s.
pub type CurveKindSet = SetOf<CurveKind>;

/// A set of [`SurfaceKind`]s: the comparand of [`face_surface_matches`]
/// and of each side of [`edge_adjacent_matches`].
pub type SurfaceKindSet = SetOf<SurfaceKind>;

/// A set of [`EdgeTurn`]s, so "the sharp edges" are one question:
/// convex or concave.
pub type EdgeTurnSet = SetOf<EdgeTurn>;

impl<E: Listed> SetOf<E> {
    /// The set of exactly these. An empty set holds nothing, and whoever
    /// asks by one says what that means: the kind predicates match
    /// nothing, and a query for edges that turn no way refuses.
    #[must_use]
    pub fn of(members: impl IntoIterator<Item = E>) -> Self {
        let bits = members.into_iter().fold(0, |set, e| set | Self::bit(e));
        Self(bits, core::marker::PhantomData)
    }

    /// The singleton set — the common case.
    #[must_use]
    pub fn just(member: E) -> Self {
        Self::of([member])
    }

    /// Whether `member` is in it.
    #[must_use]
    pub fn contains(self, member: E) -> bool {
        self.0 & Self::bit(member) != 0
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The members, in [`Listed::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = E> {
        E::ALL.iter().copied().filter(move |e| self.contains(*e))
    }

    /// A member's bit: its place in [`Listed::ALL`].
    fn bit(member: E) -> u16 {
        const { assert!(E::ALL.len() <= u16::BITS as usize) };
        1 << member.place()
    }
}

impl<E: Listed> Default for SetOf<E> {
    fn default() -> Self {
        Self::of([])
    }
}

impl<E: Listed + core::fmt::Debug> core::fmt::Debug for SetOf<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl Listed for CurveKind {
    const ALL: &'static [Self] = &Self::ALL;

    fn place(self) -> usize {
        self as usize
    }
}

impl Listed for SurfaceKind {
    const ALL: &'static [Self] = &Self::ALL;

    fn place(self) -> usize {
        self as usize
    }
}

impl Listed for EdgeTurn {
    const ALL: &'static [Self] = &Self::ALL;

    fn place(self) -> usize {
        self as usize
    }
}

// ---------------------------------------------------------------
// Materializers.
// ---------------------------------------------------------------

/// Every edge key of a body, in slot-index order (deterministic per
/// D9 — see [`Body::edges`]). "All of them", as one door: the
/// whole-body selection a caller hands to a key-taking verb.
#[must_use]
pub fn all_edges<T: Real>(body: &Body<T>) -> Vec<EdgeKey> {
    body.edges().map(|(k, _)| k).collect()
}

/// Every face key of a body, in slot-index order (deterministic per
/// D9) — [`all_edges`]'s face-side sibling.
#[must_use]
pub fn all_faces<T: Real>(body: &Body<T>) -> Vec<FaceKey> {
    body.faces().map(|(k, _)| k).collect()
}

// ---------------------------------------------------------------
// The EXACT predicates: total tag reads, no funnel, no margin.
// ---------------------------------------------------------------

/// The certified carrier kind of an edge, or `None` for a dangling key
/// or an uncertified (null-scaffold) carrier — for the EXACT
/// predicates, "no carrier" is an honest no, not a refusal.
///
/// The flattening of the typed readback door
/// [`crate::readback::edge_carrier_kind`], which is the one reading of
/// an edge's carrier tag: the walk runs once, there, and what is
/// dropped here is only WHICH of its two refusals came back.
#[must_use]
pub fn edge_carrier_kind<T: Real>(body: &Body<T>, e: EdgeKey) -> Option<CurveKind> {
    crate::readback::edge_carrier_kind(body, e).ok()
}

/// The surface kind of a face, or `None` for a dangling key or an
/// unreadable surface reference: the flattening of the typed readback
/// door [`crate::readback::face_carrier_kind`], which is the one
/// reading of a face's carrier tag.
#[must_use]
pub fn face_surface_kind<T: Real>(body: &Body<T>, f: FaceKey) -> Option<SurfaceKind> {
    crate::readback::face_carrier_kind(body, f).ok()
}

/// EXACT: whether the edge's certified carrier kind is a member of
/// `kinds`. Total — a missing edge or carrier is an honest NO.
#[must_use]
pub fn edge_carrier_matches<T: Real>(body: &Body<T>, e: EdgeKey, kinds: CurveKindSet) -> bool {
    edge_carrier_kind(body, e).is_some_and(|k| kinds.contains(k))
}

/// EXACT: whether the face's surface kind is a member of `kinds`.
/// Total — a missing face or surface is an honest NO.
#[must_use]
pub fn face_surface_matches<T: Real>(body: &Body<T>, f: FaceKey, kinds: SurfaceKindSet) -> bool {
    face_surface_kind(body, f).is_some_and(|k| kinds.contains(k))
}

/// EXACT: whether the two faces across an edge have kinds drawn one
/// from each set — UNORDERED, so `(Plane, Sphere)` matches a rim
/// whichever half-edge carries which. The unordered reading is what
/// makes the predicate equivariant under a reflection that swaps the
/// sides. Total — a side whose face kind cannot be read is an honest
/// NO.
#[must_use]
pub fn edge_adjacent_matches<T: Real>(
    body: &Body<T>,
    e: EdgeKey,
    a: SurfaceKindSet,
    b: SurfaceKindSet,
) -> bool {
    let Ok(sides) = crate::readback::edge_sides(body, e) else {
        return false;
    };
    match (
        face_surface_kind(body, sides.plus.face),
        face_surface_kind(body, sides.minus.face),
    ) {
        (Some(p), Some(m)) => (a.contains(p) && b.contains(m)) || (a.contains(m) && b.contains(p)),
        (None, _) | (_, None) => false,
    }
}

// ---------------------------------------------------------------
// The KEPT reading: what the kernel decided when it accepted the body.
// ---------------------------------------------------------------

/// Why [`edge_turn`] could not say which way an edge turns.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnUnread {
    /// The edge does not resolve in this body.
    Stale,
    /// The body was finished with no class for the edge
    /// ([`crate::Tier3Facts::class`]).
    Unclassed,
    /// The body was accepted with the edge's turn undecided
    /// ([`crate::EdgeClass::Open`], [`crate::EdgeClass::Folded`]).
    Undecided,
    /// The body does not finish at the scalar asked, so it holds no
    /// class: a box scalar's leaf ([`crate::AtRestPolicy::Leaf`]) whose
    /// taker refused it.
    NotFinished(Box<crate::NotFinished>),
}

impl core::fmt::Display for TurnUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Stale => f.write_str("the edge does not resolve in this body"),
            Self::Unclassed => f.write_str(
                "the body was accepted without a reading of how the two faces meet along the \
                 whole edge",
            ),
            Self::Undecided => f.write_str(
                "the two faces part at the edge, but whether they turn there is undecided at this \
                 tolerance: they run on so nearly flat, or lie one over the other",
            ),
            Self::NotFinished(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for TurnUnread {}

/// **Which way `e` turns**, as the finished body keeps it: no geometry is
/// read and nothing is decided here, so there is no margin and no funnel.
///
/// # Errors
///
/// [`TurnUnread::Stale`], [`TurnUnread::Unclassed`] and
/// [`TurnUnread::Undecided`]. An edge with no class, or whose class does
/// not tell, is never read as one that does not turn.
pub fn edge_turn<F: crate::FinishedBody>(body: &F, e: EdgeKey) -> Result<EdgeTurn, TurnUnread> {
    if body.edge(e).is_none() {
        return Err(TurnUnread::Stale);
    }
    let class = body.edge_class(e).ok_or(TurnUnread::Unclassed)?;
    class.turn().ok_or(TurnUnread::Undecided)
}

// ---------------------------------------------------------------
// The funnel name a pose direction is decided under: its
// constructor is `geom_core::UnitVec3::new` under this module's name.
// ---------------------------------------------------------------

// ---------------------------------------------------------------
// The rim door: the whole closed rim one arc belongs to. EXACT —
// surface keys and vertex keys, read off the topology; no carrier is
// compared, no funnel, no margin, no sampled geometry.
// ---------------------------------------------------------------

/// Why [`rim_of`] could not name a rim — a closed enum (D4 ¶3): every
/// arm is a fact about the seed or about the body, and none of them is
/// a lane that hands back part of a rim.
#[derive(Debug, Clone, PartialEq)]
pub enum RimError {
    /// The seed's certified carrier is not a circle, so it names no
    /// rim. `kind` is the carrier's kind, or `None` where the edge
    /// carries no certified carrier at all (a null scaffold) — the two
    /// are different facts and the payload says which.
    NotAnArc {
        /// The seed.
        edge: EdgeKey,
        /// The seed's carrier kind, `None` when it has no certified
        /// carrier.
        kind: Option<CurveKind>,
    },
    /// The seed's two sides lie on ONE surface: a chart-seam meridian,
    /// not a rim edge. A rim's two sides are two surfaces, so no seam
    /// meridian can ever be a rim's arc — which is the exclusion every
    /// hand-rolled radius scan had to remember.
    CoSurface {
        /// The seed.
        edge: EdgeKey,
        /// The one surface both its sides rest on.
        surface: SurfaceKey,
    },
    /// **The edges between the seed's two surfaces do not close into
    /// one chain through the seed**: at vertex `at` the chain dangles
    /// (a partial revolve's open rim is the honest instance) or
    /// branches. A partial set is never returned.
    NotOneRim {
        /// The chain as walked from the seed up to `at`, in walk order.
        walked: Vec<EdgeKey>,
        /// The vertex the walk stopped at.
        at: VertexKey,
        /// Whether the chain dangles or branches there.
        how: RimBreak,
    },
    /// The seed edge the caller passed does not resolve in this body.
    /// Every key the walk reads on from it is a record's, and resolves
    /// (D2 row 4).
    Stale(EdgeKey),
}

/// How a rim's chain fails to close at the vertex
/// [`RimError::NotOneRim`] names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RimBreak {
    /// One end of an edge between the seed's two surfaces is at the
    /// vertex — the end the walk arrived on: the chain ends there.
    Dangles,
    /// Three or more ends of edges between the seed's two surfaces are
    /// at the vertex (a closed edge's two ends both count), so it is no
    /// single chain.
    Branches,
}

impl core::fmt::Display for RimError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAnArc { edge, kind } => {
                // The kind is NAMED, not `Debug`-rendered: a payload
                // reaching a message through `Debug` is what the prose
                // census hunts, and words read better in a refusal.
                let carries = match kind {
                    None => "no certified carrier".to_owned(),
                    Some(kind) => {
                        crate::validate::with_article(&format!("{} curve", kind.adjective()))
                    }
                };
                write!(
                    f,
                    "edge {edge} carries {carries}, and a rim is named by an \
                     arc of a circle"
                )
            }
            Self::CoSurface { edge, surface } => write!(
                f,
                "edge {edge} has surface {surface} on both sides: a chart-seam \
                 meridian, and a rim's two sides are two surfaces"
            ),
            Self::NotOneRim {
                how: RimBreak::Dangles,
                ..
            } => f.write_str(
                "this edge names no closed rim: the edges between its two \
                 surfaces stop at a vertex where none continues them. Select \
                 the edges one by one instead",
            ),
            Self::NotOneRim {
                how: RimBreak::Branches,
                ..
            } => f.write_str(
                "this edge names no single rim: the edges between its two \
                 surfaces end at one vertex more than twice. Select the edges \
                 one by one instead",
            ),
            Self::Stale(edge) => write!(
                f,
                "{} does not resolve in this body — the handle is stale, or it \
                 belongs to another body's lineage",
                EntityId::Edge(*edge)
            ),
        }
    }
}

impl std::error::Error for RimError {}

/// The two side surfaces of `e`, a live edge the walk reached,
/// `he_plus` first.
fn side_surfaces<T: Real>(body: &Body<T>, e: EdgeKey) -> (SurfaceKey, SurfaceKey) {
    crate::readback::edge_sides_of(body, e, crate::live::proven(&body.edges, e, EntityId::Edge))
        .surfaces()
}

/// The start and end vertices of `he`, `holder`'s field `field`: its
/// end read as [`Body::half_edge_end`] reads it, each hop a link.
fn half_edge_ends<T: Real>(
    body: &Body<T>,
    he: HalfEdgeKey,
    holder: EntityId,
    field: &'static str,
) -> (VertexKey, VertexKey) {
    use crate::live::linked;
    let h = linked(&body.half_edges, he, EntityId::HalfEdge, holder, field);
    let next = linked(
        &body.half_edges,
        h.next,
        EntityId::HalfEdge,
        EntityId::HalfEdge(he),
        "next",
    );
    (h.start, next.start)
}

/// **The two end vertices of `e`**, a live edge the kernel reached, in
/// `he_plus`-forward order: [`Body::edge_vertices`]' reading, each hop a
/// link. A miss is a kernel bug and panics naming the hop (D2 row 4); a
/// key a caller passed reads [`Body::edge_vertices`], which answers
/// `None`.
#[track_caller]
pub(crate) fn edge_ends<T: Real>(body: &Body<T>, e: EdgeKey) -> (VertexKey, VertexKey) {
    let edge = crate::live::proven(&body.edges, e, EntityId::Edge);
    half_edge_ends(body, edge.he_plus, EntityId::Edge(e), "he_plus")
}

/// The seed's two surfaces as an unordered pair, stored lower key
/// first — the arena order the walk's direction is fixed by.
type SurfacePair = (SurfaceKey, SurfaceKey);

/// Whether `sides` is `pair`, in either order.
fn on_pair(sides: (SurfaceKey, SurfaceKey), pair: SurfacePair) -> bool {
    (sides.0.min(sides.1), sides.0.max(sides.1)) == pair
}

/// **The seed gate: a rim is named by an arc of a circle.** The one
/// carrier read the door makes, and only of the seed — the walk reads
/// no edge's carrier and is kind-agnostic.
///
/// This precondition reflects today's consumers, not the door's
/// shape: the fillet's closed-rim band reads a circle frame. It is
/// expected to be lifted, so the door names any closed chain between
/// two surfaces (an ellipse rim from a tilted plane through a
/// cylinder), when a consumer needs non-circle rims.
fn seed_is_an_arc<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<(), RimError> {
    let view = body.edge(edge).ok_or(RimError::Stale(edge))?;
    match view.certified().map(|c| c.carrier()) {
        Some(Curve3::Circle(..)) => Ok(()),
        Some(other) => Err(RimError::NotAnArc {
            edge,
            kind: Some(other.kind()),
        }),
        None => Err(RimError::NotAnArc { edge, kind: None }),
    }
}

/// **The rim an arc belongs to, whole.**
///
/// A rim is named by any ONE of its arcs. `rim_of` returns the closed
/// chain through `edge`, on shared vertices, of the edges whose two
/// sides lie on `edge`'s two surfaces — surface KEYS, so several faces
/// of one surface across chart seams count as one side. The result is
/// what a fillet verb's `&[EdgeKey]` wants: the rim entire, no more (a
/// co-surface seam meridian is never on the pair, because its two
/// sides are one surface and a rim's are two) and no less (a chain
/// that does not close refuses).
///
/// **Membership is read off the topology; no carrier is compared.** A
/// shared surface key is the producer's recorded decision that those
/// faces lie on one surface. Two circles of one surface pair's
/// intersection can cross (a bitangent plane cuts a torus in two), but
/// at a crossing with all four arcs present the walk meets more than
/// two edge ends and refuses [`RimBreak::Branches`]; a crossing where
/// a third surface has removed two of the four arcs is reached by no
/// public door known to this door. Edges on
/// the same pair in another chain are another rim (a plane through a
/// torus has two) and are not part of this answer.
///
/// **What "closes" means, exactly**: every vertex the walk reaches,
/// the seed's start included, meets exactly two ends of edges on the
/// pair, and the walk returns to the seed. It is not a covering test.
/// Arcs that cover part of the circle twice and another part not at
/// all still chain, and this door answers them as a rim — the instance
/// is issue `rim-door-admits-a-double-cover`, and what refuses such a
/// body is tier 3's conventional specs, not this door.
///
/// **The seed must be a circle arc today.** The walk is kind-agnostic;
/// the precondition ([`RimError::NotAnArc`]) reflects today's
/// consumers, whose closed-rim band reads a circle frame, and is
/// expected to be lifted to any closed chain between two surfaces when
/// a consumer needs non-circle rims.
///
/// **Order.** The answer starts at `edge` and runs the way the
/// half-edges on the pair's lower surface key (arena order) run: each
/// face's loop has its face on one side, so every rim edge's half-edge
/// on that surface winds the rim the same way. So the order is
/// deterministic (D9) and `rim_of(b)` is a rotation of `rim_of(a)` for
/// any two edges `a`, `b` of one rim, whatever winding each arc's
/// carrier was stored with.
///
/// # Errors
///
/// [`RimError::NotAnArc`] when the seed carries no circle,
/// [`RimError::CoSurface`] when its two sides are one surface,
/// [`RimError::NotOneRim`] when the chain through it dangles or
/// branches, [`RimError::Stale`] when the seed does not resolve.
///
/// # Panics
///
/// Where a record the walk reads from the live seed does not resolve,
/// or a vertex orbit on the chain does not close (D2 row 4).
pub fn rim_of<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<Vec<EdgeKey>, RimError> {
    seed_is_an_arc(body, edge)?;
    let sides = crate::readback::edge_sides_of(
        body,
        edge,
        crate::live::proven(&body.edges, edge, EntityId::Edge),
    );
    let (plus, minus) = sides.surfaces();
    if plus == minus {
        return Err(RimError::CoSurface {
            edge,
            surface: plus,
        });
    }
    let pair = (plus.min(minus), plus.max(minus));
    let (lower_side, field) = if plus == pair.0 {
        (sides.plus.half_edge, "he_plus")
    } else {
        (sides.minus.half_edge, "he_minus")
    };
    let (start, mut frontier) = half_edge_ends(body, lower_side, EntityId::Edge(edge), field);
    let mut walked = vec![edge];
    loop {
        let arrived = *walked.last().unwrap_or(&edge);
        let next = continuation(body, pair, frontier, arrived, &walked)?;
        if frontier == start {
            return Ok(walked);
        }
        walked.push(next);
        let (a, b) = edge_ends(body, next);
        frontier = if a == frontier { b } else { a };
    }
}

/// The edge on `pair` that continues the chain at `at` from `arrived`,
/// or the refusal naming `at`: exactly two ends of edges on the pair
/// meet a chain vertex — a closed edge's two at its one vertex — so
/// one end is a dangle and three or more a branch.
fn continuation<T: Real>(
    body: &Body<T>,
    pair: SurfacePair,
    at: VertexKey,
    arrived: EdgeKey,
    walked: &[EdgeKey],
) -> Result<EdgeKey, RimError> {
    let refuse = |how| RimError::NotOneRim {
        walked: walked.to_vec(),
        at,
        how,
    };
    let mut ends = 0usize;
    let mut next = None;
    for k in body.edges_of_vertex_linked(at) {
        if !on_pair(side_surfaces(body, k), pair) {
            continue;
        }
        let (a, b) = edge_ends(body, k);
        ends += usize::from(a == at) + usize::from(b == at);
        if k != arrived || a == b {
            next = Some(k);
        }
    }
    match (ends, next) {
        (2, Some(k)) if k == walked[0] || !walked.contains(&k) => Ok(k),
        (0..=1, _) => Err(refuse(RimBreak::Dangles)),
        _ => Err(refuse(RimBreak::Branches)),
    }
}

/// **Every edge face `f` and face `g` share**, each once, in the order
/// `f`'s boundary walks them (outer loop, then rings) — the edges a
/// caller holding two faces means by "the rim between them": an
/// extrusion's cap and one of its walls, a section face and the wall
/// it cut. `f == g` answers the seams inside `f`.
///
/// EXACT like [`rim_of`]: it reads half-edge mates and loop owners,
/// never a carrier. It does not decide how many edges the pair SHOULD
/// share — none, one and several are all answers, and which of them
/// contradicts anything is the caller's premise.
///
/// `None` where `f` is not a live face of `body`: a stale key is the
/// caller's to classify, as everywhere on this seat. A dead `g` shares
/// nothing.
///
/// # Panics
///
/// As `FaceView::edges`, which it walks (D2 row 4, structural
/// corruption of the body, not an answer): where a record on the walk
/// from a live `f` does not resolve — a loop, a half-edge, a dangling
/// mate, a mate's dead loop — where a loop walk does not close on the
/// half-edges that claim the loop, or where an edge does not claim a
/// half-edge that names it.
#[track_caller]
#[must_use]
pub fn edges_between<T: Real>(body: &Body<T>, f: FaceKey, g: FaceKey) -> Option<Vec<EdgeKey>> {
    let mut found: Vec<EdgeKey> = Vec::new();
    for e in body.face(f)?.edges() {
        if e.across == g && !found.contains(&e.edge) {
            found.push(e.edge);
        }
    }
    Some(found)
}

// The door-only contracts: totality on dangling keys, materializer
// determinism, empty-set and unordered-pair semantics, the unit
// constructor's two refusals, and the decided door's band partition.
// The delegation's agreement with the document layer is pinned
// upstairs (`editor-core`'s selector suites drive the same arms
// through `select_where`). Boundary rows adapted from a review probe.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Point3, Tol, UnitVec3, UnitVec3Error, Vec3};

    use super::*;
    use crate::fixtures::{plane_surface, raw_prism};

    /// A prism fixture with one wall re-surfaced as a PLANE, so the
    /// body carries two surface kinds (a finite NURBS patch on every
    /// other face, read for its kind only) and circle-certified carriers.
    fn mixed() -> Body<f64> {
        let mut p = raw_prism(4, Tol::witness()).body;
        crate::fixtures::describe_pending_as(
            &mut p,
            &crate::fixtures::patch_spanning(Point3::origin(), Point3::new(1.0, 1.0, 1.0)),
        );
        let face = all_faces(&p)[0];
        let plane = p.add_surface(plane_surface(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ));
        p.get_face_mut(face)
            .expect("a face the materializer just listed")
            .surface = plane;
        p
    }

    /// The datum door is the same body, so it answers the same way —
    /// executed rather than argued, because "shares the predicate"
    /// has been wrong before.
    ///
    /// The sentence is pinned too: this is the text a user reads, and
    /// the defect being fixed was that it named zero length for a
    /// direction that is not zero.
    #[test]
    fn the_datum_constructor_refuses_an_underflowed_direction_by_its_own_name() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let refused = UnitVec3::new(Vec3::new(1e-180, 0.0, 0.0), PoseQueryRead::UnitNorm, band)
            .expect_err("a direction with no measurable length is refused");
        assert_eq!(refused, UnitVec3Error::UnderflowedLength);
        let said = refused.to_string();
        assert!(
            said.starts_with("a direction vector's length underflowed to zero"),
            "the refusal says what happened to the LENGTH: {said}"
        );
        assert!(
            said.contains(geom_core::RANGE_RECOURSE),
            "and it names the recourse that works: {said}"
        );
        // The recourse it must NOT name, because it does not work:
        // the direction is fine, and no smaller ε recovers it.
        assert!(
            !said.contains("names no direction"),
            "an underflowed direction is not the no-direction refusal: {said}"
        );
    }

    #[test]
    fn materializers_are_the_arena_fold_and_deterministic() {
        let body = mixed();
        let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        assert_eq!(all_edges(&body), edges, "slot-index order, nothing else");
        assert_eq!(all_faces(&body), faces);
        assert_eq!(all_edges(&body), all_edges(&body), "same body, same answer");
        assert!(!edges.is_empty() && !faces.is_empty(), "not vacuous");
    }

    #[test]
    fn dangling_keys_are_an_honest_no_never_a_panic() {
        let body = mixed();
        let (e, f) = (EdgeKey::default(), FaceKey::default());
        assert_eq!(edge_carrier_kind(&body, e), None);
        assert_eq!(face_surface_kind(&body, f), None);
        assert!(!edge_carrier_matches(
            &body,
            e,
            CurveKindSet::of(CurveKind::ALL)
        ));
        assert!(!face_surface_matches(
            &body,
            f,
            SurfaceKindSet::of(SurfaceKind::ALL)
        ));
        assert!(!edge_adjacent_matches(
            &body,
            e,
            SurfaceKindSet::of(SurfaceKind::ALL),
            SurfaceKindSet::of(SurfaceKind::ALL)
        ));
    }

    /// The rim door's OTHER `NotAnArc` payload: an edge whose curve
    /// entry is null scaffolding carries no kind at all, and the arm
    /// says so rather than guessing one. Rowed here because minting a
    /// null curve is crate-internal; every other refusal is reachable
    /// from outside and rowed there (`topo/tests/rim_of.rs`,
    /// `sweep/tests/rim_of_rows.rs`).
    #[test]
    fn a_seed_with_no_certified_carrier_is_not_an_arc_and_names_no_kind() {
        let mut body = mixed();
        let e = all_edges(&body)[0];
        let null = body.add_null_curve(crate::null::NullEdge {
            below_end: VertexKey::default(),
            above_end: VertexKey::default(),
        });
        body.get_edge_mut(e).expect("an edge just listed").curve = null;
        assert_eq!(
            rim_of(&body, e),
            Err(RimError::NotAnArc {
                edge: e,
                kind: None
            })
        );
    }

    /// [`RimError::NotAnArc`]'s text, both payloads: the kind reads in
    /// the adjective register with its article (`an elliptical` is the
    /// vowel case), and a missing carrier says so.
    #[test]
    fn not_an_arc_names_the_curve_in_words() {
        let edge = all_edges(&mixed())[0];
        let text = |kind| RimError::NotAnArc { edge, kind }.to_string();
        assert_eq!(
            text(Some(CurveKind::Line)),
            format!(
                "edge {edge} carries a straight curve, and a rim is named by an arc of a circle"
            )
        );
        assert_eq!(
            text(Some(CurveKind::Ellipse)),
            format!(
                "edge {edge} carries an elliptical curve, and a rim is named by an arc of a \
                 circle"
            )
        );
        assert_eq!(
            text(None),
            format!(
                "edge {edge} carries no certified carrier, and a rim is named by an arc of a \
                 circle"
            )
        );
    }

    /// **`NotOneRim` reads within the viewer's budget, and names only
    /// what the walk saw** — under 50 words per arm, each arm saying
    /// which of the two causes it is and the recourse.
    #[test]
    fn the_not_one_rim_text_is_short_and_says_which_break() {
        for (how, says) in [
            (RimBreak::Dangles, "stop at a vertex"),
            (RimBreak::Branches, "more than twice"),
        ] {
            let text = RimError::NotOneRim {
                walked: vec![EdgeKey::default()],
                at: VertexKey::default(),
                how,
            }
            .to_string();
            let words = text.split_whitespace().count();
            assert!(words < 50, "{how:?}: {words} words: {text}");
            assert!(text.contains(says), "{how:?} names its own cause: {text}");
            assert!(
                text.contains("one by one"),
                "{how:?} names the recourse: {text}"
            );
        }
    }

    #[test]
    fn an_empty_set_matches_nothing() {
        let body = mixed();
        for e in all_edges(&body) {
            assert!(!edge_carrier_matches(&body, e, CurveKindSet::default()));
            assert!(!edge_adjacent_matches(
                &body,
                e,
                SurfaceKindSet::default(),
                SurfaceKindSet::of(SurfaceKind::ALL)
            ));
        }
        for f in all_faces(&body) {
            assert!(!face_surface_matches(&body, f, SurfaceKindSet::default()));
        }
    }

    #[test]
    fn the_adjacent_pair_is_unordered() {
        let body = mixed();
        let mut mixed_pair_hit = false;
        for e in all_edges(&body) {
            for a in SurfaceKind::ALL {
                for b in SurfaceKind::ALL {
                    let (sa, sb) = (SurfaceKindSet::just(a), SurfaceKindSet::just(b));
                    assert_eq!(
                        edge_adjacent_matches(&body, e, sa, sb),
                        edge_adjacent_matches(&body, e, sb, sa),
                        "swapping the sets cannot change the answer"
                    );
                }
            }
            let (pl, nu) = (
                SurfaceKindSet::just(SurfaceKind::Plane),
                SurfaceKindSet::just(SurfaceKind::Nurbs),
            );
            mixed_pair_hit |= edge_adjacent_matches(&body, e, pl, nu);
        }
        // The re-surfaced wall really produces a mixed pair, so the
        // symmetry loop above is exercised on a TRUE answer with two
        // DIFFERENT sets, not only on false ones.
        assert!(mixed_pair_hit, "the fixture carries a Plane x Nurbs rim");
    }

    /// **A finished brick's edges are convex at the body's seat**, and a key
    /// of no edge of it is stale rather than an edge with no class.
    #[test]
    fn a_finished_brick_turns_convex_at_every_edge() {
        let tol = Tol::witness();
        let brick: crate::Body<f64> =
            crate::test_support_fixtures::brick((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol);
        let brick = crate::finish(crate::Built::of(brick), tol).expect("a brick finishes");
        let turns: Vec<_> = brick.edges().map(|(e, _)| edge_turn(&brick, e)).collect();
        assert_eq!(turns, vec![Ok(EdgeTurn::Convex); 12]);
        assert_eq!(
            edge_turn(&brick, EdgeKey::default()),
            Err(TurnUnread::Stale)
        );
    }

    /// **A set holds what it was given and says so**, each member of each
    /// enum by a place of its own.
    #[test]
    fn a_set_holds_and_prints_its_members() {
        fn each_alone<E: Listed + PartialEq + core::fmt::Debug>() {
            for (k, &member) in E::ALL.iter().enumerate() {
                assert_eq!(member.place(), k, "{member:?}");
                let alone = SetOf::just(member);
                assert_eq!(alone.iter().collect::<Vec<_>>(), [member]);
                assert_eq!(format!("{alone:?}"), format!("{{{member:?}}}"));
            }
            let every = SetOf::of(E::ALL.iter().copied());
            assert_eq!(every.iter().collect::<Vec<_>>(), E::ALL);
            assert!(SetOf::<E>::default().is_empty() && !every.is_empty());
        }
        each_alone::<CurveKind>();
        each_alone::<SurfaceKind>();
        each_alone::<EdgeTurn>();
    }

    /// A prism's cap shares exactly its own edge with each wall and
    /// none with the other cap; the answer is the same edge from either
    /// side, and a wall shares one strut with each neighbour.
    #[test]
    fn edges_between_reads_the_mates_of_the_first_face() {
        let p = raw_prism(4, Tol::witness());
        let face = |he: HalfEdgeKey| p.body.face_of_half_edge(he).unwrap();
        let (top, bottom) = (face(p.ht[0]), face(p.hb[0]));
        let walls: Vec<FaceKey> = p.s0.iter().map(|&he| face(he)).collect();
        assert!(
            edges_between(&p.body, top, bottom).unwrap().is_empty(),
            "caps share nothing"
        );
        for &w in &walls {
            let rim = edges_between(&p.body, top, w).unwrap();
            assert_eq!(rim.len(), 1, "a cap meets a wall along one edge");
            assert!(p.et.contains(&rim[0]), "and it is a top edge");
            assert_eq!(
                edges_between(&p.body, w, top).unwrap(),
                rim,
                "from either side"
            );
        }
        let struts = edges_between(&p.body, walls[0], walls[1]).unwrap();
        assert_eq!(struts.len(), 1, "neighbouring walls share one strut");
        assert!(p.ev.contains(&struts[0]), "and it is a vertical edge");
        assert!(
            edges_between(&p.body, walls[0], walls[2])
                .unwrap()
                .is_empty(),
            "opposite walls share nothing"
        );
        assert_eq!(
            edges_between(&p.body, FaceKey::default(), walls[0]),
            None,
            "a key naming no face is stale, not an answer"
        );
    }
}
