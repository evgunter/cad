//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_brep::curve_face::BoundaryRefusal;
use geom_brep::curve_face::carrier_distance::{Run, RunReading, run_reading, uncertified_fault};
use geom_core::Band;

use super::{CensusContact, Declared, Geo, PairFindings, line_unread, witness};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::line_runs::{EndCell, FaceUnread, RunEnd};
use crate::validate::ValidationError;

/// **Each end of the touch of faces `a` and `b` along `locus` over
/// `overlap`, against the records beside theirs**
/// ([`crate::line_runs::touch_ends`]). An end is bounded where the records
/// state a meeting of the two faces at it ([`Beside::state`]). One where they
/// state none is an unrecorded [`CensusContact::FaceFaceTangentEnd`].
///
/// Where the band leaves open which cells stand at an end, it is bounded if
/// the records state it whichever they are, and unrecorded if they state it
/// for none; it refuses undecided only where the two differ.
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
    let unread = line_unread(a, b);
    let ends = match crate::line_runs::touch_ends(faces, locus, band, &unread) {
        Ok(ends) => ends,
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
    for end in ends {
        match beside.bound(&end) {
            Ok(true) => {}
            Ok(false) => errors.push(ValidationError::UnrecordedContact {
                contact: CensusContact::FaceFaceTangentEnd { a, b },
                witness: witness(end.point),
                margin: None,
            }),
            Err((i, why)) => {
                let mut held = Vec::new();
                unread(i, why, &mut held);
                errors.extend(held);
            }
        }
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
    /// Whether the records bound `end`, over every reading the band leaves
    /// of the cells there.
    fn bound(&self, end: &RunEnd<T>) -> Result<bool, Unread> {
        let [x, y] = &end.cells;
        let mut every = true;
        for x in &x.readings {
            for y in &y.readings {
                every = every && self.state(x, y)?;
            }
        }
        match &end.in_band {
            // The end stands, or nothing does there, and it is bounded.
            _ if every => Ok(true),
            None => Ok(false),
            Some(why) => {
                if end.is_end && !self.state(&x.any, &y.any)? {
                    return Ok(false);
                }
                Err(why.clone())
            }
        }
    }

    /// **Whether the records state a meeting of the two faces at an end**
    /// where `x` stands of the first and `y` of the second: a record of two
    /// of the cells there ([`Declared::states`]), or a recorded meeting that
    /// a cell there reaches ([`Self::reaches`]).
    fn state(&self, x: &[EndCell<T>], y: &[EndCell<T>]) -> Result<bool, Unread> {
        let (body, geo) = (self.body, self.geo);
        let states =
            |x: &EndCell<T>, y: &EndCell<T>| self.declared.states(body, geo, x.cell, y.cell);
        if x.iter().any(|x| y.iter().any(|y| states(x, y))) {
            return Ok(true);
        }
        let reached = |cells: &[EndCell<T>], other| {
            any_reads(cells.iter().map(|cell| self.reaches(cell, other)))
        };
        any_reads([reached(x, 1), reached(y, 0)])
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
        let runs = |end| match run_reading(surface, &course.curve, Run { root, end }, self.band) {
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
