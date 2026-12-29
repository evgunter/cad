//! **Tier 3′'s facts on a solid's ties** (`[topology.tiers]`, the
//! finished body): each confirmed record between two cells of one solid,
//! read where it lies, kept for the injectivity question to read as it
//! reads a shared vertex or edge, the ties between the sides at two
//! vertices the records make one, and the sides at every tied point. A
//! kind the question has no reading for refuses, naming it.

use geom_core::{Band, Indeterminate, Margin, Sign};

use super::{edge_geo, edge_is_line};
use crate::body::Body;
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::boolean::{ContactKind, ContactRecords};
use crate::entity::{EdgeKey, VertexKey};
use crate::rest_facts::{
    MeetingPart, MeetingTie, RecordTies, SlitTie, SpanTie, TiePoint, TouchTie,
};
use crate::validate::{UnreadTie, ValidationError};

/// **What the gate read of a body's ties inside its solids**: the ties
/// the question reads, each record it cannot read with its solid, cells
/// and why, and each tied point whose sides refuse.
#[derive(Debug)]
pub(crate) struct SelfTies<T: geom_core::Real> {
    pub(crate) ties: RecordTies<T>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    pub(crate) unread: Vec<(crate::SolidKey, [crate::Cell; 2], UnreadTie)>,
    /// The sides reading's findings at the tied points
    /// ([`ValidationError::BoundaryCrossesItself`] and its undecided
    /// twin), each naming its solid.
    pub(crate) sides: Vec<ValidationError>,
}

impl<T: geom_core::Real> Default for SelfTies<T> {
    fn default() -> Self {
        Self {
            ties: RecordTies::default(),
            unread: Vec::new(),
            sides: Vec::new(),
        }
    }
}

