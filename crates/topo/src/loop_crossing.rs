//! **Check 9's self-meeting arm**: a loop of a planar face may touch
//! itself and may not cross itself (`docs/DESIGN.md` `[topology.tiers]`,
//! "one region per face").
//!
//! **What is read.** The face's surface boundary in the loop: its edges
//! less those the face lies on both sides of, a vertex's corner running
//! past a dropped edge to the next kept one. Every two of those edges, or
//! parts of one, whose padded boxes meet ([`crate::boxes::edge_box`], or
//! the box of a part's own cover) are read through
//! [`geom_brep::curve_pair::meet`], each span named at its own vertices'
//! points. A meeting at an end of each on one point key is the loop's own
//! corner or a pinch the corner arm reads (`validate`'s
//! `pinch_corner_errors`). At every other meeting (a vertex inside an
//! edge, two vertices at one place on two keys, two edges' interiors) the
//! face's sectors beside the two passes are read against each other by
//! the corner arm's own reading
//! ([`crate::validate::TieReads::sector_holds`]). Where the two sectors
//! lie apart, or the two voids beside them do, the parts of the face
//! there lie apart and it covers nothing twice: a **touch**. Any other
//! two **cross**, and refuse. The corner arm asks more at a pinch on one
//! point key, that the sectors themselves lie apart: there the loop can
//! always take its corners in turn about the point, and a loop through an
//! edge's interior has no such choice. Along a run two edges share, their
//! two half-discs lie on one side of it (a crossing) or on its two sides
//! (a touch), which the ways the loop runs them say; the run's ends are
//! read as the meetings they are, and one left undecided beside the run
//! refuses as below. The ends are then read together ([`Squeezed`]): what
//! the touch squeezes to nothing between the two edges, void or face, is one
//! thing all along the run, and on along every run that goes on from it. Two
//! ends that ask for different things have the two edges change places
//! between them, and the loop crosses itself there though neither end says
//! so.
//!
//! **A touch is handed to the at-rest gate** ([`SelfTouch`],
//! [`crate::rest_facts::Coincidences`]), which refuses one no record
//! backs. Tier 3 keeps no fact of it.
//!
//! **What refuses undecided.** A decided meeting whose sectors do not
//! read, and two edges where the reader does not decide whether they
//! meet. Two edges that share a point key stand within the band of each
//! other beside it, so the reader may refuse them there. That stretch is
//! the corner's, whose sides the corner arm reads: the refusal stands
//! unless the two edges stand apart everywhere past it, or everywhere
//! where they share none ([`geom_brep::curve_pair::apart_past_ends`]:
//! two arcs of one circle whose carriers the reader does not decide to
//! be one). An end of either that is no corner of theirs is no part of
//! that stretch. Every meeting the reader decided before it refused is
//! read either way.
//!
//! **What passes beside a corner.** Along that stretch one edge may pass
//! over the other by less than the band's escalation, or leave the band by
//! less than the zero band and a sixteenth of the escalation and come back
//! into it on the side it left on, and nothing refuses: neither is a
//! crossing by the band (`curve_pair::beside`'s module docs and rows).
//!
//! **An edge against itself.** An edge that may meet itself is read as the
//! parts of it that run on ([`geom_brep::curve_pair::parts_that_run_on`]),
//! each against the others. Two parts beside each other share a cut, which
//! is no corner and no meeting. An edge with no such parts is undecided,
//! and says why ([`PartsUnread`]). A door that moves a face's edges reads
//! each one it moved so before it adopts the body ([`edge_meets_itself`]).
//!
//! **A pair the reader walks** ([`walked`]: a spiric, NURBS or
//! periodic carrier) is asked first whether it stands apart, which the
//! walk cannot show of two long edges close beside each other. Where it
//! meets, the sectors are read where the two edges run level
//! ([`geom_brep::curve_pair::beside_a_touch`]), since the walk names a point
//! beside a touch and the sides there cross. Where two smooth edges meet at
//! no angle, touching or crossing at an inflection, or meet twice within
//! reach of the band, the walk does not settle and the pair is undecided
//! (`work/restfront/a-kiss-of-two-smooth-splines-on-one-loop-is-undecided.md`).
//!
//! Two loops of one face meeting are check 9's ring arms'.

use std::collections::BTreeMap;

use geom::CurveKind;
use geom::cover::Cover;
use geom_brep::curve_pair::{
    AsOne, Hit, MeetFault, MeetRefusal, MeetUnread, Meeting, Meetings, PartsUnread, Sense, Span,
    SpanEnd, walked,
};
use geom_core::k_stats::{CandidateRead, SearchSite, Wanting, read_candidate};
use geom_core::{Band, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
use crate::geometry::PointKey;
use crate::live::{CycleLoop, proven};
use crate::rest_facts::SelfTouch;
use crate::separating::{ranges_apart, world_axes};
use crate::validate::{CensusContact, Sector, SectorUnread, TieReads};

/// Why whether a face's boundary crosses itself could not be decided: by
/// tier 3 ([`crate::ValidationError::LoopSelfMeetingUndecided`]), or by a
/// door that moved an edge of it
/// ([`crate::ReplaceFaceError::MovedEdgeItselfUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `TieRefused` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller, of the validator or of an offset or
/// a shell, who must tell apart a meeting in band from a reading that did
/// not finish**: a tolerance may decide the first and not the others, and
/// today that caller reads which one out of the sentence. When the façade
/// carries it, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SelfMeetingUnread {
    /// A decision fell in the band's gap: whether the two parts meet, or
    /// which side of one the other leaves along.
    Escalated(Indeterminate),
    /// The meeting reader did not run to an answer, and no margin says
    /// how far it was.
    Unread(MeetUnread),
    /// An edge that may meet itself has no parts to be read against each
    /// other.
    NoParts(PartsUnread),
    /// The two parts meet and leave along one ray, and how they part one
    /// order down is not decided.
    Tied(crate::TieRefused),
    /// The two parts meet where the side of one is not read: a corner
    /// whose own two sides leave along one carrier.
    Unsided,
}

impl SelfMeetingUnread {
    /// The margin that decided nothing, where it was read: a tolerance may
    /// decide it.
    pub(crate) fn margin(&self) -> Option<Indeterminate> {
        match *self {
            Self::Escalated(source) => Some(source).filter(|s| !s.margin.is_invalid()),
            Self::Unread(_) | Self::NoParts(_) | Self::Tied(_) | Self::Unsided => None,
        }
    }
}

/// What the arm found on one loop.
pub(crate) enum SelfMeeting {
    /// The two parts cross.
    Crosses([Cell; 2]),
    /// Whether the two parts cross could not be decided, and no crossing
    /// was found.
    Undecided([Cell; 2], SelfMeetingUnread),
}

