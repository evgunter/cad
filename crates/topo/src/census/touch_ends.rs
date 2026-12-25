//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_core::Band;

use super::{CensusContact, Declared, Geo, PairFindings, line_unread, witness};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::validate::ValidationError;

/// **Each end of the touch of faces `a` and `b` along `locus` over
/// `overlap`, against the records beside theirs**
/// ([`crate::line_runs::touch_ends`]): an end is backed where the records
/// state that a cell of one face there meets a cell of the other
/// ([`Declared::states`], the reading an edge's run in a face is bounded
/// by too), and one with none is [`CensusContact::FaceFaceTangentEnd`]
/// unrecorded. An end that does not read refuses undecided.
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
        let states = |&x: &EntityId| y.iter().any(|&y| declared.states(body, geo, x, y));
        if !x.iter().any(states) {
            errors.push(ValidationError::UnrecordedContact {
                contact: CensusContact::FaceFaceTangentEnd { a, b },
                witness: witness(end.point),
                margin: None,
            });
        }
    }
}
