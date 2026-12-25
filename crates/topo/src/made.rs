//! **What a door made, cell by cell** (`docs/DESIGN.md`
//! `[topology.tiers]`, "An op answers only for what it made").
//!
//! [`MadeCells`] is the one reader of it, for every door that hands back
//! a body it changed: from the operand, the door's [`Lineage`] and the
//! result, which of the result's cells the door **carried** and which it
//! **made**. The door's gate reads the made cells once against the
//! result's other solids ([`crate::AtRestPolicy::finish_made`]) and
//! hands back what it decided as a [`MadeRead`].

use std::collections::BTreeSet;
use std::sync::Arc;

use geom_core::Real;

// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::Cell;
use crate::body::Body;
use crate::entity::SolidKey;
use crate::lineage::{Fate, Lineage, SourceGeometry};
use crate::validate::ValidationError;

/// **The cells of a result its door made.**
///
/// A cell is *carried* where it lies within one cell of the operand: an
/// image that holds that cell's geometry unchanged, or a piece of a
/// divided cell on that cell's carrier. What two carried cells of
/// different solids do to each other, the operand's cells already did,
/// so no gate reads that pair again. Every other cell is *made*: one the
/// door minted, moved, or grew by a merge.
///
/// A cell read as made that was carried costs a reading; the other way
/// about loses a meeting. So a cell the lineage does not show to be
/// carried is made.
#[derive(Clone, Debug)]
pub(crate) struct MadeCells {
    carried: Arc<BTreeSet<Cell>>,
}

impl MadeCells {
    /// What `lineage` made of `operand` in `result`.
    pub(crate) fn of<T: Real>(operand: &Body<T>, lineage: &Lineage, result: &Body<T>) -> Self {
        let source = SourceGeometry::of(operand);
        let mut carried = BTreeSet::new();
        for cell in cells(operand) {
            match lineage.fate(cell) {
                Fate::Held(by) => carried.extend(
                    by.cells()
                        .iter()
                        .map(|&image| lineage.joined(image))
                        .filter(|&image| source.holds_as(cell, image, result)),
                ),
                Fate::Divided(division) => carried.extend(
                    division
                        .pieces
                        .iter()
                        .map(|&piece| lineage.joined(piece))
                        .filter(|&piece| source.on_carrier_of(cell, piece, result)),
                ),
                Fate::Removed => {}
            }
        }
        for grown in lineage.grown() {
            carried.remove(&grown);
        }
        Self {
            carried: Arc::new(carried),
        }
    }

    /// Whether the door made `cell`.
    pub(crate) fn made(&self, cell: Cell) -> bool {
        !self.carried.contains(&cell)
    }

    /// **Whether the door's gate reads this pair**, each cell with the
    /// solid it is of: two solids', at least one cell of them made.
    pub(crate) fn reads(
        &self,
        (x, of_x): (Cell, Option<SolidKey>),
        (y, of_y): (Cell, Option<SolidKey>),
    ) -> bool {
        of_x != of_y && (self.made(x) || self.made(y))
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
/// result's other solids** ([`crate::AtRestPolicy::finish_made`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MadeRead {
    /// The touches it recorded, in the order it decided them
    /// ([`crate::DecisionSite::CensusAtRest`]), in the result's keys. The
    /// record of each cites it by its place among the door's rows, these
    /// following the door's own coincidences.
    pub rows: Vec<crate::OwnRow>,
    /// The pairs it could not read. None refuses the door.
    pub unread: Vec<ValidationError>,
}

/// **What a door hands its gate beside the body** where the gate reads
/// what it made ([`crate::AtRestPolicy::finish_made`]).
#[derive(Clone, Debug)]
pub struct Made {
    /// The cells it made; `None` for a result of one solid or none, where
    /// they meet no other.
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
        // A gate reads them between two solids alone.
        let several = result.solids().nth(1).is_some();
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