/// The arm's broad-phase query. A pair `[k, m]` is of one loop's edges, or
/// parts of them, so its places are that loop's alone: the search opens
/// again for each edge of each loop, and its place in the record tells two
/// loops' pairs apart.
pub(crate) const LOOP_EDGE_PAIRS: SearchSite = SearchSite::new(
    "validate_loop_edge_pairs",
    "the edges of one loop whose boxes meet an edge's",
);

/// One edge of the loop's surface boundary as the arm reads it, or a part
/// of one that may meet itself ([`geom_brep::curve_pair::parts_that_run_on`]).
struct Read<'a, T: geom_core::Real> {
    he: HalfEdgeKey,
    edge: EdgeKey,
    span: Span<'a, T>,
    straight: bool,
    /// Whether the loop runs the edge from its start to its stop.
    forward: bool,
    /// What stands at the span's start and stop.
    ends: [ReadEnd; 2],
    /// Of a part, the ranges of its cover along the world axes, from the
    /// edge's own start.
    ranges: Option<[(T, T); 3]>,
}

/// What stands at an end of a [`Read`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadEnd {
    /// The edge's own vertex, with its point key.
    Vertex(VertexKey, PointKey),
    /// The cut between two parts of one edge, the `k`th from its start.
    Cut(EdgeKey, usize),
}

impl ReadEnd {
    fn vertex(self) -> Option<(VertexKey, PointKey)> {
        match self {
            Self::Vertex(vertex, point) => Some((vertex, point)),
            Self::Cut(..) => None,
        }
    }

    /// Whether the two are one place: a point key, or a cut.
    fn same_place(self, other: Self) -> bool {
        match (self, other) {
            (Self::Vertex(_, p), Self::Vertex(_, q)) => p == q,
            (x, y) => x == y,
        }
    }
}

impl<T: geom_core::Real> Read<'_, T> {
    fn end(&self, end: SpanEnd) -> ReadEnd {
        match end {
            SpanEnd::Start => self.ends[0],
            SpanEnd::Stop => self.ends[1],
        }
    }

    /// The ends of each at which the two stand on one point key, or on the
    /// cut between them.
    fn shared_ends(&self, other: &Self) -> Vec<(SpanEnd, SpanEnd)> {
        const ENDS: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
        ENDS.into_iter()
            .flat_map(|x| ENDS.map(|y| (x, y)))
            .filter(|&(x, y)| self.end(x).same_place(other.end(y)))
            .collect()
    }

    /// The box of what it runs over.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a box builder, its cover's
    // bracketed box
    fn boxed(&self, body: &Body<T>, pad: f64) -> bvh::Aabb
    where
        T: geom_core::Decide + geom_core::Bounds,
    {
        if self.ends.iter().all(|end| end.vertex().is_some()) {
            // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
            return crate::boxes::edge_box(body, self.edge, pad);
        }
        // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
        crate::boxes::cover_box(&self.covered(), pad)
    }

    /// The cover of what it runs over, off its own span.
    fn covered(&self) -> Result<Cover<T>, crate::cover::EdgeUncovered>
    where
        T: geom_core::Decide,
    {
        let (carrier, (t0, t1)) = (self.span.carrier(), self.span.params());
        let ends = (carrier.eval(t0), carrier.eval(t1));
        let window = geom::cover::ParamWindow::new(t0, t1);
        // cover-reader: prunes — two parts whose covers clear are never handed to the meeting reader: a bigger cover costs a pair the exact reading
        crate::cover::edge_cover_over(carrier, window, ends)
    }

    /// Whether this and `other` are two parts of one edge that a world axis
    /// parts, whose covers' ranges along it are read once for each. The one
    /// prune of an edge read against itself, for every reader of it.
    fn parted_from(&self, other: &Self, band: Band) -> bool
    where
        T: geom_core::Decide,
    {
        let both = self.ranges.iter().zip(&other.ranges);
        self.edge == other.edge
            && Wanting::reading(
                "two parts whose covers are not shown apart are read against each other, and that reading answers",
                || {
                    both.flat_map(|(a, b)| a.iter().zip(b))
                        .any(|(&a, &b)| ranges_apart(a, b, 0.0, band))
                },
            )
            .0
    }

    /// It cut into `parts`, its vertices' points `at`.
    fn parts(&self, parts: &[(T, T)], at: [Point3<T>; 2], band: Band) -> Vec<Self>
    where
        T: geom::StoresFoot,
    {
        let last = parts.len();
        let part = |(k, &run): (usize, &(T, T))| {
            let mut span = Span::new(self.span.carrier(), run);
            let mut ends = [k, k + 1].map(|cut| ReadEnd::Cut(self.edge, cut));
            if k == 0 {
                span = span.joined(SpanEnd::Start, at[0], band);
                ends[0] = self.ends[0];
            } else {
                span = span.ending_at_cut(SpanEnd::Start);
            }
            if k + 1 == last {
                span = span.joined(SpanEnd::Stop, at[1], band);
                ends[1] = self.ends[1];
            } else {
                span = span.ending_at_cut(SpanEnd::Stop);
            }
            let mut part = Self {
                span,
                ends,
                ..*self
            };
            if last > 1 {
                let cover = part.covered().ok();
                part.ranges = cover
                    .map(|cover| world_axes().map(|axis| cover.range_along(at[0], axis.get())));
            }
            part
        };
        parts.iter().enumerate().map(part).collect()
    }

    /// The meeting of this and `other` in the plane of `normal`, with the
    /// fault that leaves it open, where one does. Two parts of one edge that
    /// are parted ([`Self::parted_from`]) have none.
    fn meeting(&self, other: &Self, normal: Vec3<T>, band: Band) -> MeetingRead<T>
    where
        T: geom::StoresFoot,
    {
        if self.parted_from(other, band) {
            return (Ok(crate::census::no_meetings()), None);
        }
        crate::census::meet_or_apart_unlogged(
            &self.span,
            &other.span,
            Some((&self.shared_ends(other), Some(normal))),
            crate::census::MeetingAsked::Whole,
            band,
        )
    }

    /// Whether `m`, a meeting of this and `other`, is at an end of each that
    /// is one place: the loop's own corner, the corner arm's pinch, or the
    /// cut between two parts of one edge.
    fn joined_at(&self, other: &Self, m: &Meeting<T>) -> bool {
        self.one_place(other, [m.on_a, m.on_b])
    }

    /// Whether `hits`, a place on this and on `other`, are an end of each and
    /// one place.
    fn one_place(&self, other: &Self, hits: [Hit<T>; 2]) -> bool {
        matches!(hits, [Hit::End(x), Hit::End(y)]
            if self.end(x).same_place(other.end(y)))
    }

    /// The cell that `hit`, a place on this, lies on: the vertex at an end,
    /// with its point key, or the edge.
    fn cell(&self, hit: Hit<T>) -> (Cell, Option<PointKey>) {
        match hit {
            Hit::End(end) => self.end(end).vertex(),
            Hit::On { .. } => None,
        }
        .map_or((Cell::Edge(self.edge), None), |(vertex, key)| {
            (Cell::Vertex(vertex), Some(key))
        })
    }
}

