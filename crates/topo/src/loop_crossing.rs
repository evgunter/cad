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
//! refuses as below.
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
    Hit, MeetFault, MeetRefusal, MeetUnread, Meeting, Meetings, PartsUnread, Sense, Span, SpanEnd,
    walked,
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
            }
            if k + 1 == last {
                span = span.joined(SpanEnd::Stop, at[1], band);
                ends[1] = self.ends[1];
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
        matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y))
            if self.end(x).same_place(other.end(y)))
    }

    fn shares_a_vertex(&self, other: &Self) -> bool {
        let vertices = |read: &Self| read.ends.map(|end| end.vertex().map(|(v, _)| v));
        let theirs = vertices(other);
        vertices(self)
            .iter()
            .any(|v| v.is_some() && theirs.contains(v))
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
            let (points, shared) = match met {
                Ok(met) => (met.points, met.shared),
                Err(refusal) => (refusal.found, refusal.shared),
            };
            if shared.is_some() || points.iter().any(|m| !a.joined_at(b, m)) {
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
pub(crate) fn loop_self_meetings<T: geom::StoresFoot + geom_core::Bounds>(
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
        corners: corners(body, &kept),
        read: BTreeMap::new(),
        touches: Vec::new(),
        undecided: None,
    };
    arm.unsided_pinches();
    for (edge, why) in unshown {
        arm.undecide([Cell::Edge(edge); 2], SelfMeetingUnread::NoParts(why));
    }
    for (k, own) in boxes.iter().enumerate() {
        for m in tree.searched(LOOP_EDGE_PAIRS, own) {
            let (a, b) = (&reads[m], &reads[k]);
            // Two lines from one vertex are no candidate: they meet again
            // nowhere, and one along the other is a coincidence tier 3 has
            // handed on (`crate::tied_vertex`).
            if m >= k || (a.straight && b.straight && a.shares_a_vertex(b)) {
                continue;
            }
            let crossed = read_candidate(LOOP_EDGE_PAIRS, [k, m], || arm.pair(a, b));
            if let Some(cells) = crossed {
                return (Some(SelfMeeting::Crosses(cells)), Vec::new());
            }
        }
    }
    (arm.undecided, arm.touches)
}

/// The corners of `kept` at each point key.
fn corners<T: geom_core::Decide>(
    body: &Body<T>,
    kept: &Kept,
) -> BTreeMap<PointKey, Vec<Sector<T>>> {
    let mut at: BTreeMap<PointKey, Vec<Sector<T>>> = BTreeMap::new();
    for &(he, before) in kept {
        let vertex = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        let point = proven(&body.vertices, vertex, EntityId::Vertex).point;
        let side = |he| crate::validate::side(body, he);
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
        let (points, shared) = match met {
            Ok(met) => (met.points, met.shared),
            Err(refusal) => (refusal.found, refusal.shared),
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
        for m in &points {
            // A point of the run inside both edges is no meeting of its own.
            if run.is_some() && matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })) {
                continue;
            }
            match self.meeting(a, b, m) {
                At::Corner => {}
                At::Touch => found = true,
                At::Open => open = true,
                At::Crosses(cells) => return (CandidateRead::Stands, Some(cells)),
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
        if a.straight {
            // `None` too where a reading escalated, which is on the log.
            Some(crate::census::line_overlap(
                self.body, a.edge, b.edge, self.band,
            ))
        } else {
            let met = crate::census::curved_meeting(self.body, a.edge, b.edge, self.band)?;
            Some(crate::census::one_curve(Some(met)).map(|met| met.point))
        }
    }

    /// One meeting of `a` and `b` read by the face's sectors there.
    fn meeting(&mut self, a: &Read<'_, T>, b: &Read<'_, T>, m: &Meeting<T>) -> At {
        let at = |read: &Read<'_, T>, hit| {
            match hit {
                Hit::End(end) => read.end(end).vertex(),
                Hit::On { .. } => None,
            }
            .map_or((Cell::Edge(read.edge), None), |(vertex, key)| {
                (Cell::Vertex(vertex), Some(key))
            })
        };
        let ((x, kx), (y, ky)) = (at(a, m.on_a), at(b, m.on_b));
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
        let sectors = |arm: &Self, read: &Read<'_, T>, t, key: Option<PointKey>| match key {
            Some(key) => arm.corners.get(&key).cloned().unwrap_or_default(),
            None => Sector::inside_edge(arm.body, read.he, t)
                .into_iter()
                .collect(),
        };
        let (xs, ys) = (sectors(self, a, s, kx), sectors(self, b, t, ky));
        let came = match self.sectors_cross(&xs, &ys) {
            Ok(true) => At::Crosses(cells),
            Ok(false) => {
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

    /// **Whether the boundary crosses itself where one pass has the
    /// sectors `xs` beside it and the other `ys`**: some two of them cross
    /// ([`Self::two_cross`]).
    ///
    /// # Errors
    ///
    /// Why no reading decided it, `None` where tier 3 refused already the
    /// tie it needed.
    fn sectors_cross(
        &self,
        xs: &[Sector<T>],
        ys: &[Sector<T>],
    ) -> Result<bool, Option<SelfMeetingUnread>> {
        if xs.is_empty() || ys.is_empty() {
            return Err(Some(SelfMeetingUnread::Unsided));
        }
        any_true(
            xs.iter()
                .flat_map(|x| ys.iter().map(move |y| self.two_cross(x, y))),
        )
        .map_err(|why| match why {
            SectorUnread::Escalated(diag) => Some(SelfMeetingUnread::Escalated(diag)),
            SectorUnread::Tied(cause) => Some(SelfMeetingUnread::Tied(cause)),
            SectorUnread::Unsided => Some(SelfMeetingUnread::Unsided),
            SectorUnread::RefusedTie => None,
        })
    }

    /// **Whether two passes with the sectors `x` and `y` beside them cross
    /// at their one place.** They do not where the two sectors lie apart
    /// (the face twice, the void between), nor where the two voids do (the
    /// void twice, the face between: a hole's corner reaching the far side
    /// of its face), for either is a simple boundary drawn to a point and
    /// covers nothing twice. Any other two overlap past what one covering
    /// allows. Two whose sides all lie along each other's bounds run along
    /// two shared edges, which their pairs' runs read.
    ///
    /// # Errors
    ///
    /// A reading neither answer stands without.
    fn two_cross(&self, x: &Sector<T>, y: &Sector<T>) -> Result<bool, SectorUnread> {
        match overlaps(self.ties, self.normal, [x, y], self.band)? {
            [Ok(false), _] | [_, Ok(false)] => Ok(false),
            [Ok(true), Ok(true)] => Ok(true),
            [Err(why), _] | [_, Err(why)] => Err(why),
        }
    }

    fn touch(&mut self, contact: CensusContact, at: Point3<T>) {
        self.touches.push(SelfTouch {
            contact,
            witness: crate::census::witness(at),
        });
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
pub(crate) fn cuts_apart<T: geom::StoresFoot>(
    body: &Body<T>,
    normal: Vec3<T>,
    passes: [Pass<T>; 2],
    band: Band,
) -> Result<bool, SelfMeetingUnread> {
    let sector = |pass| match pass {
        Pass::Corner { out, back } => {
            let side = |he| crate::validate::side(body, he);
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
    let unread = |why| match why {
        SectorUnread::Escalated(diag) => SelfMeetingUnread::Escalated(diag),
        SectorUnread::Tied(cause) => SelfMeetingUnread::Tied(cause),
        SectorUnread::Unsided | SectorUnread::RefusedTie => SelfMeetingUnread::Unsided,
    };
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
