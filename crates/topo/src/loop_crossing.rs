//! **Check 9's self-meeting arm**: a loop of a planar face may touch
//! itself and may not cross itself (`docs/DESIGN.md` `[topology.tiers]`,
//! "one region per face").
//!
//! **What is read.** The face's surface boundary in the loop: its edges
//! less those the face lies on both sides of, a vertex's corner running
//! past a dropped edge to the next kept one. Every two of those edges
//! whose padded boxes meet ([`crate::boxes::edge_box`]) are read through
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
//! **The residue.** An edge on a `Spiric`, NURBS or periodic carrier is
//! not read against another (`validate::reads_carrier`, the list both of
//! check 9's meeting arms take)
//! (`work/restfront/the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges.md`).
//! Two loops of one face meeting are check 9's ring arms'.

use std::collections::BTreeMap;

use geom::CurveKind;
use geom_brep::curve_pair::{Hit, MeetUnread, Meeting, Sense, Span, SpanEnd};
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
use geom_core::{Band, Indeterminate, Point3, Vec3};

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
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
    /// The two parts meet and leave along one ray, and how they part one
    /// order down is not decided.
    Tied(crate::TieRefused),
    /// The two parts meet where the side of one is not read: an edge with
    /// no departure (a NURBS edge), or a corner whose own two sides leave
    /// along one carrier.
    Unsided,
}

/// What the arm found on one loop.
pub(crate) enum SelfMeeting {
    /// The two parts cross.
    Crosses([Cell; 2]),
    /// Whether the two parts cross could not be decided, and no crossing
    /// was found.
    Undecided([Cell; 2], SelfMeetingUnread),
}

/// The arm's broad-phase query. A pair `[k, m]` is of one loop's edges, so
/// its places are that loop's alone: the search opens again for each edge
/// of each loop, and its place in the record tells two loops' pairs apart.
pub(crate) const LOOP_EDGE_PAIRS: SearchSite = SearchSite::new(
    "validate_loop_edge_pairs",
    "the edges of one loop whose boxes meet an edge's",
);

/// One edge of the loop's surface boundary as the arm reads it.
struct Read<'a, T: geom_core::Real> {
    he: HalfEdgeKey,
    edge: EdgeKey,
    span: Span<'a, T>,
    straight: bool,
    /// Whether the loop runs the edge from its start to its stop.
    forward: bool,
    /// The vertices at the span's start and stop, with their point keys.
    ends: [(VertexKey, PointKey); 2],
}

impl<T: geom_core::Real> Read<'_, T> {
    fn end(&self, end: SpanEnd) -> (VertexKey, PointKey) {
        match end {
            SpanEnd::Start => self.ends[0],
            SpanEnd::Stop => self.ends[1],
        }
    }

    /// The ends of each at which the two stand on one point key.
    fn shared_ends(&self, other: &Self) -> Vec<(SpanEnd, SpanEnd)> {
        const ENDS: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
        ENDS.into_iter()
            .flat_map(|x| ENDS.map(|y| (x, y)))
            .filter(|&(x, y)| self.end(x).1 == other.end(y).1)
            .collect()
    }

    fn shares_a_vertex(&self, other: &Self) -> bool {
        self.ends
            .iter()
            .any(|(v, _)| other.ends.iter().any(|(w, _)| v == w))
    }
}

/// The loop's kept half-edges in cycle order, each with the kept one
/// before it at its start ([`surface_boundary`]).
type Kept = Vec<(HalfEdgeKey, HalfEdgeKey)>;

/// **The face's surface boundary in `lp`**: each half-edge of the loop
/// whose edge the face does not lie on both sides of, with the one that
/// arrives at its start, past every dropped edge between them.
fn surface_boundary<T: geom_core::Real>(lp: CycleLoop<'_, T>) -> Kept {
    let body = lp.body();
    let face = lp.face();
    let mate = |he| {
        crate::validate::mate(body, he)
            .unwrap_or_else(|| unreachable!("a proven loop's half-edge {he:?} has a mate"))
    };
    let dropped = |he| body.face_of_half_edge(mate(he)) == Some(face);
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
    for &(he, _) in &kept {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        if refused.contains(&edge) {
            continue;
        }
        let Some(curve) = body.proven_edge(edge).certified() else {
            continue; // scaffolding: check 2's
        };
        let kind = curve.carrier().kind();
        if !crate::validate::reads_carrier(kind) {
            continue; // the residue
        }
        let (from, to) = crate::query::edge_ends(body, edge);
        let ends = [from, to].map(|v| (v, proven(&body.vertices, v, EntityId::Vertex).point));
        let [p0, p1] = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(edge), "end"));
        let span = Span::new(curve.carrier(), curve.params())
            .joined(SpanEnd::Start, p0, band)
            .joined(SpanEnd::Stop, p1, band);
        reads.push(Read {
            he,
            edge,
            span,
            straight: kind == CurveKind::Line,
            forward: body.proven_edge(edge).record().he_plus == he,
            ends,
        });
    }
    let pad = crate::boxes::sweep_pad(band);
    // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
    let boxes: Vec<bvh::Aabb> = reads
        .iter()
        .map(|r| crate::boxes::edge_box(body, r.edge, pad))
        .collect();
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
        let mut open = false;
        let ends = a.shared_ends(b);
        let (met, unread) = crate::census::meet_unlogged_past(
            &a.span,
            &b.span,
            Some((&ends, self.normal)),
            crate::census::MeetingAsked::Whole,
            self.band,
        );
        let fault = match &met {
            Ok(met) => met.undecided,
            Err(refusal) => Some(refusal.fault),
        };
        if let (true, Some(fault)) = (unread, fault) {
            open = true;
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
        let at = |read: &Read<'_, T>, hit| match hit {
            Hit::End(end) => {
                let (vertex, key) = read.end(end);
                (Cell::Vertex(vertex), Some(key))
            }
            Hit::On { .. } => (Cell::Edge(read.edge), None),
        };
        let ((x, kx), (y, ky)) = (at(a, m.on_a), at(b, m.on_b));
        if kx.is_some() && kx == ky {
            return At::Corner; // the loop's own corner, or the corner arm's pinch
        }
        let mut cells = [x, y];
        cells.sort_unstable();
        // Each edge at a vertex meets what the vertex rests on.
        let shared = kx.is_some() || ky.is_some();
        if let Some(&came) = self.read.get(&cells).filter(|_| shared) {
            return came;
        }
        let sectors = |arm: &Self, read: &Read<'_, T>, hit, key: Option<PointKey>| match key {
            Some(key) => arm.corners.get(&key).cloned().unwrap_or_default(),
            None => Sector::inside_edge(arm.body, read.he, read.span.at(hit))
                .into_iter()
                .collect(),
        };
        let (xs, ys) = (sectors(self, a, m.on_a, kx), sectors(self, b, m.on_b, ky));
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
        for sector in [x, y] {
            self.ties.sector_turns(self.normal, sector, self.band)?;
        }
        let overlap = |x: &Sector<T>, y: &Sector<T>| {
            any_true([(x, y), (y, x)].into_iter().flat_map(|(sector, other)| {
                other
                    .sides
                    .iter()
                    .map(|d| self.ties.sector_holds(self.normal, sector, d, self.band))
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