/// What two edges' reading against each other came to ([`Read::meeting`]).
type MeetingRead<T> = (Result<Meetings<T>, MeetRefusal<T>>, Option<MeetFault>);

/// The edge of `he` as the arm reads it: the parts of it that run on, or,
/// where it is not shown to be made of such parts, the whole of it and why
/// not. `None` for an edge with no certified curve, which is check 2's.
fn edge_reads<T: geom::StoresFoot>(
    body: &Body<T>,
    he: HalfEdgeKey,
    band: Band,
) -> Option<(Vec<Read<'_, T>>, Option<PartsUnread>)> {
    let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let curve = body.proven_edge(edge).certified()?;
    let (from, to) = crate::query::edge_ends(body, edge);
    let ends =
        [from, to].map(|v| ReadEnd::Vertex(v, proven(&body.vertices, v, EntityId::Vertex).point));
    let at = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(edge), "end"));
    let span = Span::new(curve.carrier(), curve.params())
        .joined(SpanEnd::Start, at[0], band)
        .joined(SpanEnd::Stop, at[1], band);
    let read = Read {
        he,
        edge,
        span,
        straight: curve.carrier().kind() == CurveKind::Line,
        forward: body.proven_edge(edge).record().he_plus == he,
        ends,
        ranges: None,
    };
    Some(
        match geom_brep::curve_pair::parts_that_run_on(&span, band) {
            Ok(parts) => (read.parts(&parts, at, band), None),
            Err(why) => (vec![read], Some(why)),
        },
    )
}

/// **Whether the edge of `he` meets itself**, on a flat face of normal
/// `normal` that `he` bounds, by the arm's own reading of it (module docs,
/// "An edge against itself").
///
/// A touch is a meeting here as a crossing is. The at-rest gate passes one
/// that a record backs, and a door reads no record: one that an operand held
/// of its unmoved edge refuses with the rest, as a touch of two moved edges
/// does.
pub(crate) fn edge_meets_itself<T: geom::StoresFoot>(
    body: &Body<T>,
    he: HalfEdgeKey,
    normal: Vec3<T>,
    band: Band,
) -> ItselfRead {
    if on_both_sides(body, he) {
        return ItselfRead::OnBothSides;
    }
    let Some((reads, unshown)) = edge_reads(body, he, band) else {
        return ItselfRead::Uncertified;
    };
    if let Some(why) = unshown {
        return ItselfRead::Open(SelfMeetingUnread::NoParts(why));
    }
    let mut open: Option<SelfMeetingUnread> = None;
    for (k, b) in reads.iter().enumerate() {
        for a in &reads[..k] {
            let (met, fault) = a.meeting(b, normal, band);
            let met = met.unwrap_or_else(MeetRefusal::so_far);
            let one = matches!(met.as_one(), AsOne::One { .. });
            if one || met.points.iter().any(|m| !a.joined_at(b, m)) {
                return ItselfRead::Meets;
            }
            if let Some(fault) = fault {
                let why = meeting_open(fault, [a.edge, b.edge]);
                if open.is_none_or(|kept| kept.margin().is_none() && why.margin().is_some()) {
                    open = Some(why);
                }
            }
        }
    }
    open.map_or(ItselfRead::Clear, ItselfRead::Open)
}

/// What reading an edge against itself came to ([`edge_meets_itself`]).
#[derive(Debug)]
pub(crate) enum ItselfRead {
    /// It meets itself nowhere but at its own ends.
    Clear,
    /// It meets itself away from them.
    Meets,
    /// Whether it does is left open.
    Open(SelfMeetingUnread),
    /// Not read: the face lies on both sides of it, so it is no part of the
    /// face's surface boundary.
    OnBothSides,
    /// Not read: it has no certified curve, which is check 2's to refuse.
    Uncertified,
}

/// Why the meeting of `edges` is left open by `fault`.
pub(crate) fn meeting_open(fault: MeetFault, [a, b]: [EdgeKey; 2]) -> SelfMeetingUnread {
    match crate::census::meeting_unread(fault, format_args!("loop edges {a:?} and {b:?}")) {
        Ok(why) => SelfMeetingUnread::Unread(why),
        Err(diag) => SelfMeetingUnread::Escalated(diag),
    }
}

/// Whether the face of `he` lies on both sides of its edge.
fn on_both_sides<T: geom_core::Real>(body: &Body<T>, he: HalfEdgeKey) -> bool {
    let mate = crate::validate::mate(body, he)
        .unwrap_or_else(|| unreachable!("a proven loop's half-edge {he:?} has a mate"));
    body.face_of_half_edge(mate) == body.face_of_half_edge(he)
}

/// The loop's kept half-edges in cycle order, each with the kept one
/// before it at its start ([`surface_boundary`]).
type Kept = Vec<(HalfEdgeKey, HalfEdgeKey)>;

/// **The face's surface boundary in `lp`**: each half-edge of the loop
/// whose edge the face does not lie on both sides of, with the one that
/// arrives at its start, past every dropped edge between them.
fn surface_boundary<T: geom_core::Real>(lp: CycleLoop<'_, T>) -> Kept {
    let body = lp.body();
    let mate = |he| {
        crate::validate::mate(body, he)
            .unwrap_or_else(|| unreachable!("a proven loop's half-edge {he:?} has a mate"))
    };
    let dropped = |he| on_both_sides(body, he);
    lp.cycle()
        .into_iter()
        .filter(|&he| !dropped(he))
        .map(|he| {
            let mut before = proven(&body.half_edges, he, EntityId::HalfEdge).prev;
            // Back along a dropped edge to the same vertex: ends at a kept
            // half-edge, `he` itself at worst, since stepping is a
            // permutation of the half-edges arriving here.
            while dropped(before) {
                before = proven(&body.half_edges, mate(before), EntityId::HalfEdge).prev;
            }
            (he, before)
        })
        .collect()
}

/// What one meeting of two edges came to ([`Arm::meeting`]).
#[derive(Clone, Copy)]
enum At {
    /// The loop's own corner, or a pinch the corner arm reads: nothing this
    /// arm looks for.
    Corner,
    /// The two parts touch there.
    Touch,
    /// Whether the two parts cross there was not decided.
    Open,
    /// The two parts cross.
    Crosses([Cell; 2]),
}

