//! **The two lanes record alike at the nominal** (ERROR-DESIGN E6): a
//! drive's `f64` witness and its replay on the zero-width box at the
//! nominal, at the scalar the drive's leaves run at, hold equal
//! certifying vectors, checks included. A leaf certifies when its record
//! equals the witness's, so a difference here is a leaf at its own
//! witness that cannot certify.
//!
//! The witnesses are the corpus's documents, each driven over its first
//! continuous variable, so every node kind a document can evaluate is
//! among them ([`the_witnesses_hold_every_node_kind_a_document_evaluates`]).
//! One test per document, each holding the first difference its
//! witness records today beside the open row of its cause, or none: red
//! on any other difference, and on a listed one that stops differing, so
//! the list of documents only shrinks. The tour's drives are held the
//! same way in `demos/tour`.
//!
//! What it does not hold: a document is driven over its first
//! continuous variable only, so a difference that only another
//! variable's box brings out is not seen; and a listed document pins
//! its first difference only, so a second cause behind it stays green
//! until the first is repaired.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use editor_core::resolve::{RecordStep, RunStatus};
use editor_core::test_support::{Lanes, lanes_at_the_nominal};
use editor_core::{
    AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, ProfileDoc, VarRef, analyzed_box,
    apply,
};
use geom_core::Tol;

use crate::corpus::{self, CorpusDoc};

/// The row that holds the shell's cavity gate, asked at the box lane
/// alone.
const CAVITY: &str = "work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md";

/// The row that holds the narrow phase's axis set read by a key that
/// rounding moves.
const AXIS_KEY: &str = "work/boxes/the-narrow-phases-axis-key-drops-duplicate-normals-by-exact-bracket-so-the-lanes-read-different-axis-sets.md";

/// The first difference a witness records, as `(the f64 lane's entry,
/// the box lane's)`, and the row that holds its cause.
type Listed = Option<(&'static str, &'static str, &'static str)>;

/// `doc` with its first continuous variable given a band, so the
/// drive's box holds it as an axis. The band's width is the box's and
/// not the replay's: the replay is at zero width.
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

/// One run's entry where the two records first differ: a decision with
/// its sign and role, a candidate by the query that handed it on, or the
/// record's end and the node's standing.
fn entry(step: Option<RecordStep>, standing: RunStatus) -> String {
    match step {
        Some(RecordStep::Decision(v)) => format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role),
        Some(RecordStep::Candidate { site, .. }) => format!("candidate:{}", site.name),
        None => format!("end:{standing:?}"),
    }
}

/// What the comparison of the first differing node's records names, as
/// `(f64's entry, the box lane's)`; `None` where the vectors are equal.
///
/// The gate is the certificate's, equal certifying vectors (E6), which
/// leave the candidate marks out: a mark is not scalar-independent, so
/// the box lane's queries can hand on candidates the `f64` witness
/// prunes and decide nothing about them. The naming reads the whole
/// record, marks included ([`editor_core::resolve::FirstDifference`]),
/// since a difference the gate found may first show as a candidate.
fn named(lanes: &Lanes) -> Option<(String, String)> {
    let (_, compared) = lanes.first?;
    let (a, b) = compared.standings;
    Some(match compared.records {
        None => ("no record".to_owned(), "no record".to_owned()),
        Some(records) => match records.first {
            Some(first) => (entry(first.old, a), entry(first.new, b)),
            None => (entry(None, a), entry(None, b)),
        },
    })
}

/// Holds `d`'s witness to `listed`.
fn holds(d: &CorpusDoc, listed: Listed) {
    let doc = driven(&d.doc);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let lanes = lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("{}: the witness builds: {e:?}", d.name));
    let found = named(&lanes);
    if let Some((_, _, row)) = listed {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(
            root.join(row).is_file(),
            "{}: the listed difference cites {row}, which is no row",
            d.name
        );
    }
    let listed = listed.map(|(a, b, _)| (a.to_owned(), b.to_owned()));
    assert_eq!(
        found, listed,
        "{}: the two lanes' first difference at the nominal (f64's entry, the box lane's) is \
         not the listed one; a listed one that went away is struck from its test",
        d.name
    );
}

/// A test per document, holding its first difference.
macro_rules! witnesses {
    ($($name:ident: $doc:expr => $listed:expr;)*) => {
        $(
            #[test]
            fn $name() {
                holds(&$doc, $listed);
            }
        )*

        /// The documents the tests above drive, by name.
        fn held() -> BTreeSet<&'static str> {
            [$($doc.name),*].into_iter().collect()
        }
    };
}

