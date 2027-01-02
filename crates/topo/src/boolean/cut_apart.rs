//! **A face whose boundary cuts it apart at a point is two faces there**
//! (`docs/DESIGN.md` `[topology.tiers]`: a face's boundary bounds one
//! region).
//!
//! The boundary of a result's face can come to one point twice, at two
//! vertices, at a vertex and the inside of an edge, or inside two edges. Draw
//! the two passes as two curves that touch at the point:
//!
//! - **The face lies between them**, above the point and below it, and what is
//!   not face lies beyond each. The face narrows to the point from above and
//!   from below, so the point alone joins the two parts, and the passes cut it
//!   apart ([`crate::loop_crossing::cuts_apart`]). A post that fills the gap
//!   between a wall and a slab's edge leaves the slab's top so, one part on
//!   each side of the post.
//! - **What is not face lies between them**, and the face beyond each. The two
//!   parts touch at the point, and the boundary that runs from one pass to the
//!   other goes round what joins them: one region.
//!
//! [`divide`] joins the two passes of the first kind by one vertex. Of one
//! cycle that makes two, each the outline of a region of its own, or the hole
//! and the island in it. Of two cycles it makes one, since a hole that touches
//! its face's outline is no hole.
//!
//! **Every place it joins at is one that a record states, or a point that two
//! corners of the boundary stand on**: where the operation joined the two
//! passes' vertices already, no record is left to name them. It looks for no
//! other. Whether the two passes cut the
//! face apart is the reading by which the validator tells a touch from a
//! crossing. Passes of the second kind (a zero-width slot, an arm's tip
//! resting on the face's edge from outside) stay as they are, recorded.
//!
//! Two edges are joined through their records: the first is divided at the
//! point, which leaves a vertex resting on the second; the second is divided
//! on that vertex, which leaves two vertices at one point; and those are
//! fused across the face ([`crate::fuse`]). Where the two passes are of one
//! vertex, that one is parted into two, a cone of the material to each, and the
//! face comes apart between them. Material that held together there alone is
//! then two shells.
//!
//! Two cycles that a record says meet at one point are one cycle before this
//! step, of any surface ([`super::one_cycle`]). What it still finds in two
//! cycles is what that step passes over, two edges that meet at several
//! points, and what a containment fallback builds, which does not run it.
//!
//! *Not yet*: a curved face is not read
//! (`work/borders/a-curved-face-cut-apart-at-a-point-stays-one-face.md`).

use std::collections::{BTreeMap, BTreeSet};

use geom_brep::curve_pair::{Hit, Span, meet};
use geom_core::{Band, NonzeroSign, Tol, Vec3};

use super::ops::{ReadBack, Unspelled};
use super::slit::{EndCopy, close_strut, divide_across, on_span, read_on_pieces, span_of};
use super::{BooleanError, BooleanNaming, LostRegions, LostStretch, zip};
use crate::Cell;
use crate::body::Body;
use crate::coincidence::Cited;
use crate::contact_records::{Contact, ContactKind, ContactPairError, ContactRecords};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, ShellKey, VertexKey};
use crate::euler::{MevCreated, MevSite};
use crate::fuse::Joint;
use crate::geometry::PointKey;
use crate::lineage::{Fusions, LineageRows};
use crate::live::proven;
use crate::loop_crossing::{Pass, SelfMeetingUnread, boundary_passes, cuts_apart, meeting_open};
use crate::loop_winding::{LoopWinding, RunClosing};
use crate::null::NewVertexSide;
use crate::split::SplitEdgeCreated;

