//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_brep::curve_face::BoundaryRefusal;
use geom_brep::curve_face::carrier_distance::{Run, RunReading, run_reading, uncertified_fault};
use geom_core::{Band, Margin, Sign};

use super::{
    CensusContact, Declared, Geo, PairFindings, RecordConfirm, Restated, line_unread, planar_face,
    witness,
};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::line_runs::{Doubt, EndCell, FaceUnread, RunEnd, TouchEnds};
use crate::validate::{ValidationError, decide};
use crate::{Cell, Contact, ContactRecords};

/// **The ends of the touch of two faces of `body` along a line or a circle**
/// ([`crate::line_runs::touch_ends`]), or what left them unread.
pub(super) struct EndsRead<'b, T: crate::props::AtRestPolicy> {
    body: &'b Body<T>,
    faces: (FaceKey, FaceKey),
    band: Band,
    read: Result<TouchEnds<T, ValidationError>, Vec<ValidationError>>,
}

impl<'b, T: crate::props::AtRestPolicy> EndsRead<'b, T> {
    /// The ends of the touch of faces `a` and `b` along a locus over the
    /// stretch their extents share; `closed` where it ends where it starts.
    pub(super) fn of(
        body: &'b Body<T>,
        (a, b): (FaceKey, FaceKey),
        locus: (&geom::Curve3<T>, (T, T), bool),
        band: Band,
    ) -> Self {
        let faces = [(body, a), (body, b)];
        Self {
            body,
            faces: (a, b),
            band,
            read: crate::line_runs::touch_ends(faces, locus, band, line_unread(a, b)),
        }
    }

    /// The line `locus`, where a run of it is read inside both faces
    /// ([`crate::boolean::rest_line_with_ends`]).
    pub(super) fn line(
        &self,
        locus: (
            geom::Curve3<T>,
            (T, T),
            crate::boolean::contact_verify::TouchReach<T>,
        ),
    ) -> Option<crate::boolean::RestLineInBothFaces<'b, T>> {
        let (a, b) = self.faces;
        let read = self.read.as_ref().ok()?;
        crate::boolean::rest_line_with_ends(self.body, [a, b], locus, read)
    }

    /// **Each end against the records `declared` beside the touch's own.** An
    /// end is bounded where they state a meeting of the two faces at it
    /// ([`Beside::state`]). One where they state none is an unrecorded
    /// [`CensusContact::FaceFaceTangentEnd`].
    ///
    /// Where a run of the locus is unread, the touch may run along it, and end
    /// at either side or at what may cross it between. The records may state
    /// each ([`Beside::wherever`]), and nothing turns on it; where they do not,
    /// what left it unread is the finding, and never a record.
    ///
    /// The two faces' own record is not asked: it is the touch whose ends these
    /// are.
    pub(super) fn confirm(self, geo: &Geo<T>, declared: &Declared, errors: &mut PairFindings) {
        let (a, b) = self.faces;
        let beside = self.beside(geo, declared);
        let read = match self.read {
            Ok(read) => read,
            Err(held) => {
                errors.extend(held);
                return;
            }
        };
        let mut turns_on: Vec<bool> = (read.unread.iter())
            .map(|run| run.doubts.iter().any(|doubt| !beside.wherever(doubt)))
            .collect();
        let mut undecided = |(i, why)| {
            let mut held = Vec::new();
            line_unread(a, b)(i, why, &mut held);
            errors.extend(held);
        };
        let mut unrecorded = Vec::new();
        for end in read.ends {
            match (beside.state(&end.cells), end.near, end.unread) {
                (Ok(true), ..) => {}
                (_, _, Some(run)) => turns_on[run] = true,
                (Err(why), ..) => undecided(why),
                (Ok(false), Some((i, diag)), None) => {
                    undecided((i, FaceUnread::Boundary(BoundaryRefusal::Escalated(diag))));
                }
                (Ok(false), None, None) => unrecorded.push(end.point),
            }
        }
        for at in unrecorded {
            errors.push(ValidationError::UnrecordedContact {
                contact: CensusContact::FaceFaceTangentEnd { a, b },
                witness: witness(at),
                margin: None,
            });
        }
        for (run, _) in read.unread.into_iter().zip(turns_on).filter(|&(_, on)| on) {
            errors.extend(run.held);
        }
    }

    fn beside<'r>(&self, geo: &'r Geo<T>, declared: &'r Declared) -> Beside<'r, T>
    where
        'b: 'r,
    {
        Beside {
            body: self.body,
            geo,
            faces: [self.faces.0, self.faces.1],
            declared,
            band: self.band,
        }
    }
}

