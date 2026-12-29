//! **Two cycles of one face that touch are one cycle through a vertex
//! there** (DESIGN `[topology.tiers]`: a face's cycles do not meet).
//!
//! An operand whose two parts touch along a line or at a point carries
//! that touch as a record. A cut across it leaves each part its own
//! section, and where both bound one face of the result (the slab's top,
//! around a rod that rests on a plate's side) the sections are two cycles
//! of that face, and the carry lands the record on the cells of the two
//! that meet: two edges, a vertex and an edge, or two vertices. The join
//! cuts the parts one at a time and never reads the point.
//!
//! [`one_cycle`] reads the records the carry landed. For each whose two
//! cells lie on two cycles of one face it puts a vertex on each at the
//! meeting, dividing an edge that has none there, and fuses the two with
//! a joint across the cycles ([`super::zip::fuse_by_joint`]), so that one
//! cycle passes the vertex twice. The record is then structure, and goes.
//!
//! **How the ends pair is no choice** where each cycle passes the point
//! once: the one cycle that both make enters along the first and leaves
//! along the second, and enters along the second and leaves along the
//! first. The other pairing is the two cycles as they were. Where a cycle
//! already passes the vertex more than once, the pass is the one whose
//! corner holds the other cycle ([`super::slit::pass_into`]): a cycle with
//! one pass lies in one corner. Two cycles that both pass more than once
//! could lie in several corners of each other, where no one pass joins them
//! without a crossing. An edge passes its own vertex once, so only two
//! vertices could be such a pair, and it is refused
//! ([`EdgeInFaceGap::Shared`]).
//!
//! **A closed edge has its vertex at the meeting.** A circle that crosses
//! no other edge has one vertex, which the op put anywhere on it. Once the
//! circle is divided where it meets another cycle, that vertex lies between
//! two pieces of one curve, and the pieces are joined over it
//! (`[topology.conventions]`, maximal edges).
//!
//! **A vertex already at the point is the one used.** One of the two cells
//! is a vertex where the parts stand on the face and a corner of one is
//! there. Where the face cuts through the parts instead, a vertex of either
//! is on both by then: the join pierces the face with the edge that holds
//! the touch and meets the point itself. No pose is known in which both
//! cells are vertices, since the join makes one of two that a record pairs;
//! a record of two is fused as it stands.
//!
//! **A cycle that meets itself is left as it is**: its record names the
//! touch, and the gate reads it. So where touches close a round (three
//! rods each on the other two, a rod between two walls), all but one of
//! them are vertices, and the last is a record. Which one is last hangs
//! on the order of the records, which is the order the operand's own
//! records were listed in.

use std::collections::BTreeSet;

use geom_brep::curve_pair::{Hit, Span, meet};
use geom_core::{Band, Decide, Tol};

use super::BooleanError;
use super::slit::{
    EdgeInFaceGap, joint_desync, loop_leaving, meet_refused, on_span, pass_into, span_of,
};
use crate::body::Body;
use crate::coincidence::Cited;
use crate::contact_records::{Contact, ContactPairError, ContactRecords};
use crate::edge_join::{EdgeJoin, joined_cell};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
use crate::lineage::{Fusions, LineageRows};
use crate::live::proven;
use crate::{Cell, Fate, Lineage};

/// An edge [`one_cycle`] divided where another cycle meets it.
#[derive(Clone, Copy)]
struct Divided {
    /// The new piece, the edge's end part; the edge's key holds the rest.
    piece: EdgeKey,
    /// The edge divided.
    of: EdgeKey,
    /// The edge's ends before.
    ends: [VertexKey; 2],
    /// The vertex put between the two.
    at: VertexKey,
}

/// What [`one_cycle`] did to the body.
pub(super) struct Joined {
    /// Each edge it divided, in the order it did.
    divided: Vec<Divided>,
    /// Each vertex it fused into another, as `(dead, kept)`.
    pub(super) fused: Fusions,
    /// Each join over the vertex of a closed edge it divided.
    pub(super) joins: Vec<EdgeJoin>,
}