/// **What two parts of the boundary that touch may have between them**,
/// squeezed to nothing: the void, where the face's two sectors lie apart, or
/// the face, where the two voids do. Both where each part's sides run along
/// the other, which leaves it to the places the run goes on to. `None` where
/// it was not read, and `why` says why the first such was not.
#[derive(Clone, Copy)]
struct Squeezed {
    void: Option<bool>,
    face: Option<bool>,
    why: Option<SelfMeetingUnread>,
}

impl Squeezed {
    /// Nothing asked: the loop's own corner, where the boundary folds back
    /// along itself and its sides may stand either way.
    const EITHER: Self = Self {
        void: Some(true),
        face: Some(true),
        why: None,
    };
    /// Nothing: the two cross there.
    const NEITHER: Self = Self {
        void: Some(false),
        face: Some(false),
        why: None,
    };

    /// Not read.
    const fn unread(why: Option<SelfMeetingUnread>) -> Self {
        Self {
            void: None,
            face: None,
            why,
        }
    }

    /// What may stand at both places.
    fn and(self, other: Self) -> Self {
        let both = |a, b| match (a, b) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        };
        Self {
            void: both(self.void, other.void),
            face: both(self.face, other.face),
            why: self.why.or(other.why),
        }
    }

    /// Whether anything can stand between the two, `None` where that is not
    /// decided.
    fn stands(self) -> Option<bool> {
        match (self.void, self.face) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        }
    }
}

/// Where one of two edges stands at an end of their run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// With the two edges of the corner that the loop turns there, which one
    /// vertex does not say where the loop passes it twice. `None` at a cut,
    /// and where the edge has both its ends there.
    End(ReadEnd, Option<[EdgeKey; 2]>),
    Inside(EdgeKey),
}

/// Runs of the boundary along itself that go on from one another.
struct Chain {
    /// Two edges that run along each other in it.
    cells: [Cell; 2],
    /// Where its runs end, the two edges in either order.
    ends: Vec<[Spot; 2]>,
    /// What may stand between the two sides all along it.
    between: Squeezed,
}

/// The arm on one loop: what it reads, and what it has found.
struct Arm<'a, 'b, T: geom_core::Real> {
    body: &'a Body<T>,
    ties: &'b TieReads<'a, T>,
    normal: Vec3<T>,
    band: Band,
    /// The loop's corners at each point key.
    corners: BTreeMap<PointKey, Vec<Sector<T>>>,
    /// What each place at a vertex came to, for every pair that has it.
    read: BTreeMap<[Cell; 2], At>,
    touches: Vec<SelfTouch>,
    /// The runs found so far, those that share an end as one.
    chains: Vec<Chain>,
    undecided: Option<SelfMeeting>,
}

/// **Whether loop `lp` of a planar face with outward normal `normal`
/// crosses itself** (module docs), and each touch it makes. The first
/// crossing found is reported over an undecided pair, and the first
/// undecided pair only where no crossing is found. An edge in `refused`
/// is one check 2 refused, whose carrier does not reach its vertices, and
/// is not read.
///
/// # Panics
///
/// Where the reader faults ([`geom_brep::curve_pair::MeetKind::Fault`]): a carrier it misread,
/// or two of its readings contradicting, which no body reaches.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: check 9's broad phase over one loop's
// edges, as over a face's rings (argued beside topo::census in geom-core real.rs)
pub(crate) fn loop_self_meetings<T: geom_brep::ScalarLanes + geom_core::Bounds>(
    lp: CycleLoop<'_, T>,
    normal: Vec3<T>,
    ties: &TieReads<'_, T>,
    refused: &[EdgeKey],
    band: Band,
) -> (Option<SelfMeeting>, Vec<SelfTouch>) {
    let body = lp.body();
    let kept = surface_boundary(lp);
    let mut reads: Vec<Read<'_, T>> = Vec::new();
    let mut unshown = Vec::new();
    for &(he, _) in &kept {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        if refused.contains(&edge) {
            continue;
        }
        // An edge not shown to be made of parts that run on is read whole
        // against the others, and against itself not at all.
        if let Some((parts, why)) = edge_reads(body, he, band) {
            reads.extend(parts);
            unshown.extend(why.map(|why| (edge, why)));
        }
    }
    let pad = crate::boxes::sweep_pad(band);
    let boxes: Vec<bvh::Aabb> = reads.iter().map(|r| r.boxed(body, pad)).collect();
    let tree = bvh::Bvh::build(&boxes);
    let mut arm = Arm {
        body,
        ties,
        normal,
        band,
        corners: corners(body, &kept, band),
        read: BTreeMap::new(),
        touches: Vec::new(),
        chains: Vec::new(),
        undecided: None,
    };
    arm.unsided_pinches();
    for (edge, why) in unshown {
        arm.undecide([Cell::Edge(edge); 2], SelfMeetingUnread::NoParts(why));
    }
    for (k, own) in boxes.iter().enumerate() {
        for m in tree.searched(LOOP_EDGE_PAIRS, own) {
            let (a, b) = (&reads[m], &reads[k]);
            // The two lines of a corner are no candidate: they meet again
            // nowhere, and one back along the other is a coincidence tier 3
            // has handed on (`crate::tied_vertex`). Two lines from one vertex
            // that the loop passes twice may run along each other on the way
            // through a crossing.
            if m >= k || (a.straight && b.straight && arm.at_one_corner(a, b)) {
                continue;
            }
            let crossed = read_candidate(LOOP_EDGE_PAIRS, [k, m], || arm.pair(a, b));
            if let Some(cells) = crossed {
                return (Some(SelfMeeting::Crosses(cells)), Vec::new());
            }
        }
    }
    if let Some(cells) = arm.chains_cross() {
        return (Some(SelfMeeting::Crosses(cells)), Vec::new());
    }
    (arm.undecided, arm.touches)
}

/// The corners of `kept` at each point key.
fn corners<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    kept: &Kept,
    band: Band,
) -> BTreeMap<PointKey, Vec<Sector<T>>> {
    let mut at: BTreeMap<PointKey, Vec<Sector<T>>> = BTreeMap::new();
    for &(he, before) in kept {
        let vertex = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        let point = proven(&body.vertices, vertex, EntityId::Vertex).point;
        let side = |he| crate::validate::side(body, he, band);
        if let (Some(out), Some(back)) =
            (side(he), crate::validate::mate(body, before).and_then(side))
        {
            at.entry(point)
                .or_default()
                .push(Sector::of_corner((vertex, [out, back])));
        }
    }
    at
}