/// **The ties inside each solid of `body`**, read on records the gate
/// has confirmed. `held` says the census held some record on its
/// citation: every record inside a solid then refuses as held, since
/// which one the census held is not named
/// ([`super::confirm_only::Confirmation::no_lane`]).
///
/// - **Two vertices** a record ties are one shared vertex, as two on
///   one point key are; at each such point the census reads the solid's
///   whole link for one material ([`super::sweep_self_touch_points`]),
///   the reading the discovery direction makes at a self-touch, and a
///   point whose sides cross or do not read refuses there. Two edges that
///   leave two such vertices, tied or on one key, along one ray and are
///   decided apart one order down are kept as a tie of the point
///   ([`crate::tied_vertex::ties_across`]); one that does not decide is not
///   kept, and refuses nothing here.
/// - **Two line edges** a record ties, whose ends are one vertex, one
///   point key or two vertices a record ties, at both ends, are one
///   shared edge: the segment. So are two edges along one curve that run
///   between the same ends the same way round ([`arcs_end_to_end`]).
///   Their wedges' sides are read where the gate confirmed the record
///   (`confirm_edge_edge`, `Reading::Sides`): a line's at one point, a
///   curve's at three (`census::curved_overlap_sides`). The order of the
///   four sheets round the edge between those points is the question's:
///   it is asked of every two of their faces, those of one edge against
///   those of the other too, and faces it shows to meet only along the
///   edge keep one order the whole way.
///   Edges tied pairwise are named by one class, and every pair of a
///   class must be a record of its own: a pair no record states is no
///   tie ([`UnreadTie::EdgeUnrecordedPair`]).
/// - **A vertex** a record ties to a point inside an edge the question
///   can cut ([`cuttable`]: a line or a circle, read in pieces on each of
///   its faces, a plane or a cylinder on which it is a coordinate line)
///   is one shared vertex with that point: the question cuts the edge's
///   rim there on each of its faces (`clearance::PointTies::cuts`). The
///   census reads the solid's whole link at the point, the edge's wedge
///   with the vertex's cone, for one material, as at two tied vertices.
///   An edge it cannot cut refuses ([`UnreadTie::VertexEdgeOffPlanes`]), and so does one tied end to end
///   to another ([`UnreadTie::VertexTiedEdge`]).
/// - **A vertex** a record ties to a point inside a plane or a cylinder
///   face is one shared vertex with that point: the question reads the
///   face punctured there (`clearance::PointTies::punctures`), and the
///   census reads the solid's whole link at the point, the face's disc (a
///   cylinder's tangent plane) with the vertex's cone, for one material.
///   Any other face refuses ([`UnreadTie::VertexCurvedFace`]). The
///   question reads where the two boundaries meet and not which side
///   either is on, so a cone inside the face's own material is the
///   census's alone to refuse.
/// - **Two line edges** a record ties at one point inside both are one
///   shared vertex there, though no vertex is. The record names the
///   point, backed as D1 backs every record (a decision of its own
///   operation, or a record of an input it carries in), and the gate
///   checks the meeting by reading it again: the question cuts each edge's rim at the point on each of its
///   faces, both cuts under one name (`clearance::PointTies::cuts`). The
///   point and each edge's parameter there are the meeting the census
///   reads of the two edges ([`meeting_of`]), and the census reads the
///   solid's whole link at the point, the two edges' wedges, for one
///   material. A meeting the reading finds more than once or cannot
///   settle refuses
///   ([`UnreadTie::EdgeMeetingNotOne`]), one it does not read at one
///   point inside both ([`UnreadTie::EdgeMeetingUnread`]), edges
///   the question cannot cut ([`UnreadTie::EdgePointOffPlanes`]),
///   and an edge tied end to end, along a span or as a slit
///   ([`UnreadTie::EdgeMeetingOnTiedEdge`]), unless the meeting ends a slit
///   of it and lies off its others ([`cut_at_a_slits_end`]). Edges not shown to cross at
///   first order there are tangent, and tie only where they are decided
///   apart one order down each way along their tangent, the two partings
///   kept with the tie ([`MeetingPart::Tangent`]); else the record refuses
///   ([`UnreadTie::EdgeMeetingTangent`]).
/// - **A line edge** a record ties along a plane or cylinder face's interior is a
///   slit of the face, a rim with the face on both its sides
///   (`clearance::PointTies::slits`), its sides read at the middle of the
///   overlap ([`one_overlap`]). Where another record ties the same edge
///   along a span, the two are read beside each other: the question names
///   the edge's pieces one by one, each by one tie. A piece in both would
///   put the span's other edge in the face as well, which only a record
///   of that edge on the face states: with none held, the pair refuses
///   ([`UnreadTie::EdgeFaceUnrecordedPair`]), and with one held the piece
///   still refuses ([`UnreadTie::EdgeFaceOnTiedEdge`]), as every piece of an
///   edge tied end to end to another does. Where the two ties' order along
///   the edge is in band, the decision's own escalation refuses the body.
/// - **Two faces** a record ties along one straight stretch inside both
///   ([`crate::boolean::touch_line_at_rest`]) are read as parting beside
///   that line, where each end of it is a point another tie of the solid
///   names on both faces ([`touch_of`]): the question holds the two to it
///   (`injective::touch_apart`), and the census reads the link at each end
///   with both faces cut along it ([`crate::link::Link::cut_at_touches`]).
/// - **A circle's edge** that touches a face at one point inside both, as
///   the record's own confirm reads it ([`edge_touch_of`]), is one shared
///   vertex with that point: the question cuts the edge's rim there on each
///   of its faces and reads the face punctured there, each held to the side
///   of the face the edge stands off to, and the census reads the solid's
///   whole link at the point, the edge's wedge with the face's disc, for one
///   material. An edge the question cannot cut or a face it cannot puncture
///   refuses ([`UnreadTie::EdgeFaceOffPlanes`]), and so do an edge not decided
///   to one side ([`UnreadTie::EdgeFaceFlat`]) and one tied end to end to
///   another ([`UnreadTie::EdgeFaceOnTiedEdge`]).
/// - Every other kind refuses, named ([`UnreadTie`]).
pub(crate) fn self_ties<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: &ContactRecords,
    held: bool,
    band: Band,
) -> SelfTies<T> {
    let mut out = SelfTies::default();
    let own: Vec<_> = records
        .rows()
        .iter()
        .filter_map(|row| {
            let [a, b] = row.record.cells();
            let solid = super::census_cell_solid(body, a)?;
            (super::census_cell_solid(body, b) == Some(solid)).then_some((solid, row))
        })
        .collect();
    let pairs: Vec<[VertexKey; 2]> = own
        .iter()
        .filter_map(|(_, row)| match row.record.kind() {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            ContactKind::VertexVertex(a, b) => Some([a, b]),
            _ => None,
        })
        .collect();
    // Each vertex a confirmed record ties inside an edge: a span end.
    let resting: Vec<(VertexKey, EdgeKey)> = own
        .iter()
        .filter_map(|(_, row)| match row.record.kind() {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            ContactKind::VertexEdge(v, e) => Some((v, e)),
            _ => None,
        })
        .collect();
    // Each vertex a confirmed record ties inside a face: a slit end.
    let on_faces_of: Vec<(VertexKey, crate::FaceKey)> = own
        .iter()
        .filter_map(|(_, row)| match row.record.kind() {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            ContactKind::VertexFace(v, f) => Some((v, f)),
            _ => None,
        })
        .collect();
    let mut links: Vec<Link> = Vec::new();
    let mut spans = Vec::new();
    // Each edge a record ties along a face, read once every meeting is.
    let mut in_faces = Vec::new();
    // The snapshot a slit's cells and sides are read on, taken at the
    // first edge-face record.
    let geo = std::cell::OnceCell::new();
    let mut on_edges = Vec::new();
    let mut meetings = Vec::new();
    let mut touching = Vec::new();
    // Each touch of an edge and a face, read once every edge's class is.
    let mut edge_touching = Vec::new();
    // What the readings of touches, slits and touch lines find: a slit's
    // sides, and what a refused reading could not decide.
    let mut undecided = Vec::new();
    // The records that tie a vertex at a point: the sides reading's.
    let mut pointwise = Vec::new();
    for &(solid, row) in &own {
        let record = row.record;
        let unread = |kind| Some((solid, record.cells(), kind));
        let refused = if held {
            unread(UnreadTie::Held)
        } else {
            match record.kind() {
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::VertexVertex(a, b) => {
                    out.ties.vertices.push([a, b]);
                    pointwise.push(row.clone());
                    None
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::EdgeEdge(a, b) => match end_to_end(body, (a, b), &pairs, band) {
                    Ok(Lie::EndToEnd(reversed)) => {
                        links.push(Link {
                            edges: [a, b],
                            reversed,
                            solid,
                        });
                        None
                    }
                    Err(UnreadTie::EdgeSpan) => match span_ends(body, (a, b), &pairs, &resting) {
                        Ok(ends) => {
                            spans.push((
                                solid,
                                record.cells(),
                                SpanTie {
                                    edges: [a, b],
                                    ends,
                                },
                            ));
                            None
                        }
                        Err(kind) => unread(kind),
                    },
                    // A point meeting is named by the record, whatever backs
                    // it (D1: a decision of this operation, or a record an
                    // input holds, which cites its own), and checked by the
                    // reading of the two edges, not by where it lies.
                    Ok(Lie::AtAPoint) => match meeting_of(
                        body,
                        geo.get_or_init(|| super::snapshot(body)),
                        (a, b),
                        band,
                    ) {
                        Ok(meeting) => {
                            meetings.push((solid, record.cells(), meeting));
                            None
                        }
                        Err(kind) => unread(kind),
                    },
                    Err(kind) => unread(kind),
                },
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::VertexEdge(v, e) => {
                    if cuttable(body, e) {
                        on_edges.push((solid, record.cells(), v, e));
                        pointwise.push(row.clone());
                        None
                    } else {
                        unread(UnreadTie::VertexEdgeOffPlanes)
                    }
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::VertexFace(v, f) => {
                    if reads_inside(body, f) {
                        out.ties.on_faces.push((v, f));
                        pointwise.push(row.clone());
                        None
                    } else {
                        unread(UnreadTie::VertexCurvedFace)
                    }
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::EdgeFace(e, f) => {
                    // The record states a slit or a point: a line edge along
                    // a face, or the point tier 3′'s confirm read it at.
                    match edge_touch_of(body, (e, f), band) {
                        Some(Ok(touch)) => {
                            edge_touching.push((solid, record.cells(), touch));
                            None
                        }
                        Some(Err(RecordUnread::Kind(kind))) => unread(kind),
                        Some(Err(RecordUnread::Undecided(findings))) => {
                            undecided.extend(findings);
                            None
                        }
                        None => {
                            in_faces.push((solid, record.cells(), e, f));
                            None
                        }
                    }
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::FaceFace(a, b) => {
                    touching.push((solid, record.cells(), [a, b]));
                    None
                }
            }
        };
        out.unread.extend(refused);
    }
    let mut slits = Vec::new();
    for (solid, cells, e, f) in in_faces {
        let met: Vec<(usize, &MeetingTie<T>)> = meetings
            .iter()
            .map(|(_, _, m)| m)
            .enumerate()
            .filter(|(_, m)| m.edges.contains(&e))
            .collect();
        let ends = slit_ends(body, (e, f), &pairs, &resting, &on_faces_of);
        let read = ends.map_err(RecordUnread::Kind).and_then(|ends| {
            let geo = geo.get_or_init(|| super::snapshot(body));
            one_overlap(body, geo, (e, f), (&ends, &met), &pairs, band)
        });
        match read {
            Ok((ends, sides)) => {
                let slit = SlitTie {
                    edge: e,
                    face: f,
                    ends,
                };
                slits.push((solid, cells, slit, sides));
            }
            Err(RecordUnread::Kind(kind)) => out.unread.push((solid, cells, kind)),
            Err(RecordUnread::Undecided(findings)) => undecided.extend(findings),
        }
    }
    for (class, solid) in edge_classes(&links) {
        match unrecorded_pair(&class, &links) {
            Some([a, b]) => out.unread.push((
                solid,
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                [crate::Cell::Edge(a), crate::Cell::Edge(b)],
                UnreadTie::EdgeUnrecordedPair,
            )),
            None => out.ties.edges.push(class),
        }
    }
    // An edge the question reads as one with another is cut on neither,
    // and tied along a span to none.
    let whole = |e: EdgeKey| out.ties.edges.iter().flatten().any(|&(t, _)| t == e);
    // The solid of each touch kept, by its place.
    let mut touched_by = Vec::new();
    for (solid, cells, touch) in edge_touching {
        if whole(touch.edge) {
            out.unread
                .push((solid, cells, UnreadTie::EdgeFaceOnTiedEdge));
        } else {
            touched_by.push(solid);
            out.ties.edge_touches.push(touch);
        }
    }
    for (solid, cells, span) in spans {
        if span.edges.iter().any(|&e| whole(e)) {
            out.unread
                .push((solid, cells, UnreadTie::EdgeSpanOnTiedEdge));
        } else {
            out.ties.spans.push(span);
        }
    }
    // Every edge a record ties along a face, whether it reads or not.
    let in_face: Vec<(EdgeKey, crate::FaceKey)> = own
        .iter()
        .filter_map(|(_, row)| match row.record.kind() {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            ContactKind::EdgeFace(e, f) => Some((e, f)),
            _ => None,
        })
        .collect();
    // One tie reading per piece: a slit is read beside a span of its edge,
    // and never over a piece another tie names.
    let met: Vec<_> = meetings.iter().map(|(_, _, m)| m.at).collect();
    let mut kept: Vec<SlitTie> = Vec::new();
    for (solid, cells, slit, sides) in slits {
        let over = match tied_over(body, &slit, (&out.ties, &met), &pairs, band) {
            Ok(over) => over,
            Err(cause) => {
                undecided.push(ValidationError::CensusEscalated { cause });
                continue;
            }
        };
        if over.is_empty() {
            kept.push(slit);
            undecided.extend(sides);
            continue;
        }
        // An edge tied to the slit's over a piece of the slit lies in the
        // face there too, which only a record of its own states.
        let unrecorded =
            |&&(t, shown): &&(EdgeKey, bool)| shown && !in_face.contains(&(t, slit.face));
        out.unread.push(match over.iter().find(unrecorded) {
            Some(&(t, _)) => (
                solid,
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                [crate::Cell::Edge(t), crate::Cell::Face(slit.face)],
                UnreadTie::EdgeFaceUnrecordedPair,
            ),
            None => (solid, cells, UnreadTie::EdgeFaceOnTiedEdge),
        });
    }
    for (solid, cells, v, e) in on_edges {
        if out.ties.edges.iter().flatten().any(|&(t, _)| t == e) {
            out.unread.push((solid, cells, UnreadTie::VertexTiedEdge));
        } else {
            out.ties.on_edges.push((v, e));
        }
    }
    // A meeting is cut on an edge read whole, as a vertex resting inside
    // it is: an edge tied end to end or along a span is not, and one read
    // as a slit is cut only where a slit of it ends ([`cut_at_a_slits_end`]).
    let mut solids = Vec::new();
    let mut places = Vec::new();
    for (i, (solid, cells, meeting)) in meetings.into_iter().enumerate() {
        let pieced = |&e: &EdgeKey| {
            out.ties.edges.iter().flatten().any(|&(t, _)| t == e)
                || out.ties.spans.iter().any(|s| s.edges.contains(&e))
        };
        let cut = |&e: &EdgeKey| cut_at_a_slits_end(body, (e, i), &kept, &met, band);
        let slit = match meeting.edges.iter().map(cut).collect::<Result<Vec<_>, _>>() {
            Ok(cut) => cut.contains(&false),
            Err(cause) => {
                undecided.push(ValidationError::CensusEscalated { cause });
                places.push(None);
                continue;
            }
        };
        if slit || meeting.edges.iter().any(pieced) {
            out.unread
                .push((solid, cells, UnreadTie::EdgeMeetingOnTiedEdge));
            places.push(None);
        } else {
            solids.push(solid);
            places.push(Some(out.ties.meetings.len()));
            out.ties.meetings.push(meeting);
        }
    }
    // A slit names its end by the meeting's place among those kept. One
    // whose meeting is refused above is refused with it, its solid unread.
    let placed = |end: TiePoint| match end {
        TiePoint::Vertex(_) | TiePoint::Touch(_) => Some(end),
        TiePoint::Meeting(i) => places.get(i).copied().flatten().map(TiePoint::Meeting),
    };
    out.ties.slits = kept
        .into_iter()
        .filter_map(|slit| {
            let [x, y] = slit.ends.map(placed);
            Some(SlitTie {
                ends: [x?, y?],
                ..slit
            })
        })
        .collect();
    out.ties.across = crate::tied_vertex::ties_across(body, &out.ties.vertices, band);
    out.ties.feet = crate::tied_vertex::ties_at_feet(body, &out.ties, band);
    // Read last: a touch line's ends are the other ties' points.
    let mut rays: Vec<(TiePoint, crate::link::TouchRay<T>)> = Vec::new();
    for (solid, cells, faces) in touching {
        match touch_of(body, faces, &pairs, &out.ties, band) {
            Ok((tie, ends)) => {
                rays.extend(tie.ends.into_iter().zip(ends));
                out.ties.touches.push(tie);
            }
            Err(RecordUnread::Kind(kind)) => out.unread.push((solid, cells, kind)),
            Err(RecordUnread::Undecided(findings)) => undecided.extend(findings),
        }
    }
    let mut meeting_sides = Vec::new();
    for (i, (solid, meeting)) in solids.into_iter().zip(&out.ties.meetings).enumerate() {
        let here: Vec<_> = rays
            .iter()
            .filter(|(end, _)| *end == TiePoint::Meeting(i))
            .map(|&(_, ray)| ray)
            .collect();
        meeting_sides.extend(super::edge_meeting_sides(
            body,
            geo.get_or_init(|| super::snapshot(body)),
            solid,
            (&meeting.edges, None),
            &here,
            meeting.at,
            band,
        ));
    }
    for (i, (solid, touch)) in touched_by
        .into_iter()
        .zip(&out.ties.edge_touches)
        .enumerate()
    {
        let here: Vec<_> = rays
            .iter()
            .filter(|(end, _)| *end == TiePoint::Touch(i))
            .map(|&(_, ray)| ray)
            .collect();
        meeting_sides.extend(super::edge_meeting_sides(
            body,
            geo.get_or_init(|| super::snapshot(body)),
            solid,
            (&[touch.edge], Some(touch.face)),
            &here,
            touch.at,
            band,
        ));
    }
    let at_vertices: Vec<_> = rays
        .iter()
        .filter_map(|&(end, ray)| match end {
            TiePoint::Vertex(v) => Some((v, ray)),
            TiePoint::Meeting(_) | TiePoint::Touch(_) => None,
        })
        .collect();
    // The sides at every tied point are read, held or not: where a
    // record is held, it refuses `Held` above and the reading takes none
    // of the records, so the point keys are still read.
    out.sides = tied_point_sides(body, &pointwise.into_iter().collect(), &at_vertices, band);
    out.sides.extend(undecided);
    out.sides.extend(meeting_sides);
    out
}

/// **An edge that touches a face at one point inside both, as the record's
/// confirm reads it** ([`super::point::edge_touch`], the one reading): the
/// point, the edge's parameter there, and the side of the face the edge
/// stands off to each way along it ([`crate::edge_in_corner::touch_sides`]).
/// `None` where the confirm reads no such point, the record then stating the
/// edge along the face: a slit's.
///
/// # Errors
///
/// [`UnreadTie::EdgeFaceOffPlanes`] where the question cannot cut the edge
/// ([`cuttable`]) or puncture the face ([`reads_inside`]);
/// [`UnreadTie::EdgeFaceFlat`] where the edge is not decided off the face
/// each way; the confirm's own findings where one of its decisions escalates.
fn edge_touch_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (edge, face): (EdgeKey, crate::FaceKey),
    band: Band,
) -> Option<Result<crate::rest_facts::EdgeTouch<T>, RecordUnread>> {
    let curved = |e: EdgeKey| {
        (body.edge(e).and_then(|e| e.certified()))
            .is_some_and(|c| c.carrier().as_circle().is_some())
    };
    if !curved(edge) {
        return None;
    }
    let mut findings = Vec::new();
    let read = super::point::edge_touch(body, edge, face, band, &mut findings);
    let (super::point::Read::Met, Some((at, t))) = read else {
        // Findings with no escalation among them are a lane the confirm has
        // not, and no decision of this touch.
        let escalated = |f: &ValidationError| matches!(f, ValidationError::CensusEscalated { .. });
        return findings
            .iter()
            .any(escalated)
            .then_some(Err(RecordUnread::Undecided(findings)));
    };
    if !cuttable(body, edge) || !reads_inside(body, face) {
        return Some(Err(RecordUnread::Kind(UnreadTie::EdgeFaceOffPlanes)));
    }
    let sides = crate::edge_in_corner::touch_sides(body, (edge, face), (at, t), band);
    Some(match sides {
        Ok(sides) => Ok(crate::rest_facts::EdgeTouch {
            edge,
            face,
            at,
            t,
            sides,
        }),
        Err(_) => Err(RecordUnread::Kind(UnreadTie::EdgeFaceFlat)),
    })
}

/// **The meeting of two edges a record ties at a point**, as the census's
/// one reading of a pair takes it ([`super::edges_meet`], the reading the
/// boolean's door decided the meeting by): its point and each edge's
/// parameter there, the edges in the reading's key order. The gate
/// solves nothing of its own: the meeting is read first, so a decision
/// the edges no longer bear refuses as that, whatever the edges are.
///
/// # Errors
///
/// - [`UnreadTie::EdgeMeetingNotOne`] where the reading finds more than
///   one meeting, or cannot show the one it finds is the only one;
/// - [`UnreadTie::EdgeMeetingUnread`] where it finds the two apart or
///   along a run, or does not decide: the decision the record cites is
///   not the edges' meeting now;
/// - [`UnreadTie::EdgePointOffPlanes`] where the meeting reads at one
///   point and the question cannot cut either edge there ([`cuttable`]);
/// - [`UnreadTie::EdgeMeetingTangent`] where either edge is curved and
///   the two are not shown to cross at first order there
///   ([`crosses_at_first_order`]), nor to part one order down each way
///   along their tangent ([`crate::tied_vertex::read_meeting`]).
fn meeting_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &super::Geo<T>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> Result<MeetingTie<T>, UnreadTie> {
    let read = super::edges_meet(body, geo, (a, b), band).map_err(|why| match why {
        super::EdgesUnread::NotOne => UnreadTie::EdgeMeetingNotOne,
        super::EdgesUnread::Finding(_) => UnreadTie::EdgeMeetingUnread,
    })?;
    let super::EdgesMeeting::Point(met) = read.meeting else {
        return Err(UnreadTie::EdgeMeetingUnread);
    };
    if !read.edges.iter().all(|&e| cuttable(body, e)) {
        return Err(UnreadTie::EdgePointOffPlanes);
    }
    let part = if crosses_at_first_order(body, read.edges, met.params, band) == Some(true) {
        MeetingPart::Crossing
    } else {
        crate::tied_vertex::read_meeting(body, read.edges, met.params, band)
            .map(MeetingPart::Tangent)
            .ok_or(UnreadTie::EdgeMeetingTangent)?
    };
    Ok(MeetingTie {
        edges: read.edges,
        at: met.point,
        params: met.params,
        part,
    })
}

/// **Whether two edges meeting at a point cross there at first order**
/// ([`meeting_of`]): the sine of their tangents' angle at their
/// parameters, levered by the shorter edge's extent, is decided against
/// the band (`CensusRead::EdgesMeetingTransversal`). `Some(true)` where it
/// clears the band, `Some(false)` where it is zero (tangent), `None`
/// where it escalates or a tangent does not read.
///
/// **An undecided sine is read as a tangency, and no row reaches a tie by
/// it.** Two edges whose tangents lean by `δ`, and which bend apart by `κ`,
/// meet again `2δ/κ` along. The meeting is their only one, so one of them
/// ends short of that, and the sagitta that way is at most `2δ²/κ`. In band,
/// `δ` is at most `escalate/L` over the shorter extent `L`, so that sagitta
/// clears the band only where `1/κ` is past `L²/(2·escalate)`: at an ε of
/// 1e-9, 50 000 km for a metre's edge and 50 m for a millimetre's. Short of
/// that the pair refuses, here or as not one meeting. Past it the pair ties,
/// the lean not counted (`tied_vertex::read_meeting`).
///
/// Two lines that meet at one point are read apart by the census's
/// reading already ([`super::CensusRead::EdgesParallel`]), so the pair reads `true`
/// without a second decision. A curved edge can meet another tangent
/// to it, the two faces then parting only to second order: the question
/// reads that only held to how the two edges part, which the tie then
/// brings.
fn crosses_at_first_order<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edges: [EdgeKey; 2],
    params: [T; 2],
    band: Band,
) -> Option<bool> {
    let (da, xa) = tangent_at(body, edges[0], params[0])?;
    let (db, xb) = tangent_at(body, edges[1], params[1])?;
    if edges.into_iter().all(|e| edge_is_line(body, e)) {
        return Some(true);
    }
    let mut escalated = Vec::new();
    super::gap_is_zero_as(
        super::CensusRead::EdgesMeetingTransversal,
        Margin::levered(da.cross(db).norm(), xa.min(xb)),
        band,
        &mut escalated,
    )
    .map(|zero| !zero)
}

/// Edge `e`'s unit tangent at parameter `t` of its carrier, and its extent.
fn tangent_at<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: EdgeKey,
    t: T,
) -> Option<(geom_core::Vec3<T>, geom_core::Lever<T>)> {
    let curve = body.edge(e)?.certified()?;
    let (dir, _) = curve.carrier().deriv(t).checked_direction().ok()?;
    let (t0, t1) = curve.params();
    Some((dir, geom_brep::edge_extent_inf(curve.carrier(), t0, t1)))
}

/// **The one cell of line edge `e` in face `f`'s interior, and the
/// sides along it** (`[topology.tiers]`: tier 3′ reads the sides of every
/// record it confirms): the cells of the edge in the face's interior
/// ([`cells_in`]), and the edge against its face at the
/// one cell's middle, as the census's discovery direction reads an edge
/// lying in a face of its own solid ([`super::edge_in_own_face`]). A
/// crossing or unread verdict there is the census's own finding.
///
/// A slit is one overlap: an edge that leaves the face and enters it
/// again (across a notch of its rim, say) lies in it over two cells, and
/// two named ends do not say which of the rim's crossings bound which.
///
/// **Each bound of the one cell is named by the one of `named` that lies
/// there**, and the two are the slit's ends. A name is a vertex
/// ([`slit_ends`]), or one of `e`'s recorded meetings with another edge
/// (`met`, each with its index). The names are candidates: an edge
/// can touch the face's rim where it does not enter the face, and the vertex
/// there is no end of this slit and keeps its own tie. Where a named point
/// lies names nothing: it only says which of the points that records name
/// ends the cell. Two that lie at one bound and that no record or key joins
/// (`pairs`, [`one_point`]) refuse, and no choice is made between them. A
/// vertex and a meeting are never joined, nor are two meetings.
///
/// A meeting ends the cell only where `e` crosses the rim, and only as the
/// meeting with the very edge crossed there.
///
/// # Errors
///
/// [`RecordUnread::Undecided`] where a cut between the cells does not read,
/// or where whether a name lies at a bound is in band and would change the
/// pick, or where what bounds the cell is undecided and no vertex names it.
/// [`RecordUnread::Kind`] with:
///
/// - [`UnreadTie::EdgeFaceOffPlanes`] where the snapshot holds `e` as no
///   line, or `f` is neither a plane nor a cylinder;
/// - [`UnreadTie::EdgeFace`] where the cells are not exactly one, or two
///   names that are not one point lie at a bound;
/// - [`UnreadTie::EdgeFaceAcrossRim`] where no name lies at a bound of the
///   cell where the edge crosses the face's rim, or only a meeting with
///   another edge, and
///   [`UnreadTie::EdgeFaceEndUnrecorded`] at a bound that is a vertex.
fn one_overlap<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &super::Geo<T>,
    (e, f): (EdgeKey, crate::FaceKey),
    (ends, met): (&[VertexKey], &[(usize, &MeetingTie<T>)]),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<([TiePoint; 2], Vec<ValidationError>), RecordUnread> {
    let Some(line) = super::line_edge(geo, e) else {
        return Err(RecordUnread::Kind(UnreadTie::EdgeFaceOffPlanes));
    };
    let cells = cells_in(body, geo, line, f, band)?;
    let [[lo, hi]] = &cells[..] else {
        return Err(RecordUnread::Kind(UnreadTie::EdgeFace));
    };
    // Each name with its place.
    let vertices = ends
        .iter()
        .filter_map(|&v| Some((TiePoint::Vertex(v), *geo.vmap.get(&v)?)));
    let named: Vec<_> = vertices
        .chain(met.iter().map(|&(i, m)| (TiePoint::Meeting(i), m.at)))
        .collect();
    let end_at = |&(s, ref at): &Bound<T>| {
        let end = named_at(body, pairs, &named, |p, cause| {
            let gap = Margin::of((p - line.p0).dot(line.dir.get()) - s);
            super::signed_is_zero_as(super::CensusRead::SpanGap, gap, band, cause)
        })
        .map_err(RecordUnread::Undecided)?;
        // The edge of the rim that `e` crosses there, `None` at a vertex.
        let crossed = || match at {
            Ok(super::CutAt::Vertex) => Ok(None),
            Ok(super::CutAt::Crossing(g) | super::CutAt::CurvedCrossing(g)) => Ok(Some(*g)),
            Err(cause) => Err(RecordUnread::Undecided(cause.clone())),
        };
        let at_the_crossing = |i: usize| {
            let mut with = met.iter().filter(|&&(j, _)| j == i);
            crossed().map(|g| g.is_some_and(|g| with.any(|(_, m)| m.edges.contains(&g))))
        };
        let unnamed = || {
            crossed().map(|g| match g {
                Some(_) => UnreadTie::EdgeFaceAcrossRim,
                None => UnreadTie::EdgeFaceEndUnrecorded,
            })
        };
        Err(RecordUnread::Kind(match end {
            Named::One(TiePoint::Meeting(i)) if !at_the_crossing(i)? => unnamed()?,
            Named::One(end) => return Ok(end),
            Named::NotOne => UnreadTie::EdgeFace,
            Named::Nothing => unnamed()?,
        }))
    };
    let ends = [end_at(lo)?, end_at(hi)?];
    let sides = super::edge_in_own_face(body, geo, line, f, (lo.0, hi.0), band);
    Ok((ends, sides.into_iter().collect()))
}

/// A bound of an edge's cell in a face ([`cells_in`]): how far along the edge,
/// and the cell of the face's rim or the end of the edge there, or what did
/// not decide which.
type Bound<T> = (T, Result<super::CutAt, Vec<ValidationError>>);

/// **The cells of line edge `e` in face `f`'s interior**, each as its two
/// bounds along the edge: on a plane the census's overlap cells
/// ([`super::ef_overlap_cells`]); on a cylinder, the runs the face holds of an
/// edge whose ends and middle lie on it ([`super::runs_in_curved_face`]), as
/// the edge–face record on a curved face is confirmed. An edge that leans round
/// the axis within that is no ruling: the record's confirm refuses it, or the
/// sides at its ends (`clearance::slit_on_a_cylinder`). What bounds a run
/// there is read as that confirm reads it ([`super::read_on_boundary`]).
///
/// # Errors
///
/// [`UnreadTie::EdgeFaceOffPlanes`] on any other face, and
/// [`RecordUnread::Undecided`] where a cut, a run, or whether the edge lies on
/// the cylinder does not read. An edge decided off the cylinder has no cell.
fn cells_in<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &super::Geo<T>,
    e: &super::EdgeGeo<T>,
    f: crate::FaceKey,
    band: Band,
) -> Result<Vec<[Bound<T>; 2]>, RecordUnread> {
    let mut undecided = Vec::new();
    let cells = if let Some(plane) = super::planar_face(geo, f) {
        super::ef_overlap_cells(body, e, plane, geo, band, &mut undecided)
            .into_iter()
            .map(|cell| [cell.lo, cell.hi].map(|cut| (cut.s, Ok(cut.at))))
            .collect()
    } else if cylindrical(body, f) {
        let on = body.face(f).and_then(|f| f.surface().ok()).and_then(|on| {
            super::line_on_quadric_carrier(on, e.p0, e.p1, super::CensusRead::CurvedResidual, band)
        });
        match on {
            Some(Ok(true)) => {
                let whole = (T::zero(), e.len);
                super::runs_in_curved_face(body, e, f, whole, (band, true), &mut undecided)
                    .into_iter()
                    .map(|(lo, hi)| {
                        [lo, hi].map(|s| (s, super::read_on_boundary(body, geo, e, f, s, band)))
                    })
                    .collect()
            }
            Some(Err(cause)) => {
                undecided.push(ValidationError::CensusEscalated { cause });
                Vec::new()
            }
            Some(Ok(false)) | None => Vec::new(),
        }
    } else {
        return Err(RecordUnread::Kind(UnreadTie::EdgeFaceOffPlanes));
    };
    if undecided.is_empty() {
        Ok(cells)
    } else {
        Err(RecordUnread::Undecided(undecided))
    }
}

