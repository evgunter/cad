//! What reading one pair of cells found, and where a reading that names
//! no cell puts a decision the band could not call.

use geom_core::Indeterminate;

use crate::entity::EntityId;
use crate::validate::{CensusSubject, CensusUnsupportedCause, ValidationError};

/// **Where a reading pushes a decision the band could not call.**
///
/// A reading of points and carriers names no cell, so it can only hand on
/// the cause. Its caller says what was being read: a pair of cells
/// ([`PairFindings`]), or two segments no body holds (a plain list).
pub(super) trait TakesUndecided {
    /// Takes `cause`, the diagnostic of the decision that escalated.
    fn undecided(&mut self, cause: Indeterminate);
}

impl TakesUndecided for Vec<Indeterminate> {
    fn undecided(&mut self, cause: Indeterminate) {
        self.push(cause);
    }
}

/// **What the census found reading one pair of cells**, which are the pair
/// an escalation and an unread cell are reported on.
#[derive(Debug)]
pub(super) struct PairFindings {
    pair: (EntityId, EntityId),
    found: Vec<ValidationError>,
}

impl PairFindings {
    /// Nothing found yet of `a` against `b`.
    pub(super) fn of(a: EntityId, b: EntityId) -> Self {
        Self {
            pair: (a, b),
            found: Vec::new(),
        }
    }

    /// Nothing found yet of two null faces: the pair of a row that reads
    /// what was found and not of what.
    #[cfg(test)]
    pub(super) fn stand_in() -> Self {
        let null = EntityId::Face(crate::entity::FaceKey::default());
        Self::of(null, null)
    }

    /// Nothing found yet of this same pair: what a reading that may be
    /// dropped pushes to.
    pub(super) fn again(&self) -> Self {
        Self::of(self.pair.0, self.pair.1)
    }

    pub(super) fn push(&mut self, finding: ValidationError) {
        self.found.push(finding);
    }

    /// `cell` could not be read, for `cause`, on the way to deciding the
    /// pair.
    pub(super) fn unread(&mut self, cell: EntityId, cause: CensusUnsupportedCause) {
        let (a, b) = self.pair;
        self.push(ValidationError::CensusUnsupported {
            subject: CensusSubject::CellOfPair { cell, a, b },
            cause,
        });
    }

    pub(super) fn extend(&mut self, findings: impl IntoIterator<Item = ValidationError>) {
        self.found.extend(findings);
    }

    pub(super) fn retain(&mut self, keep: impl FnMut(&ValidationError) -> bool) {
        self.found.retain(keep);
    }

    pub(super) fn found(&self) -> &[ValidationError] {
        &self.found
    }

    pub(super) fn is_empty(&self) -> bool {
        self.found.is_empty()
    }

    pub(super) fn len(&self) -> usize {
        self.found.len()
    }
}

impl TakesUndecided for PairFindings {
    fn undecided(&mut self, cause: Indeterminate) {
        let (a, b) = self.pair;
        self.push(ValidationError::CensusEscalated { a, b, cause });
    }
}

impl IntoIterator for PairFindings {
    type Item = ValidationError;
    type IntoIter = std::vec::IntoIter<ValidationError>;

    fn into_iter(self) -> Self::IntoIter {
        self.found.into_iter()
    }
}