impl<T: geom::StoresFoot> Arm<'_, '_, T> {
    /// Keeps the first undecided meeting.
    fn undecide(&mut self, cells: [Cell; 2], why: SelfMeetingUnread) {
        self.undecided
            .get_or_insert(SelfMeeting::Undecided(cells, why));
    }

    /// **A pinch on one point key with a side not read** is undecided
    /// here: the corner arm, which reads every other one, is silent on it.
    fn unsided_pinches(&mut self) {
        let found = self.corners.values().find_map(|at| {
            let [first, second, ..] = at.as_slice() else {
                return None;
            };
            at.iter()
                .any(Sector::unsided)
                .then(|| [first, second].map(Sector::cell))
        });
        if let Some(cells) = found {
            self.undecide(cells, SelfMeetingUnread::Unsided);
        }
    }

    /// Two edges of the loop read against each other: the two parts that
    /// cross, where they do, beside the pair as the search's candidate. It
    /// stands where they meet or run together away from their own corners,
    /// is clear where they are decided to do neither, and is unread where
    /// whether they meet, or cross where they do, is left open.
    ///
    /// A meeting at a vertex is read by the first pair that has it, and what
    /// it came to is every later pair's answer too ([`Self::read`]): found or
    /// left open, none of them is clear, so the first one's record, which
    /// holds the reading, is whole in every run.
    fn pair(&mut self, a: &Read<'_, T>, b: &Read<'_, T>) -> (CandidateRead, Option<[Cell; 2]>) {
        let (met, fault) = a.meeting(b, self.normal, self.band);
        let mut open = fault.is_some();
        if let Some(fault) = fault {
            let edges = [a.edge, b.edge];
            self.undecide(edges.map(Cell::Edge), meeting_open(fault, edges));
        }
        let met = met.unwrap_or_else(MeetRefusal::so_far);
        let shared = match met.as_one() {
            AsOne::Two => None,
            AsOne::One { sense, .. } => Some(sense),
        };
        // Two parts of one edge along each other: the edge turns back on
        // itself, and no side of it is read. The reader names no such run
        // today, since the parts of a spline share no parameters; it stands
        // because the run's reading below would find any edge along itself.
        if shared.is_some() && a.edge == b.edge {
            let alike = SelfMeetingUnread::Tied(crate::TieRefused::CurveAlike);
            self.undecide([Cell::Edge(a.edge); 2], alike);
            return (CandidateRead::Unread, None);
        }
        let run = shared.and_then(|sense| match self.shared_run(a, b) {
            Some(on_run) => on_run.map(|on_run| (sense, on_run)),
            None => {
                open = true;
                None
            }
        });
        if let Some((sense, on_run)) = run {
            // The face's half-disc lies on one side of each run as the
            // loop runs it.
            if (a.forward == b.forward) == (sense == Sense::Same) {
                let cells = [Cell::Edge(a.edge), Cell::Edge(b.edge)];
                return (CandidateRead::Stands, Some(cells));
            }
            let [a, b] = crate::census::ordered(a.edge, b.edge);
            self.touch(CensusContact::EdgeEdgeOverlap { a, b }, on_run);
        }
        let mut found = run.is_some();
        // A point of the run inside both edges is no meeting of its own; one
        // beside the run is, which two parts that run on do not have today.
        let on_the_run = |m: &&Meeting<T>| {
            run.is_some() && matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. }))
        };
        let beside = met.every().skip(met.points.len());
        for m in met.points.iter().filter(|m| !on_the_run(m)).chain(beside) {
            match self.meeting(a, b, m) {
                At::Corner => {}
                At::Touch => found = true,
                At::Open => open = true,
                At::Crosses(cells) => return (CandidateRead::Stands, Some(cells)),
            }
        }
        if let (Some((sense, _)), Some(on)) = (run, met.points.first()) {
            for chain in self.runs(a, b, sense, on) {
                self.go_on(chain);
            }
        }
        let read = if open {
            CandidateRead::Unread
        } else if found {
            CandidateRead::Stands
        } else {
            CandidateRead::Clear
        };
        (read, None)
    }

    /// Where two edges read as one curve run along each other for a
    /// length, a point of the run as the census reads an overlap: two arcs
    /// of one circle may share its curve and meet at their ends alone, which
    /// is `Some(None)`; `None` where that is not decided. The
    /// gate backs the touch by the census's record, so its reading says
    /// whether there is one. Of two lines within the zero of each other over
    /// their overlap that each go on past the other's end, it may read none
    /// ([`crate::census::line_overlap`]): the run's middle is then a meeting
    /// like any other.
    fn shared_run(&self, a: &Read<'_, T>, b: &Read<'_, T>) -> Option<Option<Point3<T>>> {
        if a.straight && b.straight {
            // `None` too where a reading escalated, which is on the log.
            Some(crate::census::line_overlap(
                self.body, a.edge, b.edge, self.band,
            ))
        } else {
            let met = crate::census::curved_meeting(self.body, a.edge, b.edge, self.band)?;
            Some(crate::census::one_curve(Some(met)).map(|met| met.point))
        }
    }

    /// **The runs of `a` along `b`**, which run together at `on`, each with
    /// what its ends ask. A run ends where an end of one of the two lies on the
    /// other, which the reader does not list: each end is asked here.
    ///
    /// Two edges run together once, but for two arcs of one circle that go all
    /// round it between them: each may run along the other at both its ends, and
    /// those are two runs, which ask nothing of each other. A run goes from
    /// where one of the two starts, as the run goes, to where one stops; so
    /// where the start of one is the stop of the other there is no run, and they
    /// touch at a point.
    fn runs(&self, a: &Read<'_, T>, b: &Read<'_, T>, sense: Sense, on: &Meeting<T>) -> Vec<Chain> {
        let near = [a.span.at(on.on_a), b.span.at(on.on_b)];
        let mut start = Squeezed::EITHER;
        let mut lies = |read: &Read<'_, T>, q, near| {
            let hit = read.span.contact(q, near, self.band);
            hit.unwrap_or_else(|why| {
                let why = meeting_open(why.into(), [a.edge, b.edge]);
                start = start.and(Squeezed::unread(Some(why)));
                None
            })
        };
        let sides = [SpanEnd::Start, SpanEnd::Stop];
        let mut ends = Vec::new();
        for (end, (_, q)) in sides.into_iter().zip(a.span.ends()) {
            ends.extend(lies(b, q, near[1]).map(|hit| [Hit::End(end), hit]));
        }
        for (end, (_, q)) in sides.into_iter().zip(b.span.ends()) {
            // An end of both is there already.
            let hit = lies(a, q, near[0]).filter(|hit| matches!(hit, Hit::On { .. }));
            ends.extend(hit.map(|hit| [hit, Hit::End(end)]));
        }
        // The end of `b` that a run from the start of `a` stops at.
        let stops = match sense {
            Sense::Same => SpanEnd::Stop,
            Sense::Opposite => SpanEnd::Start,
        };
        ends.retain(|hits| match hits {
            [Hit::End(x), Hit::End(y)] => (*x == SpanEnd::Start) != (*y == stops),
            _ => true,
        });
        let chain = |ends: Vec<[Hit<T>; 2]>| {
            let spot = |read: &Read<'_, T>, hit| match hit {
                Hit::End(end) => {
                    let end = read.end(end);
                    let corner = (end.vertex()).and_then(|(_, key)| self.corner_of(read.edge, key));
                    Spot::End(
                        end,
                        corner.map(|corner| corner.sides.each_ref().map(|s| s.edge)),
                    )
                }
                Hit::On { .. } => Spot::Inside(read.edge),
            };
            Chain {
                cells: [Cell::Edge(a.edge), Cell::Edge(b.edge)],
                between: (ends.iter()).fold(start, |all, &hits| all.and(self.asked(a, b, hits))),
                ends: (ends.into_iter())
                    .map(|[x, y]| [spot(a, x), spot(b, y)])
                    .collect(),
            }
        };
        if ends.len() < 4 {
            return vec![chain(ends)];
        }
        let (first, second) = ends.into_iter().partition(|[x, y]| {
            matches!(x, Hit::End(SpanEnd::Start)) || matches!(y, Hit::End(y) if *y == stops)
        });
        vec![chain(first), chain(second)]
    }

    /// The corner that `edge` is a side of at point key `key`; `None` where it
    /// is not one: an edge from the point back to it, or a side not read.
    fn corner_of(&self, edge: EdgeKey, key: PointKey) -> Option<&Sector<T>> {
        let mut own = (self.corners.get(&key)?.iter()).filter(|corner| corner.has_side(edge));
        own.next().filter(|_| own.next().is_none())
    }

    /// Whether `a` and `b` are the two sides of one corner of the loop.
    fn at_one_corner(&self, a: &Read<'_, T>, b: &Read<'_, T>) -> bool {
        a.ends
            .iter()
            .filter_map(|end| end.vertex())
            .any(|(_, key)| {
                (self.corner_of(a.edge, key)).is_some_and(|corner| corner.has_side(b.edge))
            })
    }

    /// What may stand between `a` and `b` where their run ends, at `hits`:
    /// either at the corner they are the two sides of, and elsewhere what the
    /// two sectors there say ([`Self::sectors_touch`]). One point key says
    /// nothing of which: where the run goes straight on through it the sectors
    /// lie apart whichever stands between.
    fn asked(&self, a: &Read<'_, T>, b: &Read<'_, T>, hits: [Hit<T>; 2]) -> Squeezed {
        let between = if a.one_place(b, hits) {
            let vertex = match hits[0] {
                Hit::End(end) => a.end(end).vertex(),
                Hit::On { .. } => None,
            };
            // Two parts of one edge, at the joint between them.
            let Some((_, key)) = vertex else {
                return Squeezed::EITHER;
            };
            match [a, b].map(|read| self.corner_of(read.edge, key)) {
                [Some(x), Some(_)] if x.has_side(b.edge) => return Squeezed::EITHER,
                [Some(x), Some(y)] => self.two_touch(x, y).map_err(unread),
                _ => Err(Some(SelfMeetingUnread::Unsided)),
            }
        } else {
            let places = [a.span.at(hits[0]), b.span.at(hits[1])];
            self.sides(a, b, hits, places)
        };
        match between {
            Ok(between) => between.unwrap_or(Squeezed::NEITHER),
            Err(why) => Squeezed::unread(why),
        }
    }

    /// Adds a run to the chains, joined to each that ends where it does.
    fn go_on(&mut self, mut run: Chain) {
        let (joined, apart): (Vec<_>, Vec<_>) = std::mem::take(&mut self.chains)
            .into_iter()
            .partition(|chain| {
                let meets =
                    |&[a, b]: &[Spot; 2]| run.ends.contains(&[a, b]) || run.ends.contains(&[b, a]);
                chain.ends.iter().any(meets)
            });
        for chain in joined {
            run.ends.extend(chain.ends);
            run.between = run.between.and(chain.between);
        }
        self.chains = apart;
        self.chains.push(run);
    }

    /// Two edges of a chain of runs that nothing can stand between all along
    /// ([`Squeezed`]); a chain of which that is not decided is left open.
    fn chains_cross(&mut self) -> Option<[Cell; 2]> {
        for Chain { cells, between, .. } in std::mem::take(&mut self.chains) {
            match between.stands() {
                Some(true) => {}
                Some(false) => return Some(cells),
                None => {
                    self.undecide(cells, between.why.unwrap_or(SelfMeetingUnread::Unsided));
                }
            }
        }
        None
    }

    /// One meeting of `a` and `b` read by the face's sectors there.
    fn meeting(&mut self, a: &Read<'_, T>, b: &Read<'_, T>, m: &Meeting<T>) -> At {
        let ((x, kx), (y, ky)) = (a.cell(m.on_a), b.cell(m.on_b));
        if a.joined_at(b, m) {
            return At::Corner;
        }
        let mut cells = [x, y];
        cells.sort_unstable();
        // Each edge at a vertex meets what the vertex rests on.
        let shared = kx.is_some() || ky.is_some();
        if let Some(&came) = self.read.get(&cells).filter(|_| shared) {
            return came;
        }
        let (mut s, mut t) = (a.span.at(m.on_a), b.span.at(m.on_b));
        if walked(&a.span, &b.span) && kx.is_none() && ky.is_none() {
            // Beside a touch the walk names a pair where the two stand at an
            // angle; the sides are read where they run level.
            let spans = (&a.span, &b.span);
            match geom_brep::curve_pair::beside_a_touch(spans, (s, t), self.normal, self.band) {
                Ok(level) => (s, t) = level.unwrap_or((s, t)),
                Err(diag) => {
                    self.undecide(cells, SelfMeetingUnread::Escalated(diag));
                    return At::Open;
                }
            }
        }
        let came = match self.sides(a, b, [m.on_a, m.on_b], [s, t]) {
            Ok(None) => At::Crosses(cells),
            Ok(Some(_)) => {
                let contact = match cells {
                    [Cell::Vertex(a), Cell::Vertex(b)] => CensusContact::VertexVertex { a, b },
                    [Cell::Vertex(vertex), Cell::Edge(edge)] => {
                        CensusContact::VertexOnEdge { vertex, edge }
                    }
                    [Cell::Edge(a), Cell::Edge(b)] => {
                        CensusContact::EdgeEdgeCross { a, b, side: None }
                    }
                    _ => unreachable!("a meeting of two edges lies on two vertices or edges"),
                };
                self.touch(contact, m.point);
                At::Touch
            }
            Err(why) => {
                // `None` where tier 3 has refused the tie it needed.
                if let Some(why) = why {
                    self.undecide(cells, why);
                }
                At::Open
            }
        };
        if shared {
            self.read.insert(cells, came);
        }
        came
    }

    /// [`Self::sectors_touch`] where `a` and `b` meet at `hits`, the sides of
    /// each read at its parameter of `places`.
    fn sides(
        &self,
        a: &Read<'_, T>,
        b: &Read<'_, T>,
        hits: [Hit<T>; 2],
        [s, t]: [T; 2],
    ) -> Result<Option<Squeezed>, Option<SelfMeetingUnread>> {
        let sectors = |read: &Read<'_, T>, t, key: Option<PointKey>| match key {
            Some(key) => self.corners.get(&key).cloned().unwrap_or_default(),
            None => Sector::inside_edge(self.body, read.he, t)
                .into_iter()
                .collect(),
        };
        let ((_, kx), (_, ky)) = (a.cell(hits[0]), b.cell(hits[1]));
        let (xs, ys) = (sectors(a, s, kx), sectors(b, t, ky));
        self.sectors_touch([(&xs, a.edge), (&ys, b.edge)])
    }

    /// **How the boundary touches itself where one pass has the sectors
    /// `xs` beside it and the other `ys`**, `None` where some two of them
    /// cross ([`Self::two_touch`]). A point key may have other corners beside
    /// the pass's own, which is the one that its edge, handed with its sectors,
    /// is a side of: what stands between the two passes is read off their own
    /// two.
    ///
    /// # Errors
    ///
    /// Why no reading decided it, `None` where tier 3 refused already the
    /// tie it needed.
    fn sectors_touch(
        &self,
        [(xs, own_x), (ys, own_y)]: [(&[Sector<T>], EdgeKey); 2],
    ) -> Result<Option<Squeezed>, Option<SelfMeetingUnread>> {
        if xs.is_empty() || ys.is_empty() {
            return Err(Some(SelfMeetingUnread::Unsided));
        }
        let mut between = Vec::new();
        let crossed = any_true(xs.iter().flat_map(|x| ys.iter().map(move |y| (x, y))).map(
            |(x, y)| {
                let touch = self.two_touch(x, y)?;
                if let Some(touch) = touch
                    && x.has_side(own_x)
                    && y.has_side(own_y)
                {
                    between.push(touch);
                }
                Ok(touch.is_none())
            },
        ))
        .map_err(unread)?;
        Ok((!crossed).then(|| match between[..] {
            [between] => between,
            _ => Squeezed::unread(Some(SelfMeetingUnread::Unsided)),
        }))
    }

    /// **How two passes with the sectors `x` and `y` beside them touch at
    /// their one place**, `None` where they cross. They do not where the two
    /// sectors lie apart (the face twice, the void between), nor where the
    /// two voids do (the void twice, the face between: a hole's corner
    /// reaching the far side of its face), for either is a simple boundary
    /// drawn to a point and covers nothing twice. Any other two overlap past
    /// what one covering allows. Two whose sides all lie along each other's
    /// bounds run along two shared edges, which their pairs' runs read.
    ///
    /// # Errors
    ///
    /// A reading neither answer stands without.
    fn two_touch(&self, x: &Sector<T>, y: &Sector<T>) -> Result<Option<Squeezed>, SectorUnread> {
        match overlaps(self.ties, self.normal, [x, y], self.band)? {
            [Ok(true), Ok(true)] => Ok(None),
            [Err(why), Ok(true) | Err(_)] | [Ok(true), Err(why)] => Err(why),
            [sectors, voids] => Ok(Some(Squeezed {
                why: (sectors.as_ref().err().or(voids.as_ref().err())).and_then(|&why| unread(why)),
                void: sectors.ok().map(|overlap| !overlap),
                face: voids.ok().map(|overlap| !overlap),
            })),
        }
    }

    fn touch(&mut self, contact: CensusContact, at: Point3<T>) {
        self.touches.push(SelfTouch {
            contact,
            witness: crate::census::witness(at),
        });
    }
}

