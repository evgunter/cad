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

// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::Cell;
use crate::body::Body;
use crate::entity::{FaceKey, SolidKey};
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
/// A cell is *carried* where it lies within one cell of the operand: an
/// image that holds that cell unmoved, a copy of it included, or a piece of
/// a divided cell on that cell's carrier. What two carried cells do to each
/// other, the operand's cells already did, so no gate reads that pair
/// again. Every other cell is *made*: one the
/// door minted, moved, or grew by a merge.
///
/// A cell read as made that was carried costs a reading; the other way
/// about loses a meeting. So a cell the lineage does not show to be
/// carried is made.
#[derive(Clone, Debug)]
pub(crate) struct MadeCells {
    carried: Arc<BTreeSet<Cell>>,
    descent: Arc<SolidDescent>,
}

impl MadeCells {
    /// What `lineage` made of `operand` in `result`.
    pub(crate) fn of<T: Real>(operand: &Body<T>, lineage: &Lineage, result: &Body<T>) -> Self {
        let source = SourceGeometry::of(operand);
        // An op that states no source kept every cell it holds or divides
        // where it was, copies of it included, as the record carry relies
        // on ([`Lineage::from_source`]).
        let kept = lineage.source().is_none();
        let mut carried = BTreeSet::new();
        for cell in cells(operand) {
            match lineage.fate(cell) {
                Fate::Held(by) => carried.extend(
                    by.cells()
                        .iter()
                        .map(|&image| lineage.joined(image))
                        .filter(|&image| kept || source.holds_as(cell, image, result)),
                ),
                Fate::Divided(division) => carried.extend(
                    division
                        .pieces
                        .iter()
                        .map(|&piece| lineage.joined(piece))
                        .filter(|&piece| kept || source.on_carrier_of(cell, piece, result)),
                ),
                Fate::Removed => {}
            }
        }
        for grown in lineage.grown() {
            carried.remove(&grown);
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
            carried: Arc::new(carried),
            descent: Arc::new(descent),
        }
    }

    /// Which operand solids each solid of the result descends from.
    pub(crate) fn descent(&self) -> &SolidDescent {
        &self.descent
    }

    /// Whether the door made `cell`.
    pub(crate) fn made(&self, cell: Cell) -> bool {
        !self.carried.contains(&cell)
    }

    /// **Whether the door's gate reads this pair**, each cell with the
    /// solid it is of: at least one cell of them made, of two solids that
    /// descend from different solids of the operand. What the parts of one
    /// operand solid do to each other is that solid's own, which this gate
    /// does not ask; nor does it ask of a solid whose descent does not
    /// read.
    pub(crate) fn reads(
        &self,
        (x, of_x): (Cell, Option<SolidKey>),
        (y, of_y): (Cell, Option<SolidKey>),
    ) -> bool {
        let of =
            |solid: Option<SolidKey>| self.descent.get(&solid?).filter(|from| !from.is_empty());
        let apart = matches!((of(of_x), of(of_y)), (Some(a), Some(b)) if a.is_disjoint(b));
        apart && (self.made(x) || self.made(y))
    }
}

/// Every vertex, edge and face of `body`.
fn cells<T: Real>(body: &Body<T>) -> impl Iterator<Item = Cell> + '_ {
    body.vertices()
        .map(|(v, _)| Cell::Vertex(v))
        .chain(body.edges().map(|(e, _)| Cell::Edge(e)))
        .chain(body.faces().map(|(f, _)| Cell::Face(f)))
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
    /// Which operand solids each solid of the result descends from, where
    /// both hold two or more: every pair of solids that share none was
    /// read here, or carried whole. Empty where the gate read nothing.
    pub descent: SolidDescent,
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
}

impl Made {
    /// What `lineage` made of `operand` in `result`, by a door that lists
    /// `rows_before` rows ahead of its gate's.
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
    ) -> Self {
        let several = [operand, result]
            .iter()
            .all(|body| body.solids().nth(1).is_some());
        Self {
            cells: several.then(|| MadeCells::of(operand, lineage, result)),
            rows_before: u32::try_from(rows_before)
                .unwrap_or_else(|_| unreachable!("a door's rows are numbered within u32")),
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