/// What the names at one end of a tie's line come to ([`named_at`]).
enum Named {
    /// One point, by this name of it.
    One(TiePoint),
    /// Two names or more that nothing joins.
    NotOne,
    Nothing,
}

/// **The point `named` names at an end of a line**, `at` reading whether a
/// place is that end's: the one rule for every line a tie ends
/// ([`one_overlap`], [`touch_of`]). Where a named point lies names nothing;
/// it only says which of the points that records and keys name is there. So
/// two at one end that nothing joins ([`one_tie_point`]) are no one name,
/// and no choice is made between them.
///
/// # Errors
///
/// What was not decided, where a name read in band would change the answer:
/// it does unless it is the end's own point.
fn named_at<T: geom_core::Real>(
    body: &Body<T>,
    pairs: &[[VertexKey; 2]],
    named: &[(TiePoint, geom_core::Point3<T>)],
    at: impl Fn(geom_core::Point3<T>, &mut Vec<ValidationError>) -> Option<bool>,
) -> Result<Named, Vec<ValidationError>> {
    let one = |x: TiePoint, y: TiePoint| one_tie_point(body, pairs, x, y);
    // The names there, and those not decided to be there or not.
    let (mut here, mut open) = (Vec::new(), Vec::new());
    for &(name, p) in named {
        let mut cause = Vec::new();
        match at(p, &mut cause) {
            Some(true) => here.push(name),
            Some(false) => {}
            None => open.push((name, cause)),
        }
    }
    let end = (here.iter().copied()).find(|&x| here.iter().all(|&y| one(x, y)));
    let changes = |&(y, _): &(TiePoint, _)| !end.is_some_and(|x| one(x, y));
    if let Some((_, cause)) = open.into_iter().find(changes) {
        return Err(cause);
    }
    Ok(match end {
        Some(end) => Named::One(end),
        None if here.is_empty() => Named::Nothing,
        None => Named::NotOne,
    })
}

/// Why a record reads as no tie: an edge–face one as no slit
/// ([`one_overlap`]) or no touch ([`edge_touch_of`]), a face–face one as no touch line ([`touch_of`]).
#[derive(Debug)]
pub(crate) enum RecordUnread {
    /// The gate has no reading for it.
    Kind(UnreadTie),
    /// A decision that the reading rests on was not made: its findings, as
    /// a census pass reports them.
    Undecided(Vec<ValidationError>),
}

/// **The sides at every tied point of `body`** (`[topology.tiers]`: tier
/// 3′ reads the sides at every tie, point keys included): each point
/// where two vertices of one solid share a point key, or a record of
/// `records` ties a vertex to another, to an edge or to a face, read over the
/// solid's whole link there for one material
/// ([`super::sweep_self_touch_points`]). Nothing is read, and no snapshot
/// is taken, where no point is tied.
fn tied_point_sides<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: &ContactRecords,
    touches: &[(VertexKey, crate::link::TouchRay<T>)],
    band: Band,
) -> Vec<ValidationError> {
    if records.is_empty() && crate::clearance::vertex_classes(body, &[]).is_empty() {
        return Vec::new();
    }
    let geo = super::snapshot(body);
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let declared = super::Declared::index(&geo, records);
    let mut errors = Vec::new();
    super::sweep_self_touch_points(body, &geo, &declared, touches, band, &mut errors);
    errors
}

/// **Whether the question can cut edge `e`'s rim at a tied point**: the
/// edge's certified carrier is a line or a circle, and on each of its
/// faces the rim is read in pieces. A plane reads a piece off its carrier
/// and span alone; a cylinder reads it by the rim's own row over the
/// piece's span, so its row must be one of the cylinder's coordinate
/// lines (a ruling, or a circle about its axis,
/// [`crate::pcurves::LiftedRow::coordinate_line`]). The one spelling tier
/// 3′ and the question (`clearance::boundary_of`) read.
pub(crate) fn cuttable<T: geom_core::Decide>(body: &Body<T>, e: EdgeKey) -> bool {
    let Some(edge) = body.edges.get(e) else {
        return false;
    };
    let Some(curve) = body.edge(e).and_then(|view| view.certified()) else {
        return false;
    };
    if !cut_carrier(curve.carrier()) {
        return false;
    }
    [edge.he_plus, edge.he_minus]
        .iter()
        .all(|&he| cut_on_its_face(body, he))
}

/// **Whether the question cuts a rim on carrier `c`** ([`cuttable`],
/// `clearance::PointTies::cuts`): a line or a circle, whose cut it
/// places at a parameter (a projection, or an angle).
///
/// **A wider set needs a lune read at a tangent meeting.** Two of these
/// curves tangent at a point meet nowhere else, unless they are one curve,
/// so how they part at the point is how they part
/// (`tied_vertex::read_meeting`). Two edges on other curves could meet again
/// at their far ends, and close a face there that this reading does not
/// measure (`tied_vertex`'s lune).
pub(crate) fn cut_carrier<S: geom_core::Real>(c: &geom::Curve3<S>) -> bool {
    c.as_line().is_some() || c.as_circle().is_some()
}

/// **Whether half-edge `he`'s face reads its rim in pieces**
/// ([`cuttable`]): a plane, or a cylinder on which its row is a
/// coordinate line.
pub(crate) fn cut_on_its_face<T: geom_core::Decide>(
    body: &Body<T>,
    he: crate::HalfEdgeKey,
) -> bool {
    let Some(f) = body.face_of_half_edge(he) else {
        return false;
    };
    let on_a_coordinate_line = || {
        let rows = body
            .get_half_edge(he)
            .and_then(|h| crate::pcurves::Lift::read(body, h.parent_loop).ok());
        rows.is_some_and(|rows| {
            let mut rows = rows.rows().iter();
            rows.any(|r| r.half_edge == he && r.coordinate_line().is_some())
        })
    };
    planar(body, f) || (cylindrical(body, f) && on_a_coordinate_line())
}

/// **Whether `e` is a line between planar faces**: the edge a span or a
/// slit is read on, where each piece is read off its carrier and span
/// alone (`clearance::boundary_of`).
fn line_between_planes<T: crate::props::AtRestPolicy>(body: &Body<T>, e: EdgeKey) -> bool {
    edge_is_line(body, e)
        && body.edges.get(e).is_some_and(|edge| {
            [edge.he_plus, edge.he_minus]
                .iter()
                .all(|&he| body.face_of_half_edge(he).is_some_and(|f| planar(body, f)))
        })
}

