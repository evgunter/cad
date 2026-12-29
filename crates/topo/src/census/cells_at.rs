//! **What a solid holds at a point: every cell of it there, and each face as
//! it holds the point.** The one home of both: which cells hold a point is read
//! by where they lie ([`solid_cells_at`], [`every_cell_at`]), or handed over by a
//! vertex's keys and ties ([`super::gather`]), and [`holds_of`] turns either
//! into the holds that a link is built from ([`super::Germ::of_holds`]).

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Indeterminate, Margin, Point3, Real, Sign, SizedPass, k_stats};

use super::curved::EdgeUnread;
use super::{
    CensusRead, CurvedUnread, Faces, Geo, Germ, Held, TouchSides, TouchUnread, TouchVerdict,
    census_entity_solid, edge_geo, edge_is_line, face_reach, gap_zero_reading, rest,
    vertex_on_edge_reading,
};
use crate::body::Body;
use crate::cell::Cell;
use crate::contain::{
    ContainError, ContainRead, CurvedPlacement, FaceContainment, placement_region_first,
};
use crate::entity::{EdgeKey, EntityId, FaceKey};

/// Each face at a point, with every way it holds it.
pub(super) type Holds = BTreeMap<FaceKey, Vec<Held>>;

/// **How the faces of `cells` hold the point that every one of them holds**: a
/// vertex by a corner of each face about it, an edge inside each of its two
/// faces' boundaries, and a face inside it. Every hold once, in the order met.
/// An edge with an end among the vertices is not to be named: that corner
/// holds the point for it.
///
/// # Errors
///
/// [`TouchUnread::Corrupt`] where a cell does not resolve.
pub(super) fn holds_of<T: Real>(
    body: &Body<T>,
    geo: &Geo<T>,
    cells: &[Cell],
) -> Result<Holds, TouchUnread> {
    let mut holds = Holds::new();
    let mut hold = |f: FaceKey, h: Held| {
        let all = holds.entry(f).or_default();
        if !all.contains(&h) {
            all.push(h);
        }
    };
    for &cell in cells {
        match cell {
            Cell::Vertex(v) => {
                for &f in geo.vertex_faces.get(&v).ok_or(TouchUnread::Corrupt)? {
                    hold(f, Held::Corner(v));
                }
            }
            Cell::Edge(e) => {
                let edge = body.get_edge(e).ok_or(TouchUnread::Corrupt)?;
                for he in [edge.he_plus, edge.he_minus] {
                    let f = body.face_of_half_edge(he).ok_or(TouchUnread::Corrupt)?;
                    hold(f, Held::Edge(e));
                }
            }
            Cell::Face(f) => hold(f, Held::Inside),
        }
    }
    Ok(holds)
}

/// **The edges and vertices of `solid` that `q` lies on**, an edge by its
/// interior, and by a vertex alone where one of its ends holds `q`. Of a face,
/// [`crate::contain::face_cells_at`], which says why there are two.
///
/// An edge lies in both its faces, and a vertex in every face about it, so one
/// that a face shown clear of `q` holds is clear of it too, and is not asked:
/// an edge far off that no lane reads leaves nothing open.
///
/// # Errors
///
/// A cell read in band ([`TouchUnread::InBand`]), since it may hold the point,
/// one whose reading does not reach it, or a body that does not resolve.
pub(super) fn solid_cells_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    solid: crate::SolidKey,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<Cell>, TouchUnread> {
    use TouchUnread::Corrupt;
    let near = faces_near(body, solid, q, band)?;
    let mut edges = BTreeSet::new();
    for &f in &near {
        let face = body.face(f).ok_or(Corrupt)?;
        edges.extend(face.edges().iter().map(|g| g.edge));
    }
    edges.retain(|&e| crate::edge_faces(body, e).iter().all(|f| near.contains(f)));
    let mut vertices = BTreeSet::new();
    for &e in &edges {
        let (a, b) = body.edge_vertices(e).ok_or(Corrupt)?;
        vertices.extend([a, b]);
    }
    let mut undecided: Vec<Indeterminate> = Vec::new();
    let mut on = BTreeSet::new();
    for &v in &vertices {
        let gap = Margin::norm3(crate::link::position(body, v).map_err(|_| Corrupt)? - q);
        if gap_zero_reading(CensusRead::VertexVertex, gap, band, &mut undecided)
            .ok_or(TouchUnread::InBand)?
            .is_some()
        {
            on.insert(v);
        }
    }
    let mut cells: Vec<Cell> = on.iter().copied().map(Cell::Vertex).collect();
    for e in edges {
        let (a, b) = body.edge_vertices(e).ok_or(Corrupt)?;
        if on.contains(&a) || on.contains(&b) {
            continue; // at its end, that vertex's
        }
        let line = edge_is_line(body, e).then(|| edge_geo(body, e)).flatten();
        // question-mark: not-a-search — every cell at the point is needed, and one not read may be there.
        let read =
            vertex_on_edge_reading(body, line.as_ref(), e, q, band).map_err(|why| match why {
                EdgeUnread::Undecided(_) => TouchUnread::InBand,
                EdgeUnread::Refused(..) => TouchUnread::Curved(CurvedUnread::Unreadable),
            })?;
        if read.is_some() {
            cells.push(Cell::Edge(e));
        }
    }
    Ok(cells)
}