/// Why a face that its boundary cuts apart at a point is not divided there
/// ([`BooleanError::FaceCutApart`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph). Of each case a person
/// is told in the refusal's sentence what was not read, and nothing they do
/// differs by it; a Rust caller can name it, since `pncad` re-exports `topo`
/// whole.
///
/// **The falsifier is a caller that acts on the case by itself**: a driver
/// that asks again at a smaller ε where [`Self::Unread`] is in band. Then
/// carry it and delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CutApartGap {
    /// Whether the boundary cuts the face apart where it meets itself was
    /// not decided.
    Unread(SelfMeetingUnread),
    /// The hole of the face closes round an island there, and which side of
    /// it is the island is not read.
    Island,
    /// Another face that passes the same two vertices is cut apart there too:
    /// the joint that divides the one leaves the other passing one vertex
    /// twice, still one face.
    TwoFaces,
    /// A record rests the vertex on the edge, and it reads off the edge's
    /// inside.
    Unplaced,
    /// A face that the operation lost bordered an edge divided there, along a
    /// part of it, and which of the edge's two pieces that part runs along is
    /// not read.
    Lost,
}

/// One edge that [`divide`] divided.
#[derive(Debug)]
pub(super) struct DividedEdge<T: geom_core::Real> {
    /// The piece divided off it, and the edge, now the other piece.
    pub(super) piece: EdgeKey,
    pub(super) edge: EdgeKey,
    /// The vertex between the two.
    pub(super) at: VertexKey,
    /// The other end of the edge, and of the piece.
    pub(super) ends: [VertexKey; 2],
    /// The two's carriers with their spans, the edge's first.
    pub(super) spans: [(geom::Curve3<T>, (T, T)); 2],
}

/// What [`divide`] made of a result's faces.
#[derive(Debug)]
pub(super) struct Divided<T: geom_core::Real> {
    /// Each edge it divided, in the order it did.
    pub(super) edges: Vec<DividedEdge<T>>,
    /// Each face it divided, `(piece, face)`.
    pub(super) faces: Vec<(FaceKey, FaceKey)>,
    /// Each two vertices it joined, `(dead, kept)`.
    pub(super) fused: Fusions,
    /// Each vertex it parted off another on its point.
    pub(super) copies: Vec<EndCopy>,
    /// Why it stopped before the last place, where one was not read.
    unread: Option<BooleanError>,
}

impl<T: geom_core::Real> Divided<T> {
    /// **`gated`, the body as the result gate answered it, where every place
    /// was read.** A place that was not read may lie at a fault which the gate
    /// names better, so the gate is asked first. A body that it passes can
    /// still hold a face of two regions there, and is refused.
    ///
    /// # Errors
    ///
    /// The gate's; [`BooleanError::FaceCutApart`] for the place not read.
    pub(super) fn or_unread<B>(
        &mut self,
        gated: Result<B, BooleanError>,
    ) -> Result<B, BooleanError> {
        let body = gated?;
        self.unread.take().map_or(Ok(body), Err)
    }
}

/// A place where two passes of one face's boundary meet, by the record that
/// states it.
#[derive(Clone, Copy, Debug)]
enum Place<T> {
    /// The half-edges leaving the two vertices.
    Vertices([HalfEdgeKey; 2]),
    /// The vertex, and the edge with its parameter there.
    OnEdge(VertexKey, EdgeKey, T),
    /// The first edge, with its parameter there.
    InEdges(EdgeKey, T),
}

