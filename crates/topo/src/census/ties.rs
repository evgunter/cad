//! **Tier 3′'s facts on a solid's ties** (`[topology.tiers]`, the
//! finished body): each confirmed record between two cells of one solid,
//! read where it lies, kept for the injectivity question to read as it
//! reads a shared vertex or edge, and the sides at every tied point. A
//! kind the question has no reading for refuses, naming it.

use geom_core::Band;

use super::{edge_geo, edge_is_line};
use crate::body::Body;
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::boolean::{ContactKind, ContactRecords};
use crate::entity::{EdgeKey, VertexKey};
use crate::rest_facts::{MeetingTie, RecordTies, SlitTie, SpanTie};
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
///   point whose sides cross or do not read refuses there.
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
/// - **A vertex** a record ties to a point inside a planar face is one
///   shared vertex with that point: the question reads the face punctured
///   there (`clearance::PointTies::punctures`), and the census reads the
///   solid's whole link at the point, the face's disc with the vertex's
///   cone, for one material. A curved face refuses
///   ([`UnreadTie::VertexCurvedFace`]).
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
///   point inside both ([`UnreadTie::EdgeMeetingUnread`]), edges that are
///   the question cannot cut ([`UnreadTie::EdgePointOffPlanes`]),
///   and an edge another tie already reads as pieces
///   ([`UnreadTie::EdgeMeetingOnTiedEdge`]).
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
    // Each pair of edges a record ties: a slit's edge crossing a rim edge.
    let crossing: Vec<[EdgeKey; 2]> = own
        .iter()
        .filter_map(|(_, row)| match row.record.kind() {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            ContactKind::EdgeEdge(a, b) => Some([a, b]),
            _ => None,
        })
        .collect();
    let mut links: Vec<Link> = Vec::new();
    let mut spans = Vec::new();
    let mut slits = Vec::new();
    // The snapshot a slit's cells and sides are read on, taken at the
    // first edge-face record.
    let geo = std::cell::OnceCell::new();
    let mut on_edges = Vec::new();
    let mut meetings = Vec::new();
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
                    if planar(body, f) {
                        out.ties.on_faces.push((v, f));
                        pointwise.push(row.clone());
                        None
                    } else {
                        unread(UnreadTie::VertexCurvedFace)
                    }
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::EdgeFace(e, f) => {
                    let read = slit_ends(body, (e, f), &pairs, &resting, &on_faces_of, &crossing)
                        .and_then(|ends| {
                            let geo = geo.get_or_init(|| super::snapshot(body));
                            Ok((ends, one_overlap(body, geo, (e, f), band)?))
                        });
                    match read {
                        Ok((ends, sides)) => {
                            slits.push((
                                solid,
                                record.cells(),
                                SlitTie {
                                    edge: e,
                                    face: f,
                                    ends,
                                },
                                sides,
                            ));
                            None
                        }
                        Err(kind) => unread(kind),
                    }
                }
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                ContactKind::FaceFace(..) => unread(UnreadTie::FaceFace),
            }
        };
        out.unread.extend(refused);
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
    for (solid, cells, span) in spans {
        if span.edges.iter().any(|&e| whole(e)) {
            out.unread
                .push((solid, cells, UnreadTie::EdgeSpanOnTiedEdge));
        } else {
            out.ties.spans.push(span);
        }
    }
    // A slit is read on an edge no other tie reads as pieces of a class:
    // one tie reading per piece.
    let spanned = |e: EdgeKey| out.ties.spans.iter().any(|s| s.edges.contains(&e));
    let mut slit_sides = Vec::new();
    for (solid, cells, slit, sides) in slits {
        if whole(slit.edge) || spanned(slit.edge) {
            out.unread
                .push((solid, cells, UnreadTie::EdgeFaceOnTiedEdge));
        } else {
            out.ties.slits.push(slit);
            slit_sides.extend(sides);
        }
    }
    for (solid, cells, v, e) in on_edges {
        if out.ties.edges.iter().flatten().any(|&(t, _)| t == e) {
            out.unread.push((solid, cells, UnreadTie::VertexTiedEdge));
        } else {
            out.ties.on_edges.push((v, e));
        }
    }
    // A meeting is cut on an edge read whole, as a vertex resting inside
    // it is: an edge tied end to end, along a span or as a slit is not.
    let pieced: Vec<bool> = meetings
        .iter()
        .map(|(_, _, m)| {
            m.edges.iter().any(|&e| {
                out.ties.edges.iter().flatten().any(|&(t, _)| t == e)
                    || out.ties.spans.iter().any(|s| s.edges.contains(&e))
                    || out.ties.slits.iter().any(|s| s.edge == e)
            })
        })
        .collect();
    let mut meeting_sides = Vec::new();
    for ((solid, cells, meeting), pieced) in meetings.into_iter().zip(pieced) {
        if pieced {
            out.unread
                .push((solid, cells, UnreadTie::EdgeMeetingOnTiedEdge));
        } else {
            meeting_sides.extend(super::edge_meeting_sides(
                body,
                geo.get_or_init(|| super::snapshot(body)),
                solid,
                meeting.edges,
                meeting.at,
                band,
            ));
            out.ties.meetings.push(meeting);
        }
    }
    // The sides at every tied point are read, held or not: where a
    // record is held, it refuses `Held` above and the reading takes none
    // of the records, so the point keys are still read.
    out.sides = tied_point_sides(body, &pointwise.into_iter().collect(), band);
    out.sides.extend(slit_sides);
    out.sides.extend(meeting_sides);
    out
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
///   ([`crosses_at_first_order`]).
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
    if crosses_at_first_order(body, read.edges, met.params, band) != Some(true) {
        return Err(UnreadTie::EdgeMeetingTangent);
    }
    Ok(MeetingTie {
        edges: read.edges,
        at: met.point,
        params: met.params,
    })
}