/// **Every cell of `solid` that holds `q`**: its edges and vertices there
/// ([`solid_cells_at`]), and each face that holds it inside, which bounds the
/// solid's material there as they do.
///
/// # Errors
///
/// As [`solid_cells_at`]: a cell in band, or not read, is never left out.
pub(super) fn every_cell_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    solid: crate::SolidKey,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<Cell>, TouchUnread> {
    let mut cells = solid_cells_at(body, solid, q, band)?;
    let bounded: BTreeSet<FaceKey> = cells
        .iter()
        .flat_map(|&cell| faces_of(body, cell))
        .collect();
    for f in faces_near(body, solid, q, band)?
        .difference(&bounded)
        .copied()
    {
        // question-mark: not-a-search — every cell at the point is needed, and one not read may be there.
        let at = placement_region_first(body, f, q, band).map_err(|why| match why {
            ContainError::Escalated { .. } => TouchUnread::InBand,
            _ => TouchUnread::Curved(CurvedUnread::Unreadable),
        })?;
        match at {
            CurvedPlacement::OffCarrier | CurvedPlacement::Trim(Some(FaceContainment::Out)) => {}
            CurvedPlacement::Trim(Some(FaceContainment::In)) => cells.push(Cell::Face(f)),
            // On a boundary that no cell read above is of: two readings of one
            // place that disagree within the band.
            CurvedPlacement::Trim(Some(
                FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_),
            )) => return Err(TouchUnread::InBand),
            CurvedPlacement::Trim(None) => {
                return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
            }
        }
    }
    Ok(cells)
}

/// The faces about `cell`: a face's own is itself.
pub(super) fn faces_of<T: Real>(body: &Body<T>, cell: Cell) -> Vec<FaceKey> {
    match cell {
        Cell::Vertex(v) => body.faces_of_vertex_linked(v).into_iter().collect(),
        Cell::Edge(e) => crate::edge_faces(body, e).to_vec(),
        Cell::Face(f) => vec![f],
    }
}

/// The faces of `solid` not shown clear of `q` ([`clear_of_face`]).
fn faces_near<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    solid: crate::SolidKey,
    q: Point3<T>,
    band: Band,
) -> Result<BTreeSet<FaceKey>, TouchUnread> {
    let mut near: BTreeSet<FaceKey> = body
        .faces_of_solid(solid)
        .ok_or(TouchUnread::Corrupt)?
        .into_iter()
        .collect();
    near.retain(|&f| !clear_of_face(body, f, q, band));
    Ok(near)
}

/// **Whether `q` is shown off face `f` with no walk of its boundary**: off a
/// plane, or outside a curved face's box. Not shown says nothing.
fn clear_of_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    q: Point3<T>,
    band: Band,
) -> bool {
    let (name, off, by) = match body.face(f).map(|face| face.surface()) {
        Some(Ok(&geom::Surface::Plane { frame, .. })) => (
            ContainRead::PlaneCarrier,
            Margin::of(geom::plane_offset(frame.origin(), frame.axis(), q)),
            SizedPass::NonZero,
        ),
        _ => {
            let Some((lo, hi)) = face_reach(body, f, band) else {
                return false;
            };
            let past = [
                lo.x - q.x,
                q.x - hi.x,
                lo.y - q.y,
                q.y - hi.y,
                lo.z - q.z,
                q.z - hi.z,
            ];
            let Some(past) = past.into_iter().reduce(T::max) else {
                return false;
            };
            (
                ContainRead::CurvedCarrier,
                Margin::of(past),
                SizedPass::Positive,
            )
        }
    };
    k_stats::one_sided(
        name,
        off,
        band,
        "a proof: a point off the face's plane or its box is off the face, which is what the \
         placement says of it",
    )
    .prunes(by)
    .is_some_and(|sign| sign != Sign::Zero)
}