/// **Whether edge `e` bounds face `f`**: one of its half-edges is on
/// `f`. The one spelling tier 3′ and the question
/// (`clearance::boundary_of`) read.
pub(crate) fn bounds_face<T: geom_core::Real>(
    body: &Body<T>,
    e: EdgeKey,
    f: crate::FaceKey,
) -> bool {
    body.edges.get(e).is_some_and(|edge| {
        [edge.he_plus, edge.he_minus]
            .iter()
            .any(|&he| body.face_of_half_edge(he) == Some(f))
    })
}

/// **Whether the question reads a tie inside `f`**, a vertex resting there,
/// a circle's edge touching it at a point or a line edge lying along it: a
/// plane, or a cylinder. The one spelling
/// tier 3′ and the question (`clearance::boundary_of`) read.
///
/// The puncture is a vertex of the face's lifted boundary on no rim, given
/// by its class and its point in space (`boundary_of` lifts no chart point
/// for it). What parts the face from another at it is the face's own carrier
/// (`injective::departure`'s first separator): the punctured face lies on it
/// whole, whatever its curvature, and the other leaves it at first order from
/// the vertex. The run it is read at is a chord to the farthest station of
/// the face's rim, on a cylinder as at any fan's vertex
/// (`Tier3Facts::keep_record_ties`).
///
/// A slit is a rim on no loop, given by its edge's carrier in space, and on
/// a cylinder it is a ruling. The same separator parts the pair along it: the
/// face lies on its cylinder on both sides of the slit, and each face of the
/// slit's edge is a plane, which leaves the cylinder at first order from a
/// ruling unless it is tangent there. A tangent one has its side undecided or
/// decided at second order by tier 3′, and none is certified here at first.
///
/// A sphere, a cone and a torus have carriers of the same use, but a pole
/// or an apex inside them, or no row here: none is read.
pub(crate) fn reads_inside<T: geom_core::Real>(body: &Body<T>, f: crate::FaceKey) -> bool {
    planar(body, f) || cylindrical(body, f)
}

/// Whether `f` lies on a cylinder.
fn cylindrical<T: geom_core::Real>(body: &Body<T>, f: crate::FaceKey) -> bool {
    body.face(f)
        .is_some_and(|f| matches!(f.surface(), Ok(geom::Surface::Cylinder { .. })))
}

/// **Whether `f` lies on a plane**: each face of a span or of a slit's edge,
/// and each face of an edge the question cuts off its carrier alone. The face
/// that a slit lies in may be a cylinder ([`reads_inside`]). The one
/// spelling tier 3′ and the question (`clearance::boundary_of`) read; the
/// census's own `planar_face` reads its snapshot's plane, built per run.
pub(crate) fn planar<T: geom_core::Real>(body: &Body<T>, f: crate::FaceKey) -> bool {
    body.face(f)
        .is_some_and(|f| matches!(f.surface(), Ok(geom::Surface::Plane { .. })))
}

/// **The two vertices that end the span two line edges share** along part
/// of one line, each named by a record or a key, never by where it lies:
/// an end of `a` and an end of `b` that are one vertex, one point key or
/// tied by a vertex–vertex record (`pairs`), or an end of one that a
/// confirmed vertex–edge record (`resting`) ties inside the other. Two
/// collinear segments that overlap share a span with two ends, each an
/// end of one or both, so the named ends are those two.
///
/// # Errors
///
/// [`UnreadTie::EdgeSpanOffPlanes`] where either edge is no line between
/// two planar faces, [`UnreadTie::EdgeSpanEndUnrecorded`] where fewer
/// than two ends are named, and [`UnreadTie::EdgeSpan`] where more are.
fn span_ends<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    pairs: &[[VertexKey; 2]],
    resting: &[(VertexKey, EdgeKey)],
) -> Result<[VertexKey; 2], UnreadTie> {
    if !line_between_planes(body, a) || !line_between_planes(body, b) {
        return Err(UnreadTie::EdgeSpanOffPlanes);
    }
    let ends = |e| <[VertexKey; 2]>::from(crate::query::edge_ends(body, e));
    let one = |v, w| one_point(body, pairs, v, w);
    let (ea, eb) = (ends(a), ends(b));
    let mut named: Vec<VertexKey> = Vec::new();
    for v in ea {
        if eb.iter().any(|&w| one(v, w)) || resting.contains(&(v, b)) {
            named.push(v);
        }
    }
    for w in eb {
        if resting.contains(&(w, a)) {
            named.push(w);
        }
    }
    match named[..] {
        [x, y] => Ok([x, y]),
        [_, _, _, ..] => Err(UnreadTie::EdgeSpan),
        _ => Err(UnreadTie::EdgeSpanEndUnrecorded),
    }
}

/// **The vertices that can end the part of line edge `e` lying in face
/// `f`'s interior**, each named by a record or a key, never by where
/// it lies: an end of `e` that a confirmed vertex–face record ties to `f`'s
/// interior (`on_faces`), an end of `e` that a confirmed vertex–edge record
/// ties inside an edge of `f`'s boundary (`resting`), an end of `e` that is
/// one point with a vertex of `f`'s boundary (`one_point`), or a vertex of
/// `f`'s boundary that a confirmed vertex–edge record ties inside `e`
/// (`resting`). The edge–face record states that `e` meets `f`'s interior;
/// it names neither end.
///
/// These are candidates. The edge can touch the rim where it does not enter
/// the face, so there can be more than two, and [`one_overlap`] picks the
/// two that lie at the overlap's bounds.
///
/// An end inside an edge that does not bound `f` is no end on `f`. The
/// question cuts an edge that does for the vertex's own tie, which is the
/// vertex of `f`'s lifted boundary the slit ends at
/// (`clearance::boundary_of`).
///
/// An end where `e` crosses `f`'s rim at a point inside both has no vertex.
/// It is named by the record of the two edges' meeting, which
/// [`one_overlap`] takes beside these.
///
/// # Errors
///
/// [`UnreadTie::EdgeFaceOffPlanes`] where `e` is no line between planar
/// faces, or `f` is neither a plane nor a cylinder.
fn slit_ends<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (e, f): (EdgeKey, crate::FaceKey),
    pairs: &[[VertexKey; 2]],
    resting: &[(VertexKey, EdgeKey)],
    on_faces: &[(VertexKey, crate::FaceKey)],
) -> Result<Vec<VertexKey>, UnreadTie> {
    if !line_between_planes(body, e) || !reads_inside(body, f) {
        return Err(UnreadTie::EdgeFaceOffPlanes);
    }
    let rim: Vec<VertexKey> = body
        .face(f)
        .map(|face| face.boundary().map(|m| m.vertex()).collect())
        .unwrap_or_default();
    let mut named: Vec<VertexKey> = Vec::new();
    for v in <[VertexKey; 2]>::from(crate::query::edge_ends(body, e)) {
        let on_rim = |&(w, g): &(VertexKey, EdgeKey)| w == v && bounds_face(body, g, f);
        if on_faces.contains(&(v, f))
            || rim.iter().any(|&w| one_point(body, pairs, v, w))
            || resting.iter().any(on_rim)
        {
            named.push(v);
        }
    }
    for &w in &rim {
        if resting.contains(&(w, e)) && !named.contains(&w) {
            named.push(w);
        }
    }
    Ok(named)
}

/// **The edges a tie names as one with `slit`'s edge over a piece of the
/// slit**: every other edge of its end-to-end class, and the other edge
/// of each span not shown to lie beside the slit ([`lie_beside`]). Each
/// with whether the two are shown to share a piece. `met` is the place of
/// each recorded meeting, by the index a slit's end names it by.
///
/// # Errors
///
/// A gap in band: the order of a span and the slit is not decided.
fn tied_over<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    slit: &SlitTie,
    (ties, met): (&RecordTies<T>, &[geom_core::Point3<T>]),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<Vec<(EdgeKey, bool)>, Indeterminate> {
    let mut over = Vec::new();
    for class in &ties.edges {
        if class.iter().any(|&(e, _)| e == slit.edge) {
            over.extend(class.iter().map(|&(e, _)| (e, true)));
        }
    }
    for span in ties.spans.iter().filter(|s| s.edges.contains(&slit.edge)) {
        let shown = match lie_beside(
            body,
            slit.edge,
            [slit.ends, span.ends.map(TiePoint::Vertex)],
            (pairs, met),
            band,
        )? {
            Stretches::Beside => continue,
            Stretches::SharingAPiece => true,
            Stretches::EndsNotJoined | Stretches::NoLength | Stretches::NotRead => false,
        };
        over.extend(span.edges.map(|e| (e, shown)));
    }
    over.retain(|&(e, _)| e != slit.edge);
    Ok(over)
}

/// **Whether meeting `i` can be cut on edge `e` beside its `slits`**: it
/// ends one of them, and lies off every other that it does not end. A
/// slit is named piece by piece, and the piece is `e`'s between its two
/// ends: a cut inside it is a point of the slit's face that no record of
/// that face states. `e` can be a slit of several faces, side by side in one
/// plane with a gap between, and a crossing of one's rim lies off the next.
/// Off a slit is decided past the band from both its ends, on one side of
/// them. An edge with no slit is cut anywhere.
///
/// `met` is the place of each recorded meeting.
///
/// # Errors
///
/// A gap in band.
fn cut_at_a_slits_end<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (e, i): (EdgeKey, usize),
    slits: &[SlitTie],
    met: &[geom_core::Point3<T>],
    band: Band,
) -> Result<bool, Indeterminate> {
    let own = TiePoint::Meeting(i);
    let (ended, others): (Vec<&SlitTie>, Vec<&SlitTie>) = slits
        .iter()
        .filter(|s| s.edge == e)
        .partition(|s| s.ends.contains(&own));
    if ended.is_empty() {
        return Ok(others.is_empty());
    }
    let Some(line) = edge_geo(body, e) else {
        return Ok(false);
    };
    for slit in others {
        let places =
            [own, slit.ends[0], slit.ends[1]].map(|end| place_along(body, &line, end, met));
        let [Some(at), Some(x), Some(y)] = places else {
            return Ok(false);
        };
        let side = |end: T| {
            super::decide(super::CensusRead::SpanGap, Margin::of(end - at), band)
                .map_err(geom_core::decision::Escalation::erased)
        };
        if !matches!(
            (side(x)?, side(y)?),
            (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative)
        ) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Where a point records name lies along a line edge, `met` the place of
/// each recorded meeting.
fn place_along<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    line: &super::EdgeGeo<T>,
    end: TiePoint,
    met: &[geom_core::Point3<T>],
) -> Option<T> {
    let p = match end {
        TiePoint::Vertex(v) => *body.points.get(body.vertices.get(v)?.point)?,
        TiePoint::Meeting(i) => *met.get(i)?,
        TiePoint::Touch(_) => return None,
    };
    Some((p - line.p0).dot(line.dir.get()))
}

/// How two stretches of one line edge lie on it ([`lie_beside`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stretches {
    /// One ends before the other starts, or where it starts, the two ends
    /// then one point to the question ([`one_tie_point`]).
    Beside,
    /// Each starts before the other ends.
    SharingAPiece,
    /// One ends where the other starts, and no record or key joins the two
    /// ends.
    EndsNotJoined,
    /// The two ends of one stretch lie at one place.
    NoLength,
    /// The edge, or a vertex that ends a stretch, does not resolve.
    NotRead,
}

/// **How two stretches of line edge `e`, each named by its two ends, lie
/// on it** ([`Stretches`]).
///
/// The ends are named by records. Only their order along `e` is read, the
/// gap between two of them decided as two cuts along an edge are
/// ([`super::CensusRead::SpanGap`]).
///
/// # Errors
///
/// A gap in band.
fn lie_beside<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: EdgeKey,
    stretches: [[TiePoint; 2]; 2],
    (pairs, met): (&[[VertexKey; 2]], &[geom_core::Point3<T>]),
    band: Band,
) -> Result<Stretches, Indeterminate> {
    let Some(line) = edge_geo(body, e) else {
        return Ok(Stretches::NotRead);
    };
    let along = |end: TiePoint| Some((end, place_along(body, &line, end, met)?));
    let [[v0, v1], [w0, w1]] = stretches;
    let (Some(v0), Some(v1), Some(w0), Some(w1)) = (along(v0), along(v1), along(w0), along(w1))
    else {
        return Ok(Stretches::NotRead);
    };
    // Which way the second lies from the first along the edge.
    let from = |(_, s): (TiePoint, T), (_, t): (TiePoint, T)| {
        super::decide(
            super::CensusRead::SpanGap,
            geom_core::Margin::of(t - s),
            band,
        )
        .map_err(geom_core::decision::Escalation::erased)
    };
    let in_order = |v, w| {
        Ok::<_, Indeterminate>(match from(v, w)? {
            Sign::Positive => Some([v, w]),
            Sign::Negative => Some([w, v]),
            Sign::Zero => None,
        })
    };
    let (Some([a0, a1]), Some([b0, b1])) = (in_order(v0, v1)?, in_order(w0, w1)?) else {
        return Ok(Stretches::NoLength);
    };
    for (end, start) in [(a1, b0), (b1, a0)] {
        if one_tie_point(body, pairs, end.0, start.0) {
            return Ok(Stretches::Beside);
        }
        match from(end, start)? {
            Sign::Positive => return Ok(Stretches::Beside),
            Sign::Negative => {}
            Sign::Zero => return Ok(Stretches::EndsNotJoined),
        }
    }
    Ok(Stretches::SharingAPiece)
}

/// **Whether two points records name are one to the question**: two
/// vertices by [`one_point`], and a meeting with itself alone.
fn one_tie_point<T: geom_core::Real>(
    body: &Body<T>,
    pairs: &[[VertexKey; 2]],
    x: TiePoint,
    y: TiePoint,
) -> bool {
    match (x, y) {
        (TiePoint::Vertex(v), TiePoint::Vertex(w)) => one_point(body, pairs, v, w),
        _ => x == y,
    }
}

