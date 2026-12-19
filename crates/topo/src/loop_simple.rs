//! **Check 9's simple-loop arm**: a loop of a planar face meets itself
//! only where two of its edges share an end (`docs/DESIGN.md`
//! `[topology.tiers]`, "one region per face": its cycles are simple).
//!
//! **What is read.** Every two distinct edges of one loop whose padded
//! boxes meet ([`crate::boxes::edge_box`]) are read through the kernel's
//! one curve-pair meeting reader ([`geom_brep::curve_pair::meet`]), each
//! edge's span named at its own vertices' points ([`Span::joined`]). A
//! meeting at an end of each, the two ends' vertices on one point key,
//! is the loop's own corner, or a pinch the corner arm reads
//! (`validate`'s `pinch_corner_errors`). Any other meeting is the loop
//! meeting itself: an edge's interior against another edge, or against
//! a vertex of the loop, or two vertices at one place on two point keys.
//! A pair cleared by its boxes is more than twice the sweep's pad apart,
//! so no meeting or escalation about the pair's spans is reachable on it
//! (`validate`'s `ring_pairs` states the same of two rings).
//!
//! **What is left to others.** An edge walked both ways in the loop is
//! read once: the face lies on both sides of it, so it bounds nothing of
//! the face's region. Two edges the reader reads as one curve sharing a
//! run, from an end they share, are a coincidence, which tier 3 hands on
//! and the at-rest gate reads ([`crate::tied_vertex`]'s module docs); a
//! shared run whose edges share no end is the loop running along itself,
//! and refuses.
//!
//! **The residue.** An edge on a `Spiric`, NURBS or periodic carrier is
//! not read: the reader would walk it, which no closed form bounds the
//! cost of on every planar face of every validated body. A loop
//! crossing itself along such an edge is not seen, and its ends are
//! still read wherever they meet an edge of the closed-form kinds.

use geom::CurveKind;
use geom_brep::curve_pair::{Hit, MeetKind, MeetUnread, Meeting, Span, SpanEnd, meet};
use geom_core::{Band, Indeterminate};

use crate::entity::{EdgeKey, EntityId};
use crate::geometry::PointKey;
use crate::live::{CycleLoop, proven};

/// Why [`loop_self_contact`] could not decide whether two edges of one
/// loop meet ([`crate::ValidationError::LoopSelfContactUndecided`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `TieRefused` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/self-contact-unread-is-a-rung-under-loop-self-contact-undecided.md`).
///
/// **The falsifier is a Python caller who must tell apart a contact in
/// band from a reading that did not finish**: the first's recourse is the
/// scalar's, the second's the meeting reader's own, and today that caller
/// reads which one out of the sentence. When the façade carries it,
/// delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SelfContactUnread {
    /// A decision fell in the band's gap, or the reader read the two in
    /// band where they can meet.
    Escalated(Indeterminate),
    /// The reader did not run to an answer, and no margin says how far
    /// it was.
    Unread(MeetUnread),
}

/// What [`loop_self_contact`] found on one loop.
pub(crate) enum SelfContact {
    /// Two edges of the loop, in its cycle order, meet away from an end
    /// they share.
    Meets([EdgeKey; 2]),
    /// Whether two edges of the loop meet away from an end they share
    /// could not be decided, and no pair was found meeting.
    Undecided([EdgeKey; 2], SelfContactUnread),
}

/// [`loop_self_contact`]'s query.
const LOOP_EDGE_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "validate_loop_edge_pairs",
    "the edges of one loop whose boxes meet an edge's",
);

/// One edge of the loop as the arm reads it.
struct Read<'a, T: geom_core::Real> {
    edge: EdgeKey,
    span: Span<'a, T>,
    /// The point keys of the vertices at the span's start and stop.
    ends: [PointKey; 2],
}

impl<T: geom_core::Real> Read<'_, T> {
    fn end(&self, end: SpanEnd) -> PointKey {
        match end {
            SpanEnd::Start => self.ends[0],
            SpanEnd::Stop => self.ends[1],
        }
    }

    fn shares_an_end(&self, other: &Self) -> bool {
        self.ends.iter().any(|k| other.ends.contains(k))
    }
}

