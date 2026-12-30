//! **What a door made, cell by cell** (`docs/DESIGN.md`
//! `[topology.tiers]`, "An op answers only for what it made").
//!
//! [`MadeCells`] is the one reader of it, for every door that hands back
//! a body it changed: from the operand, the door's [`Lineage`] and the
//! result, which of the result's cells the door **carried** and which it
//! **made**. The door's gate reads the made cells once against the
//! operand's other pieces ([`crate::AtRestPolicy::finish_made`]) and
//! hands back what it decided as a [`MadeRead`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::Real;

use crate::Cell;
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, SolidKey};
use crate::lineage::{Fate, Lineage, SourceGeometry};
use crate::validate::ValidationError;

/// **Which operand solids each face of a result descends from**: those of
/// every operand face whose image, read through the door's lineage, it is.
/// The one reader of solid descent; a shell or a solid descends from what
/// its faces do.
pub(crate) struct FaceOrigins(BTreeMap<FaceKey, BTreeSet<SolidKey>>);

impl FaceOrigins {
    /// The origins `lineage` states, `operand` listing the operand's faces
    /// each with its solid.
    pub(crate) fn of(
        operand: impl IntoIterator<Item = (FaceKey, SolidKey)>,
        lineage: &Lineage,
    ) -> Self {
        let mut origins: BTreeMap<FaceKey, BTreeSet<SolidKey>> = BTreeMap::new();
        for (face, solid) in operand {
            for image in lineage.images(Cell::Face(face)) {
                if let Cell::Face(g) = image {
                    origins.entry(g).or_default().insert(solid);
                }
            }
        }
        Self(origins)
    }

    /// The operand solids that `faces` descend from; none where no operand
    /// face's image is among them.
    pub(crate) fn of_faces(&self, faces: impl IntoIterator<Item = FaceKey>) -> BTreeSet<SolidKey> {
        faces
            .into_iter()
            .filter_map(|f| self.0.get(&f))
            .flatten()
            .copied()
            .collect()
    }
}

/// **Which operand solids each solid of a result descends from**
/// ([`FaceOrigins`]).
pub type SolidDescent = BTreeMap<SolidKey, BTreeSet<SolidKey>>;

/// **The cells of a result its door made.**
///
/// A cell is *carried* only where the door left both the cell and the
/// material round it as they were, and it is carried from the operand that
/// holds it. What two cells carried from one operand do to each other, that
/// operand's cells already did, so no gate reads that pair again. No operand
/// holds a cell of one beside a cell of the other, so what those two do is
/// the door's, and its gate reads it. Every other cell is *made*:
///
/// - **the cell**: an image is carried where it holds one cell of the
///   operand unmoved, a copy of it included, or is a piece of a divided
///   cell on that cell's carrier. One the door minted, moved, or grew by a
///   merge or a join is made;
/// - **the material round it**: a face has material on one side, which its
///   sense says. An edge or a vertex has it between the faces round it, so
///   it is carried where those faces are carried and are the images of the
///   faces that were round it. An operand edge lying on a cut keeps its
///   place and loses part of its material, so each copy of it is made: two
///   pieces that overlapped along it may only touch there now.
///
/// A cell read as made that was carried costs a reading; the other way
/// about loses a meeting. So a cell the lineage does not show to be
/// carried is made.
#[derive(Clone, Debug)]
pub(crate) struct MadeCells {
    /// Each carried cell, with the operands it is carried from.
    carried: Arc<BTreeMap<Cell, CarriedFrom>>,
    pieces: Arc<Pieces>,
}

/// The operands, a door's first and its second, that hold a carried cell. A
/// door of one operand carries from the first.
pub(crate) type CarriedFrom = [bool; 2];

/// Which solids of a result are one piece, whose cells the gate does not
/// read against each other.
#[derive(Clone, Debug)]
enum Pieces {
    /// Those that descend from one solid of the operand: what its parts do
    /// to each other is that solid's own.
    Descent(SolidDescent),
    /// Those that one run left, by the run: its own gate read them against
    /// each other.
    Runs(BTreeMap<SolidKey, usize>),
}