/// A sector's reading that gave no answer, as the arm says it; `None` where
/// tier 3 refused already the tie it needed.
fn unread(why: SectorUnread) -> Option<SelfMeetingUnread> {
    match why {
        SectorUnread::Escalated(diag) => Some(SelfMeetingUnread::Escalated(diag)),
        SectorUnread::Tied(cause) => Some(SelfMeetingUnread::Tied(cause)),
        SectorUnread::Unsided => Some(SelfMeetingUnread::Unsided),
        SectorUnread::RefusedTie => None,
    }
}

/// Whether the two sectors overlap, and whether the two voids beside them
/// do: the one reading of two passes of a face's boundary at one place,
/// about its outward normal.
///
/// # Errors
///
/// Where a corner's own turn is not read ([`TieReads::sector_turns`]).
fn overlaps<T: geom::StoresFoot>(
    ties: &TieReads<'_, T>,
    normal: Vec3<T>,
    [x, y]: [&Sector<T>; 2],
    band: Band,
) -> Result<[Result<bool, SectorUnread>; 2], SectorUnread> {
    for sector in [x, y] {
        ties.sector_turns(normal, sector, band)?;
    }
    let overlap = |x: &Sector<T>, y: &Sector<T>| {
        any_true([(x, y), (y, x)].into_iter().flat_map(|(sector, other)| {
            other
                .sides
                .iter()
                .map(|d| ties.sector_holds(normal, sector, d, band))
        }))
    };
    Ok([overlap(x, y), overlap(&x.void(), &y.void())])
}