/// **The records that a piece of a touch is owed at its ends**, where an
/// operation cut a body `from` whose records stated them: a pair of the cells
/// at each end that the records on the piece's own body do not state
/// ([`Beside::state`], what the gate asks), where the whole touch
///
/// - ends there too, and `from`'s records state it. They may state it by an
///   edge that runs on to a corner, and the cut leaves the two on different
///   sides. The end and the corner were one meeting, and the piece that keeps
///   the end keeps that meeting there;
/// - or ran on through that place, inside both its faces, so the cut made the
///   end.
///
/// An end that `from` left unstated is owed none, and neither is one that does
/// not read, on either body: the gate that reads the piece's own body finds
/// both.
pub(super) fn ends_owed<T: crate::props::AtRestPolicy>(
    (on, faces, records): (&RecordConfirm<'_, T>, (FaceKey, FaceKey), &ContactRecords),
    (from, whole, stated): (&RecordConfirm<'_, T>, (FaceKey, FaceKey), &ContactRecords),
) -> Vec<Contact> {
    let band = on.band;
    let Some(piece) = ends_of(on, faces) else {
        return Vec::new();
    };
    let Ok(read) = &piece.read else {
        return Vec::new();
    };
    let declared = Declared::index(&on.geo, records);
    let touching = declared.faces.clone();
    let beside = piece.beside(&on.geo, &declared);
    let unstated = |end: &&RunEnd<T>| matches!(beside.state(&end.cells), Ok(false));
    let unstated: Vec<_> = read.ends.iter().filter(unstated).collect();
    if unstated.is_empty() {
        return Vec::new();
    }
    let Some(whole) = ends_of(from, whole) else {
        return Vec::new();
    };
    let Ok(before) = &whole.read else {
        return Vec::new();
    };
    let declared = Declared::index(&from.geo, stated);
    let beside = whole.beside(&from.geo, &declared);
    let owed = |end: &&RunEnd<T>| {
        let there = before.ends.iter().find(|was| {
            let apart = Margin::of((was.point - end.point).norm());
            let read = decide(crate::boolean::BooleanSiteRead::TangentLineRun, apart, band);
            matches!(read, Ok(Sign::Zero))
        });
        there.map_or_else(
            || {
                let at = crate::held::Held::in_band(end.point);
                [whole.faces.0, whole.faces.1].into_iter().all(|face| {
                    let read = crate::contain::placement_on_carrier(from.body, face, at, band);
                    matches!(
                        crate::line_runs::station_place(read.map(|(at, ..)| at)),
                        Ok(crate::contain::FaceContainment::In)
                    )
                })
            },
            |was| matches!(beside.state(&was.cells), Ok(true)),
        )
    };
    let mut out: Vec<Contact> = Vec::new();
    for end in unstated.into_iter().filter(owed) {
        out.extend(pairs_at(on, &end.cells, &touching));
    }
    out
}

/// The ends of the touch of `faces` along the line or the circle that their
/// surfaces are tangent along; `None` where they are not two such surfaces.
fn ends_of<'b, T: crate::props::AtRestPolicy>(
    on: &RecordConfirm<'b, T>,
    (a, b): (FaceKey, FaceKey),
) -> Option<EndsRead<'b, T>> {
    let (body, band) = (on.body, on.band);
    if planar_face(&on.geo, a).is_some() && planar_face(&on.geo, b).is_some() {
        return None;
    }
    let crate::boolean::RestTangent::Locus {
        carrier, overlap, ..
    } = crate::boolean::tangent_pair_at_rest(body, a, b, band).ok()?
    else {
        return None;
    };
    let closed = matches!(carrier, geom::Curve3::Circle(_));
    Some(EndsRead::of(
        body,
        (a, b),
        (&carrier, overlap, closed),
        band,
    ))
}

