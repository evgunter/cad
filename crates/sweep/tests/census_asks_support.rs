//! **What tier 3′ asks for, and what it leaves**, for the rows that put a
//! body's touches on record as the census names them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::{Body, Cell, EntityId, ValidationError};

/// The gate's findings on `body` with `held` on record, and then with every
/// record that it asks for put there until it asks for no other: what is left,
/// and what was asked for.
pub(crate) fn with_all_asked_for(
    body: &Body<f64>,
    held: &[(Cell, Cell)],
) -> (Vec<ValidationError>, Vec<(Cell, Cell)>) {
    let mut asked = vec![];
    loop {
        let on_record = held.iter().chain(&asked).copied();
        let records = topo::test_support::records(body, on_record);
        let found = topo::validate_pseudomanifold(body, &records, Tol::witness())
            .err()
            .unwrap_or_default();
        let more: Vec<_> = (found.iter())
            .filter_map(topo::census_contact_row)
            .map(|row| (row.cells[0], row.cells[1]))
            .filter(|cells| !held.contains(cells) && !asked.contains(cells))
            .collect();
        if more.is_empty() {
            return (found, asked);
        }
        asked.extend(more);
    }
}

/// The pairs in reach that `found` leaves unread, sorted: two faces by the
/// kinds of their carriers, two solids as such.
pub(crate) fn unread(body: &Body<f64>, found: &[ValidationError]) -> Vec<String> {
    let kind = |x: EntityId| match x {
        EntityId::Face(f) => format!("{:?}", body.face_surface(f).unwrap().kind()),
        EntityId::Solid(_) => "Solid".to_owned(),
        x => format!("{x:?}"),
    };
    let mut out: Vec<_> = (found.iter())
        .filter_map(|e| match e {
            ValidationError::CensusUndecidable { a, b, .. } => {
                let mut pair = [kind(*a), kind(*b)];
                pair.sort();
                Some(pair.join("-"))
            }
            _ => None,
        })
        .collect();
    out.sort();
    out
}

/// `found` without what [`unread`] names.
pub(crate) fn read(mut found: Vec<ValidationError>) -> Vec<ValidationError> {
    found.retain(|e| !matches!(e, ValidationError::CensusUndecidable { .. }));
    found
}
