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
//! ([`crate::validate::Sector::holds`]). Where the two sectors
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

use std::collections::{BTreeMap, BTreeSet};

use geom::CurveKind;
use geom_brep::claim::edge::FaceAt;
use geom_brep::curve_pair::{Hit, MeetUnread, Meeting, Sense, Span, SpanEnd};
use geom_core::{Band, Indeterminate, Point3};

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
use crate::geometry::PointKey;
use crate::live::{CycleLoop, proven};
use crate::rest_facts::SelfTouch;
use crate::validate::{CensusContact, Sector, SectorUnread};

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
    /// Which side of one part the other leaves on was not read, no number
    /// lying in the band.
    Side(geom_brep::claim::edge::Unread),
    /// The two parts meet where the face has no sector to read: an edge
    /// whose carrier is not certified. Or they run within the band's zero of
    /// each other on two curves, which no reading says the loop crosses along
    /// or not.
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

/// The arm's broad-phase query.
const LOOP_EDGE_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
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

/// The arm on one loop: what it reads, and what it has found.
struct Arm<'a, 'b, T: geom_core::Real> {
    body: &'a Body<T>,
    /// The ties tier 3 refused.
    ties: &'b [(VertexKey, [EdgeKey; 2])],
    face: FaceAt<'a, T>,
    band: Band,
    /// The loop's corners at each point key.
    corners: BTreeMap<PointKey, Vec<Sector<T>>>,
    read: BTreeSet<[Cell; 2]>,
    touches: Vec<SelfTouch>,
    undecided: Option<SelfMeeting>,
}