impl MadeCells {
    /// What `lineage` made of `operand` in `result`.
    pub(crate) fn of<T: Real>(operand: &Body<T>, lineage: &Lineage, result: &Body<T>) -> Self {
        let source = SourceGeometry::of(operand);
        // An op that states no source kept every cell it holds or divides
        // where it was, copies of it included, as the record carry relies
        // on ([`Lineage::from_source`]).
        let kept = lineage.source().is_none();
        // The images of `cell` that are where it was.
        let unmoved = |cell: Cell| -> Vec<Cell> {
            match lineage.fate(cell) {
                Fate::Held(by) => by
                    .cells()
                    .iter()
                    .map(|&image| lineage.joined(image))
                    .filter(|&image| kept || source.holds_as(cell, image, result))
                    .collect(),
                Fate::Divided(division) => division
                    .pieces
                    .iter()
                    .map(|&piece| lineage.joined(piece))
                    .filter(|&piece| kept || source.on_carrier_of(cell, piece, result))
                    .collect(),
                Fate::Removed => Vec::new(),
            }
        };
        let grown: BTreeSet<Cell> = lineage.grown().collect();
        let faces: BTreeMap<FaceKey, BTreeSet<FaceKey>> = operand
            .faces()
            .map(|(f, _)| {
                let images = unmoved(Cell::Face(f)).into_iter();
                let images = images.filter(|image| !grown.contains(image));
                let faces = images.filter_map(|image| match image {
                    Cell::Face(g) => Some(g),
                    Cell::Vertex(_) | Cell::Edge(_) => None,
                });
                (f, faces.collect())
            })
            .collect();
        let mut carried: BTreeSet<Cell> =
            faces.values().flatten().copied().map(Cell::Face).collect();
        // Whether the faces round `image` are the images of those round
        // `cell`, each carried.
        let material_kept = |cell: Cell, image: Cell| -> bool {
            let (Some(before), Some(after)) =
                (faces_round(operand, cell), faces_round(result, image))
            else {
                return false;
            };
            let mut theirs = BTreeSet::new();
            for images in before.iter().map(|f| faces.get(f)) {
                match images {
                    Some(images) if !images.is_disjoint(&after) => theirs.extend(images),
                    _ => return false,
                }
            }
            after.is_subset(&theirs)
        };
        for cell in bounding_cells(operand) {
            carried.extend(
                unmoved(cell)
                    .into_iter()
                    .filter(|&image| !grown.contains(&image) && material_kept(cell, image)),
            );
        }
        let origins = FaceOrigins::of(
            operand
                .faces()
                .filter_map(|(f, _)| Some((f, operand.solid_of_face(f)?))),
            lineage,
        );
        let descent = result
            .solids()
            .map(|(solid, _)| {
                let faces = result.faces_of_solid(solid).unwrap_or_default();
                (solid, origins.of_faces(faces))
            })
            .collect();
        Self {
            carried: Arc::new(carried.into_iter().map(|c| (c, [true, false])).collect()),
            pieces: Arc::new(Pieces::Descent(descent)),
        }
    }

    /// **What an operation left in several runs, assembled**: the cells that
    /// its runs `carried`, each with the operands it is carried from, and the
    /// solids of each run's result. A run's own gate read its solids against
    /// each other, so what is read here is one run's against another's.
    pub(crate) fn of_runs(
        carried: BTreeMap<Cell, CarriedFrom>,
        runs: impl IntoIterator<Item = Vec<SolidKey>>,
    ) -> Self {
        let runs = runs.into_iter().enumerate();
        let of = runs.flat_map(|(run, solids)| solids.into_iter().map(move |solid| (solid, run)));
        Self {
            carried: Arc::new(carried),
            pieces: Arc::new(Pieces::Runs(of.collect())),
        }
    }

