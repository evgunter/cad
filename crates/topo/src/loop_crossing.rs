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
//! refuses as below.
//!
//! **The surface gives the normal and nothing else.** A corner's sides
//! turn about the face's outward normal at the meeting: a plane's own, a
//! spline's at the chart point of the edge's image there, any other
//! surface's at the point. Where there is none (a cone's apex, a kind with
//! no reading of one) the pair is undecided
//! ([`SelfMeetingUnread::NoNormal`]).
//!
//! **An edge the face lies on both sides of**, a seam, is read against the
//! others once. The face lies all round every point inside it, and round a
//! vertex where such edges alone end, so whatever part of the boundary
//! comes there covers the face twice: any meeting off a shared vertex is a
//! crossing, and needs no normal.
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
//! be one). Off a plane two edges that leave a shared end along one ray are
//! not shown so, and where the reader refuses them the pair is undecided.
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
//! each against the others. Two parts beside each other share a cut, which
//! is no corner and no meeting. An edge with no such parts is undecided,
//! and says why ([`PartsUnread`]).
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

use std::collections::{BTreeMap, BTreeSet};

use geom::CurveKind;
use geom_brep::curve_pair::{Hit, MeetUnread, Meeting, PartsUnread, Sense, Span, SpanEnd, walked};
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
use geom_core::{Band, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::geometry::PointKey;
use crate::live::{CycleLoop, proven};
use crate::rest_facts::SelfTouch;
use crate::validate::{CensusContact, Sector, SectorUnread, TieReads};

/// Why tier 3 could not decide whether a face's boundary crosses itself
/// ([`crate::ValidationError::LoopSelfMeetingUndecided`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `TieRefused` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell apart a meeting in
/// band from a reading that did not finish**: the first's recourse is the
/// scalar's, the others' the reader's own, and today that caller reads
/// which one out of the sentence. When the façade carries it, delete this
/// paragraph and the disposition row with it.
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
    /// Whether the face lies on both sides of the edge, which the loop then
    /// runs twice: a seam.
    within: bool,
    /// What stands at the span's start and stop.
    ends: [ReadEnd; 2],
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
        let (carrier, (t0, t1)) = (self.span.carrier(), self.span.params());
        let ends = (carrier.eval(t0), carrier.eval(t1));
        let window = geom::cover::ParamWindow::new(t0, t1);
        // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
        crate::boxes::cover_box(&crate::cover::edge_cover_over(carrier, window, ends), pad)
    }

    /// It cut into `parts`, its vertices' points `at`.
    fn parts(&self, parts: &[(T, T)], at: [Point3<T>; 2], band: Band) -> Vec<Self>
    where
        T: geom_core::Decide,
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
            Self {
                span,
                ends,
                ..*self
            }
        };
        parts.iter().enumerate().map(part).collect()
    }

    fn shares_a_vertex(&self, other: &Self) -> bool {
        let vertices = |read: &Self| read.ends.map(|end| end.vertex().map(|(v, _)| v));
        let theirs = vertices(other);
        vertices(self)
            .iter()
            .any(|v| v.is_some() && theirs.contains(v))
    }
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
    let face = lp.face();
    let mate = |he| {
        crate::validate::mate(body, he)
            .unwrap_or_else(|| unreachable!("a proven loop's half-edge {he:?} has a mate"))
    };
    let dropped = |he| body.face_of_half_edge(mate(he)) == Some(face);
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

/// The arm on one loop: what it reads, and what it has found.
struct Arm<'a, 'b, T: geom_core::Real> {
    body: &'a Body<T>,
    face: FaceKey,
    ties: &'b TieReads<'a, T>,
    /// The face's outward normal, where its surface is a plane.
    plane: Option<Vec3<T>>,
    band: Band,
    /// The loop's corners at each point key.
    corners: BTreeMap<PointKey, Vec<Sector<T>>>,
    /// The point keys that the face lies all round, where edges within it
    /// alone end.
    surrounded: BTreeSet<PointKey>,
    /// What each place at a vertex came to, for every pair that has it.
    read: BTreeMap<[Cell; 2], At>,
    touches: Vec<SelfTouch>,
    undecided: Option<SelfMeeting>,
}

