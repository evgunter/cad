//! **Which of the records that a door carried stand on what it made.**
//!
//! A door that adds material carries a record onto an edge or a vertex that it
//! made: the touch is there still, but what its material does beside it the
//! carry does not read. The door's gate reads each such cell afresh against the
//! operand's other pieces ([`super::census_of_made`]), and its answer is the
//! one that a union with the finished body would have.

// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::Cell;
use crate::{Body, SolidKey};
use geom_core::{Band, Bounds, Decide, Tol};

/// **`built` less each touch on an edge or a vertex that the door made which the
/// gate's reading of that cell does not find**: the materials meet there, which
/// is an overlap of what the door added, or a rest of two faces holds it, which
/// is recorded by itself. Every other record stays.
///
/// One is let go only where that reason is there to see: where the door says
/// that the two solids overlap or may, or where a rest of two of their faces is
/// on record. Where a pair of the two did not read, which the gate says, one
/// that its confirm stands by stays.
///
/// This is a reading of its own and not the one that the gate then records
/// from: that one runs beside records that are confirmed, and which of these
/// are is what this one finds.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the census's BVH pre-filter,
// spatial-index driver code over the C10 tree
pub(crate) fn less_what_the_gate_reads_otherwise<
    T: Decide + crate::props::AtRestPolicy + Bounds,
>(
    mut built: crate::finish::Built<T>,
    made: &crate::Made,
    (band, tol): (Band, Tol),
    region: Option<T::RegionLane>,
) -> crate::finish::Built<T> {
    let crate::AddedMaterial::Reaching {
        overlaps,
        undecided,
    } = &made.added
    else {
        return built;
    };
    let Some(cells) = &made.cells else {
        return built;
    };
    let body: &Body<T> = &built.body;
    let solids_of = |pair: [Cell; 2]| -> Option<[SolidKey; 2]> {
        let [a, b] = pair.map(|cell| super::census_cell_solid(body, cell));
        let (a, b) = (a?, b?);
        Some([a.min(b), a.max(b)])
    };
    let on_a_made_bound = |pair: [Cell; 2]| {
        let of = |cell| (cell, super::census_cell_solid(body, cell));
        let bound = |cell: &Cell| !matches!(cell, Cell::Face(_)) && cells.made(*cell);
        pair.iter().any(bound) && cells.reads(of(pair[0]), of(pair[1]))
    };
    let rows = built.records.rows();
    let asked: Vec<bool> = (rows.iter())
        .map(|row| on_a_made_bound(row.record.cells()))
        .collect();
    if !asked.contains(&true) {
        return built;
    }
    let others = || rows.iter().zip(&asked).filter(|(_, asked)| !**asked);
    let confirmed = others().count();
    let group: std::collections::BTreeMap<SolidKey, u32> =
        body.solids().map(|(solid, _)| solid).zip(0..).collect();
    let read = super::record_at_rest(
        body,
        &others().map(|(row, _)| row.clone()).collect(),
        |held| super::census_of_made(body, (held, confirmed), band, tol, region, cells),
        &|solid| group.get(&solid).copied(),
        band,
    );
    let said = |of: [SolidKey; 2]| {
        let pair = |p: &crate::AddedPair| solids_of([p.added, p.reached].map(Cell::Face));
        let by_the_door = overlaps
            .iter()
            .chain(undecided)
            .any(|p| pair(p) == Some(of));
        let rests = others().map(|(row, _)| row).chain(read.records.rows());
        let rests = rests.map(|row| row.record.cells());
        let mut rests = rests.filter(|pair| matches!(pair, [Cell::Face(_), Cell::Face(_)]));
        by_the_door || rests.any(|pair| solids_of(pair) == Some(of))
    };
    let left = |of: [SolidKey; 2]| {
        read.findings.iter().any(|finding| {
            let pair = super::census_finding_solids(body, finding);
            pair.is_some_and(|(a, b)| [a.min(b), a.max(b)] == of)
        })
    };
    // Beside a pair of the two that did not read, the record may be right: it
    // goes only where the gate's confirm would refuse the body for it. What the
    // confirm refuses without it is no word on it.
    let confirm = |rows: crate::ContactRecords| super::confirm_only(body, &rows, band, region);
    let without = geom_core::work::OnceHere::new();
    let without = || {
        without.get_or_init(|| {
            let rows = others().map(|(row, _)| row.clone());
            confirm(rows.collect()).refused
        })
    };
    let refused = |row: &crate::Cited<crate::Contact>| {
        let beside = others().map(|(row, _)| row.clone());
        let read = confirm(beside.chain([row.clone()]).collect());
        read.refused.iter().any(|of| !without().contains(of))
    };
    let let_go = |row: &crate::Cited<crate::Contact>| {
        let pair = row.record.cells();
        let mut found = read.records.rows().iter().map(|row| row.record.cells());
        !found.any(|found| found == pair)
            && solids_of(pair).is_some_and(|of| said(of) && (!left(of) || refused(row)))
    };
    let stays = rows.iter().zip(&asked);
    let stays = stays.filter(|(row, asked)| !**asked || !let_go(row));
    let records = stays.map(|(row, _)| row.clone()).collect();
    built.records = records;
    built
}
