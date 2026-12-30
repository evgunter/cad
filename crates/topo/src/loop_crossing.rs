//! **Check 9's self-meeting arm**: a loop of a face may touch itself and
//! may not cross itself, on every surface (`docs/DESIGN.md`
//! `[topology.tiers]`, "one region per face").
//!
//! **What is read.** The face's surface boundary in the loop: its edges
//! less those the face lies on both sides of, a vertex's corner running
//! past a dropped edge to the next kept one. Every two of those edges, or
//! parts of one, whose padded boxes meet ([`crate::boxes::edge_box`], or
//! the box of a part's own cover) are read in space through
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
//! so. Each end's sides turn about the face's normal at that end, so the run
//! may go any way over a curved face.
//!
//! **The surface gives the normal and how fast it turns**, and nothing
//! else. The two say which way is across an edge within the face
//! ([`geom_brep::curve_pair::EdgeOnFace`]). A corner's sides turn about
//! the face's outward normal at the meeting: a plane's own, a spline's at
//! the chart point of the edge's image there, any other surface's at the
//! point. Where there is none (a cone's apex, a kind with no reading of
//! one) the pair is undecided ([`SelfMeetingUnread::NoNormal`]).
//!
//! **An edge the face lies on both sides of**, a seam, is read against the
//! others once. The face lies all round every point inside it, and round a
//! vertex where such edges alone end, so any part of the boundary that
//! passes through covers the face twice, and a meeting there off a shared
//! vertex is reported as a crossing. It needs no normal. One that only
//! touches such an edge covers nothing twice and is refused by the same
//! finding: the sectors read a corner by the one side of each edge that the
//! face is on, and there it is on both.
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
//! be one). Two edges that leave a shared end along one ray, a cusp's, are
//! shown so where one keeps to a side of the other all along that stretch.
//! An end of either that is no corner of theirs is no part of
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
//! each against the others and against every other edge of the loop. Where a
//! part and another edge, or its part, are not shown apart, the two whole
//! edges are asked (`Arm::wholes_apart`). Two parts beside each other share a cut, which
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

use slotmap::SecondaryMap;
use std::collections::{BTreeMap, BTreeSet};

use geom_brep::curve_pair::{
    AsOne, EdgeOnFace, Hit, MeetFault, MeetRefusal, MeetUnread, Meeting, PartsUnread, Sense,
    SpanEnd, walked,
};
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
use geom_core::{Band, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::cell::Cell;
use crate::census::ApartAsked;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey};
use crate::geometry::PointKey;
use crate::live::{CycleLoop, proven};
use crate::loop_edge::{LoopEdge, Part, PartEnd};
use crate::rest_facts::SelfTouch;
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
    /// The two parts meet where the face's surface gives no normal to read
    /// their sides about: a cone's apex, or a kind with no reading of one.
    NoNormal,
}

impl SelfMeetingUnread {
    /// The margin that decided nothing, where it was read: a tolerance may
    /// decide it.
    pub(crate) fn margin(&self) -> Option<Indeterminate> {
        match *self {
            Self::Escalated(source) => Some(source).filter(|s| !s.margin.is_invalid()),
            Self::Unread(_) | Self::NoParts(_) | Self::Tied(_) | Self::Unsided | Self::NoNormal => {
                None
            }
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

/// Each edge's parts that run on ([`LoopEdge::runs_on`]), cut at its first
/// reading: the faces on its two sides, and a face with a seam, read one.
pub(crate) type EdgeParts<T> = SecondaryMap<EdgeKey, Result<Vec<Part<T>>, PartsUnread>>;

/// The edge of `he` as the arm reads it: the parts of it that run on, or,
/// where it is not shown to be made of such parts, the whole of it and why
/// not. `None` for an edge with no certified curve, which is check 2's.
fn edge_reads<'a, T: geom::StoresFoot>(
    body: &'a Body<T>,
    he: HalfEdgeKey,
    parted: &mut EdgeParts<T>,
    band: Band,
) -> Option<(Vec<LoopEdge<'a, T>>, Option<PartsUnread>)> {
    let read = LoopEdge::of(body, he, band)?;
    let (from, to) = crate::query::edge_ends(body, read.edge);
    let at = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(read.edge), "end"));
    if !parted.contains_key(read.edge) {
        parted.insert(read.edge, read.runs_on(band));
    }
    Some(match &parted[read.edge] {
        Ok(parts) => (read.parts(parts, at, band), None),
        Err(why) => (vec![read], Some(*why)),
    })
}