    /// The cells it carried.
    pub(crate) fn carried(&self) -> impl Iterator<Item = Cell> + '_ {
        self.carried.keys().copied()
    }

    /// Which operand solids each solid of the result descends from; none is
    /// stated of what several runs left ([`Self::of_runs`]).
    pub(crate) fn descent(&self) -> SolidDescent {
        match &*self.pieces {
            Pieces::Descent(descent) => descent.clone(),
            Pieces::Runs(_) => SolidDescent::new(),
        }
    }

    /// **A finding for each solid of the result whose descent does not
    /// read**, against each other solid: no pair of its cells is read
    /// ([`Self::reads`]), and the door says so.
    pub(crate) fn undescended(&self) -> Vec<ValidationError> {
        let Pieces::Descent(descent) = &*self.pieces else {
            return Vec::new();
        };
        let solids = || descent.iter();
        solids()
            .filter(|(_, from)| from.is_empty())
            .flat_map(|(&a, _)| {
                solids()
                    .filter(move |&(&b, from)| b != a && (!from.is_empty() || a < b))
                    .map(move |(&b, _)| ValidationError::CensusUndecidable {
                        a: EntityId::Solid(a),
                        b: EntityId::Solid(b),
                        what: UNDESCENDED,
                        fault: None,
                        reason: crate::Undecidable::MayOverlap,
                    })
            })
            .collect()
    }

    /// Whether the door made `cell`.
    pub(crate) fn made(&self, cell: Cell) -> bool {
        !self.carried.contains_key(&cell)
    }

    /// **Whether the door's gate reads this pair**, each cell with the
    /// solid it is of: two cells that no one operand holds as they stand, at
    /// least one of them made or each carried from another operand, of two
    /// solids that are not one piece ([`Pieces`]). A solid whose descent does
    /// not read is read against nothing, and said so
    /// ([`Self::undescended`]).
    pub(crate) fn reads(
        &self,
        (x, of_x): (Cell, Option<SolidKey>),
        (y, of_y): (Cell, Option<SolidKey>),
    ) -> bool {
        let (Some(of_x), Some(of_y)) = (of_x, of_y) else {
            return false;
        };
        let apart = match &*self.pieces {
            Pieces::Descent(descent) => {
                let of = |solid| descent.get(&solid).filter(|from| !from.is_empty());
                matches!((of(of_x), of(of_y)), (Some(a), Some(b)) if a.is_disjoint(b))
            }
            Pieces::Runs(runs) => {
                matches!((runs.get(&of_x), runs.get(&of_y)), (Some(a), Some(b)) if a != b)
            }
        };
        let held = match (self.carried.get(&x), self.carried.get(&y)) {
            (Some(x), Some(y)) => (x[0] && y[0]) || (x[1] && y[1]),
            _ => false,
        };
        apart && !held
    }
}

/// What a door says of a solid none of whose faces its lineage traces to
/// the operand ([`MadeCells::undescended`]).
const UNDESCENDED: &str = "none of the first one's faces is traced to a solid that the operation \
    was given, so what the operation made of it was not read against the second. There is no way \
    through yet for this shape";

/// Every vertex and edge of `body`: the cells whose material lies between
/// faces.
fn bounding_cells<T: Real>(body: &Body<T>) -> impl Iterator<Item = Cell> + '_ {
    body.vertices()
        .map(|(v, _)| Cell::Vertex(v))
        .chain(body.edges().map(|(e, _)| Cell::Edge(e)))
}

/// The faces round `cell`, an edge or a vertex of `body`; `None` where the
/// body does not read there, and for a face or a vertex with none.
fn faces_round<T: Real>(body: &Body<T>, cell: Cell) -> Option<BTreeSet<FaceKey>> {
    let faces: BTreeSet<FaceKey> = match cell {
        Cell::Vertex(v) => body.faces_of_vertex(v)?.into_iter().collect(),
        Cell::Edge(e) => {
            let edge = body.get_edge(e)?;
            [edge.he_plus, edge.he_minus]
                .into_iter()
                .map(|he| body.face_of_half_edge(he))
                .collect::<Option<_>>()?
        }
        Cell::Face(_) => return None,
    };
    (!faces.is_empty()).then_some(faces)
}

/// **What a door's gate decided of the cells the door made, against the
/// operand's other pieces** ([`crate::AtRestPolicy::finish_made`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MadeRead {
    /// The touches it recorded, in the order it decided them
    /// ([`crate::DecisionSite::CensusAtRest`]), in the result's keys. The
    /// record of each cites it by its place among the door's rows, these
    /// following the door's own coincidences.
    pub rows: Vec<crate::OwnRow>,
    /// The pairs it could not read. None refuses the door.
    pub unread: Vec<ValidationError>,
    /// The solids that overlap in material the door added, each two once
    /// however many places they meet in, and whichever of them the door added
    /// to. None refuses the door.
    pub overlaps: Vec<AddedPair>,
    /// The solids that may overlap so, which was not decided, each two once
    /// and none that is in `overlaps`. None refuses the door.
    pub undecided: Vec<AddedPair>,
    /// Which operand solids each solid of the result descends from, where
    /// both hold two or more: every pair of solids that share none was
    /// read here, or carried whole. Empty where the gate read nothing.
    pub descent: SolidDescent,
}