/// What one meeting did to the body: one row of [`Joined`].
struct Meeting {
    divided: Vec<Divided>,
    /// The fusion, `(dead, kept)`.
    fused: (VertexKey, VertexKey),
    joins: Vec<EdgeJoin>,
}

impl Joined {
    /// Each edge minted, with the edge it was divided off, whichever of the
    /// two a join kept.
    pub(super) fn pieces(&self) -> impl Iterator<Item = (EdgeKey, EdgeKey)> + '_ {
        self.divided.iter().map(|d| (d.piece, d.of))
    }

    /// **Every stretch of a lost region along an edge it divided lies along
    /// each of the pieces** ([`super::DiscardRow::bordered`]): a stretch is
    /// read as the edge between its two ends, which no edge joins once the
    /// edge is two, so a stretch over each piece is put beside it. The one
    /// whole stretch stays, since another edge between the same two ends
    /// can be the one it lies along. Where the region's edge runs along a
    /// part of the divided edge alone, how far it runs on either piece is not
    /// said ([`super::LostStretch::reaches`]).
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where an end does not settle on a cell
    /// of `body`, the result.
    pub(super) fn border_each_piece<T: geom_core::Real>(
        &self,
        naming: &mut super::BooleanNaming,
        body: &Body<T>,
    ) -> Result<(), BooleanError> {
        let closed = |d: &&Divided| self.joins.iter().any(|j| j.vertex == d.ends[0]);
        // A closed edge joined over its vertex is one edge still, which the
        // whole stretch lies along.
        for d in self.divided.iter().filter(|d| !closed(d)) {
            let settler = naming.settler(body);
            let unsettled = |_| {
                joint_desync("an end of an edge two cycles met on does not settle on the result")
            };
            let ends = [
                settler.settle(d.ends[0]).map_err(unsettled)?,
                settler.settle(d.ends[1]).map_err(unsettled)?,
            ];
            let on = Cell::Edge(naming.joined_edge(d.of));
            // Between the edge's ends, or, where the output stage's join
            // left an end inside the edge, from there.
            let along = |x: Cell, y: Cell| {
                [x, y] == ends
                    || [y, x] == ends
                    || (x == on && (y == on || ends.contains(&y)))
                    || (y == on && ends.contains(&x))
            };
            let over = |stretches: &[super::LostStretch]| {
                let mut more = Vec::new();
                for s in stretches {
                    let xs = settler.settle_cones(s.ends.0).map_err(unsettled)?;
                    let ys = settler.settle_cones(s.ends.1).map_err(unsettled)?;
                    if xs.iter().any(|&x| ys.iter().any(|&y| along(x, y))) {
                        let to = |end| super::LostStretch {
                            edge: s.edge,
                            ends: (end, d.at),
                            reaches: (s.whole(), s.whole()),
                        };
                        more.extend(d.ends.map(to));
                    }
                }
                Ok::<_, BooleanError>(more)
            };
            let more = naming
                .discards
                .iter()
                .map(|row| Ok((over(&row.bordered)?, over(&row.bordered_through)?)))
                .collect::<Result<Vec<_>, BooleanError>>()?;
            for (row, (bordered, through)) in naming.discards.iter_mut().zip(more) {
                row.bordered.extend(bordered);
                row.bordered_through.extend(through);
            }
        }
        Ok(())
    }
}