/// **Whether the edge of `he` meets itself**, on the face that `he`
/// bounds, by the arm's own reading of it (module docs,
/// "An edge against itself").
///
/// A touch is a meeting here as a crossing is. The at-rest gate passes one
/// that a record backs, and a door reads no record: one that an operand held
/// of its unmoved edge refuses with the rest, as a touch of two moved edges
/// does.
pub(crate) fn edge_meets_itself<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    body: &Body<T>,
    he: HalfEdgeKey,
    band: Band,
) -> ItselfRead {
    if on_both_sides(body, he) {
        return ItselfRead::OnBothSides;
    }
    let Some((reads, unshown)) = edge_reads(body, he, &mut EdgeParts::new(), band) else {
        return ItselfRead::Uncertified;
    };
    if let Some(why) = unshown {
        return ItselfRead::Open(SelfMeetingUnread::NoParts(why));
    }
    let on: Vec<_> = reads.iter().map(|read| read.on_face(body)).collect();
    let mut open: Option<SelfMeetingUnread> = None;
    for (k, b) in reads.iter().enumerate() {
        for (m, a) in reads[..k].iter().enumerate() {
            let (met, fault) = a.meeting(b, both(&on, m, k), None, ApartAsked::WhereOpen, band);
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

/// The `m`th edge and the `k`th on their face, where both are read there.
fn both<'e, 'a, T: geom_core::Decide>(
    on: &'e [Option<EdgeOnFace<'a, T>>],
    m: usize,
    k: usize,
) -> Option<[&'e EdgeOnFace<'a, T>; 2]> {
    Some([on[m].as_ref()?, on[k].as_ref()?])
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

/// The edges of a loop, parted by whether the face lies on both sides.
struct Edges {
    /// The face's surface boundary.
    kept: Kept,
    /// One half-edge of each edge that the face lies on both sides of.
    within: Vec<HalfEdgeKey>,
}

/// **The face's surface boundary in `lp`**: each half-edge of the loop
/// whose edge the face does not lie on both sides of, with the one that
/// arrives at its start, past every dropped edge between them; and each
/// dropped edge, once.
fn surface_boundary<T: geom_core::Real>(lp: CycleLoop<'_, T>) -> Edges {
    let body = lp.body();
    let mate = |he| {
        crate::validate::mate(body, he)
            .unwrap_or_else(|| unreachable!("a proven loop's half-edge {he:?} has a mate"))
    };
    let dropped = |he| on_both_sides(body, he);
    let (within, kept): (Vec<_>, Vec<_>) = lp.cycle().into_iter().partition(|&he| dropped(he));
    let kept = kept
        .into_iter()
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
        .collect();
    let mut seen = BTreeSet::new();
    let within = within
        .into_iter()
        .filter(|&he| seen.insert(proven(&body.half_edges, he, EntityId::HalfEdge).edge))
        .collect();
    Edges { kept, within }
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
    /// With the corner that the loop turns there, which one vertex does not say
    /// where the loop passes it twice. `None` at a cut, and where the edge has
    /// both its ends there.
    End(PartEnd, Option<(HalfEdgeKey, HalfEdgeKey)>),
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

impl Chain {
    /// A run of two edges whose ends are not read.
    fn unread(edges: [EdgeKey; 2]) -> Self {
        Self {
            cells: edges.map(Cell::Edge),
            ends: Vec::new(),
            between: Squeezed::unread(None),
        }
    }
}

/// The arm on one loop: what it reads, and what it has found.
struct Arm<'a, 'b, T: geom_core::Real> {
    body: &'a Body<T>,
    face: FaceKey,
    ties: &'b TieReads<'a, T>,
    /// The face's outward normal, where its surface is a plane.
    plane: Option<Vec3<T>>,
    band: Band,
    /// The kept half-edges of the loop that leave each point key, each with
    /// the one before it: its corners there, whose sides are read where a
    /// meeting asks ([`Self::corners_at`]).
    corners: BTreeMap<PointKey, Kept>,
    /// The point keys that the face lies all round, where edges within it
    /// alone end.
    surrounded: BTreeSet<PointKey>,
    /// What each place at a vertex came to, for every pair that has it.
    read: BTreeMap<[Cell; 2], At>,
    /// What two whole edges came to, for every pair of their parts that asks
    /// ([`Self::wholes_apart`]).
    wholes: BTreeMap<[HalfEdgeKey; 2], bool>,
    touches: Vec<SelfTouch>,
    /// The runs found so far, those that share an end as one.
    chains: Vec<Chain>,
    undecided: Option<SelfMeeting>,
}

/// **Whether loop `lp` of a face crosses itself** (module docs), and each
/// touch it makes, `plane` the face's outward normal where its surface is a
/// plane. The first crossing found is reported over an undecided pair, and
/// the first undecided pair only where no crossing is found. An edge in `refused`
/// is one check 2 refused, whose carrier does not reach its vertices, and
/// is not read.
///
/// # Panics
///
/// Where the reader faults ([`geom_brep::curve_pair::MeetKind::Fault`]): a carrier it misread,
/// or two of its readings contradicting, which no body reaches.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: check 9's broad phase over one loop's
// edges, as over a face's rings (argued beside topo::census in geom-core real.rs)
pub(crate) fn loop_self_meetings<
    T: geom::StoresFoot + geom_core::Bounds + geom_brep::ScalarLanes,
>(
    lp: CycleLoop<'_, T>,
    plane: Option<Vec3<T>>,
    ties: &TieReads<'_, T>,
    parted: &mut EdgeParts<T>,
    refused: &[EdgeKey],
    band: Band,
) -> (Option<SelfMeeting>, Vec<SelfTouch>) {
    let body = lp.body();
    let Edges { kept, within } = surface_boundary(lp);
    let mut reads: Vec<LoopEdge<'_, T>> = Vec::new();
    let mut unshown = Vec::new();
    for &he in kept.iter().map(|(he, _)| he).chain(&within) {
        if refused.contains(&proven(&body.half_edges, he, EntityId::HalfEdge).edge) {
            continue;
        }
        // An edge not shown to be made of parts that run on is read whole
        // against the others, and against itself not at all.
        if let Some((parts, why)) = edge_reads(body, he, parted, band) {
            unshown.extend(why.map(|why| (parts[0].edge, why)));
            reads.extend(parts);
        }
    }
    let on: Vec<_> = reads.iter().map(|read| read.on_face(body)).collect();
    let pad = crate::boxes::sweep_pad(band);
    let boxes: Vec<bvh::Aabb> = reads.iter().map(|r| r.boxed(body, pad)).collect();
    let tree = bvh::Bvh::build(&boxes);
    let point = |v| proven(&body.vertices, v, EntityId::Vertex).point;
    let mut corners: BTreeMap<PointKey, Kept> = BTreeMap::new();
    for &(he, before) in &kept {
        let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        corners.entry(point(start)).or_default().push((he, before));
    }
    let surrounded = within
        .iter()
        .flat_map(|&he| {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            <[_; 2]>::from(crate::query::edge_ends(body, edge)).map(point)
        })
        .filter(|key| !corners.contains_key(key))
        .collect();
    let mut arm = Arm {
        body,
        face: lp.face(),
        ties,
        plane,
        band,
        corners,
        surrounded,
        read: BTreeMap::new(),
        wholes: BTreeMap::new(),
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
            if m >= k || (a.straight() && b.straight() && arm.at_one_corner(a, b)) {
                continue;
            }
            let crossed =
                read_candidate(LOOP_EDGE_PAIRS, [k, m], || arm.pair(a, b, both(&on, m, k)));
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

impl<T: geom::StoresFoot + geom_brep::ScalarLanes> Arm<'_, '_, T> {
    /// Keeps the first undecided meeting.
    fn undecide(&mut self, cells: [Cell; 2], why: SelfMeetingUnread) {
        self.undecided
            .get_or_insert(SelfMeeting::Undecided(cells, why));
    }

    /// The loop's corners at `key`, but for those with a side that is not a
    /// certified edge's, which check 2 refuses.
    fn corners_at(&self, key: PointKey) -> Vec<Sector<T>> {
        let there = self.corners.get(&key).into_iter().flatten();
        there.filter_map(|corner| self.sector(corner)).collect()
    }

    /// The sector of the loop's corner where the one half-edge leaves and the
    /// other arrives; `None` for a side that is not a certified edge's.
    fn sector(&self, &(he, before): &(HalfEdgeKey, HalfEdgeKey)) -> Option<Sector<T>> {
        let side = |he| crate::validate::side(self.body, he);
        let vertex = proven(&self.body.half_edges, he, EntityId::HalfEdge).start;
        let back = crate::validate::mate(self.body, before).and_then(side)?;
        Some(Sector::of_corner((vertex, [side(he)?, back])))
    }

    /// **A pinch on one point key with a side not read** is undecided
    /// here: the corner arm, which reads every other one, is silent on it.
    fn unsided_pinches(&mut self) {
        let pinched = self.corners.iter().filter(|(_, at)| at.len() > 1);
        let found = pinched
            .map(|(&key, _)| self.corners_at(key))
            .find_map(|at| {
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

    /// **Whether the edges of `x` and `y`, each read whole, share an end and
    /// stand apart but beside those they share**
    /// ([`geom_brep::curve_pair::apart_past_ends`]).
    ///
    /// An edge is cut into parts to be read against itself, and a cut falls
    /// where the edge has turned, which can be beside a cusp's vertex. The
    /// part past that cut starts within the band of the cusp's other edge and
    /// shares no end with it. Beside the vertex the two edges are shown apart
    /// by the side that one keeps to of the other, which only two that share
    /// the vertex are asked, so there the whole edges answer for their parts.
    /// It is so on a plane as on any surface.
    fn wholes_apart(&self, x: HalfEdgeKey, y: HalfEdgeKey) -> bool {
        let whole = |he| LoopEdge::of(self.body, he, self.band);
        let (Some(a), Some(b)) = (whole(x), whole(y)) else {
            return false;
        };
        let ends = a.shared_ends(&b);
        let on = a.on_face(self.body).zip(b.on_face(self.body));
        let on = on.as_ref().map(|(x, y)| [x, y]);
        !ends.is_empty()
            && geom_brep::curve_pair::apart_past_ends(&a.span, &b.span, &ends, on, self.band)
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
    fn pair(
        &mut self,
        a: &LoopEdge<'_, T>,
        b: &LoopEdge<'_, T>,
        on: Option<[&EdgeOnFace<'_, T>; 2]>,
    ) -> (CandidateRead, Option<[Cell; 2]>) {
        let asked = match self.plane {
            Some(_) => ApartAsked::WhereOpen,
            None => ApartAsked::First,
        };
        let parts = a.edge != b.edge && (a.is_a_part() || b.is_a_part());
        let held = core::cell::Cell::new(self.wholes.get(&[a.he, b.he]).copied());
        let apart = || {
            let answer = held.get().unwrap_or_else(|| self.wholes_apart(a.he, b.he));
            held.set(Some(answer));
            answer
        };
        let whole = parts.then_some(&apart as &dyn Fn() -> bool);
        let (met, fault) = a.meeting(b, on, whole, asked, self.band);
        if let Some(answer) = held.get() {
            self.wholes.insert([a.he, b.he], answer);
        }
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
            // loop runs it, and on both sides of a seam.
            if a.within || b.within || (a.forward == b.forward) == (sense == Sense::Same) {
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
        if let Some((sense, _)) = run {
            let runs = met.points.first().map(|on| self.runs(a, b, sense, on));
            for chain in runs.unwrap_or_else(|| vec![Chain::unread([a.edge, b.edge])]) {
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
    fn shared_run(&self, a: &LoopEdge<'_, T>, b: &LoopEdge<'_, T>) -> Option<Option<Point3<T>>> {
        if a.straight() && b.straight() {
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
    /// Two edges run together once, but for two arcs of one closed curve that go
    /// all round it between them: each may run along the other at both its ends,
    /// and those are two runs, which ask nothing of each other. There are no
    /// more, on any surface: a run read as one
    /// ([`geom_brep::curve_pair::Meetings::as_one`]) stops only where an edge
    /// does, each at two of the four ends. Two edges that part inside both, and
    /// may come together again, are not read as one and are undecided. So is a
    /// run of which fewer than two ends are found.
    ///
    /// A run goes from where one of the two starts, as the run goes, to where
    /// one stops; so where the start of one is the stop of the other there is no
    /// run, and they touch at a point.
    fn runs(
        &self,
        a: &LoopEdge<'_, T>,
        b: &LoopEdge<'_, T>,
        sense: Sense,
        on: &Meeting<T>,
    ) -> Vec<Chain> {
        let near = [a.span.at(on.on_a), b.span.at(on.on_b)];
        let mut start = Squeezed::EITHER;
        let mut lies = |read: &LoopEdge<'_, T>, q, near| {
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
            let spot = |read: &LoopEdge<'_, T>, hit| match hit {
                Hit::End(end) => {
                    let end = read.end(end);
                    let corner = (end.vertex()).and_then(|(_, key)| self.corner_of(read.edge, key));
                    Spot::End(end, corner.copied())
                }
                Hit::On { .. } => Spot::Inside(read.edge),
            };
            let start = if ends.len() < 2 {
                start.and(Squeezed::unread(None))
            } else {
                start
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

    /// The corner that `edge` is a side of at point key `key`, by the
    /// half-edges that leave and arrive there; `None` where it is not one: an
    /// edge from the point back to it, or a dropped one.
    fn corner_of(&self, edge: EdgeKey, key: PointKey) -> Option<&(HalfEdgeKey, HalfEdgeKey)> {
        let of_it = |corner: &&(HalfEdgeKey, HalfEdgeKey)| self.has_side(corner, edge);
        let mut own = self.corners.get(&key)?.iter().filter(of_it);
        own.next().filter(|_| own.next().is_none())
    }

    /// Whether a corner of the loop has a side on `edge`.
    fn has_side(&self, &(he, before): &(HalfEdgeKey, HalfEdgeKey), edge: EdgeKey) -> bool {
        let of = |he| proven(&self.body.half_edges, he, EntityId::HalfEdge).edge;
        of(he) == edge || of(before) == edge
    }

    /// Whether `a` and `b` are the two sides of one corner of the loop.
    fn at_one_corner(&self, a: &LoopEdge<'_, T>, b: &LoopEdge<'_, T>) -> bool {
        a.ends
            .iter()
            .filter_map(|end| end.vertex())
            .any(|(_, key)| {
                (self.corner_of(a.edge, key)).is_some_and(|corner| self.has_side(corner, b.edge))
            })
    }

    /// What may stand between `a` and `b` where their run ends, at `hits`:
    /// either at the corner they are the two sides of, and elsewhere what the
    /// two sectors there say ([`Self::sectors_touch`]), about the face's normal
    /// there. One point key says nothing of which: where the run goes straight
    /// on through it the sectors lie apart whichever stands between.
    fn asked(&self, a: &LoopEdge<'_, T>, b: &LoopEdge<'_, T>, hits: [Hit<T>; 2]) -> Squeezed {
        let places = [a.span.at(hits[0]), b.span.at(hits[1])];
        let normal = || self.normal_at(a, places[0]).map_err(Some);
        let between = if a.one_place(b, hits) {
            // Two parts of one edge, at the joint between them.
            let Some((_, key)) = a.vertex(hits[0]) else {
                return Squeezed::EITHER;
            };
            match [a, b].map(|read| self.corner_of(read.edge, key)) {
                [Some(x), Some(_)] if self.has_side(x, b.edge) => return Squeezed::EITHER,
                corners => match corners.map(|corner| corner.and_then(|c| self.sector(c))) {
                    [Some(x), Some(y)] => {
                        normal().and_then(|normal| self.two_touch(normal, &x, &y).map_err(unread))
                    }
                    _ => Err(Some(SelfMeetingUnread::Unsided)),
                },
            }
        } else {
            normal().and_then(|normal| self.sides(normal, (a, b), hits, places))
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
    fn meeting(&mut self, a: &LoopEdge<'_, T>, b: &LoopEdge<'_, T>, m: &Meeting<T>) -> At {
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
        // The face lies all round the place on the one, so whatever part of
        // the boundary the other is has the face on its other side too.
        let round = |read: &LoopEdge<'_, T>, key: Option<PointKey>| {
            key.map_or(read.within, |key| self.surrounded.contains(&key))
        };
        if round(a, kx) || round(b, ky) {
            return At::Crosses(cells);
        }
        let (mut s, mut t) = (a.span.at(m.on_a), b.span.at(m.on_b));
        let mut normal = match self.normal_at(a, s) {
            Ok(normal) => normal,
            Err(why) => {
                self.undecide(cells, why);
                return At::Open;
            }
        };
        if walked(&a.span, &b.span) && kx.is_none() && ky.is_none() {
            // Beside a touch the walk names a pair where the two stand at an
            // angle; the sides are read where they run level.
            let spans = (&a.span, &b.span);
            let level = geom_brep::curve_pair::beside_a_touch(spans, (s, t), normal, self.band)
                .map_err(SelfMeetingUnread::Escalated)
                .and_then(|level| {
                    let Some((s, t)) = level else {
                        return Ok(None);
                    };
                    Ok(Some((s, t, self.normal_at(a, s)?)))
                });
            match level {
                Ok(level) => (s, t, normal) = level.unwrap_or((s, t, normal)),
                Err(why) => {
                    self.undecide(cells, why);
                    return At::Open;
                }
            }
        }
        let came = match self.sides(normal, (a, b), [m.on_a, m.on_b], [s, t]) {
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

    /// **The face's outward normal at the point of the edge `read` at its
    /// parameter `t`**: a plane's own, a spline's at that parameter's chart
    /// point on the edge's image, and any other surface's at the point.
    ///
    /// # Errors
    ///
    /// Why it is not read.
    fn normal_at(&self, read: &LoopEdge<'_, T>, t: T) -> Result<Vec3<T>, SelfMeetingUnread> {
        use crate::face_normal::{NormalAtError, SplineNormalError, face_outward_normal_at};
        if let Some(normal) = self.plane {
            return Ok(normal);
        }
        let p = read.span.carrier().eval(t);
        let surface = self.body.face(self.face).and_then(|f| f.surface().ok());
        let found = if surface.is_some_and(|s| s.spline_chart().is_some()) {
            let Some(image) = self.body.pcurve(read.he) else {
                return Err(SelfMeetingUnread::NoNormal);
            };
            let uv = image.pcurve().eval(t);
            let (body, face) = (self.body, self.face);
            crate::face_normal::spline_outward_normal_on_image(
                body,
                face,
                (uv.x, uv.y),
                p,
                self.band,
            )
            .map(Some)
            .map_err(|why| match why {
                SplineNormalError::At(why) => Some(why),
                SplineNormalError::StaleFace
                | SplineNormalError::NotSpline
                | SplineNormalError::PendingChart => None,
            })
        } else {
            face_outward_normal_at(self.body, self.face, p, self.band).map_err(Some)
        };
        match found {
            Ok(Some(normal)) => Ok(normal.vec()),
            Err(Some(NormalAtError::Escalated { diag, .. })) => {
                Err(SelfMeetingUnread::Escalated(diag))
            }
            Ok(None) | Err(_) => Err(SelfMeetingUnread::NoNormal),
        }
    }

    /// [`Self::sectors_touch`] where `a` and `b` meet at `hits`, the sides of
    /// each read at its parameter of `places` about the face's `normal` there.
    fn sides(
        &self,
        normal: Vec3<T>,
        (a, b): (&LoopEdge<'_, T>, &LoopEdge<'_, T>),
        hits: [Hit<T>; 2],
        [s, t]: [T; 2],
    ) -> Result<Option<Squeezed>, Option<SelfMeetingUnread>> {
        let sectors = |read: &LoopEdge<'_, T>, t, key: Option<PointKey>| match key {
            Some(key) => self.corners_at(key),
            None => Sector::inside_edge(self.body, read.he, t)
                .into_iter()
                .collect(),
        };
        let ((_, kx), (_, ky)) = (a.cell(hits[0]), b.cell(hits[1]));
        let (xs, ys) = (sectors(a, s, kx), sectors(b, t, ky));
        self.sectors_touch(normal, [(&xs, a.edge), (&ys, b.edge)])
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
        normal: Vec3<T>,
        [(xs, own_x), (ys, own_y)]: [(&[Sector<T>], EdgeKey); 2],
    ) -> Result<Option<Squeezed>, Option<SelfMeetingUnread>> {
        if xs.is_empty() || ys.is_empty() {
            return Err(Some(SelfMeetingUnread::Unsided));
        }
        let mut between = Vec::new();
        let crossed = any_true(xs.iter().flat_map(|x| ys.iter().map(move |y| (x, y))).map(
            |(x, y)| {
                let touch = self.two_touch(normal, x, y)?;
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
    fn two_touch(
        &self,
        normal: Vec3<T>,
        x: &Sector<T>,
        y: &Sector<T>,
    ) -> Result<Option<Squeezed>, SectorUnread> {
        match overlaps(self.ties, normal, [x, y], self.band)? {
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
    surface_boundary(lp).kept.into_iter()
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