/// **Whether two vertices are one point to the question**: one vertex,
/// one point key, or two vertices a vertex–vertex record ties (`pairs`).
fn one_point<T: geom_core::Real>(
    body: &Body<T>,
    pairs: &[[VertexKey; 2]],
    v: VertexKey,
    w: VertexKey,
) -> bool {
    v == w
        || body.vertices.get(v).map(|x| x.point) == body.vertices.get(w).map(|x| x.point)
        || pairs.contains(&[v, w])
        || pairs.contains(&[w, v])
}

/// **Two faces a record ties, as a touch along one straight line**
/// ([`TouchTie`]), with the line's ray from each end into both faces.
///
/// Each end is a point both faces hold by name: the meeting of an edge of
/// one with an edge of the other, a vertex of one a record ties to an edge of
/// the other or inside it, two vertices, one of each, that are one point
/// ([`one_point`]), or one vertex that is a corner of both, which their own
/// boundaries name with no record. Where the line leaves the faces picks
/// which of those points is which end ([`named_at`],
/// `CensusRead::TouchLineEnd`), and names none.
///
/// # Errors
///
/// [`RecordUnread::Undecided`] where a reading it rests on is in band, or
/// is not made. [`RecordUnread::Kind`] with:
///
/// - what [`crate::boolean::touch_line_at_rest`] reads the two faces as,
///   where that is no one stretch of a line inside both;
/// - [`UnreadTie::FaceFaceEndUnrecorded`] where no named point is at an end
///   of it, and [`UnreadTie::FaceFaceEndNotOne`] where two are that nothing
///   joins.
#[allow(clippy::type_complexity)] // a tie and the ray at each of its ends
fn touch_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: [crate::FaceKey; 2],
    pairs: &[[VertexKey; 2]],
    ties: &RecordTies<T>,
    band: Band,
) -> Result<(TouchTie<T>, [crate::link::TouchRay<T>; 2]), RecordUnread> {
    let (carrier, (t0, t1)) = crate::boolean::touch_line_at_rest(body, faces, band)
        .map_err(RecordUnread::Undecided)?
        .map_err(RecordUnread::Kind)?;
    let named = points_on_both(body, faces, pairs, ties);
    let end = |t| {
        let at = carrier.eval(t);
        let there = |q, cause: &mut Vec<_>| {
            let gap = geom_core::Margin::norm3(q - at);
            super::gap_is_zero_as(super::CensusRead::TouchLineEnd, gap, band, cause)
        };
        let kind = match named_at(body, pairs, &named, there).map_err(RecordUnread::Undecided)? {
            Named::One(name) => match named.iter().find(|&&(x, _)| x == name) {
                Some(&found) => return Ok(found),
                None => UnreadTie::FaceFaceEndUnrecorded,
            },
            Named::Nothing => UnreadTie::FaceFaceEndUnrecorded,
            Named::NotOne => UnreadTie::FaceFaceEndNotOne,
        };
        Err(RecordUnread::Kind(kind))
    };
    let ((first, p), (last, q)) = (end(t0)?, end(t1)?);
    // The stretch is no zero length, and each end's name is within ε of it,
    // so no body reaches a line with no direction: it refuses all the same.
    let ray = |from, to| {
        let along = crate::link::Dir::to_far(from, to)
            .ok_or(RecordUnread::Kind(UnreadTie::FaceFaceUnread))?;
        Ok(crate::link::TouchRay { faces, along })
    };
    let tie = TouchTie {
        faces,
        at: carrier.eval(geom::mid_param(t0, t1)),
        ends: [first, last],
    };
    Ok((tie, [ray(p, q)?, ray(q, p)?]))
}

/// **Every point the solid's ties name on both of `faces`**
/// ([`touch_of`]), each with where it lies.
pub(super) fn points_on_both<T: geom_core::Real>(
    body: &Body<T>,
    [a, b]: [crate::FaceKey; 2],
    pairs: &[[VertexKey; 2]],
    ties: &RecordTies<T>,
) -> Vec<(TiePoint, geom_core::Point3<T>)> {
    let mut out = Vec::new();
    for (i, touch) in ties.edge_touches.iter().enumerate() {
        // The face touched holds the point inside it, and each of the edge's
        // two inside the edge.
        let holds = |f| touch.face == f || super::bounds_face(body, touch.edge, f);
        if holds(a) && holds(b) {
            out.push((TiePoint::Touch(i), touch.at));
        }
    }
    for (i, meeting) in ties.meetings.iter().enumerate() {
        let [x, y] = meeting.edges;
        if [(x, y), (y, x)]
            .iter()
            .any(|&(x, y)| bounds_face(body, x, a) && bounds_face(body, y, b))
        {
            out.push((TiePoint::Meeting(i), meeting.at));
        }
    }
    let corners = |f| -> Vec<VertexKey> {
        body.face(f)
            .map(|face| face.boundary().map(|m| m.vertex()).collect())
            .unwrap_or_default()
    };
    let (on_a, on_b) = (corners(a), corners(b));
    for (of, other, theirs) in [(&on_a, b, &on_b), (&on_b, a, &on_a)] {
        for &v in of {
            let tied = theirs.iter().any(|&w| one_point(body, pairs, v, w))
                || ties
                    .on_edges
                    .iter()
                    .any(|&(w, e)| w == v && bounds_face(body, e, other))
                || ties.on_faces.contains(&(v, other));
            let at = body.vertices.get(v).and_then(|x| body.points.get(x.point));
            if let (true, Some(&at)) = (tied, at) {
                out.push((TiePoint::Vertex(v), at));
            }
        }
    }
    out
}

/// Two edges a record ties end to end, whether the second runs the other
/// way, and the record's solid.
struct Link {
    edges: [EdgeKey; 2],
    reversed: bool,
    solid: crate::SolidKey,
}

/// How two edges a record ties lie where they meet ([`end_to_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// End to end on one segment or one arc, `true` where the second runs
    /// from the first's end to its start.
    EndToEnd(bool),
    /// At a point inside both: lines crossing, or a curved pair crossing
    /// or touching there.
    AtAPoint,
}

/// **Whether two edges lie end to end on one segment or arc**: two line
/// edges, each end of one an end of the other, one vertex, one point key,
/// or two vertices a record ties (`pairs`), or two that overlap along one
/// curve between the same ends ([`arcs_end_to_end`]); or meet at a point
/// inside both ([`Lie`]).
///
/// # Errors
///
/// - [`UnreadTie::EdgeCurve`] where either edge is curved and the two run
///   along one carrier but not end to end;
/// - [`UnreadTie::EdgeSpan`] for two lines along part of one segment;
/// - [`UnreadTie::EdgeMeetingUnread`] where the census reads no meeting,
///   or cannot decide one.
fn end_to_end<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<Lie, UnreadTie> {
    let line = |e| edge_is_line(body, e).then(|| edge_geo(body, e)).flatten();
    let (Some(ga), Some(gb)) = (line(a), line(b)) else {
        // A curved pair, read by the census's own curved meeting: along one
        // carrier, meeting at a point inside both edges (a crossing, or a
        // touch), or not read.
        let mut errors = Vec::new();
        return match super::curved::interiors_meeting(body, a, b, band, &mut errors) {
            Some(Some(super::curved::Interior {
                overlap: true,
                params,
                ..
            })) => arcs_end_to_end(body, (a, b), params, pairs, band),
            Some(Some(_)) => Ok(Lie::AtAPoint),
            Some(None) | None => Err(UnreadTie::EdgeMeetingUnread),
        };
    };
    let one = |v, w| one_point(body, pairs, v, w);
    if one(ga.v0, gb.v0) && one(ga.v1, gb.v1) {
        Ok(Lie::EndToEnd(false))
    } else if one(ga.v0, gb.v1) && one(ga.v1, gb.v0) {
        Ok(Lie::EndToEnd(true))
    } else {
        let mut errors = Vec::new();
        match super::ee_meeting(&ga, &gb, band, &mut errors) {
            Some(Some(super::Meeting::Cross(_))) => Ok(Lie::AtAPoint),
            Some(Some(super::Meeting::Overlap(..))) => Err(UnreadTie::EdgeSpan),
            Some(None) | None => Err(UnreadTie::EdgeMeetingUnread),
        }
    }
}

/// **Whether two edges that overlap along one curve lie end to end on
/// it**: `ta` and `tb` their parameters at one point inside both, where the
/// census read them on one carrier ([`super::curved::interiors_meeting`]).
/// Which way the second runs is read off their tangents there, and each
/// end of the first is then the end of the second it runs to
/// ([`one_point`]).
///
/// Shared ends alone do not say so, as they do for two lines: the two arcs
/// a pair of points cuts a circle into share both and lie apart, and two
/// rings on one vertex match either way round. Arcs that run between the
/// same two points one way round are one arc; the point inside both is
/// what puts two rings, whose ends are one point, on one run.
///
/// # Errors
///
/// [`UnreadTie::EdgeCurve`] where an end of one is no end of the other in
/// that order (a part of a run, or two rings on two vertices), or a
/// tangent or its sense does not read.
fn arcs_end_to_end<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    (ta, tb): (T, T),
    pairs: &[[VertexKey; 2]],
    band: Band,
) -> Result<Lie, UnreadTie> {
    let (Some((da, ea)), Some((db, eb))) = (tangent_at(body, a, ta), tangent_at(body, b, tb))
    else {
        return Err(UnreadTie::EdgeCurve);
    };
    let reversed = match crate::validate::decide(
        super::CensusRead::TiedArcsSense,
        geom_core::Margin::levered(da.dot(db), ea.min(eb)),
        band,
    ) {
        Ok(geom_core::Sign::Positive) => false,
        Ok(geom_core::Sign::Negative) => true,
        Ok(geom_core::Sign::Zero) | Err(_) => return Err(UnreadTie::EdgeCurve),
    };
    let ends = |e| <[VertexKey; 2]>::from(crate::query::edge_ends(body, e));
    let ([a0, a1], [b0, b1]) = (ends(a), ends(b));
    let (b0, b1) = if reversed { (b1, b0) } else { (b0, b1) };
    if one_point(body, pairs, a0, b0) && one_point(body, pairs, a1, b1) {
        Ok(Lie::EndToEnd(reversed))
    } else {
        Err(UnreadTie::EdgeCurve)
    }
}

/// **The edges the links tie into one run**, each class with its
/// solid and each edge's sense against its least edge (`true` where it
/// runs the other way), the least first. The one spelling of an edge
/// class: [`RecordTies::edges`] holds these, and the question's naming
/// reads them (`clearance::PointTies::of_tied`).
fn edge_classes(links: &[Link]) -> Vec<(Vec<(EdgeKey, bool)>, crate::SolidKey)> {
    let mut classes: Vec<(std::collections::BTreeMap<EdgeKey, bool>, crate::SolidKey)> = Vec::new();
    for &Link {
        edges: [a, b],
        reversed,
        solid,
    } in links
    {
        let find = |classes: &[(std::collections::BTreeMap<EdgeKey, bool>, _)], e| {
            classes.iter().position(|(c, _)| c.contains_key(&e))
        };
        match (find(&classes, a), find(&classes, b)) {
            (Some(i), Some(j)) if i == j => {}
            (Some(i), Some(j)) => {
                // `b` against `a`'s class: its sense there, and every edge
                // of its own class turned with it.
                let turn = classes[i].0[&a] ^ reversed ^ classes[j].0[&b];
                let (moved, _) = classes.remove(j);
                let i = if j < i { i - 1 } else { i };
                classes[i]
                    .0
                    .extend(moved.into_iter().map(|(e, o)| (e, o ^ turn)));
            }
            (Some(i), None) => {
                let o = classes[i].0[&a] ^ reversed;
                classes[i].0.insert(b, o);
            }
            (None, Some(j)) => {
                let o = classes[j].0[&b] ^ reversed;
                classes[j].0.insert(a, o);
            }
            (None, None) => {
                classes.push(([(a, false), (b, reversed)].into_iter().collect(), solid))
            }
        }
    }
    classes
        .into_iter()
        .map(|(c, solid)| {
            let least = c.first_key_value().is_some_and(|(_, &o)| o);
            (c.into_iter().map(|(e, o)| (e, o ^ least)).collect(), solid)
        })
        .collect()
}

/// **A pair of one class's edges no link states**, if any: the class
/// names its edges as one only where every pair of them is a record of
/// its own, whose sides the gate read where it confirmed it.
fn unrecorded_pair(class: &[(EdgeKey, bool)], links: &[Link]) -> Option<[EdgeKey; 2]> {
    class.iter().enumerate().find_map(|(i, &(a, _))| {
        class[i + 1..].iter().find_map(|&(b, _)| {
            (!links.iter().any(|l| l.edges == [a, b] || l.edges == [b, a])).then_some([a, b])
        })
    })
}

#[cfg(test)]
mod kind_rows {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::self_ties;
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::boolean::{Contact, ContactRecords};
    use crate::coincidence::{Backing, Cited, Cites};
    use crate::validate::UnreadTie;
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    use crate::{Body, Cell};
    use geom_core::{Band, Point3, Tol};

