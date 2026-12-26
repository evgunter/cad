//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_brep::curve_face::BoundaryRefusal;
use geom_brep::curve_face::carrier_distance::{Run, RunReading, run_reading, uncertified_fault};
use geom_core::Band;

use super::{CensusContact, Declared, Geo, PairFindings, line_unread, witness};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::line_runs::{EndCell, FaceUnread};
use crate::validate::ValidationError;

/// **Each end of the touch of faces `a` and `b` along `locus` over
/// `overlap`, against the records beside theirs**
/// ([`crate::line_runs::touch_ends`]). An end is bounded where the records
/// state a meeting of the two faces at it ([`Beside::state`]). One where they
/// state none is an unrecorded [`CensusContact::FaceFaceTangentEnd`].
///
/// Where a stretch of the locus is unread, the touch may run along it, and
/// have an end at either side. The records may state both, and nothing turns
/// on it; where they do not, what left it unread is the finding.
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
    if crate::te_probe::mode(crate::te_probe::SKIP) {
        return;
    }
    let mut e = errors.again();
    inner(body, geo, (a, b), locus, declared, band, &mut e);
    let e: Vec<ValidationError> = e.into_iter().collect();
    crate::te_probe::note(|l| {
        l.asked += 1;
        l.found.extend(e.iter().map(|e| format!("{e:?}")));
    });
    if !crate::te_probe::mode(crate::te_probe::OFF) {
        errors.extend(e);
    }
}

fn inner<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    geo: &Geo<T>,
    (a, b): (FaceKey, FaceKey),
    locus: (&geom::Curve3<T>, (T, T), bool),
    declared: &Declared,
    band: Band,
    errors: &mut PairFindings,
) {
    let faces = [(body, a), (body, b)];
    let unread = line_unread(a, b);
    let read = match crate::line_runs::touch_ends(faces, locus, band, &unread) {
        Ok(read) => read,
        Err(held) => {
            errors.extend(held);
            return;
        }
    };
    let beside = Beside {
        body,
        geo,
        faces: [a, b],
        declared,
        band,
    };
    crate::te_probe::note(|l| l.ends += read.ends.len());
    let mut turns_on = vec![false; read.unread.len()];
    for end in read.ends {
        match (beside.state(&end.cells), end.unread) {
            (Ok(true), _) => {}
            (Ok(false), Some(run)) => turns_on[run] = true,
            (Ok(false), None) => errors.push(ValidationError::UnrecordedContact {
                contact: CensusContact::FaceFaceTangentEnd { a, b },
                witness: witness(end.point),
                margin: None,
            }),
            (Err((i, why)), _) => {
                let mut held = Vec::new();
                unread(i, why, &mut held);
                errors.extend(held);
            }
        }
    }
    for (held, _) in read.unread.into_iter().zip(turns_on).filter(|&(_, on)| on) {
        errors.extend(held);
    }
}

/// What an end of the touch of `faces` is read against.
struct Beside<'r, T: crate::props::AtRestPolicy> {
    body: &'r Body<T>,
    geo: &'r Geo<T>,
    faces: [FaceKey; 2],
    declared: &'r Declared,
    band: Band,
}

/// The face, by index, that left an end unread, and why.
type Unread = (usize, FaceUnread);

/// `true` where one of `reads` is, else the first that did not read.
fn any_reads(reads: impl IntoIterator<Item = Result<bool, Unread>>) -> Result<bool, Unread> {
    let mut held = None;
    for read in reads {
        match read {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(why) => held = held.or(Some(why)),
        }
    }
    held.map_or(Ok(false), Err)
}