/// **Divides each planar face of `body` that its boundary cuts apart at a
/// point a record of `records` states** (module docs), and carries the
/// records over: one that a joint made structure is dropped, and one naming
/// an edge or a face that was divided is read on its pieces. It stops at a
/// place where a reading does not say whether the face is cut apart, and
/// where it has changed nothing yet it keeps the refusal for after the gate
/// ([`Divided::or_unread`]). A body half divided is no body to ask the gate
/// about: its answer would be about this step and not about the operands.
///
/// # Errors
///
/// [`BooleanError::FaceCutApart`] where a face is cut apart and not divided,
/// or where a place is not read once something was divided;
/// [`BooleanError::CarryRefused`] for a record the carry refuses; the
/// division's, the fusion's and the split's refusals.
pub(super) fn divide<T, F>(
    body: &mut Body<T>,
    records: &mut ContactRecords,
    read_back: &mut ReadBack<F>,
    (band, tol): (Band, Tol),
) -> Result<Divided<T>, BooleanError>
where
    T: geom_brep::ScalarLanes + crate::props::AtRestPolicy,
    F: Fn(Cell) -> Result<super::ops::End, Unspelled>,
{
    let mut made = Divided {
        edges: Vec::new(),
        faces: Vec::new(),
        fused: Fusions::new(LineageRows::Fusions),
        copies: Vec::new(),
        unread: None,
    };
    // Each vertex an edge was divided at: a joint keeps the other one, which
    // an operand may hold.
    let mut minted: BTreeSet<VertexKey> = BTreeSet::new();
    let mut changed = false;
    loop {
        let (face, place) = match next(body, records, band) {
            Ok(Some(found)) => found,
            Ok(None) => break,
            Err(unread @ BooleanError::FaceCutApart { .. }) if !changed => {
                made.unread = Some(unread);
                break;
            }
            Err(e) => return Err(e),
        };
        match place {
            Place::InEdges(edge, at) => {
                let split = body.split_edge(edge, at, tol)?;
                minted.insert(split.vertex);
                // question-mark: not-a-search — every divided edge is restated, and
                // one that is not leaves its records unread.
                let divided = divided_edge(body, records, (edge, &split), read_back, band)?;
                made.edges.push(divided);
            }
            Place::OnEdge(vertex, edge, at) => {
                let split = body.split_edge_onto(edge, at, vertex, tol)?;
                minted.insert(split.vertex);
                // question-mark: not-a-search — every divided edge is restated, and
                // one that is not leaves its records unread.
                let divided = divided_edge(body, records, (edge, &split), read_back, band)?;
                made.edges.push(divided);
            }
            Place::Vertices(passes) => {
                let joined = join(
                    body,
                    records,
                    (face, passes),
                    &minted,
                    &mut made,
                    (band, tol),
                );
                let piece = match joined {
                    // Read before the joint is made: the body stands.
                    Err(
                        unread @ BooleanError::FaceCutApart {
                            gap: CutApartGap::Unread(_),
                            ..
                        },
                    ) if !changed => {
                        made.unread = Some(unread);
                        break;
                    }
                    joined => joined?,
                };
                if let Some(piece) = piece {
                    read_back.minted_face((piece, face))?;
                    made.faces.push((piece, face));
                }
            }
        }
        changed = true;
    }
    if !made.copies.is_empty() {
        let shells: Vec<ShellKey> = (body.solids())
            .flat_map(|(_, solid)| solid.shells.clone())
            .collect();
        for shell in shells {
            body.movefac(shell)?;
        }
    }
    Ok(made)
}

/// The first place where the boundary of a planar face cuts it apart: in the
/// order of the records, and then where two corners of a face stand on one point
/// ([`on_one_point`]).
fn next<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    records: &ContactRecords,
    band: Band,
) -> Result<Option<(FaceKey, Place<T>)>, BooleanError> {
    for kind in records.kinds() {
        let cells = match kind {
            ContactKind::VertexVertex(v, w) => [Cell::Vertex(v), Cell::Vertex(w)],
            ContactKind::VertexEdge(v, e) => [Cell::Vertex(v), Cell::Edge(e)],
            ContactKind::EdgeEdge(e, g) => [Cell::Edge(e), Cell::Edge(g)],
            ContactKind::VertexFace(..) | ContactKind::EdgeFace(..) | ContactKind::FaceFace(..) => {
                continue;
            }
        };
        let [of, on] = cells.map(|c| bounded_by(body, c));
        for face in of.intersection(&on).copied() {
            let Some(normal) = plane_normal(body, face) else {
                continue;
            };
            // question-mark: not-a-search — every record's place is read before
            // `divide` ends, so a later one answers nothing for this one.
            if let Some(place) = cut_at(body, (face, normal), kind, band)? {
                return Ok(Some((face, place)));
            }
        }
    }
    Ok(on_one_point(body, band))
}