/// **The records of a touch at an end**, where the cells `there` are: the least
/// pair of them, one of each face, that a record of is confirmed, a vertex
/// before an edge and an edge before the face. Where two of them touch at an
/// end of one, the cell that holds the touch is named in its place (C5's end
/// rule, [`RecordConfirm::restated`]). None where no pair is confirmed.
fn pairs_at<T: crate::props::AtRestPolicy>(
    on: &RecordConfirm<'_, T>,
    there: &[Vec<EndCell<T>>; 2],
    touching: &super::TouchingFaces,
) -> Vec<Contact> {
    let [x, y] = there.each_ref().map(|cells| {
        let mut cells: Vec<Cell> = (cells.iter())
            .filter_map(|cell| match cell.cell {
                EntityId::Vertex(v) => Some(Cell::Vertex(v)),
                EntityId::Edge(e) => Some(Cell::Edge(e)),
                EntityId::Face(f) => Some(Cell::Face(f)),
                _ => None,
            })
            .collect();
        cells.sort_by_key(|cell| match cell {
            Cell::Vertex(_) => 0,
            Cell::Edge(_) => 1,
            Cell::Face(_) => 2,
        });
        cells
    });
    let pairs = x.iter().flat_map(|&x| y.iter().map(move |&y| [x, y]));
    pairs
        .filter_map(|cells| {
            let [x, y] =
                cells.map(|cell| crate::boolean::records::conventional_edge(on.body, cell));
            let pair = Contact::new(on.body, x, y).ok()?;
            if on.meets(pair, touching) == Ok(true) {
                return Some(vec![pair]);
            }
            match on.restated(pair, touching) {
                Ok(Restated::Held(held)) => Some(held),
                _ => None,
            }
        })
        .next()
        .unwrap_or_default()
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
        any_reads([reached(x, 1), reached(y, 0)])
    }

    /// **Whether `cell`, at an end of the touch, reaches a recorded meeting
    /// with the face `other`** (by index) without leaving it: a vertex is
    /// recorded on that face or its boundary ([`Declared::vertex_on`]), or an
    /// edge has a point that is, and every point of the edge from the end to
    /// that one is within the zero band of the face's surface
    /// ([`run_reading`]) and in the face, its boundary included
    /// ([`crate::line_runs::keeps_to_face`]). The end and the recorded point
    /// are then one meeting of the edge with the face. Over a notch in the
    /// face the edge meets nothing, and what is on the far side is another
    /// meeting.
    ///
    /// Where the edge runs in band of the face's boundary, for longer than the
    /// band is wide, it is undecided whether it leaves the face, and the end
    /// refuses with that. The two edges are then in band of each other all that
    /// way, which the census leaves undecided whatever ends the touch.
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
        let runs = |end| self.keeps(surface, &course.curve, (root, end), face);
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
            crate::line_runs::boundary_met(body, face, &course.curve, course.params, self.band)
                .map_err(|why| (other, why))?;
        let recorded = met
            .cells(course.params, closed)
            .filter(|(_, at)| self.declared.states(body, self.geo, cell.cell, at.cell))
            .map(|(t, _)| t);
        any_reads(recorded.map(reached))
    }

    /// Whether `curve` from `root` to `end` is on `surface`, `face`'s, and in
    /// the face ([`Self::reaches`]).
    fn keeps(
        &self,
        surface: &geom::Surface<T>,
        curve: &geom::Curve3<T>,
        (root, end): (T, T),
        face: FaceKey,
    ) -> Result<bool, FaceUnread> {
        match run_reading(surface, curve, Run { root, end }, self.band) {
            RunReading::On => {
                let way = (root.min(end), root.max(end));
                crate::line_runs::keeps_to_face((self.body, face), curve, way, self.band)
            }
            RunReading::Off | RunReading::Unread => Ok(false),
            RunReading::EndInGap(diag) => {
                Err(FaceUnread::Boundary(BoundaryRefusal::Escalated(diag)))
            }
            RunReading::Uncertified(diag) => Err(FaceUnread::Boundary(BoundaryRefusal::of(
                uncertified_fault(diag),
            ))),
        }
    }

    /// **Whether the records state the end of the touch wherever `doubt`, which
    /// may end it, does**: a vertex recorded on the other face, or an edge that
    /// reaches a recorded meeting from both ends of the part of it that may
    /// ([`Self::reaches`]), and keeps to the other face between them.
    fn wherever(&self, doubt: &Doubt<T>) -> bool {
        let other = 1 - doubt.face;
        let (edge, (from, to)) = match (doubt.cell, doubt.part) {
            (EntityId::Edge(edge), Some(part)) => (edge, part),
            (EntityId::Vertex(v), _) => return self.on(v, self.faces[other]),
            _ => return false,
        };
        let at = |t| EndCell {
            cell: doubt.cell,
            on_edge: Some(t),
        };
        let (Some(curve), Ok(surface)) = (
            (self.body.edge(edge)).and_then(crate::live::EdgeView::certified),
            self.body.face_surface(self.faces[other]),
        ) else {
            return false;
        };
        let course = crate::straight_edge::carrier_read(self.body, edge, curve);
        let between = self.keeps(surface, &course.curve, (from, to), self.faces[other]);
        matches!(between, Ok(true))
            && [from, to]
                .into_iter()
                .all(|t| matches!(self.reaches(&at(t), other), Ok(true)))
    }

    fn on(&self, v: VertexKey, face: FaceKey) -> bool {
        self.declared.vertex_on(self.body, self.geo, v, face)
    }
}