    /// **Each kind a record inside one solid names is read or refused,
    /// named**: on the unit cube, a record of two of its corners is a
    /// vertex tie, one of a corner and a line edge a tie inside the edge,
    /// and one of a corner and a face a tie inside the face; one of two
    /// edges that do not meet refuses `EdgeMeetingUnread`, two crossing
    /// at a point are a meeting tie whose sides are read there, the record
    /// decided or carried in alike; two faces refuse
    /// naming their kind; on a drum, a vertex on its other rim, a
    /// circle bounding a plane and a cylinder, is a tie, and a circle on a
    /// sphere is not cuttable; two lines bounding a
    /// cylinder sheet refuse `EdgeSpanOffPlanes`, and a line on it as a
    /// slit `EdgeFaceOffPlanes`; two arcs of one circle overlapping
    /// along it refuse `EdgeCurve`; an edge and a face it does not lie in, a
    /// record that no confirm passes, refuse by the finding of the overlap's
    /// reading; an edge on a face with three points named names all three;
    /// and
    /// where the
    /// census held a record on its citation, every record refuses
    /// `Held`. The records are not confirmed here: this reads only what
    /// the gate does with a confirmed one.
    #[test]
    fn each_kind_inside_a_solid_is_read_or_refused_named() {
        let body: Body<f64> = crate::test_support::mapped_cube(Point3::new, Tol::witness());
        let band = Band::linear(Tol::witness()).expect("the witness tolerance has a band");
        let at = |p: [f64; 3]| {
            body.vertex_points()
                .find(|(_, q)| q.equals_exactly(Point3::from_array(p)))
                .map(|(v, _)| v)
                .expect("a corner of the cube")
        };
        let (o, x, xy, xyz) = (
            at([0.0, 0.0, 0.0]),
            at([1.0, 0.0, 0.0]),
            at([1.0, 1.0, 0.0]),
            at([1.0, 1.0, 1.0]),
        );
        let edge = |a, b| {
            body.edges()
                .map(|(k, _)| k)
                .find(|&k| {
                    let (s, e) = crate::query::edge_ends(&body, k);
                    (s, e) == (a, b) || (s, e) == (b, a)
                })
                .expect("an edge of the cube")
        };
        let face_off = |v| {
            body.faces()
                .map(|(k, _)| k)
                .find(|&f| {
                    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                    !crate::boolean::records::incident(&body, [Cell::Vertex(v), Cell::Face(f)])
                })
                .expect("a face off the corner")
        };
        let (ox, top) = (edge(o, x), edge(xy, xyz));
        let far = face_off(o);
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let records_on = |body: &Body<f64>, pairs: &[(Cell, Cell)]| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            let mut out = ContactRecords::default();
            for &(a, b) in pairs {
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                let contact = Contact::new(body, a, b).expect("two cells apart");
                out.push(Cited::new(contact, Cites::one(Backing::Decided(0))));
            }
            out
        };
        let records = |pairs: &[_]| records_on(&body, pairs);
        // Each row: the record's cells, the refusal, and the ties it reads
        // (two vertices, a vertex inside an edge, a vertex inside a face).
        let rows = [
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (Cell::Vertex(o), Cell::Vertex(xyz), None, (1, 0, 0)),
            (
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Cell::Edge(ox),
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Cell::Edge(top),
                Some(UnreadTie::EdgeMeetingUnread),
                (0, 0, 0),
            ),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (Cell::Vertex(xyz), Cell::Edge(ox), None, (0, 1, 0)),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            (Cell::Vertex(o), Cell::Face(far), None, (0, 0, 1)),
        ];
        for (a, b, want, ties) in rows {
            let read = self_ties(&body, &records(&[(a, b)]), false, band);
            let got = read.unread.first().map(|&(_, _, kind)| kind);
            assert_eq!(got, want, "{a:?} against {b:?}: {read:?}");
            assert_eq!(
                (
                    read.ties.vertices.len(),
                    read.ties.on_edges.len(),
                    read.ties.on_faces.len()
                ),
                ties,
                "{a:?} against {b:?}: the ties it reads: {read:?}"
            );
        }
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let read = self_ties(
            &body,
            &records(&[(Cell::Edge(ox), Cell::Face(far))]),
            false,
            band,
        );
        assert!(
            read.unread.is_empty()
                && read.ties.slits.is_empty()
                && matches!(
                    read.sides[..],
                    [crate::ValidationError::CensusUnsupported { .. }]
                ),
            "an edge not in the face: {read:?}"
        );
        let drum: Body<f64> =
            crate::test_support_fixtures::seamless_drum::<f64>(0.8125, 1.0, Tol::witness());
        let rims: Vec<_> = drum.edges().map(|(k, _)| k).collect();
        let ends = |e| <[_; 2]>::from(crate::query::edge_ends(&drum, e));
        let (on_rim, high) = rims
            .iter()
            .flat_map(|&e| rims.iter().map(move |&f| (e, f)))
            .find_map(|(e, f)| {
                let [s, _] = ends(e);
                (!ends(f).contains(&s)).then_some((s, f))
            })
            .expect("a vertex of one rim off the other");
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let curved = records_on(&drum, &[(Cell::Vertex(on_rim), Cell::Edge(high))]);
        // Two lines bounding a curved face: a cylinder sheet's two rulings.
        let mut sheet = Body::<f64>::new();
        crate::test_support_fixtures::cyl_wall_sheet(
            &mut sheet,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        let rulings: Vec<_> = sheet
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| super::edge_is_line(&sheet, e))
            .collect();
        let [r0, r1] = rulings[..] else {
            panic!("a cylinder sheet has two rulings: {rulings:?}");
        };
        assert_eq!(
            super::span_ends(&sheet, (r0, r1), &[], &[]),
            Err(UnreadTie::EdgeSpanOffPlanes),
            "two lines on a curved face"
        );
        let wall = sheet
            .faces()
            .map(|(f, _)| f)
            .next()
            .expect("the sheet's face");
        assert_eq!(
            super::slit_ends(&sheet, (r0, wall), &[], &[], &[]),
            Err(UnreadTie::EdgeFaceOffPlanes),
            "a line on a curved face"
        );
        // Two arcs along one circle: two sheets of one cylinder whose
        // azimuth ranges overlap, their bottom rims overlapping over
        // `[0.8, 1.4]`.
        let mut arcs = Body::<f64>::new();
        for u in [(0.2, 1.4), (0.8, 2.0)] {
            crate::test_support_fixtures::cyl_wall_sheet(
                &mut arcs,
                crate::test_support_fixtures::CylFrame::canonical(1.0),
                u,
                (0.0, 1.0),
                Tol::witness(),
            );
        }
        let low: Vec<_> = arcs
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                !super::edge_is_line(&arcs, e)
                    && <[_; 2]>::from(crate::query::edge_ends(&arcs, e))
                        .iter()
                        .all(|&v| {
                            arcs.vertex_points()
                                .any(|(w, p)| w == v && p.z.abs() < 1e-12)
                        })
            })
            .collect();
        let [a0, a1] = low[..] else {
            panic!("each sheet has one bottom arc: {low:?}");
        };
        assert_eq!(
            super::end_to_end(&arcs, (a0, a1), &[], band),
            Err(UnreadTie::EdgeCurve),
            "two arcs along one circle"
        );
        // Two arcs of two unit circles a unit apart, crossing twice, at
        // (1/2, ±√3/2): the one reading finds two meetings, so a decided
        // meeting of them names no one point, whatever their faces.
        let mut twice = Body::<f64>::new();
        for origin in [Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)] {
            crate::test_support_fixtures::cyl_wall_sheet(
                &mut twice,
                crate::test_support_fixtures::CylFrame {
                    origin,
                    ..crate::test_support_fixtures::CylFrame::canonical(1.0)
                },
                (0.1, 6.1),
                (0.0, 1.0),
                Tol::witness(),
            );
        }
        let floors: Vec<_> = twice
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                !super::edge_is_line(&twice, e)
                    && <[_; 2]>::from(crate::query::edge_ends(&twice, e))
                        .iter()
                        .all(|&v| {
                            twice
                                .vertex_points()
                                .any(|(w, p)| w == v && p.z.abs() < 1e-12)
                        })
            })
            .collect();
        let [c0, c1] = floors[..] else {
            panic!("each sheet has one bottom arc: {floors:?}");
        };
        assert_eq!(
            super::meeting_of(&twice, &super::super::snapshot(&twice), (c0, c1), band).err(),
            Some(UnreadTie::EdgeMeetingNotOne),
            "two arcs crossing twice"
        );
        // The cube's edge `ox` against the face `far` off `o`: every
        // point that a record names is a candidate.
        let corners: Vec<_> = body
            .face(far)
            .map(|f| f.boundary().map(|m| m.vertex()).collect())
            .unwrap_or_default();
        let other = corners
            .iter()
            .copied()
            .find(|&w| w != x)
            .expect("a corner of far other than x");
        assert_eq!(
            super::slit_ends(&body, (ox, far), &[], &[(other, ox)], &[(o, far), (x, far)]),
            Ok(vec![o, x, other]),
            "three names, for the overlap to pick from"
        );
        // A circle bounding a plane and a cylinder, on which it is a
        // coordinate line, is cut: the vertex record ties, and its sides
        // refuse, the vertex being off the circle. A circle bounding a
        // sphere or a cone is not.
        let read = self_ties(&drum, &curved, false, band);
        assert!(
            read.unread.is_empty() && read.ties.on_edges.len() == 1 && !read.sides.is_empty(),
            "a vertex off a drum's rim circle ties, and its sides refuse: {read:?}"
        );
        assert!(
            super::cuttable(&drum, high),
            "a drum's rim circle is cuttable"
        );
        let (cap, _) = crate::test_support_fixtures::sphere_cap(0.5, Tol::witness());
        let rim: Vec<_> = cap.edges().map(|(e, _)| e).collect();
        assert!(
            !rim.is_empty() && rim.iter().all(|&e| !super::cuttable(&cap, e)),
            "a circle bounding a sphere is not cuttable"
        );
        let (cone, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
        let rim: Vec<_> = cone.edges().map(|(e, _)| e).collect();
        assert!(
            !rim.is_empty() && rim.iter().all(|&e| !super::cuttable(&cone, e)),
            "a circle bounding a cone is not cuttable"
        );
        let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let opposite = faces
            .iter()
            .flat_map(|&f| faces.iter().map(move |&g| (f, g)))
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            .find(|&(f, g)| f != g && Contact::new(&body, Cell::Face(f), Cell::Face(g)).is_ok())
            .expect("two faces apart");
        let read = self_ties(
            &body,
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            &records(&[(Cell::Face(opposite.0), Cell::Face(opposite.1))]),
            false,
            band,
        );
        assert_eq!(
            read.unread.first().map(|&(_, _, kind)| kind),
            Some(UnreadTie::FaceFaceCurvedLocus),
            "two parallel planes: {read:?}"
        );
        // A bowtie prism: its bottom edges from (0, 0) to (2, 2) and from
        // (2, 0) to (0, 1) cross at (2/3, 2/3).
        let twisted: Body<f64> = crate::test_support::prism::<f64>(
            &[(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        )
        .body;
        let bottom = |p: [f64; 3], q: [f64; 3]| {
            let at = |c: [f64; 3]| {
                twisted
                    .vertex_points()
                    .find(|(_, x)| x.equals_exactly(Point3::from_array(c)))
                    .map(|(v, _)| v)
                    .expect("a bottom corner of the bowtie")
            };
            let (a, b) = (at(p), at(q));
            twisted
                .edges()
                .map(|(k, _)| k)
                .find(|&k| {
                    let (s, e) = crate::query::edge_ends(&twisted, k);
                    (s, e) == (a, b) || (s, e) == (b, a)
                })
                .expect("a bottom edge of the bowtie")
        };
        let (diagonal, anti) = (
            bottom([0.0, 0.0, 0.0], [2.0, 2.0, 0.0]),
            bottom([2.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        );
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let mut crossing = ContactRecords::default();
        crossing.push(Cited::new(
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            Contact::new(&twisted, Cell::Edge(diagonal), Cell::Edge(anti))
                .expect("two edges apart"),
            Cites::one(Backing::Decided(0)),
        ));
        // Decided, the crossing is a meeting tie at (2/3, 2/3, 0), and its
        // sides are read there: the bowtie's floor holds the point inside
        // both edges, a face crossing itself, so they do not pass.
        let read = self_ties(&twisted, &crossing, false, band);
        assert!(
            read.unread.is_empty() && read.ties.meetings.len() == 1 && !read.sides.is_empty(),
            "two edges crossing at a decided point: {read:?}"
        );
        // Asked in either order, the meeting is the reading's, its edges in
        // key order with each parameter beside its own edge.
        let geo = super::super::snapshot(&twisted);
        let forward = super::meeting_of(&twisted, &geo, (diagonal, anti), band);
        let backward = super::meeting_of(&twisted, &geo, (anti, diagonal), band);
        let (Ok(f), Ok(b)) = (&forward, &backward) else {
            panic!("the bowtie's meeting reads both ways: {forward:?}, {backward:?}");
        };
        let mut keyed = [diagonal, anti];
        keyed.sort();
        assert!(
            f.edges == keyed && b.edges == keyed && f.params == b.params,
            "one meeting in key order: {f:?}, {b:?}"
        );
        // The same crossing carried in from an earlier body, citing no
        // decision of its own: the carried record backs it (D1), and it is
        // the same meeting tie.
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        let mut carried = ContactRecords::default();
        carried.push(Cited::new(
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            Contact::new(&twisted, Cell::Edge(diagonal), Cell::Edge(anti))
                .expect("two edges apart"),
            Cites::one(Backing::Carried {
                input: 0,
                record: 0,
            }),
        ));
        let read = self_ties(&twisted, &carried, false, band);
        assert!(
            read.unread.is_empty() && read.ties.meetings.len() == 1 && !read.sides.is_empty(),
            "a carried crossing is a meeting tie, its sides read as the decided one's: {read:?}"
        );
        let held = self_ties(
            &body,
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            &records(&[(Cell::Vertex(o), Cell::Vertex(xyz))]),
            true,
            band,
        );
        assert!(
            held.ties.vertices.is_empty()
                && held
                    .unread
                    .iter()
                    .all(|&(_, _, kind)| kind == UnreadTie::Held),
            "a held record is no tie: {held:?}"
        );
    }

    /// The body's two edges on the unit circle at height 0, the lesser key
    /// first, and, where `tied`, every two of its vertices at one point.
    fn twice_on_the_circle(
        body: &Body<f64>,
        tied: bool,
    ) -> ([crate::EdgeKey; 2], Vec<[crate::VertexKey; 2]>) {
        let at: Vec<_> = body.vertex_points().collect();
        let point = |v| at.iter().find(|p| p.0 == v).expect("a vertex").1;
        let mut low: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                !super::edge_is_line(body, e)
                    && <[_; 2]>::from(crate::query::edge_ends(body, e))
                        .iter()
                        .all(|&v| point(v).z.abs() < 1e-12)
            })
            .collect();
        low.sort_unstable();
        let [a, b] = low[..] else {
            panic!("two edges on the circle: {low:?}");
        };
        let mut pairs = Vec::new();
        for (i, &(v, p)) in at.iter().enumerate() {
            for &(w, q) in &at[i + 1..] {
                if tied && p.distance(q) < 1e-12 {
                    pairs.push([v, w]);
                }
            }
        }
        ([a, b], pairs)
    }

    /// **A face on the other edge of a tie is read on the first's carrier:
    /// its image turned to run as that edge does, and its chart row carried
    /// only where the two edges are over one parameter**
    /// (`clearance::boundary_of`, `clearance::one_parameter`). Two sheets over
    /// one arc of the unit cylinder, run alike and opposite ways: on each face
    /// the image starts at the rim's first end. A drum and its copy, tied on
    /// one circle: each cap carries its row where the copy states the circle
    /// alike, and the other's cap carries none where the copy is turned over,
    /// its circle run back. Red if a tie's sense is flipped or dropped (the
    /// image of the sheets run opposite ways starts at the wrong end), or if
    /// two carriers stated otherwise are read as one parameter.
    #[test]
    fn a_tied_arcs_other_face_is_read_the_way_the_first_edge_runs() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, seamless_drum};
        use core::f64::consts::PI;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness tolerance has a band");
        // Each face on the circle: whether it is the lesser edge's, its
        // image's start and the rim's first end, and whether it has a row.
        let faces = |body: &Body<f64>| {
            let ([a, b], pairs) = twice_on_the_circle(body, true);
            let Ok(super::Lie::EndToEnd(reversed)) = super::end_to_end(body, (a, b), &pairs, band)
            else {
                panic!("the two are one edge");
            };
            let ties = crate::clearance::PointTies::of_tied(
                body,
                &crate::rest_facts::RecordTies {
                    vertices: pairs,
                    edges: vec![vec![(a, false), (b, reversed)]],
                    ..Default::default()
                },
            );
            let mut read = Vec::new();
            for (f, _) in body.faces() {
                let own = [a, b].map(|e| crate::census::bounds_face(body, e, f));
                if own == [false; 2] {
                    continue;
                }
                let (_, boundary, _) =
                    crate::clearance::boundary_of(body, f, &ties).expect("the face lifts");
                let rim = boundary
                    .edges
                    .iter()
                    .find(|r| r.key == a)
                    .expect("both edges are read as the lesser");
                let [used] = &rim.uses[..] else {
                    panic!("one use: {:?}", rim.uses);
                };
                // A sheet's back has no chart image.
                let Some([start, _]) = used.image else {
                    continue;
                };
                let mid = |x: geom_core::Interval| {
                    let ends = geom_core::Bounds::ends(x).expect("certified");
                    0.5 * (ends.lo() + ends.hi())
                };
                let surface = body
                    .face(f)
                    .expect("a face")
                    .surface()
                    .expect("its surface");
                let on = surface.eval(mid(start.x), mid(start.y));
                let first = boundary.vertices[&rim.ends[0]].map(mid);
                read.push((own[0], on.distance(first), used.curve.is_some()));
            }
            (reversed, read)
        };
        let mut turned = Vec::new();
        for other in [(0.0, 1.0), (-1.0, 0.0)] {
            let mut body = Body::<f64>::new();
            for v in [(0.0, 1.0), other] {
                cyl_wall_sheet(&mut body, CylFrame::canonical(1.0), (0.2, 1.4), v, tol);
            }
            let (reversed, read) = faces(&body);
            assert!(
                [true, false].map(|own| read.iter().any(|r| r.0 == own)) == [true; 2],
                "a sheet's face on each edge: {read:?}"
            );
            for (first, off, _) in read {
                assert!(
                    off < 1e-9,
                    "reversed {reversed}, its own edge {first}: {off}"
                );
            }
            turned.push(reversed);
        }
        assert_eq!(turned, [false, true], "alike, then opposite ways");
        let drum: Body<f64> = seamless_drum(1.0, 1.0, tol);
        for (angle, alike) in [(0.0, true), (PI, false)] {
            let x = geom_core::Affine3::rotation_about_axis(
                Point3::origin(),
                geom_core::Vec3::unit_x(),
                angle,
            );
            let copy = crate::transform_rigid(&drum, &geom_core::test_support::rigid(&x, tol))
                .expect("the drum turns");
            let solid = drum.solids().next().expect("the drum's solid").0;
            let body = crate::test_support::grafted_unrefused(
                &drum,
                solid,
                &copy,
                crate::test_support::Grafted::AsItStands,
            );
            let (_, read) = faces(&body);
            let rows = |own: bool| -> Vec<bool> {
                read.iter().filter(|r| r.0 == own).map(|r| r.2).collect()
            };
            assert!(rows(true).contains(&true), "the first edge's cap has a row");
            assert_eq!(rows(false).contains(&true), alike, "the other's: {read:?}");
        }
    }

    /// **A line and a spline that runs straight along it are not one edge.**
    /// The unit cube twice, one copy's edge restated as a spline of degree
    /// one. As lines the two are one edge. Restated, the census reads a
    /// meeting at a point and no shared run, and a spline is no edge the
    /// question cuts at one ([`super::cuttable`]), so the record refuses
    /// (`EdgePointOffPlanes`). Red if the two are read as one edge.
    #[test]
    fn a_line_and_a_straight_spline_along_it_are_not_one_edge() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness tolerance has a band");
        let cube =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let solid = cube.solids().next().expect("the cube's solid").0;
        let mut body = crate::test_support::grafted_unrefused(
            &cube,
            solid,
            &cube,
            crate::test_support::Grafted::AsItStands,
        );
        let at: Vec<_> = body.vertex_points().collect();
        let point = |v| at.iter().find(|p| p.0 == v).expect("a vertex").1;
        let on_x: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                <[_; 2]>::from(crate::query::edge_ends(&body, e))
                    .iter()
                    .all(|&v| point(v).y == 0.0 && point(v).z == 0.0)
            })
            .collect();
        let [a, b] = on_x[..] else {
            panic!("the cube's edge twice: {on_x:?}");
        };
        let mut pairs = Vec::new();
        for (i, &(v, p)) in at.iter().enumerate() {
            pairs.extend(
                at[i + 1..]
                    .iter()
                    .filter(|(_, q)| p.distance(*q) < 1e-12)
                    .map(|&(w, _)| [v, w]),
            );
        }
        let read = |body: &Body<f64>| super::end_to_end(body, (a, b), &pairs, band);
        assert!(
            matches!(read(&body), Ok(super::Lie::EndToEnd(_))),
            "two lines"
        );
        let curve = body
            .edge(b)
            .and_then(|e| e.certified())
            .expect("its curve")
            .clone();
        let (t0, t1) = curve.params();
        let mut spec = curve.restated_spec();
        spec.carrier = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots"),
                vec![curve.carrier().eval(t0), curve.carrier().eval(t1)],
                vec![1.0; 2],
            )
            .expect("a straight spline"),
        ));
        (spec.param_start, spec.param_end) = (0.0, 1.0);
        body.set_edge_curve(b, spec, tol)
            .expect("the spline is on both walls");
        assert_eq!(read(&body), Ok(super::Lie::AtAPoint), "a line and a spline");
        assert!(super::cuttable(&body, a), "a line between planes is cut");
        assert!(!super::cuttable(&body, b), "and a spline is not");
    }

    /// **Two edges along one curve are one edge only between the same ends
    /// one way round.** Arcs on sheets of the unit cylinder, the vertices at
    /// one point tied: over one span they are one edge, run alike or (a
    /// sheet above the circle, one below) opposite ways. The two arcs a
    /// pair of points cuts the circle into share both ends, meet at no
    /// point inside, and refuse; so do two that share one end, two that
    /// share none, and two over one span whose ends no record ties. Two
    /// rings on one vertex are one edge whichever way each runs, told apart
    /// by the tangent alone, since their ends match both ways; two rings on
    /// two vertices refuse, and so does an arc along part of a ring that
    /// starts at its vertex. Red if the ends are matched without the way
    /// round (the rings read one sense for both), or without a point inside
    /// both (the two halves tie).
    #[test]
    fn two_arcs_are_one_edge_only_between_the_same_ends_one_way_round() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, seamless_drum};
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness tolerance has a band");
        let read = |body: &Body<f64>, tied: bool| {
            let ([a, b], pairs) = twice_on_the_circle(body, tied);
            super::end_to_end(body, (a, b), &pairs, band)
        };
        let sheets = |spans: [((f64, f64), (f64, f64)); 2]| {
            let mut body = Body::<f64>::new();
            for (u, v) in spans {
                cyl_wall_sheet(&mut body, CylFrame::canonical(1.0), u, v, tol);
            }
            body
        };
        let (above, below) = ((0.0, 1.0), (-1.0, 0.0));
        let end_to_end = |reversed| Ok(super::Lie::EndToEnd(reversed));
        let span = (0.2, 1.4);
        for (what, spans, tied, want) in [
            (
                "one span, alike",
                [(span, above); 2],
                true,
                end_to_end(false),
            ),
            (
                "one span, opposite ways",
                [(span, above), (span, below)],
                true,
                end_to_end(true),
            ),
            (
                "one span, its ends untied",
                [(span, above); 2],
                false,
                Err(UnreadTie::EdgeCurve),
            ),
            (
                "the circle's two halves",
                [((0.0, PI), above), ((PI, TAU), above)],
                true,
                Err(UnreadTie::EdgeMeetingUnread),
            ),
            (
                "one shared end",
                [(span, above), ((0.2, 1.0), above)],
                true,
                Err(UnreadTie::EdgeCurve),
            ),
            (
                "no shared end",
                [(span, above), ((0.8, 2.0), above)],
                true,
                Err(UnreadTie::EdgeCurve),
            ),
        ] {
            assert_eq!(read(&sheets(spans), tied), want, "{what}");
        }
        let drum: Body<f64> = seamless_drum(1.0, 1.0, tol);
        let turned = |axis: geom_core::Vec3<f64>, angle| {
            let map = geom_core::Affine3::rotation_about_axis(Point3::origin(), axis, angle);
            crate::transform_rigid(&drum, &geom_core::test_support::rigid(&map, tol))
                .expect("the drum turns")
        };
        let with = |other: &Body<f64>| {
            let solid = drum.solids().next().expect("the drum's solid").0;
            crate::test_support::grafted_unrefused(
                &drum,
                solid,
                other,
                crate::test_support::Grafted::Reverted,
            )
        };
        let (x, z) = (geom_core::Vec3::unit_x(), geom_core::Vec3::unit_z());
        let senses = [read(&with(&drum), true), read(&with(&turned(x, PI)), true)];
        assert!(
            senses == [end_to_end(false), end_to_end(true)]
                || senses == [end_to_end(true), end_to_end(false)],
            "two rings on one vertex, each way round: {senses:?}"
        );
        assert_eq!(
            read(&with(&turned(z, FRAC_PI_2)), true),
            Err(UnreadTie::EdgeCurve),
            "two rings on two vertices"
        );
        let mut on_ring = drum.clone();
        cyl_wall_sheet(
            &mut on_ring,
            CylFrame::canonical(1.0),
            (0.0, 2.0),
            below,
            tol,
        );
        assert_eq!(
            read(&on_ring, true),
            Err(UnreadTie::EdgeCurve),
            "an arc along part of a ring, from its vertex"
        );
    }
}

