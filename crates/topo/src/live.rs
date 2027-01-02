//! [`Live`] — a half-edge key a lookup has returned — and the lookups
//! that say where their key came from: the [`KeySource`] doors, and
//! [`FaceView`], a face resolved once by where its key came from, which
//! every walk from a face (its surface, its loops, its boundary members
//! and its edges) reads, and [`EdgeView`], its edge twin, which every
//! kernel read of an edge's curve goes through (the raw exceptions are
//! named under *The curve of an edge*).
//!
//! [`Body::link_half_edges`] splices by writing `next`/`prev`, and under
//! the D2 addendum a failed lookup there is a kernel bug announced with
//! `unreachable!`. The obligation to know the key resolves therefore
//! belongs to whoever supplies it — a shared helper knows none of its
//! callers. `Live` is that obligation as a type: private field, own
//! module, and **every door that hands one out performs the lookup**.
//!
//! # What a `Live` claims
//!
//! *This key resolved in this body when the token was made* — not that
//! it resolves now, which no plain value can promise across a `&mut`
//! call. Hence the rule, stated here rather than left to be re-derived:
//! **do not remove half-edges between proving a key and splicing one.**
//! Every mutation phase in this crate obeys it by shape — half-edge
//! removal is the last thing an operator does.
//!
//! Breaking it is loud: the arenas are slotmaps, so a removed key never
//! resolves again and a stale token fails at the splice. What no lookup
//! catches is a token proven against one body and spliced into another,
//! where the key may resolve to an unrelated half-edge — live-but-wrong,
//! which is foreignness and not liveness: the hazard [`crate::body`]'s
//! module docs record as unprotected.
//!
//! # Guarding
//!
//! That no `Live` exists without a lookup rests on this file's privacy,
//! which **the crate's usual instrument cannot check** — a
//! `compile_fail` doctest cannot name a `pub(crate)` type — so it is
//! checked as source instead, by this module's
//! `every_door_that_hands_out_a_live_looks_up_first`: the field and
//! `Live::new` carry no visibility, every door whose return type hands
//! a `Live` out looks the key up before it builds one and wraps the key
//! it looked up, that row's own tables enumerate the doors and the
//! construction sites so a new one of either reds, and no other file in
//! `topo/src` builds a `Live` at all.
//!
//! # Where a key came from
//!
//! Every lookup in a plan phase says where its key came from
//! ([`KeySource`]): an **argument** the caller passed ([`Arg`]), whose
//! miss is the caller's typed refusal ([`BadArgument::Stale`]), or a
//! **link** a record of the body holds ([`Link`]), whose miss is a
//! kernel bug — every public door keeps the body tier-1-valid, so a
//! record's link resolves — and panics naming the record (D2 row 4).
//! The source decides the lookup's type: through an argument it answers
//! `Result`, through a link the record itself, so a link's miss has no
//! `Err` to look like a refusal. [`lookup`] is the one place that
//! decision is made; [`require_key`], [`Body::require_live`] and
//! [`Body::resolve_half_edge_live`] are it for their callers' shapes.
//!
//! # Walks from a face
//!
//! A face's record links its surface and its loops, and every walk from
//! it lives here once, on [`FaceView`]: a face resolved once, by where
//! its key came from, and every shape read from the view (its surface,
//! its loops with their roles, its boundary member by member or a loop
//! at a time, its cycles, half-edges and edges). The source is chosen at
//! the door that builds the view: [`Body::proven_face`] for a key the
//! kernel enumerated, minted or resolved, [`Body::linked_face`] for one a
//! record holds, [`Body::face`] for one a caller passed (its miss
//! is the caller's typed refusal), and [`Body::face_views`] for every
//! face. The order of a face's loops, with each one's role, is the
//! record's own ([`crate::entity::Face::loop_roles`],
//! [`crate::entity::Face::loop_keys`]), read raw only by a reader that
//! reports a miss itself, which reads [`Body::unchecked_face_boundary`]
//! for the loops.
//!
//! # A loop that is not a cycle
//!
//! What such a loop means is a property of the loop and of the question
//! asked, stated here once; no reader re-decides it.
//!
//! - **A torn loop** (a walk that does not close, a key that misses) is a
//!   broken link, not a boundary: every shape of a [`FaceView`] panics
//!   naming it, and a reader that reports a miss itself (the validator,
//!   the census, lineage) reads [`Body::unchecked_face_boundary`] and
//!   reports it.
//! - **A point loop** is one point: a lone vertex, or a cycle of
//!   placeholders alone ([`crate::null::is_placeholder`]). It says
//!   nothing about which side of it the face is on.
//!   - **As a ring** it is a point on the face's boundary that bounds no
//!     area ([`PointRing`]).
//!   - **As the outer loop** (an mvfs skeleton, a face between two steps
//!     of an operation) it leaves the face with no outline: the face may
//!     be all of its surface or nothing. Every question about the face's
//!     region refuses it, once, as [`NoOutline`], with
//!     [`LONE_LOOP_REFUSAL`]'s standing.
//! - **An undescribed loop** holds a self-loop whose curve has not
//!   arrived ([`crate::NoCarrier::SelfLoop`]). It will bound area, so in
//!   either role the face's outline is not drawn yet: [`NoOutline`].
//!
//! Each question has its facet. Which half-edges, edges, rows or corners
//! a loop holds: none ([`BoundaryMember::half_edge`],
//! [`FaceView::cycles`], [`FaceView::cycle_loops`]). Which points bound
//! the face: a lone loop's vertex among them ([`BoundaryMember::vertex`],
//! [`Body::member_point`]). What region the face bounds:
//! [`FaceView::area_loops`]. A reader of one loop's edges takes a
//! [`CycleLoop`], and a reader of the area a loop bounds an
//! [`AreaCycle`]: only this module builds either, so the first holds no
//! lone arm and no torn arm, and the second no loop with no extent.
//!
//! # The curve of an edge
//!
//! An edge's record links its curve, and every kernel read of it goes
//! through [`EdgeView`], built by the same four sources:
//! [`Body::proven_edge`], [`Body::linked_edge`] (a key a record holds, on
//! a body tier 1 vouches for), [`Body::edge`] (a key a caller passed, or
//! one whose reader refuses its own miss on a body tier 1 has not
//! vouched for; `None` where stale) and [`Body::edge_views`]. The curve
//! hop is a link, so it panics on a torn body (D2 row 4); null
//! scaffolding is the one absence [`EdgeView::certified`] answers. The
//! curve arena is read raw only by a reader that refuses or reports its
//! own miss on a body tier 1 has not vouched for (the validator's
//! `certified_carrier`, its tier-2 and tier-3 reads and `wraps`, the
//! census's tangent read, the raw mass-properties door's
//! `props::run_edges`, mesh's one `walk::edge_curve`), beside
//! [`Body::get_curve_geom`], the public curve-keyed read, and
//! `transform`'s arena remap, which rewrites curve keys rather than
//! reading an edge's; this module's
//! `production_reads_an_edges_curve_only_through_the_view` lists them.
use crate::body::{Body, CYCLES_ARE_CLAIMANTS};
use crate::entity::{
    Edge, EdgeKey, EntityId, Face, FaceKey, GeomRef, HalfEdge, HalfEdgeKey, Loop, LoopBoundary,
    LoopKey, LoopRole, VertexKey,
};
use crate::euler::{BadArgument, EulerOpError};
use crate::geometry::{Pending, PointKey, SurfaceMiss, SurfaceSlot};
use crate::null::{CurveGeom, EdgeExtent};
use geom::Surface;
use geom_brep::EdgeCurve;
use geom_core::{Point3, Real};
use slotmap::SecondaryMap;

/// A [`HalfEdgeKey`] a lookup has returned — see the [module
/// docs](self) for the precise claim and its one residue.
///
/// `Copy`, because a proof used twice is the same proof: a splice
/// through a one-half-edge loop links a key to itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Live(HalfEdgeKey);

impl Live {
    /// **The one place a `Live` is built from a bare key.** Private, so
    /// every caller of it is in this file and is a door that has just
    /// completed a successful lookup.
    const fn new(he: HalfEdgeKey) -> Self {
        Self(he)
    }

    /// Proof from a bare key: the lookup, and nothing else. `None` when
    /// the key does not resolve.
    pub(crate) fn of<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<Self> {
        body.half_edges.contains_key(he).then(|| Self::new(he))
    }

    /// The key back out. The proof is one-way by design: this direction
    /// discards it, which is always sound.
    pub(crate) fn key(self) -> HalfEdgeKey {
        self.0
    }
}

/// The premise a link that does not resolve breaks: every link-miss
/// panic names it, and the rows that drive a torn body match on it.
pub(crate) const NAMES_ONLY_LIVE: &str = "every public door keeps the body tier-1-valid, \
     and a tier-1-valid record names only live records";

/// The premise a link that does not resolve breaks on a body
/// mid-operation, where tier 1 is not yet asked: every link-miss panic,
/// [`proven`]-miss panic and broken-walk panic ([`crate::body::Walk::closed`],
/// [`crate::body::Walk::closed_in`])
/// names it beside the at-rest premise, and the reads that panic on a
/// link mid-operation cite it rather than restate it. Every removal of
/// a surface or a curve is orphan-only
/// ([`Body::remove_surface_if_orphaned`],
/// [`Body::remove_curve_if_orphaned`], and `splitting/finish.rs`'
/// sweep, which collects the live ones from faces and curves first).
/// The one removal of topology that is not an Euler operator,
/// [`crate::carve::carve`]'s, checks its own premise (it
/// drops only records no kept record names), which a read of a carved
/// body cites beside this one.
pub(crate) const OPERATORS_KEEP_LINKS: &str = "mid-operation, every Euler operator leaves each \
     link it writes resolving and each walk it writes closed, and removes a record only once no \
     record names it";

/// Where a key a plan phase resolves came from, and so what its miss
/// is: [`Arg`]'s is the caller's typed refusal, so a lookup through it
/// answers `Result`; [`Link`]'s is a kernel bug that panics, so a
/// lookup through it answers the record itself and has no `Err` to
/// propagate.
pub(crate) trait KeySource: Copy {
    /// What a lookup through this source answers for a found `V`.
    type Answer<V>;

    /// `found`, or this source's answer for `key` failing to resolve.
    #[track_caller]
    fn answer<V>(self, found: Option<V>, key: EntityId) -> Self::Answer<V>;

    /// [`KeySource::answer`] for a geometry key.
    #[track_caller]
    fn answer_geometry<V>(self, found: Option<V>, key: GeomRef) -> Self::Answer<V>;

    /// `f` applied under the answer: the rest of a door whose every
    /// later hop is a link, so cannot refuse.
    fn map<V, W>(answer: Self::Answer<V>, f: impl FnOnce(V) -> W) -> Self::Answer<W>;
}

/// A key the caller passed, as the argument this role names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arg(pub(crate) &'static str);

impl Arg {
    /// The caller's [`BadArgument::Stale`] for `key`.
    pub(crate) fn miss(self, key: EntityId) -> EulerOpError {
        EulerOpError::Argument(BadArgument::Stale { role: self.0, key })
    }

    /// The caller's [`BadArgument::StaleGeometry`] for `key`.
    pub(crate) fn miss_geometry(self, key: GeomRef) -> EulerOpError {
        EulerOpError::Argument(BadArgument::StaleGeometry { role: self.0, key })
    }
}

impl KeySource for Arg {
    type Answer<V> = Result<V, EulerOpError>;

    fn answer<V>(self, found: Option<V>, key: EntityId) -> Result<V, EulerOpError> {
        found.ok_or_else(|| self.miss(key))
    }

    fn answer_geometry<V>(self, found: Option<V>, key: GeomRef) -> Result<V, EulerOpError> {
        found.ok_or_else(|| self.miss_geometry(key))
    }

    fn map<V, W>(
        answer: Result<V, EulerOpError>,
        f: impl FnOnce(V) -> W,
    ) -> Result<W, EulerOpError> {
        answer.map(f)
    }
}

/// A key a record of the body holds: `holder`'s field `link`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    /// The record whose field holds the key.
    pub(crate) holder: EntityId,
    /// The field.
    pub(crate) link: &'static str,
}

impl KeySource for Link {
    type Answer<V> = V;

    #[track_caller]
    fn answer<V>(self, found: Option<V>, key: EntityId) -> V {
        let Some(found) = found else {
            dangling_link(self.holder, self.link, key)
        };
        found
    }

    #[track_caller]
    fn answer_geometry<V>(self, found: Option<V>, key: GeomRef) -> V {
        let Some(found) = found else {
            dangling_link(self.holder, self.link, key)
        };
        found
    }

    fn map<V, W>(answer: V, f: impl FnOnce(V) -> W) -> W {
        f(answer)
    }
}

/// A key this call already resolved, minted, or read out of a record
/// it resolved ([`proven`]): a lookup through it answers the record,
/// and its miss is a kernel bug that panics naming the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Proven;

impl KeySource for Proven {
    type Answer<V> = V;

    #[track_caller]
    fn answer<V>(self, found: Option<V>, key: EntityId) -> V {
        let Some(found) = found else { unproven(key) };
        found
    }

    #[track_caller]
    fn answer_geometry<V>(self, found: Option<V>, key: GeomRef) -> V {
        let Some(found) = found else { unproven(key) };
        found
    }