/// **Whether loop `lp` meets itself** (module docs): `None` where every
/// two of its edges the arm reads meet only at ends they share, or the
/// first pair found meeting elsewhere. A definite meeting anywhere is
/// reported over an undecided pair elsewhere, and an undecided pair with
/// no meeting found is [`SelfContact::Undecided`], never `None`. An edge
/// in `refused` is one check 2 refused, whose carrier does not reach its
/// vertices, and is not read.
///
/// # Panics
///
/// Where the reader faults ([`MeetKind::Fault`]): a carrier it misread,
/// or two of its readings contradicting, which no body reaches.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: check 9's broad phase over one loop's
// edges, as over a face's rings (argued beside topo::census in geom-core real.rs)
pub(crate) fn loop_self_contact<T: geom::StoresFoot + geom_core::Bounds>(
    lp: CycleLoop<'_, T>,
    refused: &[EdgeKey],
    band: Band,
) -> Option<SelfContact> {
    let body = lp.body();
    let mut reads: Vec<Read<'_, T>> = Vec::new();
    for member in lp.edges() {
        let edge = member.edge.key();
        if refused.contains(&edge) || reads.iter().any(|r| r.edge == edge) {
            continue; // check 2's, or walked both ways (module docs)
        }
        let Some(curve) = member.edge.certified() else {
            continue; // scaffolding: check 2's
        };
        match curve.carrier().kind() {
            CurveKind::Line | CurveKind::Circle | CurveKind::Ellipse => {}
            CurveKind::Spiric | CurveKind::Nurbs | CurveKind::Periodic => continue, // the residue
        }
        let (from, to) = crate::query::edge_ends(body, edge);
        let ends = [from, to].map(|v| proven(&body.vertices, v, EntityId::Vertex).point);
        let [p0, p1] = [from, to].map(|v| body.linked_vertex_point(v, EntityId::Edge(edge), "end"));
        let span = Span::new(curve.carrier(), curve.params())
            .joined(SpanEnd::Start, p0, band)
            .joined(SpanEnd::Stop, p1, band);
        reads.push(Read { edge, span, ends });
    }
    let pad = crate::boxes::sweep_pad(band);
    // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
    let boxes: Vec<bvh::Aabb> = reads
        .iter()
        .map(|r| crate::boxes::edge_box(body, r.edge, pad))
        .collect();
    let tree = bvh::Bvh::build(&boxes);
    let mut undecided = None;
    for (k, own) in boxes.iter().enumerate() {
        let mut others = tree.overlapping(LOOP_EDGE_PAIRS, own);
        others.sort_unstable();
        for m in others.into_iter().filter(|&m| m < k) {
            let (a, b) = (&reads[m], &reads[k]);
            let pair = [a.edge, b.edge];
            match meet(&a.span, &b.span, band) {
                Ok(meetings) => {
                    let joint = |m: &Meeting<T>| at_a_shared_end(a, b, m);
                    let apart = match meetings.shared {
                        Some(_) => a.shares_an_end(b) || meetings.points.iter().all(joint),
                        None => meetings.points.iter().all(joint),
                    };
                    if !apart {
                        return Some(SelfContact::Meets(pair));
                    }
                }
                Err(refusal) => {
                    if refusal.shared.is_none()
                        && !refusal.found.iter().all(|m| at_a_shared_end(a, b, m))
                    {
                        return Some(SelfContact::Meets(pair));
                    }
                    let why = match refusal.fault.kind() {
                        MeetKind::Escalated(diag) | MeetKind::Touch(diag) => {
                            SelfContactUnread::Escalated(diag)
                        }
                        MeetKind::Unread(why) => SelfContactUnread::Unread(why),
                        MeetKind::Fault { what } => unreachable!(
                            "check 9: the meeting reading of edges {:?} and {:?} of loop {:?} \
                             faulted: {what}",
                            a.edge,
                            b.edge,
                            lp.key()
                        ),
                    };
                    undecided = undecided.or(Some(SelfContact::Undecided(pair, why)));
                }
            }
        }
    }
    undecided
}

/// Whether meeting `m` of `a` and `b` is at an end of each whose vertices
/// share one point key: the loop's own corner, or a pinch.
fn at_a_shared_end<T: geom_core::Real>(a: &Read<'_, T>, b: &Read<'_, T>, m: &Meeting<T>) -> bool {
    match (m.on_a, m.on_b) {
        (Hit::End(ea), Hit::End(eb)) => a.end(ea) == b.end(eb),
        _ => false,
    }
}