/// **Material a door added, and another solid of its result**: a pair that
/// overlaps, a new interference finding at that door (`docs/DESIGN.md`
/// `[topology.tiers]`), or one whose overlap was not decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AddedPair {
    /// A face the door made that bounds the material it added.
    pub added: FaceKey,
    /// A face of the other solid near where they overlap, or may; any of it
    /// where that solid holds the material whole.
    pub reached: FaceKey,
}

/// **The material a door added to its operand's solids**, which every door
/// that reads what it made states ([`Made::of`]). An overlap of what the
/// operand already held is the operand's, and is said nowhere again; one of
/// added material is new, and only the door knows where that lies. So a door
/// that adds none says so, and a door that adds some says what it reaches.
#[derive(Clone, Debug, PartialEq)]
pub enum AddedMaterial {
    /// None: every solid of the result lies in the operand solid it descends
    /// from.
    Nothing,
    /// Some, read by the door against every other solid of its operand.
    Reaching {
        /// Two solids that it makes overlap, each two once.
        overlaps: Vec<AddedPair>,
        /// Two solids that it is neither certified to keep clear nor certified
        /// to make overlap, each two once.
        undecided: Vec<AddedPair>,
    },
}

impl AddedMaterial {
    /// What a door `found` of the material it added to `result`, each pair
    /// with whether the two certainly overlap: **one pair for each two
    /// solids**, whichever of them the material was added to, an overlap
    /// before a pair that was not decided, and the first found.
    pub fn reaching<T: Real>(
        result: &Body<T>,
        found: impl IntoIterator<Item = (AddedPair, bool)>,
    ) -> Self {
        let mut said: BTreeMap<_, (AddedPair, bool)> = BTreeMap::new();
        for (pair, overlaps) in found {
            let [a, b] = [pair.added, pair.reached].map(|f| result.solid_of_face(f));
            let held = said.entry((a.min(b), a.max(b))).or_insert((pair, overlaps));
            if overlaps && !held.1 {
                *held = (pair, overlaps);
            }
        }
        let of = |sure: bool| {
            let said = said.values().filter(move |(_, overlaps)| *overlaps == sure);
            said.map(|&(pair, _)| pair).collect()
        };
        Self::Reaching {
            overlaps: of(true),
            undecided: of(false),
        }
    }
}

/// **What a door hands its gate beside the body** where the gate reads
/// what it made ([`crate::AtRestPolicy::finish_made`]).
#[derive(Clone, Debug)]
pub struct Made {
    /// The cells it made; `None` where the operand or the result has no
    /// second solid, and so there is no other piece to read them against.
    pub(crate) cells: Option<MadeCells>,
    /// How many rows of its own the door lists before the gate's.
    pub(crate) rows_before: u32,
    /// The material it added.
    pub(crate) added: AddedMaterial,
}

impl Made {
    /// What `lineage` made of `operand` in `result`, by a door that lists
    /// `rows_before` rows ahead of its gate's and added `added`.
    ///
    /// # Panics
    ///
    /// Where `rows_before` is past `u32`, which numbers a door's rows.
    #[must_use]
    pub fn of<T: Real>(
        operand: &Body<T>,
        lineage: &Lineage,
        result: &Body<T>,
        rows_before: usize,
        added: AddedMaterial,
    ) -> Self {
        let several = [operand, result]
            .iter()
            .all(|body| body.solids().nth(1).is_some());
        Self {
            cells: several.then(|| MadeCells::of(operand, lineage, result)),
            rows_before: u32::try_from(rows_before)
                .unwrap_or_else(|_| unreachable!("a door's rows are numbered within u32")),
            added,
        }
    }
}

/// **A body finished by a door whose gate read what it made**.
#[derive(Debug)]
pub struct FinishedMade<T: crate::AtRestPolicy> {
    /// The finished body, holding the records it was handed and one for
    /// each touch of [`MadeRead::rows`].
    pub body: T::Finished,
    /// What the gate decided of the made cells.
    pub read: MadeRead,
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::MadeCells;
    use crate::Cell;
    use crate::lineage::{Fate, Holders, Lineage, SourceGeometry};
    use crate::test_support::brick;
    use crate::{Body, FaceKey, SolidKey};
    use geom_core::Tol;