/// The first planar face, with the half-edges leaving the two corners, that two
/// corners of its boundary on one point cut apart. One whose reading is open is
/// left for the gate, which reads the same two corners and names them.
fn on_one_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Option<(FaceKey, Place<T>)> {
    body.faces().find_map(|(face, _)| {
        let normal = plane_normal(body, face)?;
        let mut corners: BTreeMap<PointKey, Vec<(HalfEdgeKey, HalfEdgeKey)>> = BTreeMap::new();
        for (out, back) in
            (body.proven_face(face).cycle_loops()).flat_map(|(lp, _)| boundary_passes(lp))
        {
            let start = proven(&body.half_edges, out, EntityId::HalfEdge).start;
            let point = proven(&body.vertices, start, EntityId::Vertex).point;
            corners.entry(point).or_default().push((out, back));
        }
        corners.into_values().find_map(|at| {
            let pairs = (0..at.len()).flat_map(|x| (x + 1..at.len()).map(move |y| [x, y]));
            pairs.map(|pair| pair.map(|k| at[k])).find_map(|pair| {
                let passes = pair.map(|(out, back)| Pass::Corner { out, back });
                (cuts_apart(body, normal, passes, band) == Ok(true))
                    .then(|| (face, Place::Vertices(pair.map(|(out, _)| out))))
            })
        })
    })
}

/// The faces a vertex or an edge bounds.
fn bounded_by<T: geom_core::Real>(body: &Body<T>, cell: Cell) -> BTreeSet<FaceKey> {
    match cell {
        Cell::Vertex(v) => body.faces_of_vertex_linked(v).into_iter().collect(),
        Cell::Edge(e) => {
            let edge = proven(&body.edges, e, EntityId::Edge);
            [edge.he_plus, edge.he_minus]
                .map(|he| body.face_of_linked(he))
                .into()
        }
        Cell::Face(_) => BTreeSet::new(),
    }
}

/// The outward normal of a planar face; `None` of any other.
fn plane_normal<T: geom_core::Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec3<T>> {
    match body.proven_face(face).expect_described() {
        geom::Surface::Plane { frame } => {
            let record = proven(&body.faces, face, EntityId::Face);
            Some(crate::face_normal::plane_outward_normal(record, frame.axis()).vec())
        }
        _ => None,
    }
}

/// Where `kind`'s two cells meet and the boundary of `face` passes both, so
/// as to cut the face apart; `None` where it does not.
fn cut_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (face, normal): (FaceKey, Vec3<T>),
    kind: ContactKind,
    band: Band,
) -> Result<Option<Place<T>>, BooleanError> {
    let refused = |gap| BooleanError::FaceCutApart { face, gap };
    let unread = |why| refused(CutApartGap::Unread(why));
    let passes: Vec<(HalfEdgeKey, HalfEdgeKey)> = body
        .proven_face(face)
        .cycle_loops()
        .flat_map(|(lp, _)| boundary_passes(lp))
        .collect();
    let record = |he| proven(&body.half_edges, he, EntityId::HalfEdge);
    let corners = |v| {
        (passes.iter())
            .filter(move |&&(out, _)| record(out).start == v)
            .map(|&(out, back)| (out, Pass::Corner { out, back }))
    };
    let half = |e| {
        (passes.iter())
            .map(|&(he, _)| he)
            .find(move |&he| record(he).edge == e)
    };
    let cut = |x, y| cuts_apart(body, normal, [x, y], band).map_err(unread);
    match kind {
        ContactKind::VertexVertex(v, w) => {
            for (x, at_x) in corners(v) {
                for (y, at_y) in corners(w) {
                    if cut(at_x, at_y)? {
                        return Ok(Some(Place::Vertices([x, y])));
                    }
                }
            }
        }
        ContactKind::VertexEdge(v, e) => {
            let Some(he) = half(e) else {
                return Ok(None);
            };
            let point = crate::readback::vertex_point(body, v).map_err(|_| desync())?;
            let (carrier, span) = span_of(body, e).ok_or_else(desync)?;
            let unplaced = refused(CutApartGap::Unplaced);
            let at = on_span(&Span::new(&carrier, span), point, band, unplaced)?;
            for (_, at_v) in corners(v) {
                if cut(at_v, Pass::Inside(he, at))? {
                    return Ok(Some(Place::OnEdge(v, e, at)));
                }
            }
        }
        ContactKind::EdgeEdge(e, g) => {
            let (Some(he), Some(hg)) = (half(e), half(g)) else {
                return Ok(None);
            };
            let [(a, on_a), (b, on_b)] = [
                span_of(body, e).ok_or_else(desync)?,
                span_of(body, g).ok_or_else(desync)?,
            ];
            let met = meet(&Span::new(&a, on_a), &Span::new(&b, on_b), band)
                .map_err(|why| unread(meeting_open(why.fault, [e, g])))?;
            for m in met.points {
                // A meeting at an end of one is its vertex's own record.
                let (Hit::On { t, .. }, Hit::On { t: s, .. }) = (m.on_a, m.on_b) else {
                    continue;
                };
                if cut(Pass::Inside(he, t), Pass::Inside(hg, s))? {
                    return Ok(Some(Place::InEdges(e, t)));
                }
            }
        }
        ContactKind::VertexFace(..) | ContactKind::EdgeFace(..) | ContactKind::FaceFace(..) => {}
    }
    Ok(None)
}