#[cfg(test)]
mod overlap_rows {
    #![allow(clippy::expect_used)]

    use super::{
        MeetingTie, RecordUnread, TiePoint, UnreadTie, ValidationError, bounds_face, meeting_of,
        one_overlap,
    };
    use geom_core::{Band, Tol};

    /// **A bound of an overlap is named by one recorded meeting, with the
    /// rim edge crossed there, at the bound.** The unit cube and a part
    /// below its floor whose edge runs in the floor from `(0.3, 0.4, 0)`
    /// across the edge `y = 1` at `(0.42, 1, 0)`. The overlap's far bound
    /// is that crossing:
    ///
    /// - the meeting as the gate reads it: the bound is that meeting;
    /// - moved along the edge past the band: `EdgeFaceAcrossRim`; in it, the
    ///   decision's own finding;
    /// - with a vertex there too, that no record joins to it: `EdgeFace`;
    /// - a meeting with another edge of the floor, put there:
    ///   `EdgeFaceAcrossRim`;
    /// - both, the second at the bound: `EdgeFace`, two names for one place;
    ///   in band of it, the decision's own finding; past the band it is no
    ///   end of the overlap, and the first names the bound.
    ///
    /// The meetings moved and put there are ones the gate's own reading
    /// ([`meeting_of`]) would not give: handed in to show what holds a
    /// recorded point to the bound.
    #[test]
    fn a_bound_is_named_by_one_meeting_with_the_edge_crossed_there() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let (body, corners, _) = crate::record_ties::cube_and_parts(&[
            (
                [0.3, 0.4, 0.0],
                [0.2, 1.0, 0.0],
                [0.2, 0.0, -0.1],
                [0.0, 0.0, -0.3],
            ),
            // A corner at the crossing.
            (
                [0.42, 1.0, 0.0],
                [0.1, 0.3, -0.3],
                [0.0, 0.2, -0.5],
                [-0.1, 0.3, -0.3],
            ),
        ]);
        let floor = crate::record_ties::cube_floor(&body, &corners);
        let start = corners[0];
        let point = |v| {
            let mut all = body.vertex_points();
            all.find(|&(w, _)| w == v)
                .map(|(_, p)| p)
                .expect("a vertex")
        };
        let edge = |on: &dyn Fn(geom_core::Point3<f64>) -> bool| {
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    on(point(s)) && on(point(t))
                })
                .expect("the edge")
        };
        let e = edge(&|p| p.z == 0.0 && (p.y - 0.4 - 5.0 * (p.x - 0.3)).abs() < 1e-9);
        let crossed = edge(&|p| p.z == 0.0 && p.y == 1.0);
        let other = edge(&|p| p.z == 0.0 && p.x == 1.0);
        assert!(bounds_face(&body, crossed, floor) && bounds_face(&body, other, floor));
        let geo = super::super::snapshot(&body);
        let met = meeting_of(&body, &geo, (e, crossed), band).expect("the crossing reads");
        let along = (geom_core::Vec3::new(0.2, 1.0, 0.0)).normalize();
        let moved = |edges, by: f64| MeetingTie {
            edges,
            at: met.at + along * by,
            params: met.params,
            part: crate::rest_facts::MeetingPart::Crossing,
        };
        let eps = tol.eps();
        let read_with = |ends: &[_], met: &[MeetingTie<f64>]| {
            let met: Vec<_> = met.iter().enumerate().collect();
            match one_overlap(&body, &geo, (e, floor), (ends, &met), &[], band) {
                Ok((mut ends, sides)) => {
                    ends.sort();
                    Ok((ends, sides.len()))
                }
                Err(RecordUnread::Kind(kind)) => Err(Some(kind)),
                Err(RecordUnread::Undecided(found)) => {
                    assert!(
                        matches!(found[..], [ValidationError::CensusEscalated { .. }]),
                        "{found:?}"
                    );
                    Err(None)
                }
            }
        };
        let read = |met: &[MeetingTie<f64>]| read_with(&[start], met);
        let named = Ok(([TiePoint::Vertex(start), TiePoint::Meeting(0)], 0));
        assert_eq!(read(&[met]), named, "the meeting at the bound");
        assert_eq!(
            read_with(&[start, corners[1]], &[met]),
            Err(Some(UnreadTie::EdgeFace)),
            "a vertex at the bound too"
        );
        let across = Err(Some(UnreadTie::EdgeFaceAcrossRim));
        for (by, want) in [
            (20.0 * eps, across),
            (-20.0 * eps, across),
            (3.0 * eps, Err(None)),
        ] {
            let got = read(&[moved(met.edges, by)]);
            assert_eq!(got, want, "the meeting {by} along the edge");
        }
        let got = read(&[moved([e, other], 0.0)]);
        assert_eq!(got, across, "a meeting with an edge not crossed there");
        for (by, want) in [
            (0.0, Err(Some(UnreadTie::EdgeFace))),
            (0.5 * eps, Err(Some(UnreadTie::EdgeFace))),
            (3.0 * eps, Err(None)),
            (20.0 * eps, named),
            (-20.0 * eps, named),
        ] {
            for turned in [false, true] {
                let mut both = [met, moved([e, other], by)];
                if turned {
                    both.reverse();
                }
                let want = want.map(|(ends, sides): ([TiePoint; 2], usize)| {
                    let at = TiePoint::Meeting(usize::from(turned));
                    ([ends[0], at], sides)
                });
                assert_eq!(read(&both), want, "a second meeting {by} from the bound");
            }
        }
    }

    /// **A bound of an overlap is named by the one name that lies there.**
    /// The unit cube and three parts below its floor. The first's edge runs
    /// in the floor from `start`, inside it, to the corner `(1, 1, 0)`; the
    /// second has a corner `twin` where `start` is, and the third one 3ε
    /// along the edge, `near`. The names at the bound `start` lies at:
    ///
    /// - `start` and `twin`, joined by a record: one name, in either order;
    /// - the two, not joined: `EdgeFace`, neither chosen;
    /// - `start` and `near`, in band: joined, the end is `start`; not joined,
    ///   the decision's own finding;
    /// - `near` alone: the finding;
    /// - a name elsewhere, first or last: left alone;
    /// - no name there: `EdgeFaceEndUnrecorded`.
    #[test]
    fn a_bound_is_named_by_the_one_name_that_lies_there() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let beside = |x: f64| {
            let (a, b, c) = ([0.1, 0.0, -0.3], [0.0, 0.1, -0.3], [0.0, 0.0, -0.3]);
            ([x, x, 0.0], b, a, c)
        };
        let along = 3.0 * tol.eps() * std::f64::consts::FRAC_1_SQRT_2;
        let (body, corners, _) = crate::record_ties::cube_and_parts(&[
            (
                [0.4, 0.4, 0.0],
                [0.6, 0.6, 0.0],
                [0.2, -0.2, -0.1],
                [0.0, 0.0, -0.3],
            ),
            beside(0.4),
            beside(0.4 + along),
        ]);
        let floor = crate::record_ties::cube_floor(&body, &corners);
        let [start, twin, near] = corners.try_into().expect("a corner of each part");
        let geo = super::super::snapshot(&body);
        let (e, end) = body
            .edges()
            .find_map(|(e, _)| {
                let (s, t) = crate::query::edge_ends(&body, e);
                let far = if s == start { t } else { s };
                let p = geo.vmap[&far];
                ((s == start || t == start) && p.z == 0.0 && p.x == p.y).then_some((e, far))
            })
            .expect("the first part's edge in the floor");
        let elsewhere = body
            .vertex_points()
            .find(|(_, p)| p.x == 1.0 && p.y == 0.0 && p.z == 0.0)
            .map(|(v, _)| v)
            .expect("a corner of the floor");
        let read = |named: &[_], pairs: &[_]| {
            let read = one_overlap(&body, &geo, (e, floor), (named, &[]), pairs, band);
            match read {
                Ok((mut ends, _)) => {
                    ends.sort();
                    Ok(ends)
                }
                Err(RecordUnread::Kind(kind)) => Err(Some(kind)),
                Err(RecordUnread::Undecided(found)) => {
                    assert!(
                        matches!(
                            found[..],
                            [ValidationError::CensusEscalated { cause }]
                                if cause.predicate == Some(super::super::CensusRead::SpanGap.erased())
                        ),
                        "the pick's own decision: {found:?}"
                    );
                    Err(None)
                }
            }
        };
        let ends = |v| {
            let mut ends = [end, v].map(TiePoint::Vertex);
            ends.sort();
            Ok(ends)
        };
        let kind = |k: UnreadTie| Err(Some(k));
        for (named, pairs, want) in [
            (vec![start, end], vec![], ends(start)),
            (vec![elsewhere, start, end], vec![], ends(start)),
            (vec![start, end, elsewhere], vec![], ends(start)),
            (
                vec![elsewhere, end],
                vec![],
                kind(UnreadTie::EdgeFaceEndUnrecorded),
            ),
            (vec![start, twin, end], vec![[twin, start]], ends(start)),
            (vec![twin, start, end], vec![[twin, start]], ends(twin)),
            (vec![start, twin, end], vec![], kind(UnreadTie::EdgeFace)),
            (vec![start, near, end], vec![[near, start]], ends(start)),
            (vec![near, start, end], vec![[near, start]], ends(start)),
            (vec![start, near, end], vec![], Err(None)),
            (vec![near, end], vec![], Err(None)),
        ] {
            assert_eq!(
                read(&named, &pairs),
                want,
                "named {named:?}, joined {pairs:?}"
            );
        }
    }
}