/// **Makes one cycle of every two cycles of a face a record says meet**
/// (module docs), one meeting at a time, the cycles read again after
/// each. Returns what it did, and the records that hold after it: a
/// record of a divided edge is read again on its pieces and its vertex.
///
/// A pair whose edges do not meet at one point inside both is passed over
/// and stays two cycles. Tier 3 refuses two cycles that meet where it reads
/// the meeting, which it does not on every edge (`[topology.tiers]`, *Not
/// yet*, one region per face), so such a pair can stand in the result with
/// its record.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the meeting, or a vertex's place on
/// an edge, is in band; [`BooleanError::EdgeInFace`] where it is not read
/// ([`EdgeInFaceGap::CrossedCurve`], [`EdgeInFaceGap::Unplaced`]);
/// [`BooleanError::CarryRefused`] ([`super::RefusedRow::CycleReread`])
/// where a record of a divided edge lands on none of its pieces; the
/// splits' and the fusion's refusals.
pub(super) fn one_cycle<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    contacts: ContactRecords,
    band: Band,
    tol: Tol,
) -> Result<(Joined, ContactRecords), BooleanError> {
    let mut records = contacts;
    let mut joined = Joined {
        divided: Vec::new(),
        fused: Fusions::new(LineageRows::Fusions),
        joins: Vec::new(),
    };
    // Each meeting leaves the body one cycle fewer.
    while let Some((made, meeting)) = first_meeting(body, &records, band, tol)? {
        records = reread(body, &records, made, &meeting, band)?;
        joined.fused.push(meeting.fused)?;
        joined.divided.extend(meeting.divided);
        joined.joins.extend(meeting.joins);
    }
    Ok((joined, records))
}

/// The first of `records` whose two cycles meet at one point, made one
/// there; `None` where none does.
fn first_meeting<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    records: &ContactRecords,
    band: Band,
    tol: Tol,
) -> Result<Option<(Contact, Meeting)>, BooleanError> {
    for row in records.rows() {
        let contact = row.record;
        let Some((face, loops)) = apart(body, contact) else {
            continue;
        };
        // question-mark: not-a-search — every record of two cycles is owed its reading: one that
        // is not decided leaves the face with cycles that may meet.
        let Some((ends, divided)) = vertices_at(body, contact, face, band, tol)? else {
            continue;
        };
        // question-mark: not-a-search — the meeting is found, and the loop ends with this pass.
        let fused = fuse_at(body, face, loops, ends, band, tol)?;
        let closed: Vec<VertexKey> = (divided.iter())
            .filter(|d| d.ends[0] == d.ends[1])
            .map(|d| d.ends[0])
            .collect();
        // Two pieces of one edge are one construction, so the join decides
        // no coincidence and its Zeros are no rows.
        let (joins, ..) = crate::edge_join::join_all(
            body,
            band,
            tol,
            &|v| closed.contains(&v),
            &BTreeSet::new(),
        )?;
        return Ok(Some((
            contact,
            Meeting {
                divided,
                fused,
                joins,
            },
        )));
    }
    Ok(None)
}

/// A face that holds the two cells of `contact` on two of its cycles, and
/// the two cycles, in the record's order.
fn apart<T: Decide>(body: &Body<T>, contact: Contact) -> Option<(FaceKey, [LoopKey; 2])> {
    let on = contact.cells().map(|cell| cycles_through(body, cell));
    on[0].iter().find_map(|&(face, x)| {
        let &(_, y) = on[1].iter().find(|&&(f, y)| f == face && y != x)?;
        let shares = on[1].contains(&(face, x)) || on[0].contains(&(face, y));
        (!shares).then_some((face, [x, y]))
    })
}

/// Every cycle that passes `cell`, a vertex or an edge, with its face.
fn cycles_through<T: Decide>(body: &Body<T>, cell: Cell) -> Vec<(FaceKey, LoopKey)> {
    let halves: Vec<HalfEdgeKey> = match cell {
        Cell::Edge(e) => {
            let edge = proven(&body.edges, e, EntityId::Edge);
            vec![edge.he_plus, edge.he_minus]
        }
        Cell::Vertex(v) => body
            .edges_of_vertex(v)
            .into_iter()
            .flatten()
            .flat_map(|e| {
                let edge = proven(&body.edges, e, EntityId::Edge);
                [edge.he_plus, edge.he_minus]
            })
            .filter(|&h| proven(&body.half_edges, h, EntityId::HalfEdge).start == v)
            .collect(),
        Cell::Face(_) => Vec::new(),
    };
    halves
        .into_iter()
        .filter_map(|h| {
            let cycle = proven(&body.half_edges, h, EntityId::HalfEdge).parent_loop;
            Some((body.face_of_half_edge(h)?, cycle))
        })
        .collect()
}