/// Carries `records` over the split of `edge`: each record naming it is read
/// on its two pieces and the vertex between them. Returns the split.
fn divided_edge<T, F>(
    body: &Body<T>,
    records: &mut ContactRecords,
    (edge, split): (EdgeKey, &SplitEdgeCreated),
    read_back: &mut ReadBack<F>,
    band: Band,
) -> Result<DividedEdge<T>, BooleanError>
where
    T: geom_brep::ScalarLanes + crate::props::AtRestPolicy,
    F: Fn(Cell) -> Result<super::ops::End, Unspelled>,
{
    let (at, piece) = (split.vertex, split.new_edge);
    read_back.minted_edge((piece, edge))?;
    let pieces = vec![Cell::Edge(edge), Cell::Edge(piece)];
    let minted = vec![Cell::Vertex(at)];
    reread(body, records, (Cell::Edge(edge), pieces, minted), band)?;
    let far = |e| {
        let (v, w) = body.edge_vertices(e).ok_or_else(desync)?;
        Ok::<_, BooleanError>(if v == at { w } else { v })
    };
    let span = |e| span_of(body, e).ok_or_else(desync);
    Ok(DividedEdge {
        piece,
        edge,
        at,
        ends: [far(edge)?, far(piece)?],
        spans: [span(edge)?, span(piece)?],
    })
}

/// Where a point stands along a divided edge, in the order it comes there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Along {
    /// The edge's end that the edge kept.
    Start,
    /// Inside what the edge kept.
    InEdge,
    /// The vertex it was divided at.
    At,
    /// Inside the piece.
    InPiece,
    /// The end that the piece took.
    End,
}

impl<T: geom::StoresFoot> DividedEdge<T> {
    /// Where `point` stands; `None` off the edge.
    fn along(
        &self,
        point: geom_core::Point3<T>,
        (face, band): (FaceKey, Band),
    ) -> Result<Option<Along>, BooleanError> {
        let gap = CutApartGap::Lost;
        let on = |(carrier, (t0, t1)): &(geom::Curve3<T>, (T, T))| {
            Span::new(carrier, (*t0, *t1))
                .contact(point, geom::mid_param(*t0, *t1), band)
                .map_err(|refusal| {
                    super::AskedReading::of_division_point(&refusal).map_or(
                        BooleanError::FaceCutApart { face, gap },
                        super::AskedReading::raise,
                    )
                })
        };
        let [edge, piece] = &self.spans;
        Ok(match (on(edge)?, on(piece)?) {
            (Some(Hit::On { .. }), _) => Some(Along::InEdge),
            (_, Some(Hit::On { .. })) => Some(Along::InPiece),
            (Some(Hit::End(_)), Some(Hit::End(_))) => Some(Along::At),
            (Some(Hit::End(_)), None) => Some(Along::Start),
            (None, Some(Hit::End(_))) => Some(Along::End),
            (None, None) => None,
        })
    }