/// One pass of a face's surface boundary through a place: the half-edge
/// that leaves the vertex there, or the one whose inside the place is in,
/// with the carrier's parameter.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Pass<T> {
    /// Through a vertex.
    Corner {
        /// The half-edge leaving it.
        out: HalfEdgeKey,
        /// The one that arrives, past every dropped edge between them.
        back: HalfEdgeKey,
    },
    /// Through the inside of an edge.
    Inside(HalfEdgeKey, T),
}

/// The surface boundary of the loop `lp` as [`Pass::Corner`]s, one for
/// each half-edge of it ([`surface_boundary`]).
pub(crate) fn boundary_passes<T: geom_core::Real>(
    lp: CycleLoop<'_, T>,
) -> impl Iterator<Item = (HalfEdgeKey, HalfEdgeKey)> {
    surface_boundary(lp).into_iter()
}

/// **Whether a face's boundary cuts the face apart where two of its passes
/// meet**: drawn as two curves that touch at the point, they have the face
/// between them, above the point and below it, and what is not face beyond
/// each. Each pass is read alone, so its sector takes in all that lies past
/// the other: the two sectors overlap, and the two voids lie apart. (At a
/// crossing neither pair does.) A cycle that passes so is an
/// outline drawn in to a point, whose face is two regions there, or a hole
/// closed round an island. Two cycles that pass so are one, drawn apart at
/// the point.
///
/// # Errors
///
/// Why no reading decided it. One that would cross whichever way an open
/// reading fell is no such meeting, and is answered.
pub(crate) fn cuts_apart<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    normal: Vec3<T>,
    passes: [Pass<T>; 2],
    band: Band,
) -> Result<bool, SelfMeetingUnread> {
    let sector = |pass| match pass {
        Pass::Corner { out, back } => {
            let side = |he| crate::validate::side(body, he, band);
            let vertex = proven(&body.half_edges, out, EntityId::HalfEdge).start;
            let back = crate::validate::mate(body, back).and_then(side)?;
            Some(Sector::of_corner((vertex, [side(out)?, back])))
        }
        Pass::Inside(he, t) => Sector::inside_edge(body, he, t),
    };
    let [Some(x), Some(y)] = passes.map(sector) else {
        return Err(SelfMeetingUnread::Unsided);
    };
    let ties = TieReads::at_need(body);
    let unread = |why| unread(why).unwrap_or(SelfMeetingUnread::Unsided);
    match overlaps(&ties, normal, [&x, &y], band).map_err(unread)? {
        [Ok(false), _] | [_, Ok(true)] => Ok(false),
        [Ok(true), Ok(false)] => Ok(true),
        [Err(why), _] | [_, Err(why)] => Err(unread(why)),
    }
}