    /// Bricks one unit wide, 3 apart along x, as solids of one body.
    fn bricks(n: u32) -> (Body<f64>, Vec<SolidKey>) {
        let at = |k: u32| {
            let x = 3.0 * f64::from(k);
            brick::<f64>((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness())
        };
        let mut body = at(0);
        for k in 1..n {
            crate::graft_disjoint_all_keyed(&mut body, &at(k)).unwrap();
        }
        let solids = body.solids().map(|(s, _)| s).collect();
        (body, solids)
    }

    /// The first faces of the solids `a` and `b`.
    fn a_face_of_each(body: &Body<f64>, [a, b]: [SolidKey; 2]) -> [FaceKey; 2] {
        [a, b].map(|s| body.faces_of_solid(s).unwrap()[0])
    }

    /// `lineage` with face `f` held by face `g`.
    fn held_by(lineage: Lineage, f: FaceKey, g: FaceKey) -> Lineage {
        let by = Holders::of([Cell::Face(g)]).unwrap();
        lineage.with(Cell::Face(f), Fate::Held(by)).unwrap()
    }

    /// **An image is carried where it holds its cell unmoved.** One op says
    /// a face of the first brick is held by a face of a brick that is new in
    /// its result: with its operand's geometry to read against, the image is
    /// elsewhere and is made. An op that hands none kept every cell in
    /// place, so its word is taken. Red where any held image is carried.
    #[test]
    fn a_moved_image_is_made() {
        let (operand, _) = bricks(2);
        let (result, solids) = bricks(3);
        let [f, g] = a_face_of_each(&result, [solids[0], solids[2]]);
        let told = held_by(Lineage::new(), f, g);
        assert!(!MadeCells::of(&operand, &told, &result).made(Cell::Face(g)));
        let read = told.from_source(SourceGeometry::of(&operand));
        assert!(MadeCells::of(&operand, &read, &result).made(Cell::Face(g)));
    }

    /// **A face a merge grew is made**, and so is every edge and vertex
    /// round it; the cells away from it are carried.
    #[test]
    fn a_grown_face_and_the_cells_round_it_are_made() {
        let (body, solids) = bricks(2);
        let faces = body.faces_of_solid(solids[0]).unwrap();
        let grown = faces[0];
        let taken = a_face_of_each(&body, [solids[1], solids[1]])[0];
        let lineage = Lineage::new().through_merges([(Cell::Face(taken), Cell::Face(grown))]);
        let made = MadeCells::of(&body, &lineage, &body);
        assert!(made.made(Cell::Face(grown)));
        for &f in &faces[1..] {
            assert!(!made.made(Cell::Face(f)));
        }
        let round = |v| body.faces_of_vertex(v).unwrap();
        let of_first = body.vertices().map(|(v, _)| v);
        let of_first: Vec<_> = of_first
            .filter(|&v| round(v).iter().any(|f| faces.contains(f)))
            .collect();
        assert_eq!(of_first.len(), 8);
        for v in of_first {
            assert_eq!(made.made(Cell::Vertex(v)), round(v).contains(&grown));
        }
    }

    /// **A gate reads a made cell against the operand's other pieces, and
    /// not against another part of its own**: three bricks, the third a part
    /// of the first. Red where the parts of one solid are read against each
    /// other, or a pair of carried cells is.
    #[test]
    fn the_parts_of_one_piece_are_not_read_against_each_other() {
        let (operand, _) = bricks(2);
        let (result, solids) = bricks(3);
        let [f, part] = a_face_of_each(&result, [solids[0], solids[2]]);
        let other = result.faces_of_solid(solids[1]).unwrap()[0];
        let lineage = held_by(Lineage::new(), f, part).from_source(SourceGeometry::of(&operand));
        let made = MadeCells::of(&operand, &lineage, &result);
        let of = |f| (Cell::Face(f), result.solid_of_face(f));
        assert!(made.made(Cell::Face(part)));
        let kept = result.faces_of_solid(solids[0]).unwrap()[1];
        assert!(!made.reads(of(part), of(kept)), "a part of the same piece");
        assert!(
            made.reads(of(part), of(other)),
            "a made cell and another piece"
        );
        assert!(!made.reads(of(kept), of(other)), "two carried cells");
        assert!(made.undescended().is_empty());
    }

    /// **Of what several runs left, a pair of carried cells is read where no
    /// one operand holds both**: the solids of three runs, a cell of each
    /// carried from A, from B and from both. Two solids of one run are not
    /// read. Red where a cell's operand is not asked.
    #[test]
    fn two_cells_carried_from_two_operands_are_read() {
        let (body, solids) = bricks(4);
        let face = |k: usize| {
            let f = body.faces_of_solid(solids[k]).unwrap()[0];
            (Cell::Face(f), Some(solids[k]))
        };
        let [of_a, of_b, of_both, beside] = [face(0), face(1), face(2), face(3)];
        let carried = [
            (of_a.0, [true, false]),
            (of_b.0, [false, true]),
            (of_both.0, [true, true]),
        ];
        let runs = [vec![solids[0], solids[3]], vec![solids[1]], vec![solids[2]]];
        let made = MadeCells::of_runs(carried.into_iter().collect(), runs);
        assert!(made.reads(of_a, of_b), "no operand holds the two");
        assert!(!made.reads(of_a, of_both), "A holds both");
        assert!(!made.reads(of_b, of_both), "B holds both");
        assert!(made.reads(beside, of_b), "one of them made");
        assert!(!made.reads(beside, of_a), "two solids of one run");
        assert!(made.undescended().is_empty());
    }

    /// **A solid no face of which traces to the operand is said**, once
    /// against each other solid, since none of its pairs is read.
    #[test]
    fn a_solid_of_no_descent_is_said_against_each_other_one() {
        let (operand, _) = bricks(2);
        let (result, solids) = bricks(4);
        let made = MadeCells::of(&operand, &Lineage::new(), &result);
        let new = result.faces_of_solid(solids[2]).unwrap()[0];
        let old = result.faces_of_solid(solids[0]).unwrap()[0];
        let of = |f| (Cell::Face(f), result.solid_of_face(f));
        assert!(!made.reads(of(new), of(old)));
        let mut said: Vec<_> = made
            .undescended()
            .iter()
            .map(|finding| crate::census_uncleared_solids(&result, finding).unwrap())
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        said.sort_unstable();
        let mut want: Vec<_> = [(0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]
            .map(|(a, b): (usize, usize)| (solids[a], solids[b]))
            .map(|(a, b)| (a.min(b), a.max(b)))
            .to_vec();
        want.sort_unstable();
        assert_eq!(said, want);
    }

    /// **An edge or a vertex keeps its material only where every face round
    /// it stays round it, and no other joins them.** One corner of a brick,
    /// held where it was, over a body whose three faces there are stated
    /// otherwise. Red on either half read alone.
    #[test]
    fn a_corner_that_lost_a_face_or_gained_one_is_made() {
        let (body, solids) = bricks(1);
        let (corner, _) = body.vertices().next().unwrap();
        let round = body.faces_of_vertex(corner).unwrap();
        let [_, second, third] = round[..] else {
            panic!("three faces round a brick's corner: {round:?}");
        };
        let all = body.faces_of_solid(solids[0]).unwrap();
        let away = *all.iter().find(|f| !round.contains(f)).unwrap();
        let held = |f, by: &[FaceKey]| {
            let by = Holders::of(by.iter().copied().map(Cell::Face)).unwrap();
            move |lineage: Lineage| lineage.with(Cell::Face(f), Fate::Held(by)).unwrap()
        };
        let made = |lineage| MadeCells::of(&body, &lineage, &body).made(Cell::Vertex(corner));
        assert!(!made(Lineage::new()), "the premise: carried as it stands");
        // The third face went elsewhere, and the second covers its place.
        let lost = held(second, &[second, third])(Lineage::new());
        assert!(made(held(third, &[away])(lost)), "a face round it left");
        // The third face is held by the second, and another took its place.
        assert!(
            made(held(third, &[second])(Lineage::new())),
            "a face that was not round it is"
        );
    }

    /// Every cell of `body` made, and each solid descended from `from`'s
    /// operand solids.
    fn all_made(from: &[(SolidKey, &[SolidKey])]) -> crate::Made {
        let descent = from
            .iter()
            .map(|&(s, of)| (s, of.iter().copied().collect()));
        crate::Made {
            cells: Some(MadeCells {
                carried: std::sync::Arc::default(),
                pieces: std::sync::Arc::new(super::Pieces::Descent(descent.collect())),
            }),
            rows_before: 0,
            added: crate::AddedMaterial::Nothing,
        }
    }

    /// **What a door says its material reaches is handed on whatever the gate
    /// has to read**: with cells to read and with none. Red where a gate with
    /// no cell to read drops it.
    #[test]
    fn what_the_added_material_reaches_is_handed_on_with_or_without_cells() {
        let (body, solids) = bricks(2);
        let face = |s: SolidKey| body.faces_of_solid(s).unwrap()[0];
        let pair = |a, b| crate::AddedPair {
            added: face(a),
            reached: face(b),
        };
        let (sure, unsure) = (pair(solids[0], solids[1]), pair(solids[1], solids[0]));
        let both = all_made(&[(solids[0], &solids[..1]), (solids[1], &solids[1..])]);
        for cells in [None, both.cells] {
            let made = crate::Made {
                cells,
                rows_before: 0,
                added: crate::AddedMaterial::Reaching {
                    overlaps: vec![sure],
                    undecided: vec![unsure],
                },
            };
            let what = made.cells.is_some();
            let read = read(body.clone(), &made);
            assert_eq!(read.overlaps, [sure], "cells {what}");
            assert_eq!(read.undecided, [unsure], "cells {what}");
        }
    }

    /// **An edge that a door names as grown is made**, the faces round it kept.
    /// Red where faces alone are read as grown.
    #[test]
    fn a_grown_edge_is_made() {
        let (body, _) = bricks(1);
        let (edge, _) = body.edges().next().unwrap();
        let grown = Lineage::new().with_grown([Cell::Edge(edge)]);
        assert!(MadeCells::of(&body, &grown, &body).made(Cell::Edge(edge)));
        assert!(!MadeCells::of(&body, &Lineage::new(), &body).made(Cell::Edge(edge)));
    }

    /// **A record on a cell that the door made goes where the materials meet and
    /// the door says so, and refuses where it does not say so**: a wedge whose
    /// edge lies on a base's side and that leans into the base, with the records
    /// of that edge. Leaning off it, the records stay. Red where a record goes
    /// for no stated reason, and where the overlap refuses.
    #[test]
    fn a_record_on_a_made_edge_goes_with_the_overlap_the_door_states() {
        let tol = Tol::witness();
        let ring = |ring: &[(f64, f64)], z: (f64, f64)| {
            crate::test_support::prism_z::<f64>(ring, z.0, z.1, tol).body
        };
        let leaning = |to: (f64, f64), stated: bool| {
            let mut body = ring(
                &[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)],
                (0.0, 1.0),
            );
            let wedge = ring(&[(1.0, 1.0), to, (1.2, 1.5)], (0.2, 0.8));
            crate::graft_disjoint_all_keyed(&mut body, &wedge).unwrap();
            let solids: Vec<SolidKey> = body.solids().map(|(s, _)| s).collect();
            let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let on = |v| (at(v).x - 1.0).abs() < 1e-12 && (at(v).y - 1.0).abs() < 1e-12;
            let ends: Vec<_> = body.vertices().map(|(v, _)| v).filter(|&v| on(v)).collect();
            let edge = body.edges().map(|(e, _)| e).find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                on(a) && on(b)
            });
            let side = body
                .faces_of_solid(solids[0])
                .unwrap()
                .into_iter()
                .find(|&f| {
                    let corners = body
                        .vertices()
                        .filter(|&(v, _)| body.faces_of_vertex(v).unwrap().contains(&f));
                    corners
                        .map(|(v, _)| at(v).y)
                        .all(|y| (y - 1.0).abs() < 1e-12)
                });
            let side = Cell::Face(side.unwrap());
            let cells = ends.iter().copied().map(Cell::Vertex);
            let records = cells.chain([Cell::Edge(edge.unwrap())]).map(|cell| {
                let pair = crate::Contact::new(&body, cell, side).unwrap();
                crate::Cited::new(pair, crate::Cites::decided(0))
            });
            let records: crate::ContactRecords = records.collect();
            assert_eq!(records.len(), 3, "FIXTURE: the edge and its two ends");
            let mut made = all_made(&[(solids[0], &solids[..1]), (solids[1], &solids[1..])]);
            let pair = crate::AddedPair {
                added: body.faces_of_solid(solids[0]).unwrap()[0],
                reached: body.faces_of_solid(solids[1]).unwrap()[0],
            };
            made.added = crate::AddedMaterial::Reaching {
                overlaps: if stated { vec![pair] } else { Vec::new() },
                undecided: Vec::new(),
            };
            let built = crate::finish::Built::of(body).recording(records);
            let read = crate::AtRestBody::validate_made(built, &made, tol);
            read.map(|read| crate::FinishedBody::records(&read.body).len())
        };
        let (into, off) = ((1.5, 0.5), (1.5, 1.2));
        assert_eq!(leaning(into, true), Ok(0), "the overlap answers for it");
        assert!(leaning(into, false).is_err(), "nothing answers for it");
        assert_eq!(leaning(off, true), Ok(3), "a touch stays");
    }

    /// **Two solids are said once**, whichever of them the material was added
    /// to: an overlap in place of what was not decided, and the first of
    /// either.
    #[test]
    fn two_solids_are_one_pair_of_the_added_material() {
        let (body, solids) = bricks(3);
        let face = |s: usize, k: usize| body.faces_of_solid(solids[s]).unwrap()[k];
        let pair = |a: usize, b: usize, k: usize| crate::AddedPair {
            added: face(a, k),
            reached: face(b, k),
        };
        let found = [
            (pair(0, 1, 0), false),
            (pair(1, 0, 0), true),
            (pair(0, 1, 1), true),
            (pair(0, 2, 0), false),
            (pair(2, 0, 1), false),
        ];
        assert_eq!(
            crate::AddedMaterial::reaching(&body, found),
            crate::AddedMaterial::Reaching {
                overlaps: vec![pair(1, 0, 0)],
                undecided: vec![pair(0, 2, 0)],
            }
        );
    }

    /// What the gate reads of `body`, every cell of it made.
    fn read(body: Body<f64>, made: &crate::Made) -> crate::MadeRead {
        crate::AtRestBody::validate_made(crate::finish::Built::of(body), made, Tol::witness())
            .unwrap()
            .read
    }

    /// **A made touch whose sides do not read is said undecided**: a wedge
    /// stands on a base along its edge, and one of its walls leaves the
    /// base's top by an angle in the band, so which side of the top it goes
    /// to is not decided. Red where such a touch is dropped with the old
    /// overlaps.
    #[test]
    fn a_made_touch_whose_sides_do_not_read_is_undecided() {
        let tol = Tol::witness();
        let prism =
            |ring: &[(f64, f64)]| crate::test_support::prism_z::<f64>(ring, 0.0, 1.0, tol).body;
        let wedge_on = |rise: f64| {
            let mut body = prism(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)]);
            let wedge = prism(&[(1.0, 1.0), (2.0, 1.0 + rise), (1.0, 2.0)]);
            crate::graft_disjoint_all_keyed(&mut body, &wedge).unwrap();
            let solids: Vec<SolidKey> = body.solids().map(|(s, _)| s).collect();
            let made = all_made(&[(solids[0], &solids[..1]), (solids[1], &solids[1..])]);
            read(body, &made)
        };
        let clear = wedge_on(0.5);
        assert!(clear.unread.is_empty(), "the premise: {:?}", clear.unread);
        assert!(!clear.rows.is_empty(), "the premise: the edge rests");
        let in_band = wedge_on(3.0 * tol.eps());
        let edge = |x| matches!(x, crate::EntityId::Edge(_));
        assert!(
            in_band.unread.iter().any(|finding| matches!(
                finding,
                crate::ValidationError::CensusUndecidable { a, .. } if edge(*a)
            )),
            "{:?}",
            in_band.unread
        );
    }

    /// **The gate says a solid of no descent**, which none of its reads
    /// covers.
    #[test]
    fn the_gate_says_a_solid_of_no_descent() {
        let (body, solids) = bricks(2);
        let made = all_made(&[(solids[0], &solids[..1]), (solids[1], &[])]);
        let said = made.cells.as_ref().unwrap().undescended();
        assert_eq!(said.len(), 1);
        assert_eq!(read(body, &made).unread, said);
    }
}