/// **Whether two edges meeting at a point cross there at first order**
/// ([`meeting_of`]): the sine of their tangents' angle at their
/// parameters, levered by the shorter edge's extent, is decided against
/// the band (`pm_census_ee_meeting_transversal`). `Some(true)` where it
/// clears the band, `Some(false)` where it is zero (tangent), `None`
/// where it escalates or a tangent does not read.
///
/// Two lines that meet at one point are read apart by the census's
/// reading already (`pm_census_ee_parallel`), so the pair reads `true`
/// without a second decision. A curved edge can meet another tangent
/// to it, the two faces then parting only to second order, which the
/// question's shared-vertex departure does not read.
fn crosses_at_first_order<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edges: [EdgeKey; 2],
    params: [T; 2],
    band: Band,
) -> Option<bool> {
    let read = |e: EdgeKey, t: T| {
        let curve = body.edge(e)?.certified()?;
        let line = curve.carrier().as_line().is_some();
        let (dir, _) = curve.carrier().deriv(t).checked_direction().ok()?;
        let (t0, t1) = curve.params();
        Some((
            line,
            dir,
            geom_brep::edge_extent_inf(curve.carrier(), t0, t1),
        ))
    };
    let (la, da, xa) = read(edges[0], params[0])?;
    let (lb, db, xb) = read(edges[1], params[1])?;
    if la && lb {
        return Some(true);
    }
    let mut escalated = Vec::new();
    super::gap_is_zero_as(
        "pm_census_ee_meeting_transversal",
        geom_core::Margin::levered(da.cross(db).norm(), xa.min(xb)),
        band,
        &mut escalated,
    )
    .map(|zero| !zero)
}

/// **The one cell of line edge `e` in planar face `f`'s interior, and the
/// sides along it** (`[topology.tiers]`: tier 3′ reads the sides of every
/// record it confirms): the cells of the edge in the face's interior
/// ([`super::ef_overlap_cells`]), and the edge against its face at the
/// one cell's middle, as the census's discovery direction reads an edge
/// lying in a face of its own solid ([`super::edge_in_own_face`]). A
/// crossing or unread verdict there is the census's own finding.
///
/// A slit is one overlap: an edge that leaves the face and enters it
/// again (across a notch of its rim, say) lies in it over two cells, and
/// two named ends do not say which of the rim's crossings bound which.
///
/// # Errors
///
/// - [`UnreadTie::EdgeFaceOffPlanes`] where the snapshot holds `e` as no
///   line or `f` as no plane;
/// - [`UnreadTie::EdgeFace`] where the cells are not exactly one, or a
///   cut between them does not read.
fn one_overlap<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &super::Geo<T>,
    (e, f): (EdgeKey, crate::FaceKey),
    band: Band,
) -> Result<Vec<ValidationError>, UnreadTie> {
    let (Some(line), Some(plane)) = (super::line_edge(geo, e), super::planar_face(geo, f)) else {
        return Err(UnreadTie::EdgeFaceOffPlanes);
    };
    let mut undecided = Vec::new();
    let cells = super::ef_overlap_cells(body, line, plane, geo, band, &mut undecided);
    match cells[..] {
        [ref cell] if undecided.is_empty() => {
            Ok(super::edge_in_own_face(body, geo, line, f, cell.mid, band)
                .into_iter()
                .collect())
        }
        _ => Err(UnreadTie::EdgeFace),
    }
}