/// **Two solids where an edge of each crosses the other at `q`, inside both,
/// read from every cell of each there** ([`every_cell_at`], [`rest::meet`]).
/// `read` is what the two edges say. It stands where it is a rest, or a touch
/// that no reading of a curved wall reaches, and where neither solid has another
/// cell there.
///
/// Each edge's wedge holds its solid's material along the edge, but a solid can
/// touch itself at the point, and the wedge then holds the empty side of the
/// solid's other cells. So a crossing of the two wedges is not yet one of the
/// solids.
///
/// - **A rest** is over the solids' whole links: every face that holds the point
///   takes part, so no material there is left out, and none is counted that a
///   wall of the solid's own cuts off.
/// - **A crossing** is of the same links.
/// - **A cell in band of the point** may be there, so the touch is unread.
/// - **Another cell that no planar reading reaches**, a curved wall or an edge
///   whose lane does not read, leaves `read` as it was. A curved cause would be
///   held on the touch's record, and a crossing passed with it.
pub(super) fn from_every_cell<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    edges: (EdgeKey, EdgeKey),
    q: Point3<T>,
    read: TouchSides,
    band: Band,
) -> TouchSides {
    match read {
        TouchSides::Rest(_) => return read,
        TouchSides::Unread(why) if why.curved_unread() => return read,
        TouchSides::Crossing | TouchSides::Unread(_) => {}
    }
    match whole_links(body, geo, edges, q, band) {
        Ok(None) => read,
        Ok(Some(TouchVerdict::Unread(why))) | Err(why) if why.curved_unread() => read,
        Ok(Some(whole)) => whole.into(),
        Err(why) => TouchSides::Unread(why),
    }
}

/// What the whole links at `q` of the two solids of the edges `a` and `b` say;
/// `None` where neither has a cell there but its edge.
fn whole_links<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    (a, b): (EdgeKey, EdgeKey),
    q: Point3<T>,
    band: Band,
) -> Result<Option<TouchVerdict>, TouchUnread> {
    let cells = |e: EdgeKey| {
        let solid = census_entity_solid(body, EntityId::Edge(e)).ok_or(TouchUnread::Corrupt)?;
        let cells = every_cell_at(body, solid, q, band)?;
        // The crossing puts `q` inside its edge: another reading of the place
        // that says less is within the band of it.
        if cells.contains(&Cell::Edge(e)) {
            Ok(cells)
        } else {
            Err(TouchUnread::InBand)
        }
    };
    let (a, b) = (cells(a)?, cells(b)?);
    if a.len() == 1 && b.len() == 1 {
        return Ok(None);
    }
    let (a, b) = (holds_of(body, geo, &a)?, holds_of(body, geo, &b)?);
    Ok(Some(Faces::in_turn(|faces| {
        let germ = |holds| Germ::of_holds(body, geo, holds, (q, faces), band);
        match (germ(&a), germ(&b)) {
            (Ok(a), Ok(b)) => rest::meet(&a, &b, band),
            (Err(why), _) | (_, Err(why)) => why.into(),
        }
    })))
}

/// Whether two crossed edges of two solids are read as a rest, for
/// [`crate::test_support`]: `None` where the reading is not decided.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn crossed_edges_rest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> Option<bool> {
    let geo = super::snapshot(body);
    let site = super::TouchSite::EdgeCross(a, b);
    match site.verdict_at(body, &geo, &super::Ties::default(), band).0 {
        TouchSides::Rest(_) => Some(true),
        TouchSides::Crossing => Some(false),
        TouchSides::Unread(_) => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::*;
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    use geom_core::Tol;

    /// **Every cell at a point is named, and one in band of it is never left
    /// out**, on a slab over `z = 0` with a trench whose keel runs in its floor
    /// (`y = 2`). The keel's place holds the keel and the floor's inside. Red
    /// where the floor is not asked, where a cell in band is taken as off, and
    /// where a place far off is.
    #[test]
    fn a_keel_in_a_floor_is_two_cells_and_none_in_band_is_dropped() {
        let ring = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 1.0),
            (2.3, 1.0),
            (2.0, 0.0),
            (1.7, 1.0),
            (0.0, 1.0),
        ];
        let mut body = Body::<f64>::new();
        let at = |y, z, x| Point3::new(x, y, z);
        let tol = Tol::witness();
        prism_ops(
            &mut body,
            &ring,
            (0.0, 4.0),
            at,
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        let band = Band::linear(tol).unwrap();
        let solid = body.solids().next().unwrap().0;
        let cells = |z: f64| every_cell_at(&body, solid, at(2.0, z, 1.0), band);
        for z in [0.0, 0.5 * band.zero()] {
            let found = cells(z).unwrap();
            assert!(
                matches!(found[..], [Cell::Edge(_), Cell::Face(_)]),
                "{z}: {found:?}"
            );
        }
        for z in [-3.0, 3.0] {
            assert_eq!(cells(z * band.zero()), Err(TouchUnread::InBand), "{z}");
        }
        assert_eq!(cells(0.5), Ok(vec![]));
    }
}