#[cfg(test)]
mod stretch_rows {
    #![allow(clippy::expect_used)]

    use super::{Stretches, lie_beside};
    use geom_core::{Band, Point3, Tol};

    /// **Each way two stretches of an edge lie on it is told apart, in either
    /// order.** A unit cube sheared so that its corners over the edge
    /// `y = z = 0` stand at 1/4, 1/2 and 3/4 along it past the edge's own
    /// ends: eight places, `0` to `7/4` by quarters, one to a vertex. Then
    /// the cube itself, two corners to a place, and one sheared by 3ε, two
    /// places in band.
    #[test]
    fn each_way_two_stretches_lie_is_told_apart() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("a band");
        let read = |shear: [f64; 2], stretches: [[[f64; 3]; 2]; 2], joined: bool| {
            let body: crate::Body<f64> = crate::test_support::mapped_cube(
                move |x, y, z| Point3::new(x + shear[0] * y + shear[1] * z, y, z),
                tol,
            );
            let at = |[x, y, z]: [f64; 3]| {
                let p = Point3::new(x + shear[0] * y + shear[1] * z, y, z);
                body.vertex_points()
                    .find(|(_, q)| q.equals_exactly(p))
                    .map(|(v, _)| v)
                    .expect("a corner")
            };
            let (o, x) = (at([0.0; 3]), at([1.0, 0.0, 0.0]));
            let e = body
                .edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (s, t) = crate::query::edge_ends(&body, e);
                    (s, t) == (o, x) || (s, t) == (x, o)
                })
                .expect("the edge");
            let ends = stretches.map(|s| s.map(at));
            let pairs = if joined {
                vec![[ends[0][1], ends[1][0]]]
            } else {
                Vec::new()
            };
            let ends = ends.map(|s| s.map(crate::rest_facts::TiePoint::Vertex));
            lie_beside(&body, e, ends, (&pairs, &[]), band)
        };
        // The corners at 0, 1/4, 1/2 and 3/4 along the edge.
        let quarter = [0.25, 0.5];
        let [q0, q1, q2, q3] = [
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
        ];
        for (what, stretches, want) in [
            ("apart", [[q0, q1], [q2, q3]], Stretches::Beside),
            (
                "overlapping",
                [[q0, q2], [q1, q3]],
                Stretches::SharingAPiece,
            ),
            ("nested", [[q0, q3], [q1, q2]], Stretches::SharingAPiece),
            ("end to end", [[q0, q1], [q1, q3]], Stretches::Beside),
            ("of no length", [[q0, q3], [q1, q1]], Stretches::NoLength),
        ] {
            let [a, b] = stretches;
            for turned in [[a, b], [b, a], [[a[1], a[0]], b], [b, [a[1], a[0]]]] {
                let got = read(quarter, turned, false);
                assert!(matches!(got, Ok(w) if w == want), "{what}: {got:?}");
            }
        }
        // On the cube, `(0, 1, 0)` stands where `(0, 0, 0)` does.
        let (o, over, x) = ([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        let got = read([0.0; 2], [[o, over], [o, x]], false);
        assert!(matches!(got, Ok(Stretches::NoLength)), "one place: {got:?}");
        // At 1 on the edge, `(1, 0, 0)` and, sheared by one, `(0, 1, 0)`.
        let meet = [[o, x], [over, [1.0, 1.0, 0.0]]];
        let got = read([1.0, 0.0], meet, false);
        assert!(matches!(got, Ok(Stretches::EndsNotJoined)), "{got:?}");
        let got = read([1.0, 0.0], meet, true);
        assert!(matches!(got, Ok(Stretches::Beside)), "joined: {got:?}");
        let got = read([1.0 + 3.0 * tol.eps(), 0.0], meet, false);
        assert!(got.is_err(), "a gap in band: {got:?}");
    }
}

#[cfg(test)]
mod name_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Named, named_at};
    use crate::census::{CensusRead, gap_is_zero_as};
    use crate::rest_facts::TiePoint;
    use geom_core::{Band, Margin, Point3, Tol, Vec3};

    /// **An end has one name or none** ([`named_at`]): of the points named
    /// on a line, one at its end is the end's; two there that nothing joins
    /// are no one name, in either order; two vertices there that a record
    /// joins are one; one in band leaves the end undecided, unless it is
    /// joined to the one that is there; and with none near there is none. Red
    /// where the first found is taken, or a name in band is passed over.
    #[test]
    fn an_ends_name_is_the_only_one_there() {
        let tol = Tol::witness();
        let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
        let body: crate::Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let mut vertices = body.vertices().map(|(v, _)| v);
        let (v, w) = (vertices.next().unwrap(), vertices.next().unwrap());
        let (m, n) = (TiePoint::Meeting(0), TiePoint::Meeting(1));
        let (x, y) = (TiePoint::Vertex(v), TiePoint::Vertex(w));
        let read = |names: &[(TiePoint, f64)], pairs: &[[crate::VertexKey; 2]]| {
            let named: Vec<_> = (names.iter())
                .map(|&(name, off)| (name, Point3::origin() + Vec3::unit_x() * (off * eps)))
                .collect();
            let end = named_at(&body, pairs, &named, |p, cause| {
                let gap = Margin::norm3(p - Point3::origin());
                gap_is_zero_as(CensusRead::TouchLineEnd, gap, band, cause)
            });
            match end {
                Ok(Named::One(name)) => format!("{name:?}"),
                Ok(Named::NotOne) => "not one".to_owned(),
                Ok(Named::Nothing) => "nothing".to_owned(),
                Err(cause) => format!("undecided, {}", cause.len()),
            }
        };
        let of = |name: TiePoint| format!("{name:?}");
        assert_eq!(read(&[(m, 0.3), (n, 1e6)], &[]), of(m));
        assert_eq!(read(&[(m, 0.3), (n, 0.5)], &[]), "not one");
        assert_eq!(read(&[(n, 0.5), (m, 0.3)], &[]), "not one");
        assert_eq!(read(&[(x, 0.3), (y, 0.5)], &[]), "not one");
        assert_eq!(read(&[(x, 0.3), (y, 0.5)], &[[w, v]]), of(x));
        assert_eq!(read(&[(m, 0.3), (n, 4.0)], &[]), "undecided, 1");
        assert_eq!(read(&[(x, 0.3), (y, 4.0)], &[[v, w]]), of(x));
        assert_eq!(read(&[(m, 4.0)], &[]), "undecided, 1");
        assert_eq!(read(&[(m, 1e6)], &[]), "nothing");
    }
}