    /// `stretch` of a region that the operation lost, on the pieces of this
    /// edge that it borders; `None` where it does not run along the edge.
    /// `settled` are the cells its two ends settle on, and `far` those that
    /// [`Self::ends`] do.
    pub(super) fn restated(
        &self,
        stretch: &LostStretch,
        (settled, far): (&[Vec<Cell>; 2], [Cell; 2]),
        lost: &Body<T>,
        (face, band): (FaceKey, Band),
    ) -> Result<Option<[Option<LostStretch>; 2]>, BooleanError> {
        // An end that the region's own edge runs to stands at that vertex. Any
        // other lies along the edge, and is read off the region's own edge.
        let known = |cells: &[Cell], reached: bool| {
            if reached && cells.contains(&far[0]) {
                Some(Some(Along::Start))
            } else if reached && cells.contains(&far[1]) {
                Some(Some(Along::End))
            } else if cells.contains(&Cell::Edge(self.edge))
                || far.iter().any(|c| cells.contains(c))
            {
                Some(None)
            } else {
                None
            }
        };
        let reaches = [stretch.reaches.0, stretch.reaches.1];
        let [Some(u), Some(w)] = [0, 1].map(|k| known(&settled[k], reaches[k])) else {
            return Ok(None);
        };
        let mut ends = [Along::Start; 2];
        if let (Some(u), Some(w)) = (u, w) {
            // A closed edge starts and ends at one vertex.
            let closed = self.ends[0] == self.ends[1];
            ends = if closed {
                [Along::Start, Along::End]
            } else {
                [u, w]
            };
        } else {
            let (v0, v1) = lost.edge_vertices(stretch.edge).ok_or_else(desync)?;
            for (end, v) in ends.iter_mut().zip([v0, v1]) {
                let point = crate::readback::vertex_point(lost, v).map_err(|_| desync())?;
                // question-mark: not-a-search — both ends of the stretch are needed.
                match self.along(point, (face, band))? {
                    Some(along) => *end = along,
                    None => return Ok(None),
                }
            }
        }
        ends.sort_unstable();
        let [from, to] = ends;
        if from == to && matches!(from, Along::Start | Along::At | Along::End) {
            return Ok(None);
        }
        let on = |ends, reaches| LostStretch {
            edge: stretch.edge,
            ends,
            reaches,
        };
        // Two ends inside one piece are a part of it.
        Ok(Some([
            (from < Along::At).then(|| {
                on(
                    (self.ends[0], self.at),
                    (from == Along::Start, to >= Along::At),
                )
            }),
            (to > Along::At).then(|| {
                on(
                    (self.at, self.ends[1]),
                    (from <= Along::At, to == Along::End),
                )
            }),
        ]))
    }
}

/// **Reads the discard rows of `naming` on the pieces of the edges divided**
/// ([`divide`]). A row states where a lost region bordered a kept face by the
/// two ends of a stretch, which a reader takes for the ends of a live edge, so
/// a stretch along a divided edge is stated anew on each piece that the region
/// borders.
///
/// # Errors
///
/// [`BooleanError::FaceCutApart`] ([`CutApartGap::Lost`]) and
/// [`BooleanError::Escalated`] where it is not read which pieces those are;
/// [`BooleanError::JoinDesync`] for a row that names no cell.
pub(super) fn restate_discards<T: geom::StoresFoot>(
    naming: &mut BooleanNaming,
    lost: &LostRegions<T>,
    body: &Body<T>,
    divided: &[DividedEdge<T>],
    band: Band,
) -> Result<(), BooleanError> {
    if divided.is_empty() {
        return Ok(());
    }
    let mut discards = std::mem::take(&mut naming.discards);
    let settler = naming.settler(body);
    let cells = |v| settler.settle_cones(v).map_err(|_| desync());
    for edge in divided {
        let [Ok(start), Ok(end)] = edge.ends.map(|v| settler.settle(v)) else {
            return Err(desync());
        };
        for row in &mut discards {
            let region = lost.of(row);
            let face = row.face;
            for stretches in [&mut row.bordered, &mut row.bordered_through] {
                let mut read = Vec::with_capacity(stretches.len());
                for stretch in stretches.drain(..) {
                    let settled = [cells(stretch.ends.0)?, cells(stretch.ends.1)?];
                    let on = (&settled, [start, end]);
                    match edge.restated(&stretch, on, region.body(), (face, band))? {
                        None => read.push(stretch),
                        Some(pieces) => {
                            // Another edge can run between the same two ends.
                            if joined(body, &settled) {
                                read.push(stretch);
                            }
                            read.extend(pieces.into_iter().flatten());
                        }
                    }
                }
                *stretches = read;
            }
        }
    }
    naming.discards = discards;
    Ok(())
}

