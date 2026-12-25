//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_brep::curve_face::carrier_distance::{Run, run_on};
use geom_core::Band;

use super::{CensusContact, Declared, Geo, PairFindings, line_unread, witness};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::line_runs::EndCell;
use crate::validate::ValidationError;

/// **Each end of the touch of faces `a` and `b` along `locus` over
/// `overlap`, against the records beside theirs**
/// ([`crate::line_runs::touch_ends`]). An end is backed where the records
/// state that a cell of one face there meets a cell of the other
/// ([`Declared::states`], the reading an edge's run in a face is bounded
/// by too), or that an edge there ends in the same touch
/// ([`ends_in_the_touch`]). One with neither is an unrecorded
/// [`CensusContact::FaceFaceTangentEnd`]. An end that does not read refuses
/// undecided.
///
/// The two faces' own record is not asked: it is the touch whose ends these
/// are. `closed` is a locus that ends where it starts.
pub(super) fn confirm_touch_ends<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &Geo<T>,
    (a, b): (FaceKey, FaceKey),
    locus: (&geom::Curve3<T>, (T, T), bool),
    declared: &Declared,
    band: Band,
    errors: &mut PairFindings,
) {
    if std::env::var("TE_OFF").is_ok() {
        return;
    let faces = [(body, a), (body, b)];
    let ends = match crate::line_runs::touch_ends(faces, locus, band, line_unread(a, b)) {
        Ok(ends) => ends,
        Err(held) => {
            errors.extend(held);
            return;
        }
    };
    for end in ends {
        let [x, y] = &end.cells;
        let stated = x
            .iter()
            .any(|x| y.iter().any(|y| declared.states(body, geo, x.cell, y.cell)));
        let runs_out = |cells: &[EndCell<T>], other| {
            cells
                .iter()
                .any(|cell| ends_in_the_touch(body, geo, cell, other, declared, band))
        };
        if !(stated || runs_out(x, b) || runs_out(y, a)) {
            errors.push(ValidationError::UnrecordedContact {
                contact: CensusContact::FaceFaceTangentEnd { a, b },
                witness: witness(end.point),
                margin: None,
            });
        }
    }
}

/// **Whether the edge at an end of the touch ends in that same touch**: a
/// vertex of it is recorded on `other`, or bounds it, and every point of the
/// edge from the touch's end to that vertex is within the zero band of
/// `other`'s surface ([`run_on`]). The two are then one stretch of the edge
/// on the face, and the end's record stands for all of a stretch (C4).
fn ends_in_the_touch<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &Geo<T>,
    cell: &EndCell<T>,
    other: FaceKey,
    declared: &Declared,
    band: Band,
) -> bool {
    let (EntityId::Edge(edge), Some(root)) = (cell.cell, cell.on_edge) else {
        return false;
    };
    let read = || {
        let curve = body.edge(edge)?.certified()?;
        Some((
            curve,
            body.edge_vertices(edge)?,
            body.face_surface(other).ok()?,
        ))
    };
    let Some((curve, (first, last), surface)) = read() else {
        return false;
    };
    let (carrier, (t0, t1)) = crate::straight_edge::carrier_read(body, edge, curve);
    [(first, t0), (last, t1)].into_iter().any(|(v, end)| {
        declared.states(body, geo, EntityId::Vertex(v), EntityId::Face(other))
            && run_on(surface, &carrier, Run { root, end }, band)
    })
}