/// **Whether loop `lp` of a face crosses itself** (module docs), and each
/// touch it makes, `plane` the face's outward normal where its surface is a
/// plane. The first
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
    plane: Option<Vec3<T>>,
    ties: &TieReads<'_, T>,
    refused: &[EdgeKey],
    band: Band,
) -> (Option<SelfMeeting>, Vec<SelfTouch>) {
    let body = lp.body();
    let Edges { kept, within } = surface_boundary(lp);
    let mut reads: Vec<Read<'_, T>> = Vec::new();
    let mut unshown = Vec::new();
    let edges = kept.iter().map(|&(he, _)| (he, false));
    for (he, within) in edges.chain(within.iter().map(|&he| (he, true))) {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        if refused.contains(&edge) {
            continue;
        }
        let Some(curve) = body.proven_edge(edge).certified() else {
            continue; // scaffolding: check 2's
        };
        let (from, to) = crate::query::edge_ends(body, edge);
        let ends = [from, to]
            .map(|v| ReadEnd::Vertex(v, proven(&body.vertices, v, EntityId::Vertex).point));
        let [p0, p1] = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(edge), "end"));
        let span = Span::new(curve.carrier(), curve.params())
            .joined(SpanEnd::Start, p0, band)
            .joined(SpanEnd::Stop, p1, band);
        let read = Read {
            he,
            edge,
            span,
            straight: curve.carrier().kind() == CurveKind::Line,
            forward: body.proven_edge(edge).record().he_plus == he,
            within,
            ends,
        };
        // An edge not shown to be made of such parts is read whole against
        // the others, and against itself not at all.
        match geom_brep::curve_pair::parts_that_run_on(&span, band) {
            Ok(parts) => reads.extend(read.parts(&parts, [p0, p1], band)),
            Err(why) => {
                unshown.push((edge, why));
                reads.push(read);
            }
        }
    }
    let pad = crate::boxes::sweep_pad(band);
    let boxes: Vec<bvh::Aabb> = reads.iter().map(|r| r.boxed(body, pad)).collect();
    let tree = bvh::Bvh::build(&boxes);
    let point = |v| proven(&body.vertices, v, EntityId::Vertex).point;
    let bounded: BTreeSet<PointKey> = kept
        .iter()
        .map(|&(he, _)| point(proven(&body.half_edges, he, EntityId::HalfEdge).start))
        .collect();
    let surrounded = within
        .iter()
        .flat_map(|&he| {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            <[_; 2]>::from(crate::query::edge_ends(body, edge)).map(point)
        })
        .filter(|key| !bounded.contains(key))
        .collect();
    let mut arm = Arm {
        body,
        face: lp.face(),
        ties,
        plane,
        band,
        corners: corners(body, &kept),
        surrounded,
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
        let ends = a.shared_ends(b);
        let (met, fault) = crate::census::meet_unlogged_past(
            &a.span,
            &b.span,
            Some((&ends, self.plane)),
            crate::census::MeetingAsked::Whole,
            self.band,
        );
        let mut open = fault.is_some();
        if let Some(fault) = fault {
            let cells = [Cell::Edge(a.edge), Cell::Edge(b.edge)];
            let named = format_args!("loop edges {:?} and {:?}", a.edge, b.edge);
            self.undecide(
                cells,
                match crate::census::meeting_unread(fault, named) {
                    Ok(why) => SelfMeetingUnread::Unread(why),
                    Err(diag) => SelfMeetingUnread::Escalated(diag),
                },
            );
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
            // loop runs it, and on both sides of a seam.
            if a.within || b.within || (a.forward == b.forward) == (sense == Sense::Same) {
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
        let at_the_cut = |x: SpanEnd, y: SpanEnd| a.end(x).same_place(b.end(y));
        if matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y)) if at_the_cut(x, y)) {
            // The loop's own corner, the corner arm's pinch, or the cut
            // between two parts of one edge.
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
        let round = |read: &Read<'_, T>, key: Option<PointKey>| {
            key.map_or(read.within, |key| self.surrounded.contains(&key))
        };
        if round(a, kx) || round(b, ky) {
            return At::Crosses(cells);
        }
        let (mut s, mut t) = (a.span.at(m.on_a), b.span.at(m.on_b));
        let mut normal = match self.normal_at((a, s), m.point) {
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
            match geom_brep::curve_pair::beside_a_touch(spans, (s, t), normal, self.band) {
                Ok(level) => (s, t) = level.unwrap_or((s, t)),
                Err(diag) => {
                    self.undecide(cells, SelfMeetingUnread::Escalated(diag));
                    return At::Open;
                }
            }
        }
        match self.normal_at((a, s), a.span.carrier().eval(s)) {
            Ok(there) => normal = there,
            Err(why) => {
                self.undecide(cells, why);
                return At::Open;
            }
        }
        let sectors = |arm: &Self, read: &Read<'_, T>, t, key: Option<PointKey>| match key {
            Some(key) => arm.corners.get(&key).cloned().unwrap_or_default(),
            None => Sector::inside_edge(arm.body, read.he, t)
                .into_iter()
                .collect(),
        };
        let (xs, ys) = (sectors(self, a, s, kx), sectors(self, b, t, ky));
        let came = match self.sectors_cross(normal, &xs, &ys) {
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

    /// **The face's outward normal at `p`**, the point of the edge `read` at
    /// its parameter `t`: a plane's own, a spline's at that parameter's chart
    /// point on the edge's image, and any other surface's at `p`.
    ///
    /// # Errors
    ///
    /// Why it is not read.
    fn normal_at(
        &self,
        (read, t): (&Read<'_, T>, T),
        p: Point3<T>,
    ) -> Result<Vec3<T>, SelfMeetingUnread> {
        use crate::face_normal::{NormalAtError, SplineNormalError, face_outward_normal_at};
        if let Some(normal) = self.plane {
            return Ok(normal);
        }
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
        normal: Vec3<T>,
        xs: &[Sector<T>],
        ys: &[Sector<T>],
    ) -> Result<bool, Option<SelfMeetingUnread>> {
        if xs.is_empty() || ys.is_empty() {
            return Err(Some(SelfMeetingUnread::Unsided));
        }
        any_true(
            xs.iter()
                .flat_map(|x| ys.iter().map(move |y| self.two_cross(normal, x, y))),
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
    fn two_cross(
        &self,
        normal: Vec3<T>,
        x: &Sector<T>,
        y: &Sector<T>,
    ) -> Result<bool, SectorUnread> {
        for sector in [x, y] {
            self.ties.sector_turns(normal, sector, self.band)?;
        }
        let overlap = |x: &Sector<T>, y: &Sector<T>| {
            any_true([(x, y), (y, x)].into_iter().flat_map(|(sector, other)| {
                other
                    .sides
                    .iter()
                    .map(|d| self.ties.sector_holds(normal, sector, d, self.band))
            }))
        };
        match (overlap(x, y), overlap(&x.void(), &y.void())) {
            (Ok(false), _) | (_, Ok(false)) => Ok(false),
            (Ok(true), Ok(true)) => Ok(true),
            (Err(why), _) | (_, Err(why)) => Err(why),
        }
    }

    fn touch(&mut self, contact: CensusContact, at: Point3<T>) {
        self.touches.push(SelfTouch {
            contact,
            witness: crate::census::witness(at),
        });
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
