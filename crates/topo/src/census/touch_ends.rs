//! **The ends of a touch of two faces along a line or a circle** (C3): a
//! record of the touch at each end bounds it, unless it closes.

use geom_brep::curve_face::BoundaryRefusal;
use geom_brep::curve_face::carrier_distance::{Run, RunReading, run_reading, uncertified_fault};
use geom_core::Band;

use super::{
    CensusContact, Declared, Geo, PairFindings, RecordConfirm, Restated, line_unread, planar_face,
    witness,
};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::line_runs::{Doubt, EndCell, FaceUnread, RunEnd, TouchEnds};
use crate::validate::ValidationError;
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
    /// ([`crate::touch_at_rest::rest_line_with_ends`]).
    pub(super) fn line(
        &self,
        locus: (
            geom::Curve3<T>,
            (T, T),
            crate::contact_verify::TouchReach<T>,
        ),
    ) -> Option<crate::touch_at_rest::RestLineInBothFaces<'b, T>> {
        let (a, b) = self.faces;
        let read = self.read.as_ref().ok()?;
        crate::touch_at_rest::rest_line_with_ends(self.body, [a, b], locus, read)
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

/// **The records that a piece of a touch is owed at its ends**, where a split
/// cut a body at rest: a pair of the cells at each end that `records`, the
/// piece's own body's, do not state ([`Beside::state`], what the gate asks).
///
/// The operand's records state every end of the whole touch, since its own gate
/// confirmed them, and the touch throughout. So an end of a piece is one that
/// they stated, perhaps by an edge that runs on to a corner which the cut left
/// on the other side, or one that the cut made in the touch they state. The
/// piece that keeps the end keeps that meeting there either way.
///
/// An end that does not read is owed none: the gate that reads the piece's own
/// body finds it.
pub(super) fn ends_owed<T: crate::props::AtRestPolicy>(
    on: &RecordConfirm<'_, T>,
    faces: (FaceKey, FaceKey),
    records: &ContactRecords,
) -> Vec<Contact> {
    let Some(piece) = ends_of(on, faces) else {
        return Vec::new();
    };
    let Ok(read) = &piece.read else {
        return Vec::new();
    };
    let declared = Declared::index(&on.geo, records);
    let beside = piece.beside(&on.geo, &declared);
    let unstated = |end: &&RunEnd<T>| matches!(beside.state(&end.cells), Ok(false));
    (read.ends.iter().filter(unstated))
        .flat_map(|end| pairs_at(on, &end.cells, &declared.faces))
        .collect()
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
    let crate::touch_at_rest::RestTangent::Locus {
        carrier, overlap, ..
    } = crate::touch_at_rest::tangent_pair_at_rest(body, a, b, band).ok()?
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
/// rule, [`RecordConfirm::restated`]). Where none is confirmed, the least pair
/// that does not decide stands, so the gate that reads its record says what did
/// not, and not that the end has none.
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
    let mut undecided = None;
    for cells in x.iter().flat_map(|&x| y.iter().map(move |&y| [x, y])) {
        let [x, y] = cells.map(|cell| crate::contact_records::conventional_edge(on.body, cell));
        let Ok(pair) = Contact::new(on.body, x, y) else {
            continue;
        };
        match on.meets(pair, touching) {
            Ok(true) => return vec![pair],
            Ok(false) => {}
            Err(_) => {
                undecided.get_or_insert(pair);
                continue;
            }
        }
        if let Ok(Restated::Held(held)) = on.restated(pair, touching) {
            return held;
        }
    }
    undecided.into_iter().collect()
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
            body.proven_face(face).surface(),
        ) else {
            return Ok(false);
        };
        let course = crate::straight_edge::carrier_read(body, edge, curve);
        let (t0, t1) = course.params;
        let runs = |end| self.keeps(surface, (&course.curve, course.params), (root, end), face);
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

    /// Whether `curve`, an edge's over `params`, is from `root` to `end` on
    /// `surface`, `face`'s, and in the face ([`Self::reaches`]). A way that a
    /// side of the face leaves unread, in band of all of it, is read as part of
    /// a longer stretch of the edge, while all of that is on the surface too.
    fn keeps(
        &self,
        surface: &geom::Surface<T>,
        (curve, params): (&geom::Curve3<T>, (T, T)),
        (root, end): (T, T),
        face: FaceKey,
    ) -> Result<bool, FaceUnread> {
        match run_reading(surface, curve, Run { root, end }, self.band) {
            RunReading::On => {
                // work-bound: cap — the way stays unread, for the reason that it was read alone
                const WIDER: usize = 16;
                let way = (root.min(end), root.max(end));
                let read = |within| {
                    let faced = (self.body, face);
                    crate::line_runs::keeps_to_face(faced, curve, (way, within), self.band)
                };
                let (from, to) = (params.0.min(way.0), params.1.max(way.1));
                let mut past = way.1 - way.0;
                read(way).or_else(|why| {
                    for _ in 0..WIDER {
                        past = past + past;
                        let (root, end) = ((way.0 - past).max(from), (way.1 + past).min(to));
                        let on = run_reading(surface, curve, Run { root, end }, self.band);
                        if on != RunReading::On {
                            break;
                        }
                        if let Ok(kept) = read((root, end)) {
                            return Ok(kept);
                        }
                    }
                    Err(why)
                })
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
    /// keeps to the other face over the part of it that may, and reaches a
    /// recorded meeting from one end of that ([`Self::reaches`]). Every point of
    /// the part then runs to the meeting without leaving the face.
    fn wherever(&self, doubt: &Doubt<T>) -> bool {
        let other = 1 - doubt.face;
        let (edge, (from, to)) = match (doubt.cell, doubt.part) {
            (EntityId::Edge(edge), Some(part)) => (edge, part),
            (EntityId::Vertex(v), _) => return self.on(v, self.faces[other]),
            _ => return false,
        };
        let at = EndCell {
            cell: doubt.cell,
            on_edge: Some(from),
        };
        let (Some(curve), Ok(surface)) = (
            (self.body.edge(edge)).and_then(crate::live::EdgeView::certified),
            self.body.proven_face(self.faces[other]).surface(),
        ) else {
            return false;
        };
        let course = crate::straight_edge::carrier_read(self.body, edge, curve);
        let on = (&course.curve, course.params);
        let between = self.keeps(surface, on, (from, to), self.faces[other]);
        matches!(between, Ok(true)) && matches!(self.reaches(&at, other), Ok(true))
    }

    fn on(&self, v: VertexKey, face: FaceKey) -> bool {
        self.declared.vertex_on(self.body, self.geo, v, face)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use geom_core::{Band, Point3, Tol};

    use super::{Declared, EndsRead, PairFindings};
    use crate::validate::ValidationError;
    use crate::{Cell, EntityId, FaceKey};

    /// A plate past the line's stretch on every side but where it starts and
    /// stops: `[-2, stop] × [-2, 2]`.
    fn block(stop: f64) -> [(f64, f64); 4] {
        [(-2.0, -2.0), (stop, -2.0), (stop, 2.0), (-2.0, 2.0)]
    }

    /// What the ends of a touch along `y = 0`, from `x = -1` to `stop`, leave
    /// found: of the tops of two plates `z < 0`, against records of the sides
    /// and corners of either that `recorded` picks by where its middle is, each
    /// with the other's top.
    fn found(
        outlines: [&[(f64, f64)]; 2],
        stop: f64,
        recorded: &[(f64, f64)],
    ) -> Vec<ValidationError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let [a, b] =
            outlines.map(|o| crate::test_support_fixtures::prism_z::<f64>(o, -1.0, 0.0, tol));
        let mut body = a.body;
        let keys = crate::graft_disjoint_all_keyed(&mut body, &b.body).unwrap();
        let tops: [FaceKey; 2] = [a.top_face, keys.face(b.top_face).unwrap()];
        let place = |v| crate::readback::vertex_point(&body, v).unwrap();
        let mut pairs = vec![(Cell::Face(tops[0]), Cell::Face(tops[1]))];
        for (face, other) in [(tops[0], tops[1]), (tops[1], tops[0])] {
            for side in body.proven_face(face).edges() {
                let (v, w) = body.edge_vertices(side.edge).unwrap();
                let mid = place(v).lerp(place(w), 0.5);
                for (cell, at) in [(Cell::Edge(side.edge), mid), (Cell::Vertex(v), place(v))] {
                    if recorded.contains(&(at.x, at.y)) {
                        pairs.push((cell, Cell::Face(other)));
                    }
                }
            }
        }
        assert_eq!(pairs.len(), 1 + recorded.len(), "each names one cell");
        let records = crate::test_support::records(&body, pairs);
        let geo = super::super::snapshot(&body);
        let declared = Declared::index(&geo, &records);
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_x(),
        });
        let [a, b] = tops;
        let mut errors = PairFindings::of(EntityId::Face(a), EntityId::Face(b));
        EndsRead::of(&body, (a, b), (&line, (-1.0, stop), false), band).confirm(
            &geo,
            &declared,
            &mut errors,
        );
        errors.into_iter().collect()
    }

    /// Whether what was found is that the touch is undecided, and no record is
    /// asked for.
    fn undecided(found: &[ValidationError]) -> bool {
        let one = |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
        !found.is_empty() && found.iter().all(one)
    }

    /// **A web too thin to read asks a record at each of its sides**, and is
    /// undecided where one has none; with both, nothing turns on it.
    ///
    /// Mutant: an end beside an unread stretch passed by, red.
    #[test]
    fn a_web_too_thin_to_read_asks_a_record_at_each_side() {
        let web = 16.0 * Tol::witness().eps();
        let holed = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (web + 0.5, 1.0),
            (web + 0.5, -1.0 + 0.5),
            (web, -1.0 + 0.5),
            (web, 0.5),
            (0.0, 0.5),
            (0.0, -0.5),
            (-0.5, -0.5),
            (-0.5, 1.0),
            (-1.0, 1.0),
        ];
        let sides = [-1.0, 1.0, -0.5, web + 0.5, 0.0, web];
        let mid = |x: f64| {
            let y = if x == -0.5 || x == web + 0.5 {
                0.25
            } else {
                0.0
            };
            (x, y)
        };
        let all = sides.map(mid);
        assert_eq!(found([&holed, &block(2.0)], 1.0, &all), []);
        for lost in [0.0, web] {
            let kept: Vec<_> = sides.into_iter().filter(|&x| x != lost).map(mid).collect();
            let found = found([&holed, &block(2.0)], 1.0, &kept);
            assert!(undecided(&found), "less {lost:e}: {found:?}");
        }
    }

    /// **An edge states an end by a corner past a notch in the other face only
    /// where it stays in the face beside the notch**: well inside it, the corner
    /// bounds the touch; over the notch, the end has no record; and in band of
    /// the notch's side all along it, the end is undecided.
    ///
    /// Mutants, each red: the edge not read against the notch; a long way in
    /// band taken as kept to.
    #[test]
    fn an_edge_past_a_notch_states_an_end_only_where_it_stays_in_the_face() {
        let eps = Tol::witness().eps();
        let ends = [(-1.0, -1.0), (0.0, -1.0), (0.0, 0.5), (-1.0, 0.5)];
        let beside = |x| {
            let notched = [
                (-2.0, -2.0),
                (2.0, -2.0),
                (2.0, 0.1),
                (x, 0.1),
                (x, 0.4),
                (2.0, 0.4),
                (2.0, 2.0),
                (-2.0, 2.0),
            ];
            found([&ends, &notched], 0.0, &[(-1.0, -0.25), (0.0, 0.5)])
        };
        assert_eq!(beside(1000.0 * eps), []);
        assert!(undecided(&beside(5.0 * eps)));
        let gap = beside(-1000.0 * eps);
        let unrecorded =
            |e: &ValidationError| matches!(e, ValidationError::UnrecordedContact { .. });
        assert!(gap.len() == 1 && gap.iter().all(unrecorded), "{gap:?}");
    }

    /// **A side that may cross the touch anywhere along it asks a record that
    /// states it wherever that is**: it stands in band of the line for the last
    /// half of the touch, and the record of its corner speaks for all of it.
    /// The end where the other plate stops, beside that stretch, wants its own.
    ///
    /// Mutants, each red: an undecided side taken as stated; taken as unstated
    /// whatever its corner's record; an end beside an unread stretch passed by.
    #[test]
    fn a_side_in_band_along_a_touch_asks_a_record_that_states_it_throughout() {
        let near = 5.0 * Tol::witness().eps();
        let sided = [
            (-1.0, -0.5),
            (0.0, -near),
            (1.0, -near),
            (1.0, 0.5),
            (-1.0, 0.5),
        ];
        let plates: [&[(f64, f64)]; 2] = [&sided, &block(0.5)];
        let (left, stop) = ((-1.0, 0.0), (0.5, 0.0));
        let corner = (0.0, -near);
        let found = |kept: &[_]| found(plates, 0.5, kept);
        assert_eq!(found(&[left, corner, stop]), []);
        assert!(undecided(&found(&[left, stop])));
        assert!(undecided(&found(&[left, corner])));
    }

    /// **A pair that reads in band is the record of an end where no pair is
    /// confirmed**, so the gate says that it is undecided: a corner stands in
    /// band over the top of a plate. One clear of it is none, and one on the
    /// top is confirmed.
    ///
    /// Mutant: a pair that does not decide passed by, red.
    #[test]
    fn a_pair_in_band_stands_where_no_pair_is_confirmed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (under, over) = (block(2.0), [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
        for (gap, held) in [(0.0, 1), (5.0, 1), (1000.0, 0)] {
            let foot = gap * tol.eps();
            let a = crate::test_support_fixtures::prism_z::<f64>(&under, -1.0, 0.0, tol);
            let b = crate::test_support_fixtures::prism_z::<f64>(&over, foot, 1.0, tol);
            let mut body = a.body;
            crate::graft_disjoint_all_keyed(&mut body, &b.body).unwrap();
            let corner = Point3::new(0.0, 0.0, foot);
            let mut corners = body
                .vertex_points()
                .filter(|&(_, p)| (p - corner).norm() == 0.0);
            let corner = corners.next().unwrap().0;
            let on = super::RecordConfirm::of(&body, band, None);
            let at = |cell| {
                vec![super::EndCell {
                    cell,
                    on_edge: None,
                }]
            };
            let there = [at(EntityId::Face(a.top_face)), at(EntityId::Vertex(corner))];
            let got = super::pairs_at(&on, &there, &super::super::TouchingFaces::new());
            assert_eq!(got.len(), held, "{gap} eps over: {got:?}");
        }
    }

    /// **A side in band of the line states no end over a gap in the other
    /// face**, though both its corners are recorded there: a notch in the other
    /// plate comes down between the side and the line, so the side is off that
    /// plate for a while. Without the notch the same records state it.
    ///
    /// Mutant: a side taken as kept to the other face over the part of it that
    /// may end the touch, red.
    #[test]
    fn a_side_in_band_along_a_touch_states_no_end_over_a_gap() {
        let eps = Tol::witness().eps();
        let side = 5.0 * eps;
        let sided = [
            (-1.0, -0.5),
            (0.5, -0.5),
            (0.5, 0.5),
            (0.125, 0.5),
            (0.125, side),
            (-0.625, side),
            (-0.625, 0.5),
            (-1.0, 0.5),
        ];
        let notched = |tip| {
            [
                (-2.0, -2.0),
                (2.0, -2.0),
                (2.0, 2.0),
                (-0.125, 1.0),
                (-0.25, tip),
                (-0.45, 0.03),
                (-2.0, 2.0),
            ]
        };
        let tip = 2.0 * eps;
        let every = [
            (-1.0, 0.0),
            (0.5, 0.0),
            (0.125, side),
            (-0.625, side),
            (-0.25, tip),
        ];
        assert_eq!(found([&sided, &notched(0.01)], 0.5, &every[..4]), []);
        let gap = found([&sided, &notched(tip)], 0.5, &every);
        assert!(undecided(&gap), "{gap:?}");
    }

    /// **What is undecided past an end leaves the end read**: a plate's side
    /// comes down to the line past where the other plate stops, near enough
    /// there to be in band of it. The touch before it has both its ends.
    ///
    /// Mutant: a face read over all of its own run though a side of it is
    /// undecided there, red.
    #[test]
    fn a_side_in_band_past_the_other_plates_end_leaves_the_touch_read() {
        let eps = Tol::witness().eps();
        let low = 3.5 * eps;
        let sided = [
            (0.0, -0.5),
            (0.5, -0.5),
            (0.5, low),
            (55.0 * eps, low),
            (0.0, 20.0 * eps),
        ];
        let stop = 28.0 * eps;
        let found = found([&sided, &block(stop)], stop, &[]);
        let end = |e: &ValidationError| matches!(e, ValidationError::UnrecordedContact { .. });
        assert!(found.len() == 2 && found.iter().all(end), "{found:?}");
    }
}