/// **Whether loop `lp` of the planar face `face` crosses itself**
/// (module docs), and each touch it makes. The first
/// crossing found is reported over an undecided pair, and the first
/// undecided pair only where no crossing is found. An edge in `refused`
/// is one check 2 refused, whose carrier does not reach its vertices, and
/// is not read; `ties` are those tier 3 refused.
///
/// # Panics
///
/// Where the reader faults ([`geom_brep::curve_pair::MeetKind::Fault`]): a carrier it misread,
/// or two of its readings contradicting, which no body reaches.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: check 9's broad phase over one loop's
// edges, as over a face's rings (argued beside topo::census in geom-core real.rs)
pub(crate) fn loop_self_meetings<'a, T: geom_brep::ScalarLanes + geom_core::Bounds>(
    lp: CycleLoop<'a, T>,
    face: FaceAt<'a, T>,
    ties: &[(VertexKey, [EdgeKey; 2])],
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
        face,
        band,
        corners: corners(body, &kept),
        read: BTreeSet::new(),
        touches: Vec::new(),
        undecided: None,
    };
    for (k, own) in boxes.iter().enumerate() {
        let mut others = tree.overlapping(LOOP_EDGE_PAIRS, own);
        others.sort_unstable();
        for m in others.into_iter().filter(|&m| m < k) {
            if let Some(cells) = arm.pair(&reads[m], &reads[k]) {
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
        let side = |he| {
            let edge = body.half_edges.get(he)?.edge;
            Some((he, edge, crate::star::corner::edge_run(body, he)?))
        };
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

impl<T: geom_brep::ScalarLanes> Arm<'_, '_, T> {
    /// Keeps the first undecided meeting.
    fn undecide(&mut self, cells: [Cell; 2], why: SelfMeetingUnread) {
        self.undecided
            .get_or_insert(SelfMeeting::Undecided(cells, why));
    }

    /// Two edges of the loop read against each other: the two parts that
    /// cross, where they do.
    fn pair(&mut self, a: &Read<'_, T>, b: &Read<'_, T>) -> Option<[Cell; 2]> {
        // Two lines from one vertex meet again nowhere, and one along the
        // other is a coincidence tier 3 has handed on
        // (`crate::tied_vertex`).
        if a.straight && b.straight && a.shares_a_vertex(b) {
            return None;
        }
        let ends = a.shared_ends(b);
        let (met, unread) = crate::census::meet_unlogged_past(
            &a.span,
            &b.span,
            Some((&ends, self.face.normal)),
            crate::census::MeetingAsked::Whole,
            self.band,
        );
        let fault = match &met {
            Ok(met) => met.undecided,
            Err(refusal) => Some(refusal.fault),
        };
        if let (true, Some(fault)) = (unread, fault) {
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
        let run = shared.and_then(|sense| Some((sense, self.shared_run(a.edge, b.edge)?)));
        if let Some((sense, on_run)) = run {
            // The face's half-disc lies on one side of each run as the
            // loop runs it.
            if (a.forward == b.forward) == (sense == Sense::Same) {
                return Some([Cell::Edge(a.edge), Cell::Edge(b.edge)]);
            }
            let [a, b] = crate::census::ordered(a.edge, b.edge);
            self.touch(CensusContact::EdgeEdgeOverlap { a, b }, on_run);
        }
        points
            .iter()
            // A point of the run inside both edges is no meeting of its own.
            .filter(|m| {
                !(run.is_some() && matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })))
            })
            .find_map(|m| self.meeting(a, b, m))
    }

    /// Where two edges read as one curve run along each other for a
    /// length, a point of the run as the census reads an overlap: two arcs
    /// of one circle may share its curve and meet at their ends alone. The
    /// gate backs the touch by the census's record, so its reading says
    /// whether there is one. Of two lines within the zero of each other over
    /// their overlap that each go on past the other's end, it may read none
    /// ([`crate::census::line_overlap`]): the run's middle is then a meeting
    /// like any other.
    fn shared_run(&self, a: EdgeKey, b: EdgeKey) -> Option<Point3<T>> {
        if crate::census::edge_is_line(self.body, a) {
            crate::census::line_overlap(self.body, a, b, self.band)
        } else {
            crate::census::curved_overlap(self.body, a, b, self.band).map(|met| met.point)
        }
    }

    /// One meeting of `a` and `b` read by the face's sectors there: the
    /// two parts, where they cross.
    fn meeting(&mut self, a: &Read<'_, T>, b: &Read<'_, T>, m: &Meeting<T>) -> Option<[Cell; 2]> {
        let at = |read: &Read<'_, T>, hit| match hit {
            Hit::End(end) => {
                let (vertex, key) = read.end(end);
                (Cell::Vertex(vertex), Some(key))
            }
            Hit::On { .. } => (Cell::Edge(read.edge), None),
        };
        let ((x, kx), (y, ky)) = (at(a, m.on_a), at(b, m.on_b));
        if kx.is_some() && kx == ky {
            return None; // the loop's own corner, or the corner arm's pinch
        }
        let mut cells = [x, y];
        cells.sort_unstable();
        // Each edge at a vertex meets what the vertex rests on.
        if (kx.is_some() || ky.is_some()) && !self.read.insert(cells) {
            return None;
        }
        let sectors = |arm: &Self, read: &Read<'_, T>, hit, key: Option<PointKey>| match key {
            Some(key) => arm.corners.get(&key).cloned().unwrap_or_default(),
            None => Sector::inside_edge(arm.body, read.he, read.span.at(hit))
                .into_iter()
                .collect(),
        };
        let (xs, ys) = (sectors(self, a, m.on_a, kx), sectors(self, b, m.on_b, ky));
        match self.sectors_cross(&xs, &ys) {
            Ok(true) => return Some(cells),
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
            }
            Err(Some(why)) => self.undecide(cells, why),
            // Tier 3 has refused the tie it needed.
            Err(None) => {}
        }
        None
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
            SectorUnread::Side(why) => Some(SelfMeetingUnread::Side(why)),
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
    /// allows.
    ///
    /// **A side along a bound of the other** says nothing at one end of the
    /// run of the two edges: a loop that comes to the run from one side and
    /// leaves it to the other crosses, and lies apart at each end. Where the
    /// census reads the two on one curve ([`Self::shared_run`]) their pair's
    /// run says which ([`Self::pair`]). Two within the zero of each other on
    /// two curves have no such reading, and refuse
    /// ([`SelfMeetingUnread::Unsided`]).
    ///
    /// # Errors
    ///
    /// A reading neither answer stands without.
    fn two_cross(&self, x: &Sector<T>, y: &Sector<T>) -> Result<bool, SectorUnread> {
        let overlap = |x: &Sector<T>, y: &Sector<T>| {
            any_true([(x, y), (y, x)].into_iter().flat_map(|(sector, other)| {
                other.sides.iter().map(|d| {
                    match sector.bound_beside(d, self.face, self.ties, self.band)? {
                        Ok(inside) => Ok(inside),
                        Err(bound) if bound == d.1 || self.shared_run(bound, d.1).is_some() => {
                            Ok(false)
                        }
                        Err(_) => Err(SectorUnread::Unsided),
                    }
                })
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