impl<T: crate::props::AtRestPolicy> Beside<'_, T> {
    /// **Whether the records state a meeting of the two faces at an end**
    /// where `x` stands of the first and `y` of the second: a record of two
    /// of the cells there ([`Declared::states`]), or a recorded meeting that
    /// a cell there reaches ([`Self::reaches`]).
    fn state(&self, [x, y]: &[Vec<EndCell<T>>; 2]) -> Result<bool, Unread> {
        let (body, geo) = (self.body, self.geo);
        let states =
            |x: &EndCell<T>, y: &EndCell<T>| self.declared.states(body, geo, x.cell, y.cell);
        if x.iter().any(|x| y.iter().any(|y| states(x, y))) {
            return Ok(true);
        }
        let reached = |cells: &[EndCell<T>], other| {
            any_reads(cells.iter().map(|cell| self.reaches(cell, other)))
        };
        let r = any_reads([reached(x, 1), reached(y, 0)]);
        if matches!(r, Ok(true)) {
            crate::te_probe::note(|l| l.ran_out += 1);
        }
        r
    }

    /// **Whether `cell`, at an end of the touch, reaches a recorded meeting
    /// with the face `other`** (by index) without leaving it: a vertex is
    /// recorded on that face or its boundary ([`Declared::vertex_on`]), or an
    /// edge has a point that is, and every point of the edge from the end to
    /// that one is within the zero band of the face's surface
    /// ([`run_reading`]). The end and the recorded point are then one
    /// meeting of the edge with the face.
    ///
    /// The points of an edge read are its own two vertices, and each place
    /// where it meets the face's boundary at a cell it is recorded with. Each
    /// is taken where it lies, so a record of some other meeting of the two
    /// is no answer.
    fn reaches(&self, cell: &EndCell<T>, other: usize) -> Result<bool, Unread> {
        let (body, face) = (self.body, self.faces[other]);
        let (edge, root) = match (cell.cell, cell.on_edge) {
            (EntityId::Vertex(v), _) => return Ok(self.on(v, face)),
            (EntityId::Edge(edge), Some(root)) => (edge, root),
            _ => return Ok(false),
        };
        let (Some(curve), Some((first, last)), Ok(surface)) = (
            body.edge(edge).and_then(crate::live::EdgeView::certified),
            body.edge_vertices(edge),
            body.face_surface(face),
        ) else {
            return Ok(false);
        };
        let course = crate::straight_edge::carrier_read(body, edge, curve);
        let (t0, t1) = course.params;
        let runs = |end| match if crate::te_probe::mutant(1) {
            RunReading::On
        } else {
            run_reading(surface, &course.curve, Run { root, end }, self.band)
        } {
            RunReading::On => Ok(true),
            RunReading::Off | RunReading::Unread => Ok(false),
            RunReading::EndInGap(diag) => {
                Err(FaceUnread::Boundary(BoundaryRefusal::Escalated(diag)))
            }
            RunReading::Uncertified(diag) => Err(FaceUnread::Boundary(BoundaryRefusal::of(
                uncertified_fault(diag),
            ))),
        };
        // A closed edge reaches a point of it either way round.
        let turn = t1 - t0;
        let closed = first == last;
        let reached = |t| {
            let round = closed.then_some([t - turn, t + turn]);
            let ways = core::iter::once(t).chain(round.into_iter().flatten());
            any_reads(ways.map(|t| runs(t).map_err(|why| (other, why))))
        };
        let own = [(first, t0), (last, t1)];
        let own = own.into_iter().filter(|&(v, _)| self.on(v, face));
        if any_reads(own.map(|(_, t)| reached(t)))? {
            return Ok(true);
        }
        let met =
            crate::line_runs::boundary_cuts(body, face, &course.curve, course.params, self.band)
                .map_err(|why| (other, why))?;
        let recorded = met
            .cells(course.params, closed)
            .filter(|(_, at)| self.declared.states(body, self.geo, cell.cell, at.cell))
            .map(|(t, _)| t);
        any_reads(recorded.map(reached))
    }

    fn on(&self, v: VertexKey, face: FaceKey) -> bool {
        self.declared.vertex_on(self.body, self.geo, v, face)
    }
}