    fn map<V, W>(answer: V, f: impl FnOnce(V) -> W) -> W {
        f(answer)
    }
}

/// The panic for a [`Proven`] key that does not resolve.
#[track_caller]
fn unproven(key: impl core::fmt::Display) -> ! {
    unreachable!(
        "{key}, which this call minted and kept, resolved, or read out of a record, does not \
         resolve: nothing removes a record during a plan, a call keeps every record it mints \
         and still reads, and {NAMES_ONLY_LIVE}; {OPERATORS_KEEP_LINKS}"
    )
}

/// The panic for a link that does not resolve: `holder`'s field `link`
/// names `key`. Only a kernel bug reaches it ([`NAMES_ONLY_LIVE`]).
#[track_caller]
pub(crate) fn dangling_link(
    holder: impl core::fmt::Display,
    link: &str,
    key: impl core::fmt::Display,
) -> ! {
    unreachable!(
        "{holder}'s {link} names {key}, which does not resolve: {NAMES_ONLY_LIVE}; \
         {OPERATORS_KEEP_LINKS}"
    )
}

/// The miss of a surface a certified record names (an edge's
/// description, a chart image): certification refuses a pending key, so
/// either miss is a torn body (D2 row 4), and the panic names which.
#[track_caller]
pub(crate) fn described_link(
    holder: impl core::fmt::Display,
    link: &str,
    key: crate::geometry::SurfaceKey,
    miss: SurfaceMiss,
) -> ! {
    match miss {
        SurfaceMiss::Stale => dangling_link(holder, link, GeomRef::Surface(key)),
        SurfaceMiss::Pending => unreachable!(
            "{holder}'s {link} names {key:?}, which is pending: certification refuses a \
             pending key"
        ),
    }
}

/// [`Link`]: `holder`'s field `link`.
pub(crate) const fn link(holder: EntityId, link: &'static str) -> Link {
    Link { holder, link }
}

/// `key`'s record in `arena`, its miss answered as `from` says
/// ([`KeySource`]). The one lookup a plan phase resolves a key through.
#[track_caller]
pub(crate) fn lookup<K: slotmap::Key, V, S: KeySource>(
    arena: &slotmap::SlotMap<K, V>,
    key: K,
    id: fn(K) -> EntityId,
    from: S,
) -> S::Answer<&V> {
    from.answer(arena.get(key), id(key))
}

/// [`lookup`] through a [`Link`]: `holder`'s field `link` names `key`.
#[track_caller]
pub(crate) fn linked<'a, K: slotmap::Key, V>(
    arena: &'a slotmap::SlotMap<K, V>,
    key: K,
    id: fn(K) -> EntityId,
    holder: EntityId,
    link: &'static str,
) -> &'a V {
    lookup(arena, key, id, Link { holder, link })
}

/// `key`'s record in `arena`, for a key this call already resolved,
/// minted, or read out of a record it resolved: nothing removes a record
/// during a plan, a tier-1-valid record names only live records, and
/// mid-operation [`OPERATORS_KEEP_LINKS`], so a miss is a kernel bug and
/// panics. A key read out of a record is better resolved through
/// [`linked`], whose panic names the record that holds it.
#[track_caller]
pub(crate) fn proven<K: slotmap::Key, V, I: core::fmt::Display>(
    arena: &slotmap::SlotMap<K, V>,
    key: K,
    id: fn(K) -> I,
) -> &V {
    let Some(record) = arena.get(key) else {
        unproven(id(key))
    };
    record
}

/// [`proven`], for a record this call writes.
#[track_caller]
pub(crate) fn proven_mut<K: slotmap::Key, V, I: core::fmt::Display>(
    arena: &mut slotmap::SlotMap<K, V>,
    key: K,
    id: fn(K) -> I,
) -> &mut V {
    let Some(record) = arena.get_mut(key) else {
        unproven(id(key))
    };
    record
}

/// Requires a key to be live in its arena, answering a miss as `from`
/// says — [`lookup`] for a plan phase that wants the refusal and not
/// the record. Only half-edges are spliced through a key held across a
/// `&mut` call, so only they carry a [`Live`] forward.
#[track_caller]
pub(crate) fn require_key<K: slotmap::Key, V, S: KeySource>(
    arena: &slotmap::SlotMap<K, V>,
    key: K,
    id: fn(K) -> EntityId,
    from: S,
) -> S::Answer<()> {
    S::map(lookup(arena, key, id, from), |_| ())
}

/// `he`'s place on edge `ek` (its record `data`), for a `he` that names
/// `ek`: on a tier-1-valid body the edge claims it, and mid-operation
/// an operator writes a half-edge's `edge` and that edge's slot
/// together, so a miss panics naming both premises.
#[track_caller]
pub(crate) fn claimed(he: HalfEdgeKey, ek: EdgeKey, data: &Edge) -> crate::entity::Claim {
    data.claim(he).unwrap_or_else(|| {
        unreachable!(
            "{he:?}'s edge {ek:?} does not claim it in either slot: on a tier-1-valid \
             body an edge claims the two half-edges that name it; {OPERATORS_KEEP_LINKS}"
        )
    })
}

/// **An edge of a face's loops** ([`FaceView::edges`]), as one of its
/// half-edges walks it: the half-edge, the edge, its two ends in the
/// half-edge's direction, the half-edge's mate, and the face across it
/// (the face itself across a seam inside it).
#[derive(Clone, Copy)]
pub(crate) struct FaceEdge {
    pub(crate) half: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    pub(crate) ends: [VertexKey; 2],
    pub(crate) mate: HalfEdgeKey,
    pub(crate) across: FaceKey,
}

/// One member of a face's boundary ([`FaceView::boundary`]).
pub(crate) enum BoundaryMember<'a, T: Real> {
    /// An isolated-vertex loop's `vertex`, at `point`.
    Isolated { vertex: VertexKey, point: Point3<T> },
    /// A loop cycle member `he`, whose record is `half`, and its edge,
    /// resolved as `edge`, a link `he`'s record holds.
    Edge {
        he: HalfEdgeKey,
        half: &'a HalfEdge,
        edge: EdgeView<'a, T>,
    },
}

/// **A lone-vertex loop's standing to a ladder**, wherever a reader
/// that takes none refuses it over a body tier 1 admits: a limit, a fact
/// of the body no tolerance moves. Its sentences end in
/// [`geom_core::KERNEL_OR_FILE_DEFECT_ENDING`], as tier 2's
/// [`ScaffoldingEmptyLoop`](crate::ValidationError::ScaffoldingEmptyLoop)
/// does at rest. The one home of the standing:
/// [`TouchUnread::LoneLoop`](crate::TouchUnread::LoneLoop),
/// [`PointInLoopError::LoneLoop`](crate::PointInLoopError::LoneLoop),
/// [`ChartRegionError::NoOutline`](crate::ChartRegionError::NoOutline),
/// [`FaceUncovered`](crate::FaceUncovered) for a face with no outline,
/// and the boolean's `ContainError::EmptyLoop` answer it.
pub(crate) const LONE_LOOP_REFUSAL: geom_core::ladder::Refusal = geom_core::ladder::Refusal::Limit;

/// **A loop of a face that is a cycle**, resolved and checked once: the
/// handle every per-loop reader of a region takes (a loop's edges, its
/// carriers, its corners, its pcurve rows). Only this module builds one,
/// and only once its walk is proven ([`prove_cycle`]): the claims walk
/// closes, every member's half-edge, edge, start vertex and point
/// resolve, and the face the loop names lists it. The body is borrowed
/// for the handle's life, so the proof holds while it does, and a reader
/// holding one has no lone-vertex arm and no torn arm to write. The
/// doors are [`FaceView::cycle_loops`] (a face's cycle loops),
/// [`Body::cycle_loop`] (a loop key a caller passed) and
/// [`AreaCycle::cycle_loop`]. It may be a point loop, which bounds no
/// area: a reader of the area takes an [`AreaCycle`].
#[derive(Clone, Copy)]
pub struct CycleLoop<'a, T: Real> {
    body: &'a Body<T>,
    key: LoopKey,
    record: &'a Loop,
    first: HalfEdgeKey,
}

impl<'a, T: Real> CycleLoop<'a, T> {
    /// The loop's key.
    pub fn key(self) -> LoopKey {
        self.key
    }

    /// The body the loop was resolved in.
    pub(crate) fn body(self) -> &'a Body<T> {
        self.body
    }

    /// The face the loop bounds, a link its record holds.
    pub(crate) fn face(self) -> FaceKey {
        self.record.face
    }

    /// The loop's first half-edge, where its walks start.
    pub(crate) fn first(self) -> HalfEdgeKey {
        self.first
    }

    /// **The loop's sides in its walk's order**: per half-edge, the vertex
    /// it leaves and the edge it runs along.
    pub fn sides(self) -> Vec<(VertexKey, EdgeKey)> {
        (self.edges().into_iter())
            .map(|m| (m.half.start, m.edge.key()))
            .collect()
    }

    /// The loop's half-edges in `next` order: the walk the handle proved.
    pub(crate) fn cycle(self) -> Vec<HalfEdgeKey> {
        self.body
            .loop_walk_of(self.first, self.key)
            .closed_in(self.key, self.first)
    }

    /// The loop's members in `next` order, each an edge
    /// ([`EdgeMember`]): the walk the handle proved, every record on it
    /// resolving.
    pub(crate) fn edges(self) -> Vec<EdgeMember<'a, T>> {
        let body = self.body;
        self.cycle()
            .into_iter()
            .map(|he| {
                let half = proven(&body.half_edges, he, EntityId::HalfEdge);
                let edge = body.linked_edge(half.edge, EntityId::HalfEdge(he), "edge");
                let point = body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start");
                EdgeMember {
                    he,
                    half,
                    edge,
                    point,
                }
            })
            .collect()
    }
}

/// **A cycle loop with extent**: at least one of its edges is no
/// placeholder ([`crate::null::is_placeholder`]) and none is an
/// undescribed self-loop, so it is no point and has a region to ask
/// about. The handle every reader of the area a loop bounds takes. Only
/// this module builds one ([`read_loop`]), so such a reader cannot be
/// handed a loop that bounds nothing. The doors are
/// [`FaceView::area_loops`] and [`Body::area_cycle`].
#[derive(Clone, Copy)]
pub struct AreaCycle<'a, T: Real>(CycleLoop<'a, T>);

impl<'a, T: Real> AreaCycle<'a, T> {
    /// The loop's key.
    pub fn key(self) -> LoopKey {
        self.0.key
    }

    /// The loop as a cycle, for a reader of its edges.
    pub fn cycle_loop(self) -> CycleLoop<'a, T> {
        self.0
    }
}

/// **What a loop's record holds, read once** (module docs): the one
/// classification every area door reads.
enum LoopReading<'a, T: Real> {
    /// A cycle with extent.
    Area(AreaCycle<'a, T>),
    /// One point: a lone vertex, or placeholders alone.
    Point(PointRing<T>),
    /// A cycle holding a self-loop whose curve has not arrived: its half
    /// in the loop, and the vertex that starts at.
    Undescribed(HalfEdgeKey, VertexKey),
}

/// Loop `key` (its record `record`) read ([`LoopReading`]): `None` where
/// it does not walk ([`prove_members`]), or where a lone loop's vertex or
/// point does not resolve.
fn read_loop<'a, T: Real>(
    body: &'a Body<T>,
    key: LoopKey,
    record: &'a Loop,
) -> Option<LoopReading<'a, T>> {
    let point_loop = |vertices: Vec<VertexKey>| {
        let point = body.vertices.get(*vertices.first()?)?.point;
        Some(LoopReading::Point(PointRing {
            r#loop: key,
            point: *body.points.get(point)?,
            vertices,
        }))
    };
    let first = match record.boundary {
        LoopBoundary::Cycle { first } => first,
        LoopBoundary::Empty { vertex } => return point_loop(vec![vertex]),
    };
    let (cycle, members) = prove_members(body, key, record, first)?;
    // Each member's half-edge, start vertex, the point that sits on, and
    // curve.
    let mut read = Vec::with_capacity(members.len());
    for he in members {
        let half = body.half_edges.get(he)?;
        let point = body.vertices.get(half.start)?.point;
        read.push((he, half.start, point, body.edges.get(half.edge)?.curve));
    }
    let mut extent = false;
    for (i, &(he, start, from, curve)) in read.iter().enumerate() {
        // An edge ends where the next member of the walk starts.
        let (_, _, to, _) = read[(i + 1) % read.len()];
        // A curve that does not resolve is the reader of it's to panic on
        // or report: the loop is handed over for it to be read.
        extent |= match body.curves.get(curve).map(|c| c.extent(|| from == to)) {
            Some(EdgeExtent::Undescribed) => return Some(LoopReading::Undescribed(he, start)),
            Some(EdgeExtent::Placeholder) => false,
            Some(EdgeExtent::Extent) | None => true,
        };
    }
    if extent {
        return Some(LoopReading::Area(AreaCycle(cycle)));
    }
    point_loop(read.into_iter().map(|(_, start, _, _)| start).collect())
}

/// One member of a [`CycleLoop`] ([`CycleLoop::edges`]): a half-edge
/// `he` (its record `half`), its edge resolved as `edge`, and the point
/// it starts at.
#[derive(Clone, Copy)]
pub(crate) struct EdgeMember<'a, T: Real> {
    pub(crate) he: HalfEdgeKey,
    pub(crate) half: &'a HalfEdge,
    pub(crate) edge: EdgeView<'a, T>,
    pub(crate) point: Point3<T>,
}