/// **The sides at every tied point of `body`** (`[topology.tiers]`: tier
/// 3′ reads the sides at every tie, point keys included): each point
/// where two vertices of one solid share a point key, or a record of
/// `records` ties a vertex to another or to an edge, read over the
/// solid's whole link there for one material
/// ([`super::sweep_self_touch_points`]). Nothing is read, and no snapshot
/// is taken, where no point is tied.
fn tied_point_sides<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: &ContactRecords,
    band: Band,
) -> Vec<ValidationError> {
    let mut on_key: std::collections::BTreeMap<_, usize> = std::collections::BTreeMap::new();
    for (v, vertex) in body.vertices() {
        if let Some(s) = super::census_entity_solid(body, crate::entity::EntityId::Vertex(v)) {
            *on_key.entry((s, vertex.point)).or_default() += 1;
        }
    }
    if records.is_empty() && on_key.values().all(|&n| n < 2) {
        return Vec::new();
    }
    let geo = super::snapshot(body);
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let declared = super::Declared::index(&geo, records);
    let mut errors = Vec::new();
    super::sweep_self_touch_points(body, &geo, &declared, band, &mut errors);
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
    if planar(body, f) {
        return true;
    }
    let cylinder = body
        .face(f)
        .is_some_and(|f| matches!(f.surface(), Ok(geom::Surface::Cylinder { .. })));
    cylinder
        && body
            .get_half_edge(he)
            .and_then(|h| crate::pcurves::Lift::read(body, h.parent_loop).ok())
            .is_some_and(|rows| {
                rows.rows()
                    .iter()
                    .any(|r| r.half_edge == he && r.coordinate_line().is_some())
            })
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

/// **Whether `f` lies on a plane**: the face the question punctures at a
/// vertex resting inside it, and each face of an edge it cuts. The one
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

/// **The two vertices that end the part of line edge `e` lying in planar
/// face `f`'s interior**, each named by a record or a key, never by where
/// it lies: an end of `e` that a confirmed vertex–face record ties inside
/// `f` (`on_faces`), a vertex of `f`'s boundary that a confirmed
/// vertex–edge record ties inside `e` (`resting`), or an end of `e` that is
/// one point with a vertex of `f`'s boundary (`one_point`). The edge–face
/// record states that `e` meets `f`'s interior; it names neither end.
///
/// One overlap reads: records naming more than two ends refuse here, and
/// an edge lying in the face over more than one cell refuses where its
/// cells are counted ([`one_overlap`]).
///
/// # Errors
///
/// - [`UnreadTie::EdgeFaceOffPlanes`] where `e` is no line between planar
///   faces or `f` is not planar;
/// - [`UnreadTie::EdgeFaceAcrossRim`] where fewer than two ends are named
///   and a record ties `e` to an edge of `f`'s boundary: the overlap ends
///   where `e` crosses that edge, a point inside both no cell names;
/// - [`UnreadTie::EdgeFaceEndUnrecorded`] where fewer than two ends are
///   named otherwise;
/// - [`UnreadTie::EdgeFace`] where more than two are.
fn slit_ends<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (e, f): (EdgeKey, crate::FaceKey),
    pairs: &[[VertexKey; 2]],
    resting: &[(VertexKey, EdgeKey)],
    on_faces: &[(VertexKey, crate::FaceKey)],
    crossing: &[[EdgeKey; 2]],
) -> Result<[VertexKey; 2], UnreadTie> {
    if !line_between_planes(body, e) || !planar(body, f) {
        return Err(UnreadTie::EdgeFaceOffPlanes);
    }
    let rim: Vec<VertexKey> = body
        .face(f)
        .map(|face| face.boundary().map(|m| m.vertex()).collect())
        .unwrap_or_default();
    let mut named: Vec<VertexKey> = Vec::new();
    for v in <[VertexKey; 2]>::from(crate::query::edge_ends(body, e)) {
        if on_faces.contains(&(v, f)) || rim.iter().any(|&w| one_point(body, pairs, v, w)) {
            named.push(v);
        }
    }
    for &w in &rim {
        if resting.contains(&(w, e)) && !named.contains(&w) {
            named.push(w);
        }
    }
    match named[..] {
        [x, y] => Ok([x, y]),
        [_, _, _, ..] => Err(UnreadTie::EdgeFace),
        _ if crossing.iter().any(|&[a, b]| {
            (a == e && bounds_face(body, b, f)) || (b == e && bounds_face(body, a, f))
        }) =>
        {
            Err(UnreadTie::EdgeFaceAcrossRim)
        }
        _ => Err(UnreadTie::EdgeFaceEndUnrecorded),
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
    let tangent = |e: EdgeKey, t: T| {
        let curve = body.edge(e)?.certified()?;
        let (dir, _) = curve.carrier().deriv(t).checked_direction().ok()?;
        let (t0, t1) = curve.params();
        Some((dir, geom_brep::edge_extent_inf(curve.carrier(), t0, t1)))
    };
    let (Some((da, ea)), Some((db, eb))) = (tangent(a, ta), tangent(b, tb)) else {
        return Err(UnreadTie::EdgeCurve);
    };
    let reversed = match crate::validate::decide(
        "tied_arcs_sense",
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
    /// along it refuse `EdgeCurve`; an edge on a face with no end named
    /// refuses `EdgeFaceEndUnrecorded`, one crossing its rim
    /// `EdgeFaceAcrossRim`, and one with three ends named `EdgeFace`; and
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
            (
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Cell::Edge(ox),
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Cell::Face(far),
                Some(UnreadTie::EdgeFaceEndUnrecorded),
                (0, 0, 0),
            ),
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
            super::slit_ends(&sheet, (r0, wall), &[], &[], &[], &[]),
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
        // The cube's edge `ox` against the face `far` off `o`: its end `x`
        // is a corner of `far` or not, so one end is named at most; a
        // record of `ox` crossing an edge of `far` ends the overlap there,
        // and records naming a third end contradict each other.
        let rim: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| super::bounds_face(&body, e, far))
            .collect();
        assert_eq!(
            super::slit_ends(&body, (ox, far), &[], &[], &[], &[[ox, rim[0]]]),
            Err(UnreadTie::EdgeFaceAcrossRim),
            "an edge across the face's rim"
        );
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
            super::slit_ends(
                &body,
                (ox, far),
                &[],
                &[(other, ox)],
                &[(o, far), (x, far)],
                &[]
            ),
            Err(UnreadTie::EdgeFace),
            "three ends named"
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
            Some(UnreadTie::FaceFace),
            "two faces: {read:?}"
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
        // The body's two edges on the circle at height 0, and every two of
        // its vertices at one point.
        let read = |body: &Body<f64>, tied: bool| {
            let point = |v| {
                body.vertex_points()
                    .find(|&(w, _)| w == v)
                    .map(|(_, p)| p)
                    .expect("a vertex")
            };
            let low: Vec<_> = body
                .edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    !super::edge_is_line(body, e)
                        && <[_; 2]>::from(crate::query::edge_ends(body, e))
                            .iter()
                            .all(|&v| point(v).z.abs() < 1e-12)
                })
                .collect();
            let [a, b] = low[..] else {
                panic!("two edges on the circle: {low:?}");
            };
            let at: Vec<_> = body.vertex_points().collect();
            let mut pairs = Vec::new();
            for (i, &(v, p)) in at.iter().enumerate() {
                for &(w, q) in &at[i + 1..] {
                    if tied && p.distance(q) < 1e-12 {
                        pairs.push([v, w]);
                    }
                }
            }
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
            crate::test_support::grafted_reverted_unrefused(&drum, solid, other)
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