/// Whether an edge of `body` runs between a vertex of the one list and a
/// vertex of the other.
fn joined<T: geom_core::Real>(body: &Body<T>, [us, ws]: &[Vec<Cell>; 2]) -> bool {
    us.iter().any(|u| {
        let Cell::Vertex(v) = *u else { return false };
        let edges = body.edges_of_vertex(v).unwrap_or_default();
        edges.into_iter().any(|e| {
            body.edge_vertices(e).is_some_and(|(s, t)| {
                let other = if s == v { t } else { s };
                ws.contains(&Cell::Vertex(other))
            })
        })
    })
}

/// `records`, each that names `divided`'s cell read on its pieces.
fn reread<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &mut ContactRecords,
    divided: (Cell, Vec<Cell>, Vec<Cell>),
    band: Band,
) -> Result<(), BooleanError> {
    let mut kept = ContactRecords::default();
    let mut rows: Vec<([Cell; 2], usize)> = Vec::new();
    for (index, row) in records.rows().iter().enumerate() {
        let cells = row.record.cells();
        if cells.contains(&divided.0) {
            rows.push((cells, index));
        } else {
            kept.push(row.clone());
        }
    }
    if !rows.is_empty() {
        for row in read_on_pieces(body, records, divided, &rows, band)? {
            kept.push(row);
        }
        *records = kept;
    }
    Ok(())
}