witnesses! {
    die: corpus::die::document() => None;
    corner_table: corpus::table::document() => None;
    heat_sink: corpus::heatsink::document() => None;
    crossing_slots: corpus::slots::document() => None;
    nested_islands_105: corpus::islands::document_105() => None;
    nested_islands_106_depth1: corpus::islands::document_106_depth1() => None;
    nested_islands_106_depth2: corpus::islands::document_106_depth2() => None;
    declared_tangency: corpus::tangency::document() => None;
    kitchen_sink: corpus::sink::document() => None;
    cut_cylinder: corpus::cut_cylinder::document() => None;
    measured_web: corpus::measured_web::document() => None;
    boss_union: corpus::boss::document() => None;
    die_fillet: corpus::die_fillet::document() => None;
    die_chamfer: corpus::die_chamfer::document() => None;
    die_pips: corpus::die_pips::document() => None;
    heat_sink_fins: corpus::heatsink_union::document() => None;
    die_tool: corpus::die_tool::document() => None;
    face_sketch: corpus::face_sketch::document() => None;
    part_select: corpus::part_select::document() => None;
    symmetric_plate: corpus::symmetric_plate::document() => None;
    loft_prism: corpus::loft_prism::document() => None;
    die_composed: corpus::die_composed::document() => None;
    die_composed_tour: corpus::die_composed_tour::document() => None;
    plate_param: corpus::plate_param::document() => None;
    kiss_carry: corpus::kiss_carry::document() => None;
    tube_ring: corpus::tube_ring::document() => None;
    tube_arc: corpus::tube_arc::document() => None;
    hollow_tube_elbow: corpus::hollow_tube_elbow::document() => None;
    hollow_tube_ring: corpus::hollow_tube_ring::document() => None;
    reshaped_rod: corpus::reshaped_rod::document() => None;
    pin_in_bore: corpus::pin_in_bore::document() => None;
    axis_projection: corpus::axis_projection::document() => Some((
        "bool_pair_axis:Positive:Choice", "bool_pair_gap:Negative:Choice", AXIS_KEY,
    ));
    blocks_on_one_floor: corpus::blocks_on_one_floor::document() => None;
    path_sweeps: corpus::path_sweeps::document() => None;
    revolves_on_one_axis: corpus::revolves_on_one_axis::document() => None;
    cup: corpus::cup::document() => Some((
        "offset_chart_motion:Zero:Choice", "session_box_reach:Positive:Choice", CAVITY,
    ));
    vessel: corpus::vessel::document() => Some((
        "props_sphere_circle_on:Zero:Choice", "session_box_reach:Positive:Choice", CAVITY,
    ));
}

/// **The witnesses hold every node kind a document evaluates**: the
/// corpus's roster less the kinds no document evaluates. Every registry
/// document is driven above, and `cup` and `vessel` hold the `Shell`s
/// the registry cannot.
#[test]
fn the_witnesses_hold_every_node_kind_a_document_evaluates() {
    let mut docs = corpus::documents();
    docs.extend([corpus::cup::document(), corpus::vessel::document()]);
    let names: BTreeSet<_> = docs.iter().map(|d| d.name).collect();
    assert_eq!(
        names,
        held(),
        "every corpus document's witness is held, and no other"
    );
    let kinds: BTreeSet<_> = docs
        .iter()
        .flat_map(|d| {
            d.doc
                .ids()
                .into_iter()
                .filter_map(|id| d.doc.node(id).map(corpus::node_kind))
                .collect::<Vec<_>>()
        })
        .collect();
    let missing: Vec<_> = corpus::NODE_KINDS
        .iter()
        .filter(|k| !corpus::NEVER_EVALUATES.contains(k) && !kinds.contains(*k))
        .collect();
    assert!(missing.is_empty(), "no witness holds a {missing:?} node");
}

/// **A zero-width replay records alike with the read door open or shut**
/// (ERROR-DESIGN E6, and the door's opening predicate in
/// `geom_core::sym::read`): at the nominal no parameter has width, so no
/// margin's expression reaches a moving one and the door never opens;
/// the box lane's record is the plain lane's whether `read_door` is on or
/// off. A row per corpus witness, driven as the tests above drive it, so
/// the documents run in parallel. Red where the door opens by anything
/// but a moving parameter in the margin's expression.
mod zero_width_door {
    use super::*;

    /// `d`'s box lane records alike at the nominal with the door open and
    /// shut, or refuses alike.
    fn records_alike(d: &CorpusDoc) {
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
                let first =
                    (0..open.len().max(closed.len())).find(|&k| open.get(k) != closed.get(k));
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

    /// A row per document.
    macro_rules! rows {
        ($($name:ident: $doc:expr;)*) => {
            $(
                #[test]
                fn $name() {
                    records_alike(&$doc);
                }
            )*

            /// The documents the rows above drive, by name.
            fn rowed() -> BTreeSet<&'static str> {
                [$($doc.name),*].into_iter().collect()
            }
        };
    }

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
        cut_cylinder: corpus::cut_cylinder::document();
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
        die_composed_tour: corpus::die_composed_tour::document();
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
    }

    /// **The rows above drive every corpus document**, and `cup` and
    /// `vessel`, which hold the `Shell`s the registry cannot (as the
    /// witnesses above add them).
    #[test]
    fn every_corpus_document_has_a_row() {
        let mut docs = corpus::documents();
        docs.extend([corpus::cup::document(), corpus::vessel::document()]);
        let docs: BTreeSet<_> = docs.iter().map(|d| d.name).collect();
        assert_eq!(rowed(), docs);
    }
}