/// **The proof a [`CycleLoop`] carries**, the one walk that decides
/// whether a cycle loop walks: `lk` (its record `record`, first
/// half-edge `first`) is built only where the claims walk from `first`
/// closes ([`Body::loop_walk_of`]), each member's half-edge, edge, start
/// vertex and point resolve, and the face the loop names lists it.
/// `None` is a torn loop.
fn prove_cycle<'a, T: Real>(
    body: &'a Body<T>,
    key: LoopKey,
    record: &'a Loop,
    first: HalfEdgeKey,
) -> Option<CycleLoop<'a, T>> {
    prove_members(body, key, record, first).map(|(cycle, _)| cycle)
}

/// [`prove_cycle`], with the members its walk met, in `next` order.
fn prove_members<'a, T: Real>(
    body: &'a Body<T>,
    key: LoopKey,
    record: &'a Loop,
    first: HalfEdgeKey,
) -> Option<(CycleLoop<'a, T>, Vec<HalfEdgeKey>)> {
    let crate::body::Walk::Closed(members) = body.loop_walk_of(first, key) else {
        return None;
    };
    let resolves = members.iter().all(|&he| {
        body.half_edges.get(he).is_some_and(|half| {
            body.edges.contains_key(half.edge)
                && body
                    .vertices
                    .get(half.start)
                    .is_some_and(|v| body.points.contains_key(v.point))
        })
    });
    let listed = body
        .faces
        .get(record.face)
        .is_some_and(|f| f.holds_loop(key));
    let cycle = CycleLoop {
        body,
        key,
        record,
        first,
    };
    (resolves && listed).then_some((cycle, members))
}

/// [`prove_cycle`] for a loop a face record links: a torn one panics
/// naming it (D2 row 4).
#[track_caller]
fn proven_cycle<'a, T: Real>(
    body: &'a Body<T>,
    key: LoopKey,
    record: &'a Loop,
    first: HalfEdgeKey,
) -> CycleLoop<'a, T> {
    prove_cycle(body, key, record, first).unwrap_or_else(|| body.torn_loop(key))
}

impl<T: Real> Body<T> {
    /// **A loop met torn where every hop is a link**: panics naming the
    /// hop that broke. The linked walk ([`Body::loop_members_linked`])
    /// names a hop that does not resolve or leaves the loop, and each
    /// member's point ([`Body::member_point`]) a vertex or point that does
    /// not; what both pass is a face that does not list the loop.
    #[track_caller]
    pub(crate) fn torn_loop(&self, key: LoopKey) -> ! {
        let record = linked(
            &self.loops,
            key,
            EntityId::Loop,
            EntityId::Loop(key),
            "itself",
        );
        for member in self.loop_members_linked(key, record) {
            let _ = self.member_point(&member);
        }
        unreachable!(
            "loop {key:?} names face {:?}, which does not list it: {NAMES_ONLY_LIVE}; {}",
            record.face, OPERATORS_KEEP_LINKS
        )
    }
}

/// **The region a face bounds, read from its loops**
/// ([`FaceView::area_loops`]): its outer cycle and its ring cycles, each
/// with extent, and its point rings, which bound no area and are points
/// of the face's boundary.
pub struct AreaLoops<'a, T: Real> {
    outer: AreaCycle<'a, T>,
    rings: Vec<(usize, AreaCycle<'a, T>)>,
    points: Vec<PointRing<T>>,
}

/// A ring of a face that is one point ([`AreaLoops::point_rings`]), a
/// lone vertex or placeholders alone: a point on the face's boundary that
/// bounds no area.
#[derive(Clone, Debug)]
pub struct PointRing<T: Real> {
    /// The ring.
    pub r#loop: LoopKey,
    /// Its one point.
    pub point: Point3<T>,
    /// The vertex each step of its walk starts at, in walk order, each on
    /// that point: a lone vertex once, and a cycle's vertex once for each
    /// half-edge of the ring leaving it.
    pub vertices: Vec<VertexKey>,
}

impl<'a, T: Real> AreaLoops<'a, T> {
    /// The outer cycle.
    pub fn outer(&self) -> AreaCycle<'a, T> {
        self.outer
    }

    /// The ring cycles, each with its index in [`Face::rings`].
    pub fn rings(&self) -> impl Iterator<Item = (usize, AreaCycle<'a, T>)> + '_ {
        self.rings.iter().copied()
    }

    /// Every cycle bounding the region, the outer first, each with its
    /// role.
    pub fn cycles(&self) -> impl Iterator<Item = (AreaCycle<'a, T>, LoopRole)> + '_ {
        core::iter::once((self.outer, LoopRole::Outer))
            .chain(self.rings().map(|(i, ring)| (ring, LoopRole::Ring(i))))
    }

    /// Each ring that is one point: a point on the face's boundary that
    /// bounds no area.
    pub fn point_rings(&self) -> &[PointRing<T>] {
        &self.points
    }
}

/// **A face with no outline** (module docs): its outer loop is one point,
/// or one of its loops holds a self-loop whose curve has not arrived.
/// Nothing says what the face covers, so it has no region to ask a
/// question of. Every area question refuses it here, once, with
/// [`LONE_LOOP_REFUSAL`]'s standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoOutline {
    /// The face.
    pub face: FaceKey,
    /// The loop that leaves it none: its outer loop, or an undescribed
    /// one in either role.
    pub r#loop: LoopKey,
    /// The loop's first vertex, or the undescribed self-loop's.
    pub vertex: VertexKey,
    /// The self-loop whose curve has not arrived, as its half in the
    /// loop; `None` where the outer loop is one point.
    pub undescribed: Option<HalfEdgeKey>,
}

/// What [`Body::area_cycle`] found for a loop key that has no area to
/// read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoArea {
    /// The key does not resolve, or the loop does not walk.
    Torn,
    /// The loop is one point.
    Point,
    /// The loop holds a self-loop whose curve has not arrived.
    Undescribed,
}

/// What [`Body::cycle_loop`] found for a loop key that is no cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoCycle {
    /// The key does not resolve: the caller's to refuse.
    Stale,
    /// The loop is a lone vertex: it has no half-edge.
    Lone(VertexKey),
    /// The loop is a cycle that does not walk: its claims walk does not
    /// close, a record on it does not resolve, or its face does not list
    /// it. A broken link, which a body every door keeps valid never
    /// holds.
    Torn,
}

/// What [`FaceView::area_loops_unchecked`] found where a face bounds no
/// region it can read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AreaMiss {
    /// The face has no outline.
    NoOutline(NoOutline),
    /// A loop of the face does not resolve or does not walk
    /// ([`NoCycle::Torn`]), or a lone loop's vertex or point does not
    /// resolve.
    Torn(LoopKey),
}

/// One loop of a face as [`Body::unchecked_face_boundary`] reads it: a
/// mirror of [`LoopBoundary`], whose discards `loop-boundary-discards.sh`
/// reads off this declaration's variants. [loop-boundary-mirror]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum UncheckedLoop {
    /// An isolated-vertex loop's vertex.
    Lone(VertexKey),
    /// A cycle loop's half-edges, in `next` order.
    Cycle(Vec<HalfEdgeKey>),
}

impl<T: Real> BoundaryMember<'_, T> {
    /// The member's half-edge; none for a lone vertex. **The one
    /// disposition of a lone-vertex loop for a reader of half-edges**: it
    /// holds no half-edge and no edge, so it bounds no area and has
    /// nothing to walk. [`FaceView::cycles`], [`FaceView::half_edges`] and
    /// [`FaceView::edges`] inherit this skip; [`Body::half_edges_proven_whole`]
    /// reads the loop itself through [`FaceView::loops`], since no
    /// half-edge may claim it.
    pub(crate) fn half_edge(&self) -> Option<HalfEdgeKey> {
        // loop-discard: audited — a lone-vertex loop holds no half-edge and no edge, so it bounds
        // no area and a reader of half-edges has nothing to walk; its vertex is still yielded by
        // the walk (BoundaryMember::vertex, Body::member_point) to every reader of points
        let BoundaryMember::Edge { he, .. } = *self else {
            return None;
        };
        Some(he)
    }

    /// The member's vertex: the lone vertex, or where the half-edge
    /// starts.
    pub(crate) fn vertex(&self) -> VertexKey {
        match *self {
            Self::Isolated { vertex, .. } => vertex,
            Self::Edge { half, .. } => half.start,
        }
    }
}

/// **A face resolved once, by where its key came from**, and every shape
/// of it read from here: its record, its surface, its loops with their
/// roles, its boundary member by member, its cycles, its half-edges and
/// its edges.
///
/// The source decides how the face's own miss reads, once, at the door
/// that builds the view: [`Body::proven_face`] for a key the kernel
/// enumerated, minted or resolved, [`Body::linked_face`] for one a
/// record holds, [`Body::face`] for one a caller passed (whose
/// miss is the caller's to refuse), and [`Body::face_views`] for every
/// face. Every hop past the face is a link its record holds, so every
/// shape below panics on a torn body naming the hop and its holder
/// (D2 row 4), and none of them answers a miss.
///
/// The fields are private to this module, so a view exists only where a
/// door resolved its face: a shape of a face is never read from a bare
/// key. A reader that reports a miss itself (the validators) reads the
/// record's raw keys ([`Face::loop_keys`]) or
/// [`Body::unchecked_face_boundary`] instead.
#[derive(Clone, Copy)]
pub struct FaceView<'a, T: Real> {
    body: &'a Body<T>,
    key: FaceKey,
    record: &'a Face,
}

impl<'a, T: Real> FaceView<'a, T> {
    /// The face's key.
    pub fn key(self) -> FaceKey {
        self.key
    }