/// The vertex each cell of a record has at the meeting, in the record's
/// order, with each edge divided to put one there.
type AtMeeting = ([VertexKey; 2], Vec<Divided>);

/// **Puts a vertex on each of `contact`'s cells where they meet**, both on
/// one point key: a cell that is a vertex has it, and an edge is divided
/// there. `None` where two edges do not meet at one point inside both.
fn vertices_at<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    contact: Contact,
    face: FaceKey,
    band: Band,
    tol: Tol,
) -> Result<Option<AtMeeting>, BooleanError> {
    let gone = || joint_desync("an edge two cycles of a face meet on does not resolve");
    Ok(match contact.cells() {
        [Cell::Vertex(v), Cell::Vertex(w)] => Some(([v, w], Vec::new())),
        [Cell::Vertex(v), Cell::Edge(edge)] => {
            let unplaced = BooleanError::EdgeInFace {
                edge,
                face,
                gap: EdgeInFaceGap::Unplaced,
            };
            let point = crate::readback::vertex_point(body, v).map_err(|_| gone())?;
            let (carrier, span) = span_of(body, edge).ok_or_else(gone)?;
            let at = on_span(&Span::new(&carrier, span), point, band, unplaced)?;
            let ends = crate::query::edge_ends(body, edge).into();
            let split = body.split_edge_onto(edge, at, v, tol)?;
            let divided = Divided {
                piece: split.new_edge,
                of: edge,
                ends,
                at: split.vertex,
            };
            Some(([v, split.vertex], vec![divided]))
        }
        [Cell::Edge(edge), Cell::Edge(other)] => {
            let unread = BooleanError::EdgeInFace {
                edge,
                face,
                gap: EdgeInFaceGap::CrossedCurve,
            };
            let (on_edge, edge_span) = span_of(body, edge).ok_or_else(gone)?;
            let (on_other, other_span) = span_of(body, other).ok_or_else(gone)?;
            let met = meet(
                &Span::new(&on_edge, edge_span),
                &Span::new(&on_other, other_span),
                band,
            )
            .map_err(|refusal| meet_refused(refusal.fault, unread))?;
            let ([one], None) = (&met.points[..], met.shared) else {
                return Ok(None);
            };
            let (Hit::On { t, .. }, Hit::On { t: u, .. }) = (one.on_a, one.on_b) else {
                return Ok(None);
            };
            let ends = [edge, other].map(|e| crate::query::edge_ends(body, e).into());
            let first = body.split_edge_at(edge, t, one.point, tol)?;
            let second = body.split_edge_onto(other, u, first.vertex, tol)?;
            Some((
                [first.vertex, second.vertex],
                vec![
                    Divided {
                        piece: first.new_edge,
                        of: edge,
                        ends: ends[0],
                        at: first.vertex,
                    },
                    Divided {
                        piece: second.new_edge,
                        of: other,
                        ends: ends[1],
                        at: second.vertex,
                    },
                ],
            ))
        }
        // No cycle passes a face.
        _ => None,
    })
}

/// **Fuses the vertices `ends` of `face`'s two cycles `loops`** by a joint
/// across the two, which makes them one: `(dead, kept)`.
fn fuse_at<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    loops: [LoopKey; 2],
    ends: [VertexKey; 2],
    band: Band,
    tol: Tol,
) -> Result<(VertexKey, VertexKey), BooleanError> {
    let gone = || joint_desync("a cycle does not pass the vertex it meets another at");
    let passes = |k: usize| -> Vec<HalfEdgeKey> {
        loop_leaving(body, face, ends[k])
            .into_iter()
            .filter(|&h| proven(&body.half_edges, h, EntityId::HalfEdge).parent_loop == loops[k])
            .collect()
    };
    let refused = |gap| BooleanError::EdgeInFace {
        edge: proven(
            &body.half_edges,
            passes(0).first().copied().unwrap_or_default(),
            EntityId::HalfEdge,
        )
        .edge,
        face,
        gap,
    };
    if (0..2).all(|k| passes(k).len() > 1) {
        return Err(refused(EdgeInFaceGap::Shared));
    }
    let mut at = [HalfEdgeKey::default(); 2];
    for k in 0..2 {
        at[k] = match passes(k)[..] {
            [] => return Err(gone()),
            [one] => one,
            // The corner that holds the way the other cycle leaves.
            _ => {
                let toward = *passes(1 - k).first().ok_or_else(gone)?;
                let aim = super::fate::departure(body, toward).map(|d| d.ray());
                pass_into(body, face, ends[k], aim, &refused, band)?.ok_or_else(gone)?
            }
        };
    }
    let joint = super::zip::Joint::between(body, at[0], at[1]).ok_or_else(gone)?;
    super::zip::fuse_by_joint(body, joint, ends[0], joint_desync, tol)
}