/// **Joins the two vertices that `passes` leave across `face`**, and returns
/// the face divided off it, where the two are on one cycle.
fn join<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    records: &mut ContactRecords,
    (face, passes): (FaceKey, [HalfEdgeKey; 2]),
    minted: &BTreeSet<VertexKey>,
    made: &mut Divided<T>,
    (band, tol): (Band, Tol),
) -> Result<Option<FaceKey>, BooleanError> {
    let [v, w] = passes.map(|he| proven(&body.half_edges, he, EntityId::HalfEdge).start);
    let kind = ContactKind::VertexVertex(v, w);
    let [of, on] = [v, w].map(|v| bounded_by(body, Cell::Vertex(v)));
    // One vertex parted into two leaves each face a corner at each, so only a
    // joint can leave another face cut apart.
    let others = of
        .intersection(&on)
        .copied()
        .filter(|&f| f != face && v != w);
    for other in others {
        let Some(normal) = plane_normal(body, other) else {
            continue;
        };
        if cut_at(body, (other, normal), kind, band)?.is_some() {
            let gap = CutApartGap::TwoFaces;
            return Err(BooleanError::FaceCutApart { face, gap });
        }
    }
    let keep = if minted.contains(&v) { w } else { v };
    let mut joint = Joint::between(body, passes[0], passes[1]).ok_or_else(desync)?;
    let mut cycle = None;
    if let Joint::Chord { he1, he2 } = joint {
        let r#loop = proven(&body.half_edges, he1, EntityId::HalfEdge).parent_loop;
        cycle = Some(r#loop);
        // The run from the first half-edge becomes the new face's outline:
        // either region's of an outline, and of a hole the island's.
        if r#loop != proven(&body.faces, face, EntityId::Face).outer {
            let gap = BooleanError::FaceCutApart {
                face,
                gap: CutApartGap::Island,
            };
            let normal = plane_normal(body, face).ok_or_else(desync)?;
            let last = proven(&body.half_edges, he2, EntityId::HalfEdge).prev;
            let turn = body
                .planar_run_winding((he1, last), RunClosing::Straight, normal, band)
                .map_err(|_| desync())?;
            joint = match turn {
                LoopWinding::Wound(Ok(NonzeroSign::Positive)) => joint,
                LoopWinding::Wound(Ok(NonzeroSign::Negative)) => {
                    Joint::Chord { he1: he2, he2: he1 }
                }
                LoopWinding::Wound(Err(_))
                | LoopWinding::EnclosesNothing
                | LoopWinding::Unsupported(_) => return Err(gap),
            };
        }
    }
    let mut divided = None;
    let mut home = |body: &mut Body<T>, piece| {
        divided = Some(piece);
        // A joint across two cycles divides nothing, so `cycle` stands for each piece.
        let cycle = cycle.ok_or_else(desync)?;
        super::fate::home_whole_rings(body, (face, cycle), piece, (band, tol))
    };
    // The vertex that is gone, and those that stand where it did.
    let (was, left) = if v == w {
        let (strut, piece) = part_vertex(body, face, joint, tol)?;
        if let Some(piece) = piece {
            home(body, piece)?;
        }
        made.copies.push(EndCopy {
            copy: strut.vertex,
            end: v,
            after: made.fused.rows().len(),
        });
        (v, vec![Cell::Vertex(v), Cell::Vertex(strut.vertex)])
    } else {
        let desync = |what| BooleanError::JoinDesync { what };
        let fused = zip::fuse_by_joint(body, joint, keep, desync, tol)?;
        let (dead, kept) = fused.homing(|piece| home(body, piece))?;
        made.fused.push((dead, kept))?;
        (dead, vec![Cell::Vertex(kept)])
    };
    let settle = |c| match c {
        Cell::Vertex(v) if v == was => left.clone(),
        c => vec![c],
    };
    let mut carried = ContactRecords::default();
    for row in records.rows() {
        let [xs, ys] = row.record.cells().map(settle);
        for x in xs {
            for &y in &ys {
                match Contact::new(body, x, y) {
                    Ok(record) => carried.push(Cited::new(record, row.cites.clone())),
                    // The joint made it structure.
                    Err(ContactPairError::OneCell(_) | ContactPairError::Incident(_)) => {}
                }
            }
        }
    }
    *records = carried;
    if let Some(piece) = divided {
        let pieces = vec![Cell::Face(face), Cell::Face(piece)];
        reread(body, records, (Cell::Face(face), pieces, Vec::new()), band)?;
    }
    Ok(divided)
}

/// **Parts the one vertex that both corners of `joint` are at into two**, one
/// for each of the two runs of the edges about it that the corners lie between,
/// and returns the strut between the two, which is gone, with the face divided
/// off `face`, where the corners are on one cycle.
fn part_vertex<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    joint: Joint,
    tol: Tol,
) -> Result<(MevCreated, Option<FaceKey>), BooleanError> {
    let (he1, he2) = match joint {
        Joint::Chord { he1, he2 } => (he1, he2),
        Joint::Loops { target, ring } => (target, ring),
    };
    let strut = body.mev_null(MevSite::Fan { he1, he2 }, NewVertexSide::Above)?;
    let piece = match joint {
        Joint::Chord { .. } => Some(divide_across(body, strut, tol)?),
        Joint::Loops { .. } => {
            let outer = proven(&body.faces, face, EntityId::Face).outer;
            close_strut(body, outer, strut, tol).map_err(|why| why.unwrap_or_else(desync))?
        }
    };
    Ok((strut, piece))
}

/// A cell a record of the result names that no longer resolves.
fn desync() -> BooleanError {
    BooleanError::JoinDesync {
        what: "a cell that a record of the result names does not resolve",
    }
}