    /// The body the face was resolved in.
    pub(crate) fn body(self) -> &'a Body<T> {
        self.body
    }

    /// The face's record.
    pub(crate) fn record(self) -> &'a Face {
        self.record
    }

    /// The face's orientation against its surface's chart
    /// ([`Face::sense`]).
    pub fn sense(self) -> geom_brep::FaceSense {
        self.record.sense
    }

    /// The face's surface slot, described or pending, a link its record
    /// holds.
    #[track_caller]
    pub fn slot(self) -> &'a SurfaceSlot<T> {
        let surface = self.record.surface;
        self.body.surface_slot(surface).unwrap_or_else(|| {
            dangling_link(
                EntityId::Face(self.key),
                "surface",
                GeomRef::Surface(surface),
            )
        })
    }

    /// The surface the face is a region of, a link its record holds;
    /// [`Pending`] while the face has none yet.
    ///
    /// # Errors
    ///
    /// [`Pending`] for a pending slot.
    #[track_caller]
    pub fn surface(self) -> Result<&'a Surface<T>, Pending> {
        self.slot().described().map_err(|_| Pending)
    }

    /// The surface of a face a finished body holds: tier 3 refuses a
    /// pending slot at rest, so a reader that takes only bodies past it
    /// never meets one, and meeting one is a kernel bug (D2 row 4).
    ///
    /// # Panics
    ///
    /// On a pending slot.
    #[track_caller]
    pub(crate) fn expect_described(self) -> &'a Surface<T> {
        self.surface().unwrap_or_else(|_| {
            unreachable!(
                "{} is pending at a reader of finished bodies: tier 3 refuses a pending \
                 surface slot at rest",
                EntityId::Face(self.key)
            )
        })
    }

    /// The face's loops, each a link its record holds, in
    /// [`Face::loop_roles`]' order, each with its role: the outer loop,
    /// then its rings. A miss names the role's field.
    pub fn loops(self) -> impl Iterator<Item = (LoopKey, &'a Loop, LoopRole)> + 'a {
        let (body, holder) = (self.body, EntityId::Face(self.key));
        self.record.loop_roles().map(move |(role, lk)| {
            let l = linked(&body.loops, lk, EntityId::Loop, holder, role.field());
            (lk, l, role)
        })
    }

    /// The face's outer loop, a link its record holds: the first of
    /// [`FaceView::loops`], for a reader of it alone.
    #[track_caller]
    pub(crate) fn outer(self) -> (LoopKey, &'a Loop) {
        let lk = self.record.outer;
        let l = linked(
            &self.body.loops,
            lk,
            EntityId::Loop,
            EntityId::Face(self.key),
            LoopRole::Outer.field(),
        );
        (lk, l)
    }

    /// The half-edges of the face's outer loop in cycle order; `None`
    /// for an outer loop that is not a cycle. The loop is a link of the
    /// face, and its walk closes on the half-edges that claim it (tier 1
    /// at rest, [`OPERATORS_KEEP_LINKS`] mid-operation): a miss panics.
    #[track_caller]
    pub(crate) fn outer_cycle(self) -> Option<Vec<HalfEdgeKey>> {
        let (lk, l) = self.outer();
        // loop-discard: audited — the discarded variant is answered — a non-cycle outline returns
        // None; every caller reads the face out of its class
        let LoopBoundary::Cycle { first } = l.boundary else {
            return None;
        };
        Some(self.body.loop_walk_of(first, lk).closed_in(lk, first))
    }

    /// **Each loop of the face that is a cycle**, with its role, in
    /// [`FaceView::loops`]' order: the reading of a question asked of
    /// one loop's half-edges at a time (its rows, its winding), to which
    /// a lone-vertex loop, outer or ring, answers nothing
    /// ([`BoundaryMember::half_edge`]'s disposition). A question about
    /// the region reads [`FaceView::area_loops`].
    ///
    /// # Panics
    ///
    /// Where a loop does not resolve or a cycle does not walk
    /// ([`prove_cycle`]): a torn link (D2 row 4).
    #[track_caller]
    pub fn cycle_loops(self) -> impl Iterator<Item = (CycleLoop<'a, T>, LoopRole)> + 'a {
        let body = self.body;
        self.loops().filter_map(move |(key, record, role)| {
            // loop-discard: audited — half_edge's disposition — a lone-vertex loop holds no half-
            // edge, so a question asked of one loop's half-edges has nothing to read of it; a
            // question about the region reads area_loops, which answers both lone shapes
            let LoopBoundary::Cycle { first } = record.boundary else {
                return None;
            };
            Some((proven_cycle(body, key, record, first), role))
        })
    }

    /// **The region the face bounds**, the one reading of what a loop
    /// that bounds nothing means to an area question (module docs): the
    /// outer cycle and each ring cycle ([`AreaCycle`]); a ring that is one
    /// point bounds no area and is yielded as a boundary point
    /// ([`AreaLoops::point_rings`]).
    ///
    /// # Errors
    ///
    /// [`NoOutline`] where the outer loop is one point, or a loop holds a
    /// self-loop whose curve has not arrived.
    ///
    /// # Panics
    ///
    /// Where a loop does not resolve or walk ([`AreaMiss::Torn`]): every
    /// hop is a link (D2 row 4).
    #[track_caller]
    pub fn area_loops(self) -> Result<AreaLoops<'a, T>, NoOutline> {
        match self.area_loops_unchecked() {
            Ok(area) => Ok(area),
            Err(AreaMiss::NoOutline(no)) => Err(no),
            Err(AreaMiss::Torn(lk)) => {
                // A loop the face lists that does not resolve panics
                // naming the face's field that holds it.
                let _ = self.loops().count();
                self.body.torn_loop(lk)
            }
        }
    }

    /// [`FaceView::area_loops`] for a reader that reports a miss itself
    /// (the raw measuring door over a body no validator certified): the
    /// same reading, with a loop that does not resolve or walk answered
    /// [`AreaMiss::Torn`] rather than met as a broken link. One walk
    /// decides it, [`prove_cycle`]'s.
    ///
    /// # Errors
    ///
    /// [`AreaMiss`].
    pub(crate) fn area_loops_unchecked(self) -> Result<AreaLoops<'a, T>, AreaMiss> {
        let body = self.body;
        let mut outer = None;
        let mut rings = Vec::new();
        let mut points = Vec::new();
        for (role, lk) in self.record.loop_roles() {
            let l = body.loops.get(lk).ok_or(AreaMiss::Torn(lk))?;
            let no_outline = |vertex, undescribed| {
                AreaMiss::NoOutline(NoOutline {
                    face: self.key,
                    r#loop: lk,
                    vertex,
                    undescribed,
                })
            };
            match (read_loop(body, lk, l).ok_or(AreaMiss::Torn(lk))?, role) {
                (LoopReading::Area(cycle), LoopRole::Outer) => outer = Some(cycle),
                (LoopReading::Area(cycle), LoopRole::Ring(i)) => rings.push((i, cycle)),
                (LoopReading::Point(ring), LoopRole::Ring(_)) => points.push(ring),
                (LoopReading::Point(PointRing { vertices, .. }), LoopRole::Outer) => {
                    return Err(no_outline(vertices[0], None));
                }
                (LoopReading::Undescribed(he, vertex), _) => {
                    return Err(no_outline(vertex, Some(he)));
                }
            }
        }
        let Some(outer) = outer else {
            unreachable!("a face's loops start with its outer loop")
        };
        Ok(AreaLoops {
            outer,
            rings,
            points,
        })
    }

    /// [`FaceView::boundary`] a loop at a time: each loop's key, its
    /// members and its role, so a reader that needs a loop whole has it.
    pub(crate) fn boundary_by_loop(
        self,
    ) -> impl Iterator<Item = (LoopKey, Vec<BoundaryMember<'a, T>>, LoopRole)> + 'a {
        let body = self.body;
        self.loops()
            .map(move |(lk, l, role)| (lk, body.loop_members_linked(lk, l), role))
    }

    /// The face's boundary, member by member, in [`FaceView::loops`]'
    /// order: each isolated-vertex loop's vertex and point, and each
    /// closed loop cycle member with its edge. A loop walk that does not
    /// close on the half-edges claiming the loop panics
    /// ([`Body::loop_walk_of`], [`crate::body::Walk::closed_in`]).
    pub(crate) fn boundary(self) -> impl Iterator<Item = BoundaryMember<'a, T>> + 'a {
        self.boundary_by_loop().flat_map(|(_, members, _)| members)
    }

    /// **Each cycle loop of the face with its cycle**, in
    /// [`FaceView::loops`]' order, each in `next` order. A lone-vertex
    /// loop has no cycle and is not yielded
    /// ([`BoundaryMember::half_edge`]'s disposition).
    pub(crate) fn cycles(self) -> impl Iterator<Item = (LoopKey, Vec<HalfEdgeKey>)> + 'a {
        self.boundary_by_loop()
            .map(|(lk, members, _)| {
                let cycle: Vec<HalfEdgeKey> = members
                    .iter()
                    .filter_map(BoundaryMember::half_edge)
                    .collect();
                (lk, cycle)
            })
            .filter(|(_, cycle)| !cycle.is_empty())
    }

    /// [`FaceView::cycles`]' half-edges in one list: the members of every
    /// cycle bounding the face, outer loop then rings, each in `next`
    /// order.
    /// A reader of the face's vertices reads [`FaceView::boundary`]'s
    /// [`BoundaryMember::vertex`]: a lone-vertex loop is no cycle, and
    /// its vertex is not here.
    pub fn half_edges(self) -> Vec<HalfEdgeKey> {
        self.cycles().flat_map(|(_, cycle)| cycle).collect()
    }

    /// **Every edge of the face's loops**, rings included, in
    /// [`FaceView::boundary`]'s order ([`FaceEdge`]). A loop with no edge
    /// (a lone ring vertex, whose point the walk resolves) bounds no
    /// area and has none.
    ///
    /// # Panics
    ///
    /// Where a record on the walk from the face does not resolve, a loop
    /// walk does not close on the half-edges that claim the loop, or an
    /// edge does not claim a half-edge that names it (D2 row 4).
    #[track_caller]
    pub(crate) fn edges(self) -> Vec<FaceEdge> {
        let body = self.body;
        self.boundary()
            .filter_map(|member| {
                // loop-discard: audited — half_edge's disposition — a lone-vertex loop has no edge,
                // so it is no edge of the face
                let BoundaryMember::Edge { he, half, edge } = member else {
                    return None;
                };
                let ek = edge.key();
                let (mate, across) = body.face_across_linked(he, ek, edge.record());
                Some(FaceEdge {
                    half: he,
                    edge: ek,
                    ends: [half.start, body.proven_half_edge_end(he)],
                    mate,
                    across,
                })
            })
            .collect()
    }

    /// The keys of [`FaceView::edges`], each once (a seam inside the face
    /// once).
    pub(crate) fn edge_set(self) -> std::collections::BTreeSet<EdgeKey> {
        self.edges().into_iter().map(|e| e.edge).collect()
    }
}

/// **An edge resolved once, by where its key came from**, and its curve
/// read from here: its record, its curve-arena entry, and the certified
/// carrier that entry holds.
///
/// The source decides how the edge's own miss reads, once, at the door
/// that builds the view: [`Body::proven_edge`] for a key the kernel
/// enumerated, minted or resolved, [`Body::linked_edge`] for one a
/// record holds, [`Body::edge`] for one a caller passed (whose miss is
/// the caller's to refuse), and [`Body::edge_views`] for every edge. The
/// curve is a link the edge's record holds, so [`EdgeView::curve`] and
/// [`EdgeView::certified`] panic on a torn body naming the edge (D2 row
/// 4); the one absence left is null scaffolding, which certifies no
/// carrier.
///
/// The fields are private to this module, so a view exists only where a
/// door resolved its edge. A reader that reports a miss itself (the
/// validator) reads the record's raw curve key instead.
#[derive(Clone, Copy)]
pub struct EdgeView<'a, T: Real> {
    body: &'a Body<T>,
    key: EdgeKey,
    record: &'a Edge,
}

impl<'a, T: Real> EdgeView<'a, T> {
    /// The edge's key.
    pub fn key(self) -> EdgeKey {
        self.key
    }

    /// The edge's record.
    pub(crate) fn record(self) -> &'a Edge {
        self.record
    }

    /// The edge's curve-arena entry, a link its record holds: a certified
    /// carrier, or null-edge scaffolding.
    #[track_caller]
    pub fn curve(self) -> &'a CurveGeom<T> {
        let curve = self.record.curve;
        self.body.get_curve_geom(curve).unwrap_or_else(|| {
            dangling_link(EntityId::Edge(self.key), "curve", GeomRef::Curve(curve))
        })
    }

    /// The edge's certified carrier and interval; `None` for null
    /// scaffolding, which has no carrier by type.
    #[track_caller]
    pub fn certified(self) -> Option<&'a EdgeCurve<T>> {
        self.curve().certified()
    }
}

impl<T: Real> Body<T> {
    /// **`edge`, a key the kernel enumerated, minted, resolved or read out
    /// of its own records** ([`proven`]): a miss is a kernel bug, and
    /// panics naming the key. A key a record holds is better resolved
    /// through [`Body::linked_edge`], whose panic names the record.
    #[track_caller]
    pub(crate) fn proven_edge(&self, edge: EdgeKey) -> EdgeView<'_, T> {
        EdgeView {
            body: self,
            key: edge,
            record: proven(&self.edges, edge, EntityId::Edge),
        }
    }

    /// **`edge`, a key `holder`'s field `field` holds**: a miss is a
    /// kernel bug ([`NAMES_ONLY_LIVE`]), and panics naming the record and
    /// its field.
    #[track_caller]
    pub(crate) fn linked_edge(
        &self,
        edge: EdgeKey,
        holder: EntityId,
        field: &'static str,
    ) -> EdgeView<'_, T> {
        EdgeView {
            body: self,
            key: edge,
            record: linked(&self.edges, edge, EntityId::Edge, holder, field),
        }
    }

    /// **`edge`, a key a caller passed, or one whose reader refuses its
    /// own miss on a body tier 1 has not vouched for** (the census, the
    /// validator): `None` where it does not resolve, which is the
    /// caller's to refuse in its own terms; a foreign key is not caught.
    /// A key a record holds on a body tier 1 vouches for is a link
    /// ([`Body::linked_edge`]).
    ///
    /// The public door to an edge's curve: read it off the returned
    /// [`EdgeView`], whose curve link panics on a torn body (D2 row 4).
    #[must_use]
    pub fn edge(&self, edge: EdgeKey) -> Option<EdgeView<'_, T>> {
        let record = self.edges.get(edge)?;
        Some(EdgeView {
            body: self,
            key: edge,
            record,
        })
    }

    /// **Every edge of the body**, in arena order.
    pub fn edge_views(&self) -> impl Iterator<Item = EdgeView<'_, T>> {
        self.edges.iter().map(move |(key, record)| EdgeView {
            body: self,
            key,
            record,
        })
    }
}