/// The records after `made`, the record two cycles were joined at, became
/// structure, in their order: one naming the vertex the fusion took names
/// the one it kept, one naming a divided edge lands on its pieces and that
/// vertex, wherever it is met (`[topology.records]`'s carry), and one naming
/// a cell a join took names the edge that holds it.
fn reread<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    made: Contact,
    meeting: &Meeting,
    band: Band,
) -> Result<ContactRecords, BooleanError> {
    let (dead, kept) = meeting.fused;
    // A closed edge joined over its vertex is one edge still.
    let divided: Vec<Divided> = (meeting.divided.iter())
        .filter(|d| !meeting.joins.iter().any(|j| j.vertex == d.ends[0]))
        .copied()
        .collect();
    let mut held: Vec<(usize, Contact)> = Vec::new();
    let mut on_divided: Vec<([Cell; 2], usize)> = Vec::new();
    for (index, row) in records.rows().iter().enumerate() {
        if row.record == made {
            continue;
        }
        let cells = row.record.cells().map(|c| match c {
            Cell::Vertex(v) if v == dead => Cell::Vertex(kept),
            c => joined_cell(&meeting.joins, c),
        });
        if divided.iter().any(|d| cells.contains(&Cell::Edge(d.of))) {
            on_divided.push((cells, index));
            continue;
        }
        match Contact::new(body, cells[0], cells[1]) {
            Ok(record) => held.push((index, record)),
            // The fusion made the two one, or one bound the other.
            Err(ContactPairError::OneCell(_) | ContactPairError::Incident(_)) => {}
        }
    }
    let lineage = divided.iter().fold(Lineage::new(), |lineage, d| {
        let division = crate::lineage::Division {
            pieces: vec![Cell::Edge(d.of), Cell::Edge(d.piece)],
            minted: vec![Cell::Vertex(kept)],
            removed: Vec::new(),
        };
        lineage
            .with(Cell::Edge(d.of), Fate::Divided(division))
            .unwrap_or_else(|e| unreachable!("each divided edge is stated once: {e:?}"))
    });
    let cells: Vec<[Cell; 2]> = on_divided.iter().map(|&(cells, _)| cells).collect();
    let refused = |refusal| BooleanError::CarryRefused {
        row: super::RefusedRow::CycleReread,
        refusal,
    };
    let landed = crate::contact_records::landings(
        &cells,
        &lineage,
        (&[body], None),
        &mut crate::contact_records::Confirms::new(1),
        band,
        T::region_lane(),
    )
    .map_err(|refusal| {
        let index = on_divided[refusal.record() as usize].1;
        refused(refusal.renumbered(crate::coincidence::index(index)))
    })?;
    for landing in landed {
        let index = on_divided[landing.row].1;
        if landing.minted {
            return Err(refused(crate::CarryRefusal::MintedMeeting {
                record: crate::coincidence::index(index),
                cells: landing.pair.cells(),
            }));
        }
        held.push((index, landing.pair));
    }
    held.sort_by_key(|&(index, _)| index);
    let mut out = ContactRecords::default();
    for (index, record) in held {
        out.push(Cited::new(record, records.rows()[index].cites.clone()));
    }
    Ok(out)
}
