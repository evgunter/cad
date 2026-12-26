//! **A zero-width replay records alike with the read door open or shut**
//! (ERROR-DESIGN E6, and the door's opening predicate in
//! `geom_core::sym::read`): at the nominal no parameter has width, so no
//! margin's expression reaches a moving one and the door never opens;
//! the box lane's record is the plain lane's whether `read_door` is on or
//! off. A row per corpus witness, driven as
//! `the_lanes_record_alike_at_the_nominal_interval` drives it, so the
//! documents run in parallel. Red where the door opens by anything but a
//! moving parameter in the margin's expression.
//!
//! **Why this file**: each row replays its witness's lanes twice, so it
//! costs what `the_lanes_record_alike_at_the_nominal_interval`'s row of
//! the same witness costs, twice. The two slowest witnesses (`cut_cylinder`
//! 4,282 s and `die_composed_tour` 1,176 s on the hosted slow set, against
//! 2,446 s and 684 s for that file's single-lane rows of them) have a file
//! of their own (`a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval`), so a PR that edits this file or that one runs
//! only its own rows; the slowest row here is `vessel`, 130 s hosted.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use editor_core::test_support::lanes_at_the_nominal;
use editor_core::{
    AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, ProfileDoc, VarRef, analyzed_box,
    apply,
};
use geom_core::Tol;

use crate::corpus::{self, CorpusDoc};

/// `doc` with its first continuous variable given a band, so the
/// drive's box holds it as an axis; the replay is at zero width. The
/// same as `the_lanes_record_alike_at_the_nominal_interval`'s, so these
/// rows drive each witness as its rows there do; a copy, so that an edit
/// here runs neither that file's rows nor theirs here.
fn driven(doc: &ProfileDoc) -> ProfileDoc {
    let Some((var, value)) = doc.free_vars().find_map(|(id, free)| match free {
        FreeVar::Continuous { value, .. } => Some((id, *value)),
        _ => None,
    }) else {
        return doc.clone();
    };
    let half = value.abs().max(1.0) * 1e-3;
    let edit = DocEdit::SetVarDistribution {
        var: VarRef::Id(var),
        distribution: Some(Distribution::Band {
            lo: -half,
            hi: half,
        }),
    };
    apply(doc, &edit, Tol::witness())
        .unwrap_or_else(|e| panic!("a band applies: {e:?}"))
        .doc
}

/// `d`'s box lane records alike at the nominal with the door open and
/// shut, or refuses alike.
pub(crate) fn records_alike(d: &CorpusDoc) {
    let tol = Tol::witness();
    let mut shut = DriveConfig::default();
    shut.symbolic.rules.read_door = false;
    let doc = driven(&d.doc);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let open = lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), tol);
    let closed = lanes_at_the_nominal(&doc, &analyzed, &shut, tol);
    match (open, closed) {
        (Ok(open), Ok(closed)) => {
            let (open, closed) = (&open.vectors[1].rows, &closed.vectors[1].rows);
            let first = (0..open.len().max(closed.len())).find(|&k| open.get(k) != closed.get(k));
            assert!(
                first.is_none(),
                "{}: the zero-width replay records otherwise with the read door open, first at row {first:?}: shut {:?}, open {:?}",
                d.name,
                first.and_then(|k| closed.get(k)),
                first.and_then(|k| open.get(k)),
            );
        }
        (Err(open), Err(closed)) => assert_eq!(
            format!("{open:?}"),
            format!("{closed:?}"),
            "{}: the witness refuses otherwise with the read door open",
            d.name
        ),
        (open, closed) => panic!(
            "{}: the witness builds with the door open or shut only: open {:?}, shut {:?}",
            d.name,
            open.err(),
            closed.err()
        ),
    }
}

/// A row per document, and the names of the documents they drive.
macro_rules! rows {
    ($($name:ident: $doc:expr;)*) => {
        $(
            #[test]
            fn $name() {
                records_alike(&$doc);
            }
        )*

        /// The documents the rows above drive, by name.
        pub(crate) fn rowed() -> BTreeSet<&'static str> {
            [$($doc.name),*].into_iter().collect()
        }
    };
}
pub(crate) use rows;

rows! {
    die: corpus::die::document();
    corner_table: corpus::table::document();
    heat_sink: corpus::heatsink::document();
    crossing_slots: corpus::slots::document();
    nested_islands_105: corpus::islands::document_105();
    nested_islands_106_depth1: corpus::islands::document_106_depth1();
    nested_islands_106_depth2: corpus::islands::document_106_depth2();
    declared_tangency: corpus::tangency::document();
    kitchen_sink: corpus::sink::document();
    measured_web: corpus::measured_web::document();
    boss_union: corpus::boss::document();
    die_fillet: corpus::die_fillet::document();
    die_chamfer: corpus::die_chamfer::document();
    die_pips: corpus::die_pips::document();
    heat_sink_fins: corpus::heatsink_union::document();
    die_tool: corpus::die_tool::document();
    face_sketch: corpus::face_sketch::document();
    part_select: corpus::part_select::document();
    symmetric_plate: corpus::symmetric_plate::document();
    loft_prism: corpus::loft_prism::document();
    die_composed: corpus::die_composed::document();
    plate_param: corpus::plate_param::document();
    kiss_carry: corpus::kiss_carry::document();
    tube_ring: corpus::tube_ring::document();
    tube_arc: corpus::tube_arc::document();
    hollow_tube_elbow: corpus::hollow_tube_elbow::document();
    hollow_tube_ring: corpus::hollow_tube_ring::document();
    reshaped_rod: corpus::reshaped_rod::document();
    pin_in_bore: corpus::pin_in_bore::document();
    axis_projection: corpus::axis_projection::document();
    blocks_on_one_floor: corpus::blocks_on_one_floor::document();
    path_sweeps: corpus::path_sweeps::document();
    revolves_on_one_axis: corpus::revolves_on_one_axis::document();
    cup: corpus::cup::document();
    vessel: corpus::vessel::document();
    drafted_box: corpus::drafted_box::document();
    imported_cube: corpus::imported_cube::document();
}

/// **The rows here and in `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval` drive every corpus document**, and `cup`,
/// `vessel`, `drafted_box` and `imported_cube`, which hold the kinds the registry cannot (as
/// `the_lanes_record_alike_at_the_nominal_interval`'s witnesses add them).
#[test]
fn every_corpus_document_has_a_row() {
    let mut docs = corpus::documents();
    docs.extend([
        corpus::cup::document(),
        corpus::vessel::document(),
        corpus::drafted_box::document(),
        corpus::imported_cube::document(),
    ]);
    let docs: BTreeSet<_> = docs.iter().map(|d| d.name).collect();
    let mut rowed = rowed();
    rowed.extend(
        crate::a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::rowed(),
    );
    assert_eq!(rowed, docs);
}