impl<T: Real> Body<T> {
    /// **Each face's half-edges, proven whole**: [`FaceView::half_edges`]
    /// of each of `faces`, in order, with the proof that no half-edge
    /// claims a loop of any of them but the members their cycles walk, so
    /// each list is every half-edge its face holds. A door that drops or
    /// moves every row a face holds reads its rows here, never through the
    /// plain [`FaceView::half_edges`]: a surface setter
    /// re-charting a face in place drops the face's rows
    /// ([`Body::drop_rows_on_chart_change`]), and the rows it removes are
    /// then the rows [`crate::pcurves::validate_pcurves`] would have read,
    /// one set by construction.
    ///
    /// The members' half of the proof (each claims the loop it was walked
    /// in) is the walk's own ([`crate::body::Walk::closed_in`]); this adds
    /// the other half, one pass over the half-edge arena for every face
    /// at once. A lone-vertex loop is read too: no half-edge may claim it.
    ///
    /// # Panics
    ///
    /// As [`FaceView::boundary`], and where a half-edge claims a loop of
    /// one of `faces` its cycle walk does not reach.
    #[track_caller]
    pub(crate) fn half_edges_proven_whole<'a>(
        &'a self,
        faces: impl IntoIterator<Item = FaceView<'a, T>>,
    ) -> Vec<Vec<HalfEdgeKey>> {
        let mut loops: SecondaryMap<LoopKey, ()> = SecondaryMap::new();
        let mut members: SecondaryMap<HalfEdgeKey, ()> = SecondaryMap::new();
        let mut proven = Vec::new();
        for face in faces {
            for (lk, _, _) in face.loops() {
                loops.insert(lk, ());
            }
            let halves = face.half_edges();
            for &he in &halves {
                members.insert(he, ());
            }
            proven.push(halves);
        }
        if let Some((stray, data)) = self
            .half_edges
            .iter()
            .find(|&(he, data)| loops.contains_key(data.parent_loop) && !members.contains_key(he))
        {
            unreachable!(
                "{stray:?} claims loop {:?} and its cycle walk does not reach it: \
                 {CYCLES_ARE_CLAIMANTS}",
                data.parent_loop
            );
        }
        proven
    }

    /// **`face`, a key the kernel enumerated, minted, resolved or read out
    /// of its own records** ([`proven`]): a miss is a kernel bug, and
    /// panics naming the key and the premise it breaks. A key a record
    /// holds is better resolved through [`Body::linked_face`], whose
    /// panic names the record.
    #[track_caller]
    pub(crate) fn proven_face(&self, face: FaceKey) -> FaceView<'_, T> {
        FaceView {
            body: self,
            key: face,
            record: proven(&self.faces, face, EntityId::Face),
        }
    }

    /// **`face`, a key `holder`'s field `field` holds**: a miss is a
    /// kernel bug ([`NAMES_ONLY_LIVE`]), and panics naming the record and
    /// its field.
    #[track_caller]
    pub(crate) fn linked_face(
        &self,
        face: FaceKey,
        holder: EntityId,
        field: &'static str,
    ) -> FaceView<'_, T> {
        FaceView {
            body: self,
            key: face,
            record: linked(&self.faces, face, EntityId::Face, holder, field),
        }
    }

    /// **`face`, a key a caller passed**: `None` where it does not
    /// resolve, which is the caller's to refuse in its own terms; a
    /// foreign key is not caught.
    ///
    /// The public door to a face: each shape of it is read off the
    /// returned [`FaceView`], whose every hop past the face is a link that
    /// panics on a torn body (D2 row 4).
    #[must_use]
    pub fn face(&self, face: FaceKey) -> Option<FaceView<'_, T>> {
        let record = self.faces.get(face)?;
        Some(FaceView {
            body: self,
            key: face,
            record,
        })
    }

    /// **Loop `lk`, a key a caller passed, as a cycle**: the door for a
    /// reader of a loop's edges handed a bare key.
    /// [`NoCycle::Stale`] where it does not resolve, [`NoCycle::Lone`]
    /// where it is a lone vertex, [`NoCycle::Torn`] where it does not walk
    /// ([`prove_cycle`]); a foreign key is not caught.
    ///
    /// # Errors
    ///
    /// [`NoCycle`].
    pub fn cycle_loop(&self, lk: LoopKey) -> Result<CycleLoop<'_, T>, NoCycle> {
        let record = self.loops.get(lk).ok_or(NoCycle::Stale)?;
        match record.boundary {
            LoopBoundary::Cycle { first } => {
                prove_cycle(self, lk, record, first).ok_or(NoCycle::Torn)
            }
            LoopBoundary::Empty { vertex } => Err(NoCycle::Lone(vertex)),
        }
    }

    /// **Loop `lk`, a key a caller passed, as a loop that bounds area**:
    /// [`Body::cycle_loop`]'s twin for a reader of the region one loop
    /// bounds ([`crate::point_in_loop`]).
    ///
    /// # Errors
    ///
    /// [`NoArea`].
    pub(crate) fn area_cycle(&self, lk: LoopKey) -> Result<AreaCycle<'_, T>, NoArea> {
        let record = self.loops.get(lk).ok_or(NoArea::Torn)?;
        match read_loop(self, lk, record).ok_or(NoArea::Torn)? {
            LoopReading::Area(cycle) => Ok(cycle),
            LoopReading::Point(_) => Err(NoArea::Point),
            LoopReading::Undescribed(..) => Err(NoArea::Undescribed),
        }
    }

    /// **Every face of the body**, in arena order.
    pub fn face_views(&self) -> impl Iterator<Item = FaceView<'_, T>> {
        self.faces.iter().map(move |(key, record)| FaceView {
            body: self,
            key,
            record,
        })
    }

    /// **The explicitly unchecked walk of a face's boundary**, for a
    /// reader that reports a miss itself (the census over a body the
    /// validator has not certified, a snapshot taken before a door's
    /// checks): each of `face`'s loops in [`Face::loop_keys`]' order,
    /// `Ok` with its lone vertex or its cycle, `Err(loop)` for a loop the
    /// body cannot read (a lost loop, an unwalkable cycle). What that
    /// means is the caller's to say; this walk never decides it. A reader
    /// of a body every door keeps valid reads a [`FaceView`]
    /// ([`FaceView::boundary`]).
    pub(crate) fn unchecked_face_boundary<'a>(
        &'a self,
        face: &'a Face,
    ) -> impl Iterator<Item = Result<UncheckedLoop, LoopKey>> + 'a {
        face.loop_keys().map(move |lk| {
            let Some(loop_) = self.loops.get(lk) else {
                return Err(lk);
            };
            match loop_.boundary {
                LoopBoundary::Empty { vertex } => Ok(UncheckedLoop::Lone(vertex)),
                LoopBoundary::Cycle { first } => {
                    self.loop_cycle(first).map(UncheckedLoop::Cycle).ok_or(lk)
                }
            }
        })
    }

    /// **Each vertex on the face's boundary, lone ones included**: each
    /// loop's [`Body::loop_vertices`], in [`Face::loop_keys`]' order. A
    /// loop the body cannot read contributes none, and is the caller's to
    /// notice through the boundary walk itself
    /// ([`Body::unchecked_face_boundary`]).
    pub(crate) fn unchecked_face_vertices<'a>(
        &'a self,
        face: &'a Face,
    ) -> impl Iterator<Item = VertexKey> + 'a {
        face.loop_keys()
            .flat_map(move |lk| self.loop_vertices(lk).unwrap_or_default())
    }

    /// Resolves a vertex's point coordinates (the certification gate's
    /// endpoints): the vertex's miss answered as `from` says
    /// ([`KeySource`]), and its point's, a link the vertex holds, a
    /// panic.
    #[track_caller]
    pub(crate) fn resolve_vertex_point<S: KeySource>(
        &self,
        vertex: VertexKey,
        from: S,
    ) -> S::Answer<Point3<T>> {
        S::map(
            lookup(&self.vertices, vertex, EntityId::Vertex, from),
            |v| {
                *link(EntityId::Vertex(vertex), "point")
                    .answer_geometry(self.points.get(v.point), GeomRef::Point(v.point))
            },
        )
    }

    /// The mate of `he`, a half of edge `ek` (its record `data`), and the
    /// face across it, the face of the mate's loop: every hop a link.
    #[track_caller]
    fn face_across_linked(
        &self,
        he: HalfEdgeKey,
        ek: EdgeKey,
        data: &Edge,
    ) -> (HalfEdgeKey, FaceKey) {
        let claim = claimed(he, ek, data);
        let mate = linked(
            &self.half_edges,
            claim.mate,
            EntityId::HalfEdge,
            EntityId::Edge(ek),
            claim.mate_field(),
        );
        let across = linked(
            &self.loops,
            mate.parent_loop,
            EntityId::Loop,
            EntityId::HalfEdge(claim.mate),
            "parent_loop",
        )
        .face;
        (claim.mate, across)
    }

    /// Loop `lk`'s members (its record is `l`), as
    /// [`FaceView::boundary`] yields them.
    pub(crate) fn loop_members_linked(&self, lk: LoopKey, l: &Loop) -> Vec<BoundaryMember<'_, T>> {
        match l.boundary {
            LoopBoundary::Empty { vertex } => {
                let point = self.linked_vertex_point(vertex, EntityId::Loop(lk), "boundary");
                vec![BoundaryMember::Isolated { vertex, point }]
            }
            LoopBoundary::Cycle { first } => self
                .loop_walk_of(first, lk)
                .closed_in(lk, first)
                .into_iter()
                .map(|he| {
                    let half = proven(&self.half_edges, he, EntityId::HalfEdge);
                    let edge = self.linked_edge(half.edge, EntityId::HalfEdge(he), "edge");
                    BoundaryMember::Edge { he, half, edge }
                })
                .collect(),
        }
    }

    /// The point of `member`'s vertex ([`BoundaryMember::vertex`]): the
    /// lone vertex's, or the point of the vertex its half-edge starts at,
    /// a link.
    #[track_caller]
    pub(crate) fn member_point(&self, member: &BoundaryMember<'_, T>) -> Point3<T> {
        match *member {
            BoundaryMember::Isolated { point, .. } => point,
            BoundaryMember::Edge { he, half, .. } => {
                self.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
            }
        }
    }

    /// [`Body::resolve_vertex_point`] for a vertex `holder`'s field `link`
    /// names.
    #[track_caller]
    pub(crate) fn linked_vertex_point(
        &self,
        vertex: VertexKey,
        holder: EntityId,
        field: &'static str,
    ) -> Point3<T> {
        self.resolve_vertex_point(vertex, link(holder, field))
    }

    /// One clockwise step of `he`'s vertex orbit, `next(mate(he))`
    /// ([`Body::orbit_step`]), for a `he` this call proved: every hop
    /// past it is a link, and a miss panics.
    #[track_caller]
    pub(crate) fn proven_orbit_step(&self, he: HalfEdgeKey) -> HalfEdgeKey {
        let edge = proven(&self.half_edges, he, EntityId::HalfEdge).edge;
        let data = linked(
            &self.edges,
            edge,
            EntityId::Edge,
            EntityId::HalfEdge(he),
            "edge",
        );
        let claim = claimed(he, edge, data);
        linked(
            &self.half_edges,
            claim.mate,
            EntityId::HalfEdge,
            EntityId::Edge(edge),
            claim.mate_field(),
        )
        .next
    }

    /// `he`'s end vertex, `start(next(he))` ([`Body::half_edge_end`]),
    /// for a `he` this call proved: its `next` is a link, and a miss
    /// panics.
    #[track_caller]
    pub(crate) fn proven_half_edge_end(&self, he: HalfEdgeKey) -> VertexKey {
        let next = proven(&self.half_edges, he, EntityId::HalfEdge).next;
        linked(
            &self.half_edges,
            next,
            EntityId::HalfEdge,
            EntityId::HalfEdge(he),
            "next",
        )
        .start
    }

    /// The key of a vertex's point, both resolving, with the misses
    /// answered as [`Body::resolve_vertex_point`] answers them.
    #[track_caller]
    pub(crate) fn resolve_vertex_point_key<S: KeySource>(
        &self,
        vertex: VertexKey,
        from: S,
    ) -> S::Answer<PointKey> {
        S::map(self.resolve_vertex_point(vertex, from), |_| {
            self.vertices[vertex].point
        })
    }

    /// Requires a half-edge key to be live, answering a miss as `from`
    /// says ([`KeySource`]).
    ///
    /// This is the plan-phase door: an operator that will splice through
    /// a key proves it here, **before any mutation**, so the mutation
    /// phase below cannot fail midway (atomicity).
    #[track_caller]
    pub(crate) fn require_live<S: KeySource>(&self, he: HalfEdgeKey, from: S) -> S::Answer<Live> {
        S::map(self.resolve_half_edge_live(he, from), |(live, _)| live)
    }

    /// [`Body::resolve_half_edge`] keeping the proof its lookup earns,
    /// for an operator that both reads a half-edge's fields and splices
    /// through the key itself.
    ///
    /// The proof comes out of the same lookup the fields do, so this
    /// door looks up exactly once.
    #[track_caller]
    pub(crate) fn resolve_half_edge_live<S: KeySource>(
        &self,
        he: HalfEdgeKey,
        from: S,
    ) -> S::Answer<(Live, HalfEdge)> {
        S::map(
            lookup(&self.half_edges, he, EntityId::HalfEdge, from),
            |data| (Live::new(he), data.clone()),
        )
    }

    /// The loop walk from `he`, closed ([`crate::body::Walk::closed`]:
    /// a walk a torn body breaks panics naming the hop), with its
    /// members proven: a closed walk resolved every member it returns.
    #[track_caller]
    pub(crate) fn loop_cycle_live(&self, he: HalfEdgeKey) -> Vec<Live> {
        self.loop_walk(he)
            .closed("loop", he)
            .into_iter()
            .map(|member| {
                Live::of(self, member).unwrap_or_else(|| {
                    unreachable!("the closed loop walk from {he:?} resolved {member:?}")
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
#[path = "area_loops_rows.rs"]
mod area_loops_rows;

#[cfg(test)]
#[path = "point_loop_rows.rs"]
pub(crate) mod point_loop_rows;

#[cfg(test)]
// Test-support code: panicking is a test's failure mechanism (L5).
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Arg, BoundaryMember, Live};
    use crate::body::Body;
    use crate::entity::{
        EdgeKey, EntityId, FaceKey, HalfEdge, HalfEdgeKey, LoopBoundary, LoopKey, LoopRole,
        VertexKey,
    };
    use crate::euler::{BadArgument, EulerOpError};
    use crate::fixtures::pillow;
    use crate::source_walk::{CodeOnly, crate_sources, src_root, tokens};
    use geom_core::Tol;
    use test_utils::source::{ItemBody, balanced_end, holds, item_body};

    /// `require_live`'s answer for `he` as an argument: the caller's
    /// stale key, under the role it was passed as.
    fn refused_stale<T: geom_core::Real>(body: &Body<T>, he: HalfEdgeKey) -> bool {
        body.require_live(he, Arg("he"))
            == Err(EulerOpError::Argument(BadArgument::Stale {
                role: "he",
                key: EntityId::HalfEdge(he),
            }))
    }

    fn scaffold() -> HalfEdge {
        HalfEdge {
            edge: EdgeKey::default(),
            start: VertexKey::default(),
            parent_loop: LoopKey::default(),
            next: HalfEdgeKey::default(),
            prev: HalfEdgeKey::default(),
        }
    }

    /// The null key is what an unspliced half-edge's `next`/`prev` hold
    /// — [`Body::mint_halves`] leaves both provisional — so it is the
    /// key likeliest to reach a door by accident. It resolves in no
    /// body, populated or not.
    #[test]
    fn the_null_key_is_never_live() {
        let empty = Body::<f64>::new();
        assert!(Live::of(&empty, HalfEdgeKey::default()).is_none());
        assert!(refused_stale(&empty, HalfEdgeKey::default()));
        let body = pillow(Tol::witness()).body;
        assert!(!body.half_edges.is_empty(), "the arena must be populated");
        assert!(Live::of(&body, HalfEdgeKey::default()).is_none());
        assert!(refused_stale(&body, HalfEdgeKey::default()));
    }

    /// A key a record holds that does not resolve is a kernel bug, and
    /// the door panics naming the record and its field rather than
    /// refusing typed.
    #[test]
    #[should_panic(expected = "'s next names half-edge")]
    fn a_link_that_misses_panics_naming_its_holder() {
        let body = Body::<f64>::new();
        let holder = EntityId::HalfEdge(HalfEdgeKey::default());
        let _ = body.require_live(HalfEdgeKey::default(), super::link(holder, "next"));
    }

    /// A removed key never becomes live again, however hard the slot it
    /// vacated is reused. This is what makes the module's residue rule
    /// *loud*: a proof that outlived its key fails at the splice rather
    /// than resolving to whatever now occupies the slot.
    #[test]
    fn a_removed_key_stays_dead_across_slot_reuse() {
        let mut body = Body::<f64>::new();
        let dead = body.half_edges.insert(scaffold());
        body.half_edges.remove(dead);
        assert!(Live::of(&body, dead).is_none());
        for _ in 0..200_000 {
            let fresh = body.half_edges.insert(scaffold());
            assert_ne!(fresh, dead, "a reused slot must mint a NEW key");
            assert!(
                Live::of(&body, dead).is_none(),
                "the dead key resolved once its slot was reused"
            );
            body.half_edges.remove(fresh);
        }
        assert!(refused_stale(&body, dead));
    }

    /// The spellings that count as *this door resolved the key*, each
    /// with the position of the key among its call's arguments: a read
    /// of the half-edge arena, or a call to a door this row itself pins
    /// to have performed one.
    ///
    /// **Closed, and it is this file's list rather than a sketch of
    /// one.** Every entry is a spelling a door below actually uses; a
    /// door whose lookup is spelled any other way matches nothing here
    /// and reds. Treating an unrecognised spelling as a lookup would
    /// pass a door that looks nothing up, which is the one thing this
    /// row exists to catch — so a spelling joins the list with the door
    /// that made it necessary, and never ahead of one.
    ///
    /// **Each is anchored on the arena it reads, not on the bare
    /// method.** A bare `.get(` or `lookup(` is answered by a read of
    /// any map at all, so `lookup(&self.faces, f, ..)` would stand as
    /// the lookup for a half-edge nothing resolved.
    const LOOKUPS: [(&str, usize); 5] = [
        ("half_edges.contains_key(", 0), // the membership test, and nothing else
        ("lookup(&self.half_edges,", 1), // the read whose `Ok` carries the fields
        ("resolve_half_edge_live(", 0),  // delegation to a door this same row pins
        ("loop_cycle(", 0),              // the bounded walk, which resolves every member
        ("Live::of(", 1),                // delegation to a door this same row pins
    ];

    /// Every spelling that builds a `Live` from a bare key. `Live` and
    /// `Self` both, because inside `impl Live` the constructor answers
    /// to either name. The `new` paths carry no `(`, so a constructor
    /// named point-free — `.map(Live::new)` — is a construction too.
    const CONSTRUCTIONS: [&str; 4] = ["Live::new", "Self::new", "Live(", "Self("];

    /// The doors that hand a `Live` out, in source order. **This is the
    /// list** — the module header points at this row rather than
    /// restating it, so there is one copy of it to keep true.
    const DOORS: [&str; 4] = [
        "of",
        "require_live",
        "resolve_half_edge_live",
        "loop_cycle_live",
    ];

    /// The items that build one, in source order. `new` is the
    /// constructor itself; the other two are doors that have just
    /// completed a lookup. `require_live` hands one out without
    /// building it: it delegates to `resolve_half_edge_live`.
    const BUILDERS: [&str; 3] = ["new", "of", "resolve_half_edge_live"];

    /// The 1-based line of byte `at` in `src`.
    fn line_of(src: &str, at: usize) -> usize {
        src[..at].bytes().filter(|c| *c == b'\n').count() + 1
    }

    /// Whether `text` names `name` as a whole token.
    fn mentions(text: &str, name: &str) -> bool {
        tokens(text, name).next().is_some()
    }

    /// The `index`th argument of the call `needle` makes at its first
    /// occurrence in `body` — `None` when that occurrence makes no call,
    /// as a constructor named point-free does not. A needle that spells
    /// its own `(` opens the call there; one that does not, at the
    /// first character after it.
    fn argument<'a>(body: &'a str, needle: &str, index: usize) -> Option<&'a str> {
        let at = tokens(body, needle).next()?;
        let open = match needle.find('(') {
            Some(paren) => at + paren,
            None => {
                let end = at + needle.len();
                end + body[end..].find(|c: char| !c.is_whitespace())?
            }
        };
        if body.as_bytes()[open] != b'(' {
            return None;
        }
        let inner = &body[open + 1..balanced_end(body, open)?];
        let mut depth = 0_usize;
        let mut start = 0;
        let mut args = Vec::new();
        for (i, c) in inner.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    args.push(inner[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        args.push(inner[start..].trim());
        args.get(index).copied()
    }

    /// What parts 1–3 of the guard below read off one file's code.
    struct Reading<'a> {
        /// Each names the item it is about, in backticks, first.
        violations: Vec<String>,
        /// The items handing a `Live` out, in source order.
        doors: Vec<&'a str>,
        /// The item holding each construction site, in source order.
        builders: Vec<&'a str>,
    }

    /// Parts 1–3 of the guard below, over any file's code: the live
    /// tree's `live.rs` there, and synthetic text in the rows after it,
    /// which is where the attribution and the blanking have a nested
    /// item to be wrong about.
    fn read_live_guard(code: &CodeOnly) -> Reading<'_> {
        let src = code.as_str();
        let items = code.fns();
        let mut violations: Vec<String> = Vec::new();

        // 1. The declaration, in both halves.
        let decl = src.find("struct Live").expect("the `Live` declaration");
        let open = decl + "struct Live".len();
        let close = balanced_end(src, open).expect("the field list closes");
        let field = src[open + 1..close].trim();
        if field.contains("pub") {
            violations.push(format!(
                "`Live`'s field is `{field}`: a public field is a constructor, and every \
                 crate that can name the type could then forge a proof"
            ));
        }
        let new = items
            .iter()
            .find(|item| item.name == "new")
            .expect("`Live::new`, the one place a `Live` is built from a bare key");
        if new.lead.contains("pub") {
            violations.push(format!(
                "`new` is declared `{}`: a caller outside this module could then build a \
                 `Live` from a key nothing resolved",
                new.lead.trim()
            ));
        }

        // 2. Every door looks up before it builds, and wraps what it
        //    looked up. `Self` in a return type names whichever impl the
        //    item sits in, so only inside `impl Live` does it mean a
        //    `Live`; `Live` itself means one anywhere. Each door is read
        //    by its own body, so what an item nested in it does is that
        //    item's row and not the door's.
        let impl_live = match item_body(src, src.find("impl Live").expect("the `impl Live` block"))
        {
            ItemBody::Body(body) => body,
            other => panic!("the `impl Live` block has no body: {other:?}"),
        };
        let mut doors: Vec<&str> = Vec::new();
        for item in &items {
            let name = item.name;
            let body = item.own_body();
            let hands_out = mentions(item.returns, "Live")
                || (mentions(item.returns, "Self") && impl_live.contains(&item.span.start));
            if name == "new" || !hands_out {
                continue;
            }
            doors.push(name);
            let first = |needles: &mut dyn Iterator<Item = (&'static str, usize)>| {
                needles
                    .filter_map(|(n, key)| tokens(body, n).next().map(|at| (at, n, key)))
                    .min()
            };
            let lookups = first(&mut LOOKUPS.into_iter());
            let builds = first(&mut CONSTRUCTIONS.into_iter().map(|n| (n, 0)));
            match (lookups, builds) {
                (None, _) => violations.push(format!(
                    "`{name}` hands out a `Live` and reaches no lookup this guard knows. \
                     The vocabulary is {LOOKUPS:?} — a door that resolves its key some \
                     other way is a spelling to add there deliberately, never one to pass \
                     unread."
                )),
                (Some((lookup, ..)), Some((build, ..))) if build < lookup => {
                    violations.push(format!(
                        "`{name}` builds a `Live` at line {} before it looks the key up \
                         at line {}",
                        line_of(src, item.span.start + build),
                        line_of(src, item.span.start + lookup),
                    ));
                }
                (Some((_, looked, key)), Some((_, built, _))) => {
                    let (resolved, wrapped) =
                        (argument(body, looked, key), argument(body, built, 0));
                    if resolved != wrapped {
                        violations.push(format!(
                            "`{name}` looks up `{}` and wraps `{}`: the proof it hands \
                             out is about a key it never resolved",
                            resolved.unwrap_or("<unreadable>"),
                            wrapped.unwrap_or("<unreadable>"),
                        ));
                    }
                }
                (Some(_), None) => {}
            }
        }

        // 3. Every construction site, credited to the item it stands in.
        let mut sites: Vec<(usize, &str)> = Vec::new();
        for needle in CONSTRUCTIONS {
            for at in tokens(src, needle) {
                // The innermost item holding the site: the scan yields
                // a host before the items declared inside it.
                match items.iter().rfind(|item| item.span.contains(&at)) {
                    Some(item) => sites.push((at, item.name)),
                    // The declaration itself, which part 1 reads.
                    None if src[..at].trim_end().ends_with("struct") => {}
                    None => violations.push(format!(
                        "`<no item>`: a `Live` is built at line {}, outside every item the \
                         scan read — nothing here can say which door it belongs to",
                        line_of(src, at)
                    )),
                }
            }
        }
        sites.sort_unstable();
        let builders = sites.into_iter().map(|(_, name)| name).collect();
        Reading {
            violations,
            doors,
            builders,
        }
    }

    /// **The guard the module header names.** The claim is stated
    /// there; this is how it is checked, and what a red says.
    ///
    /// The reader is the shared lexer's code-only view of this file, in
    /// which every comment and every literal is spaces — so a match is
    /// code, and the needles above, being literals, cannot answer for
    /// the row that spells them. The items come from `source_walk`'s
    /// item scan; `balanced_end` carves the field list and each call's
    /// arguments; `item_body` carves the `impl Live` block, which is
    /// what separates a `-> Self` that means a `Live` from one that
    /// means a `Body`.
    ///
    /// Every violation is collected before any is reported and each
    /// names the item it is about, so a red says which door and what it
    /// did rather than which assertion happened to fire first. An item
    /// declared inside a door's body is a row of its own, read apart
    /// from its host (`FnItem::own_body`), so a red names the item that
    /// did the thing.
    ///
    /// **What it cannot see**, all of it inherited from reading text:
    /// a lookup reached one hop away through a helper reads as no
    /// lookup (a red, which is the safe direction); the argument check
    /// compares SPELLINGS, so a rebinding between the lookup and the
    /// construction defeats it; a construction whose path no needle
    /// spells defeats every part — the type under another name
    /// (`type L = Live;` or `use … as L`, then `L::new(k)`), the tuple
    /// constructor named point-free (`.map(Self)`, which no spelling
    /// tells from the type), and a path a `macro_rules!` body assembles
    /// from fragments (`$t::new(k)` invoked with `Live`), where only a
    /// construction spelled whole is read; and `cfg` is not evaluated.
    ///
    /// **Which body the lookup read is not this guard's to know, and
    /// nothing catches it.** That `other.half_edges.get(he)` reads the
    /// body the `Live` is spliced into is a data-flow question, which
    /// `source_walk`'s module header rules out; a key proven against
    /// one body and spliced into another is the foreign-key hazard
    /// [`crate::body`]'s module docs record as unprotected, and no
    /// validator row pins that a splice of one is reported.
    #[test]
    fn every_door_that_hands_out_a_live_looks_up_first() {
        let path = src_root().join("live.rs");
        let text = std::fs::read_to_string(&path).expect("this module's own source reads back");
        let code = CodeOnly::of(&text);
        let Reading {
            mut violations,
            doors,
            builders,
        } = read_live_guard(&code);

        // 3. The doors and the construction sites are the listed ones.
        if doors != DOORS {
            violations.push(format!(
                "the items handing out a `Live` are {doors:?}, not {DOORS:?} — each owes a \
                 lookup before it builds, so a new door joins this list once it has one"
            ));
        }
        if builders != BUILDERS {
            violations.push(format!(
                "the items building a `Live` are {builders:?}, not {BUILDERS:?} — \
                 construction is the whole of what this file guards, so a new site joins \
                 that list only behind the lookup that earns it"
            ));
        }

        // 4. The compiler's half, restated over the rest of the crate.
        let mut saw_this_file = false;
        let needles = ["Live(", "Live::new"];
        for file in crate_sources() {
            if file == path {
                saw_this_file = true;
                continue;
            }
            // `holds`, since a search written here runs at this harness's opt-level.
            let may_build = |text: &str| needles.iter().any(|needle| holds(text, needle));
            let Some(other) = code_where(&file, may_build) else {
                continue;
            };
            for needle in needles {
                if tokens(other.as_str(), needle).next().is_some() {
                    violations.push(format!(
                        "{} builds a `Live` (`{needle}`): construction lives in live.rs \
                         alone, where every site stands beside the lookup that earns it",
                        file.display()
                    ));
                }
            }
        }
        assert!(
            saw_this_file,
            "the crate walk did not reach live.rs — the guard read nothing"
        );
        assert!(violations.is_empty(), "\n{}", violations.join("\n"));
    }

    /// **The guard's reading, on text that has something to get wrong.**
    /// `live.rs` holds no nested item and no point-free construction, so
    /// the guard's own row is green whichever way it reads them; this
    /// one is not.
    ///
    /// `door` looks its key up and hands a proof out through `of`, but
    /// hosts `forge`, which hosts `deeper`, which builds a `Live` from a
    /// bare key. Read by its whole text, `door` would build before it
    /// looks up; read by its own, it is clean, and the forgery reds
    /// under the name of the item two levels down that commits it — the
    /// innermost item holding the site, not the outermost. `point_free`
    /// looks up and then wraps through `.map(Live::new)`, which a
    /// needle ending in `(` never sees. `resolved` and `wrong_key` look
    /// up through `lookup`, whose key is its second argument: the first
    /// wraps that key and is clean, the second wraps another.
    #[test]
    fn the_guard_credits_each_act_to_the_innermost_item_that_commits_it() {
        let src = "
struct Live(K);
impl Live {
    const fn new(he: K) -> Self { Self(he) }
    fn of(body: &B, he: K) -> Option<Self> { body.half_edges.contains_key(he).then(|| Self::new(he)) }
}
fn door(body: &B, he: K) -> Option<Live> {
    fn forge(k: K) -> Live {
        fn deeper(k: K) -> Live { Live::new(k) }
        deeper(k)
    }
    body.half_edges.contains_key(he).then_some(())?;
    Live::of(body, he)
}
fn point_free(body: &B, he: K) -> Option<Live> {
    body.half_edges.contains_key(he).then_some(he).map(Live::new)
}
fn resolved(&self, he: K, from: F) -> Result<Live, E> {
    lookup(&self.half_edges, he, id, from)?;
    Ok(Live::new(he))
}
fn wrong_key(&self, he: K, other: K, from: F) -> Result<Live, E> {
    lookup(&self.half_edges, he, id, from)?;
    Ok(Live::new(other))
}
";
        let code = CodeOnly::of(src);
        let reading = read_live_guard(&code);
        let named: Vec<&str> = reading
            .violations
            .iter()
            .map(|v| v.split('`').nth(1).unwrap_or(v))
            .collect();
        assert_eq!(
            named,
            vec!["forge", "deeper", "point_free", "wrong_key"],
            "the violations are misattributed, or a nested item's act was read as its \
             host's, or the point-free construction went unseen: {:#?}",
            reading.violations
        );
        assert_eq!(
            reading.doors,
            vec![
                "of",
                "door",
                "forge",
                "deeper",
                "point_free",
                "resolved",
                "wrong_key"
            ],
            "a nested item was not read as a door of its own"
        );
        assert_eq!(
            reading.builders,
            vec!["new", "of", "deeper", "point_free", "resolved", "wrong_key"],
            "a construction site was credited to an item other than the innermost one \
             holding it"
        );
    }

    /// [`crate::fixtures::ops_two_ring_face`]'s face given a third ring,
    /// a triangle planted beside the hole: an outer cycle, then rings
    /// `[hole, tip, pocket]` — a cycle, a lone vertex, a cycle — so the
    /// lone-vertex ring sits between two cycle rings. Returns the body,
    /// the face, its loops in that order and the tip's point.
    fn three_ring_face() -> (Body<f64>, FaceKey, [LoopKey; 4], geom_core::Point3<f64>) {
        let tol = Tol::witness();
        let t = crate::fixtures::ops_two_ring_face(tol);
        let mut body = t.body;
        let LoopBoundary::Cycle { first } = body.get_loop(t.outer).unwrap().boundary else {
            panic!("the ringed face's outer loop is a cycle")
        };
        let z = body
            .get_point(
                body.get_vertex(body.get_half_edge(first).unwrap().start)
                    .unwrap()
                    .point,
            )
            .unwrap()
            .z;
        let rim =
            [(0.85, 0.4), (0.95, 0.5), (0.85, 0.6)].map(|(x, y)| geom_core::Point3::new(x, y, z));
        let pocket = crate::test_support_fixtures::plant_ring_face(&mut body, first, &rim, tol)
            .kill
            .ring;
        let rings = &body.get_face(t.face).unwrap().rings;
        assert_eq!(
            rings[..],
            [t.hole, t.tip, pocket],
            "fixture: the ring order"
        );
        assert_eq!(crate::validate::validate(&body), Ok(()), "fixture: valid");
        let LoopBoundary::Empty { vertex } = body.get_loop(t.tip).unwrap().boundary else {
            panic!("fixture: the tip is a lone-vertex ring")
        };
        let tip = *body
            .get_point(body.get_vertex(vertex).unwrap().point)
            .unwrap();
        (body, t.face, [t.outer, t.hole, t.tip, pocket], tip)
    }

    /// The face boundary iterator yields the outer loop, then the rings
    /// in `face.rings` order; each cycle loop's members are its own
    /// half-edges with their edges, and the lone-vertex ring yields
    /// exactly one `Isolated` member, its vertex at its point.
    #[test]
    fn the_face_boundary_yields_outer_then_rings_and_one_member_per_lone_vertex() {
        let (body, face, order, tip) = three_ring_face();
        let view = body.proven_face(face);
        let by_loop: Vec<_> = view.boundary_by_loop().collect();
        let keys: Vec<LoopKey> = by_loop.iter().map(|(lk, ..)| *lk).collect();
        assert_eq!(keys, order, "outer, then the rings in `face.rings` order");
        let roles: Vec<LoopRole> = by_loop.iter().map(|&(.., role)| role).collect();
        assert_eq!(
            roles,
            [
                LoopRole::Outer,
                LoopRole::Ring(0),
                LoopRole::Ring(1),
                LoopRole::Ring(2)
            ],
            "each loop's role is its place on the face"
        );
        for (lk, members, _) in &by_loop {
            match body.get_loop(*lk).unwrap().boundary {
                LoopBoundary::Empty { vertex } => match members[..] {
                    [BoundaryMember::Isolated { vertex: v, point }] => {
                        assert_eq!(v, vertex, "the lone vertex");
                        assert_eq!(
                            [point.x, point.y, point.z],
                            [tip.x, tip.y, tip.z],
                            "the lone vertex at its point"
                        );
                    }
                    _ => panic!("{lk:?}: a lone-vertex loop yields exactly one `Isolated`"),
                },
                LoopBoundary::Cycle { first } => {
                    let walk = body.loop_walk(first).closed("loop", first);
                    let hes: Vec<HalfEdgeKey> = members
                        .iter()
                        .map(|m| match *m {
                            BoundaryMember::Edge { edge, he, half, .. } => {
                                let ek = edge.key();
                                assert_eq!(half.edge, ek, "{he:?}: its own edge");
                                he
                            }
                            BoundaryMember::Isolated { .. } => {
                                panic!("{lk:?}: a cycle yields no `Isolated`")
                            }
                        })
                        .collect();
                    assert_eq!(hes, walk, "{lk:?}: the members are the loop's walk");
                }
            }
        }
        let flat: Vec<Option<VertexKey>> = view
            .boundary()
            .map(|m| match m {
                BoundaryMember::Isolated { vertex, .. } => Some(vertex),
                BoundaryMember::Edge { .. } => None,
            })
            .collect();
        let per_loop: Vec<Option<VertexKey>> = by_loop
            .iter()
            .flat_map(|(_, ms, _)| ms.iter())
            .map(|m| match m {
                BoundaryMember::Isolated { vertex, .. } => Some(*vertex),
                BoundaryMember::Edge { .. } => None,
            })
            .collect();
        assert_eq!(
            flat, per_loop,
            "the flat view is the by-loop view flattened"
        );
        assert_eq!(
            flat.iter().flatten().count(),
            1,
            "one lone vertex on the face"
        );
    }

    /// **`cycles` skips a lone-vertex ring, and the whole proof reads
    /// every loop**: the ring with no cycle yields none, and a half-edge
    /// claiming it is a stray the proof names.
    #[test]
    fn cycles_skip_a_lone_vertex_ring_and_the_whole_proof_reads_every_loop() {
        let (mut body, face, [outer, hole, tip, pocket], _) = three_ring_face();
        let view = body.proven_face(face);
        let keys: Vec<LoopKey> = view.cycles().map(|(lk, _)| lk).collect();
        assert_eq!(
            keys,
            [outer, hole, pocket],
            "the lone-vertex ring has no cycle"
        );
        let flat: Vec<HalfEdgeKey> = view.cycles().flat_map(|(_, c)| c).collect();
        assert_eq!(
            view.half_edges(),
            flat,
            "the half-edges are the cycles, in order"
        );
        body.half_edges_proven_whole([body.proven_face(face)]);
        let stray = body.half_edges.insert(HalfEdge {
            parent_loop: tip,
            ..scaffold()
        });
        let named = format!("{stray:?} claims loop {tip:?} and its cycle walk does not reach it");
        crate::review_d18::assert_torn_op_panics(
            "half_edges_proven_whole, a half-edge claiming the lone-vertex ring",
            &mut body,
            &[&named, crate::body::CYCLES_ARE_CLAIMANTS],
            |b| b.half_edges_proven_whole([b.proven_face(face)]),
        );
    }

    /// A member half-edge whose edge record is gone panics naming the
    /// half-edge's `edge` link and its premises, rather than skipping
    /// the member.
    #[test]
    fn the_face_boundary_panics_on_a_member_whose_edge_is_gone() {
        let (mut body, face, [outer, ..], _) = three_ring_face();
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("fixture: a cycle outer loop")
        };
        let ek = body.get_half_edge(first).unwrap().edge;
        body.edges.remove(ek);
        let named = format!(
            "{}'s edge names {}, which does not resolve",
            EntityId::HalfEdge(first),
            EntityId::Edge(ek)
        );
        crate::review_d18::assert_torn_op_panics(
            "FaceView::boundary, a dead edge",
            &mut body,
            &[&named, super::NAMES_ONLY_LIVE, super::OPERATORS_KEEP_LINKS],
            |b| b.proven_face(face).boundary().count(),
        );
    }

    /// A lone vertex whose point is gone panics naming the vertex's
    /// `point` link and its premises, rather than skipping the loop.
    #[test]
    fn the_face_boundary_panics_on_a_lone_vertex_whose_point_is_gone() {
        let (mut body, face, [_, _, tip, _], _) = three_ring_face();
        let LoopBoundary::Empty { vertex } = body.get_loop(tip).unwrap().boundary else {
            panic!("fixture: a lone-vertex ring")
        };
        let pk = body.get_vertex(vertex).unwrap().point;
        body.points.remove(pk);
        let named = format!("{}'s point names", EntityId::Vertex(vertex));
        crate::review_d18::assert_torn_op_panics(
            "FaceView::boundary, a dead point",
            &mut body,
            &[&named, super::NAMES_ONLY_LIVE, super::OPERATORS_KEEP_LINKS],
            |b| b.proven_face(face).boundary().count(),
        );
    }

    /// **A face's loops are spelled in one order, in one place**
    /// ([`crate::entity::Face::loop_keys`]): no statement in this crate
    /// chains a record's `outer` loop onto its `rings` but a type's own
    /// method over its own fields (`self.outer`). That chain is the shape
    /// every inline walk of a face's loops took; a walk of a body's face
    /// reads a [`FaceView`], and a reader
    /// that reports a miss itself reads `Face::loop_keys`.
    ///
    /// Blind to a walk that reads `outer` and `rings` in separate
    /// statements, which no shape of text tells from a read of the outer
    /// loop alone and then of the rings alone.
    #[test]
    fn a_faces_loops_are_walked_in_one_place() {
        let mut copies = Vec::new();
        for file in crate_sources() {
            let code = CodeOnly::of(&std::fs::read_to_string(&file).expect("a readable source"));
            for statement in code.as_str().split([';', '{', '}']) {
                let flat: String = statement.split_whitespace().collect();
                let holders = |field: &str| -> Vec<String> {
                    flat.match_indices(field)
                        .map(|(at, _)| at)
                        .filter(|&at| {
                            flat[at + field.len()..]
                                .chars()
                                .next()
                                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
                        })
                        .map(|at| {
                            let head = &flat[..at];
                            let start = head
                                .rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                                .map_or(0, |i| i + 1);
                            head[start..].to_owned()
                        })
                        .collect()
                };
                let (outer, rings) = (holders(".outer"), holders(".rings"));
                let chained = flat.contains("chain(")
                    && outer.iter().any(|h| h != "self" && rings.contains(h));
                if chained {
                    copies.push(format!("{}: {}", file.display(), statement.trim()));
                }
            }
        }
        assert!(
            copies.is_empty(),
            "a face's loops walked beside `Face::loop_keys` / `FaceView::loops`: \
             {copies:#?}"
        );
    }

    /// **The explicitly unchecked walk of a face's boundary is read only
    /// where a miss is reported**: [`Body::unchecked_face_boundary`] and
    /// its projections answer a torn loop `Err(loop)` rather than naming
    /// the hop, which is right only for a reader over a body no door has
    /// certified.
    #[test]
    fn the_unchecked_cycles_are_read_only_where_a_miss_is_reported() {
        const READERS: &[(&str, &str)] = &[
            ("live.rs", "the walks' home"),
            (
                "census.rs",
                "the tier-3 census hands an unwalkable loop back",
            ),
            (
                "link.rs",
                "the census's touch readers refuse an unwalkable loop as Corrupt",
            ),
            (
                "euler.rs",
                "find_half_edge is total by its contract, for hand construction",
            ),
            (
                "lineage.rs",
                "the snapshot is taken before a door's own checks run",
            ),
        ];
        let strays = read_outside(
            &["unchecked_face_boundary(", "unchecked_face_vertices("],
            READERS,
        );
        assert!(
            strays.is_empty(),
            "a face's cycles read unchecked outside a reader that reports a miss: {strays:#?}"
        );
    }

    /// **No code in this crate reads a face's surface through the public
    /// door** ([`Body::face_surface`]): inside the crate a face is read
    /// through a resolved [`FaceView`], so the door's `Result` is never
    /// a second spelling of [`Body::face`]'s.
    #[test]
    fn the_public_surface_door_is_read_only_outside_the_crate() {
        const READERS: &[(&str, &str)] = &[("body.rs", "the door itself")];
        let strays = read_outside(&["face_surface("], READERS);
        assert!(
            strays.is_empty(),
            "the public surface door read inside the crate: {strays:#?}"
        );
    }

    /// The crate sources outside `readers` whose code reads any of
    /// `reads`, as a method (`.read`) or by path (`::read`).
    fn read_outside(reads: &[&str], readers: &[(&str, &str)]) -> Vec<std::path::PathBuf> {
        let reads_one = |text: &str| {
            reads.iter().any(|read| {
                text.match_indices(read)
                    .any(|(at, _)| text[..at].ends_with('.') || text[..at].ends_with("::"))
            })
        };
        crate_sources()
            .into_iter()
            .filter(|f| {
                let p = f.to_string_lossy().replace('\\', "/");
                let p = p.rsplit("/src/").next().unwrap_or(&p).to_owned();
                if readers.iter().any(|(r, _)| p == *r) {
                    return false;
                }
                code_where(f, reads_one).is_some_and(|code| reads_one(code.as_str()))
            })
            .collect()
    }

    /// The code of `file`, or `None` where `may_hold` says its text as it
    /// stands holds none of what the caller looks for. Blanking a file
    /// ([`CodeOnly::of`]) is nearly all of a scan's cost, and only takes text
    /// away: a spelling that the text lacks, its code lacks.
    fn code_where(file: &std::path::Path, may_hold: impl Fn(&str) -> bool) -> Option<CodeOnly> {
        let text = std::fs::read_to_string(file).expect("a readable source file");
        may_hold(&text).then(|| CodeOnly::of(&text))
    }

    /// A declined cube and its first face, to tear.
    fn torn_cube() -> (Body<f64>, FaceKey) {
        let body = crate::test_support_fixtures::declined_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().unwrap().0;
        (body, face)
    }

    /// **A live face whose surface link no longer resolves is a kernel
    /// bug**, and [`FaceView::surface`] panics naming the link.
    #[test]
    #[should_panic(expected = "'s surface names")]
    fn a_views_surface_panics_on_a_dangling_link() {
        let (mut body, face) = torn_cube();
        let surface = body.get_face(face).unwrap().surface;
        body.surfaces.remove(surface);
        let _ = body.proven_face(face).surface();
    }

    /// **`FaceView::edges` panics on a torn loop or a torn mate**, the
    /// links its walk reads.
    #[test]
    #[should_panic(expected = "'s outer names")]
    fn face_edges_panic_on_a_torn_loop() {
        let (mut body, face) = torn_cube();
        let outer = body.get_face(face).unwrap().outer;
        body.loops.remove(outer);
        let _ = body.proven_face(face).edges();
    }

    #[test]
    fn face_edges_panic_on_a_torn_mate() {
        let (mut body, face) = torn_cube();
        let edge = body.proven_face(face).edges()[0];
        let claim = body.get_edge(edge.edge).unwrap().claim(edge.half).unwrap();
        assert_eq!(
            claim.mate, edge.mate,
            "fixture: the walk's mate is the edge's"
        );
        body.half_edges.remove(edge.mate);
        let named = format!(
            "{}'s {} names {}, which does not resolve",
            EntityId::Edge(edge.edge),
            claim.mate_field(),
            EntityId::HalfEdge(edge.mate)
        );
        crate::review_d18::assert_torn_op_panics(
            "FaceView::edges, a dead mate",
            &mut body,
            &[&named, super::NAMES_ONLY_LIVE, super::OPERATORS_KEEP_LINKS],
            |b| b.proven_face(face).edges().len(),
        );
    }

    /// **A stale face key is answered once, by its source**: through
    /// [`Body::proven_face`] it panics naming the key and the premise it
    /// breaks, through [`Body::linked_face`] naming the record that holds
    /// it, and through [`Body::face`] it is `None`, the caller's
    /// to refuse.
    #[test]
    fn a_stale_face_key_is_answered_by_its_source() {
        let (mut body, face) = torn_cube();
        let outer = body.get_face(face).unwrap().outer;
        assert!(body.face(face).is_some(), "a live face resolves");
        body.faces.remove(face);
        assert!(body.face(face).is_none(), "a passed stale key is None");
        let proven = format!(
            "{}, which this call minted and kept, resolved, or read out of a record, does not \
             resolve",
            EntityId::Face(face)
        );
        crate::review_d18::assert_torn_op_panics(
            "proven_face",
            &mut body,
            &[&proven, super::NAMES_ONLY_LIVE, super::OPERATORS_KEEP_LINKS],
            |b| b.proven_face(face).key(),
        );
        let linked = format!(
            "{}'s face names {}, which does not resolve",
            EntityId::Loop(outer),
            EntityId::Face(face)
        );
        crate::review_d18::assert_torn_op_panics(
            "linked_face",
            &mut body,
            &[&linked, super::NAMES_ONLY_LIVE, super::OPERATORS_KEEP_LINKS],
            |b| b.linked_face(face, EntityId::Loop(outer), "face").key(),
        );
    }

    /// **Production code reads the curve arena only through
    /// [`super::EdgeView`], or at one of the readers named here**, each a
    /// reader that refuses or reports its own miss on a body tier 1 has
    /// not vouched for, or the doors themselves. Swept over every crate
    /// that reads an edge's curve, test-only code (a test-only `cfg` on an
    /// item or on a file module) left out. A raw read anywhere else is a
    /// sixth hand-written ladder; a listed reader that no longer reads
    /// raw is a stale entry.
    ///
    /// What counts as a raw read is `get_curve_geom(` and every use of the
    /// `curves` field itself, broken across lines or not, so the arena
    /// handed on whole is seen as an entry looked up is. The doors that
    /// insert, remove, copy or walk every entry are therefore listed too:
    /// what they read is the arena, and no edge's view offers it.
    #[test]
    fn production_reads_an_edges_curve_only_through_the_view() {
        use crate::policy_lane::origin_census::production;
        /// `(file under crates/, fn)`: the raw curve-arena readers.
        const RAW: [(&str, &str); 27] = [
            ("topo/src/body.rs", "get_curve_geom"),
            ("topo/src/live.rs", "curve"),
            ("topo/src/transform.rs", "map_isometry"),
            ("topo/src/validate.rs", "certified_carrier"),
            ("topo/src/validate.rs", "closed_by_tier"),
            ("topo/src/validate.rs", "wraps"),
            ("topo/src/validate.rs", "tier3_local_checks_marked"),
            ("topo/src/census/curved.rs", "read"),
            // The census's wedge reading of a curved edge: an edge or a
            // curve it cannot read is `WedgeRefusal::Unread`.
            ("topo/src/census.rs", "curved_edge_at"),
            ("topo/src/props.rs", "edges_with_exits"),
            ("topo/src/euler_kill.rs", "kev_merge_moves"),
            ("mesh/src/boundary.rs", "edge_curve"),
            // The arena's own doors: an entry inserted, released or
            // re-stated, or every entry walked.
            ("topo/src/body.rs", "add_curve"),
            ("topo/src/body.rs", "add_null_curve"),
            ("topo/src/body.rs", "add_withheld_curve"),
            ("topo/src/body.rs", "remove_curve_if_orphaned"),
            ("topo/src/body.rs", "remove_surface_if_orphaned"),
            ("topo/src/body.rs", "release_curve"),
            ("topo/src/body.rs", "reap_surfaces"),
            ("topo/src/body.rs", "curves"),
            ("topo/src/euler.rs", "add_new_edge_curve"),
            ("topo/src/mirror.rs", "place_stated_images"),
            ("topo/src/revert.rs", "reverted"),
            ("topo/src/validate.rs", "tier1"),
            // The arena rebuilt or thinned, orphans and all.
            ("topo/src/carve.rs", "carve"),
            ("topo/src/copy_out.rs", "copied_out"),
            ("topo/src/graft.rs", "graft_solids_impl"),
        ];
        const DOOR: &str = "get_curve_geom(";
        const FIELD: &str = ".curves";
        let crates = src_root().join("../..");
        let read = |f: &std::path::Path| std::fs::read_to_string(f).expect("a readable source");
        let mut seen = std::collections::BTreeSet::new();
        let mut violations = Vec::new();
        let mut gated_any = false;
        for krate in ["topo", "mesh", "step-export", "editor-core", "sweep"] {
            let files = test_utils::source::rust_sources(&crates.join(krate).join("src"));
            let mut gated = std::collections::BTreeSet::new();
            for file in &files {
                let dir = match file.file_stem().and_then(|s| s.to_str()) {
                    Some("lib" | "mod") => {
                        file.parent().expect("a file has a directory").to_owned()
                    }
                    Some(stem) => file.with_file_name(stem),
                    None => continue,
                };
                let beside = file.parent().expect("a file has a directory");
                for name in production(&read(file)).1 {
                    gated.insert(dir.join(format!("{name}.rs")));
                    gated.insert(dir.join(&name));
                }
                // A test-only `#[path = "..."]` module: its file sits beside
                // its parent, under whatever name the attribute gives.
                let text = read(file);
                let lines: Vec<&str> = text.lines().collect();
                for (i, l) in lines.iter().enumerate() {
                    let Some(rest) = l.trim().strip_prefix("#[path = \"") else {
                        continue;
                    };
                    let test_only = lines[i.saturating_sub(3)..i]
                        .iter()
                        .any(|a| a.trim() == "#[cfg(test)]");
                    if let (true, Some(target)) = (test_only, rest.strip_suffix("\"]")) {
                        gated.insert(beside.join(target));
                    }
                }
            }
            gated_any |= !gated.is_empty();
            for file in &files {
                if gated.iter().any(|g| file.starts_with(g)) {
                    continue;
                }
                let code = production(&read(file)).0;
                let fns = test_utils::source::fn_items(&code).expect("every fn body closes");
                let shown = file
                    .strip_prefix(&crates)
                    .unwrap_or(file)
                    .display()
                    .to_string();
                for needle in [DOOR, FIELD] {
                    for (at, _) in code.match_indices(needle) {
                        if code[..at].trim_end().ends_with("fn") {
                            continue;
                        }
                        // A longer name, or the `curves()` accessor.
                        if needle == FIELD
                            && code[at + needle.len()..]
                                .starts_with(|c: char| c == '(' || c == '_' || c.is_alphanumeric())
                        {
                            continue;
                        }
                        let within = fns
                            .iter()
                            .filter(|(_, body)| body.contains(&at))
                            .min_by_key(|(_, body)| body.len())
                            .map_or("", |(name, _)| name.as_str());
                        if RAW.contains(&(shown.as_str(), within)) {
                            seen.insert((shown.clone(), within.to_owned()));
                        } else {
                            violations.push(format!(
                                "{shown}:{} (`{within}`) reads the curve arena raw (`{needle}`)",
                                test_utils::source::line(&code, at)
                            ));
                        }
                    }
                }
            }
        }
        assert!(
            gated_any,
            "the walk read no test-only module, so it cannot tell one"
        );
        for (file, within) in RAW {
            if !seen.contains(&(file.to_owned(), within.to_owned())) {
                violations.push(format!(
                    "{file} `{within}` is listed and reads no curve raw"
                ));
            }
        }
        assert!(
            violations.is_empty(),
            "an edge's curve is read through `EdgeView` (`Body::edge`, `proven_edge`, \
             `linked_edge`, `edge_views`); a raw read is listed here only for a reader that \
             reports its own miss:\n{}",
            violations.join("\n")
        );
    }
}