/// Whether any reading is `true`; else the first that refused, a tie
/// tier 3 refused already last.
fn any_true(
    readings: impl Iterator<Item = Result<bool, SectorUnread>>,
) -> Result<bool, SectorUnread> {
    let mut unread = None;
    for reading in readings {
        match reading {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(why) => {
                if matches!(unread, None | Some(SectorUnread::RefusedTie)) {
                    unread = Some(why);
                }
            }
        }
    }
    unread.map_or(Ok(false), Err)
}

#[cfg(test)]
mod squeezed_rows {
    use super::Squeezed;

    /// **An end that was not read leaves its run undecided**, unless the other
    /// end shows that nothing can stand there. An end that says one thing and
    /// not the other passes only with an end that says the same, or with a fold
    /// ([`Squeezed::EITHER`]), which asks nothing and leaves the answer to the
    /// rest: a fold beside two ends that differ hides neither. That takes three
    /// ends: a path out to a fold and back is the same path with a spur on it,
    /// whose one open end is a touch however the loop goes on.
    #[test]
    fn an_end_not_read_passes_no_run() {
        let is = |void, face| Squeezed {
            void,
            face,
            why: None,
        };
        let unread = Squeezed::unread(None);
        let (void, face) = (is(Some(true), Some(false)), is(Some(false), Some(true)));
        let half = is(Some(true), None);
        for (one, other, stands) in [
            (void, void, Some(true)),
            (face, face, Some(true)),
            (void, face, Some(false)),
            (Squeezed::EITHER, Squeezed::EITHER, Some(true)),
            (void, Squeezed::EITHER, Some(true)),
            (face, Squeezed::EITHER, Some(true)),
            (void, unread, None),
            (face, unread, None),
            (Squeezed::EITHER, unread, None),
            (half, void, Some(true)),
            (half, face, None),
        ] {
            assert_eq!(one.and(other).stands(), stands);
            assert_eq!(other.and(one).stands(), stands);
        }
        assert_eq!(void.and(Squeezed::EITHER).and(face).stands(), Some(false));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod cut_rows {
    use super::*;
    use geom_core::{Interval, Real};

    /// **The parts of one spline edge are read apart at the cuts between them, over a box of
    /// its place a millimetre wide**: a cut is one point of the edge. Each part against the
    /// next, as the arm reads an edge against itself.
    ///
    /// Red where nothing is said of the cut: the two are then read there as far past each
    /// other as the box is wide, and the pair is left open.
    #[test]
    fn the_parts_of_a_boxed_spline_edge_part_at_their_cuts() {
        // Any edge, for its key.
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let (body, _, e) = crate::loop_crossing_rows::sheet(&square, &[]);
        let he = body.get_edge(e[0]).unwrap().he_plus;
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let k = Interval::from_f64;
        for wide in [0.0, 1e-7, 1e-5, 1e-3] {
            let by = Interval::from_bounds(-wide, wide);
            let poles = [
                (0.0, 0.0),
                (1.5, 0.0),
                (1.5, 1.0),
                (0.5, 1.0),
                (-0.5, 1.4),
                (-0.2, 2.2),
            ];
            let knots = geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0],
                3,
            )
            .unwrap();
            let net: Vec<_> = (poles.iter())
                .map(|&(x, y)| Point3::new(k(x) + by, k(y) + by, k(0.0)))
                .collect();
            let knots = geom_core::spline::Knots::from(knots).fixture_at(k);
            let weights = vec![k(1.0); net.len()];
            let curve = geom::NurbsCurve3::new(knots, net, weights).unwrap();
            let curve = geom::Curve3::Nurbs(std::sync::Arc::new(curve));
            let params = (k(0.0), k(3.0));
            let at = [params.0, params.1].map(|t| curve.eval(t));
            let span = Span::new(&curve, params)
                .joined(SpanEnd::Start, at[0], band)
                .joined(SpanEnd::Stop, at[1], band);
            let whole = Read {
                he,
                edge: e[0],
                span,
                straight: false,
                forward: true,
                ends: [0, 9].map(|cut| ReadEnd::Cut(e[0], cut)),
                ranges: None,
            };
            let runs = geom_brep::curve_pair::parts_that_run_on(&span, band).unwrap();
            assert!(runs.len() > 2, "premise: cut more than once, ±{wide:e}");
            let parts = whole.parts(&runs, at, band);
            for pair in parts.windows(2) {
                let (met, fault) = pair[0].meeting(&pair[1], Vec3::unit_z(), band);
                assert!(fault.is_none(), "±{wide:e}: {fault:?}, {met:?}");
                let met = met.unwrap_or_else(|refusal| refusal.so_far());
                assert!(
                    met.points.iter().all(|m| pair[0].joined_at(&pair[1], m)),
                    "±{wide:e}: {met:?}"
                );
            }
        }
    }
}
