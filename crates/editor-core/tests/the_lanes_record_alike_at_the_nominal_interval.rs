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

use editor_core::test_support::lanes_at_the_nominal;
use editor_core::{
    AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, ProfileDoc, VarRef, VerdictRow,
    VerdictVector, analyzed_box, apply,
};
use geom_core::Tol;

use crate::corpus::{self, CorpusDoc};

/// The open row the logging pairs at one point belong to, traced or
/// not.
const TWO_LANES: &str =
    "work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md";

/// The row that holds the cup's point replay parting from its witness.
const CUP: &str = "work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md";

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

/// One entry of a record: a decision with its sign and role, or the
/// record's end and the node's standing.
fn entry(row: Option<&VerdictRow>, step: usize) -> String {
    match row {
        None => "no row".to_owned(),
        Some(row) => row.verdicts.get(step).map_or_else(
            || format!("end:{:?}", row.outcome),
            |v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role),
        ),
    }
}

/// The first difference of two vectors, as `(f64's entry, the box
/// lane's)`; `None` where they are equal.
fn first_difference(theirs: &VerdictVector, ours: &VerdictVector) -> Option<(String, String)> {
    let rows = theirs.rows.len().max(ours.rows.len());
    let k = (0..rows).find(|&k| theirs.rows.get(k) != ours.rows.get(k))?;
    let (a, b) = (theirs.rows.get(k), ours.rows.get(k));
    let step = match (a, b) {
        (Some(a), Some(b)) => a
            .verdicts
            .iter()
            .zip(&b.verdicts)
            .position(|(x, y)| x != y)
            .unwrap_or(a.verdicts.len().min(b.verdicts.len())),
        _ => 0,
    };
    Some((entry(a, step), entry(b, step)))
}

/// Holds `d`'s witness to `listed`.
fn holds(d: &CorpusDoc, listed: Listed) {
    let doc = driven(&d.doc);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let [theirs, ours] =
        lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness())
            .unwrap_or_else(|e| panic!("{}: the witness builds: {e:?}", d.name));
    let found = first_difference(&theirs, &ours);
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
    boss_union: corpus::boss::document() => Some((
        "curve_carrier_gap:Positive:Choice", "curve_carrier_clear:Positive:Choice", TWO_LANES,
    ));
    die_fillet: corpus::die_fillet::document() => Some((
        "chart_singularity_nearer:Zero:Check", "chart_singularity_at_vertex:Positive:Check",
        TWO_LANES,
    ));
    die_chamfer: corpus::die_chamfer::document() => None;
    die_pips: corpus::die_pips::document() => Some((
        "curve_carrier_gap:Positive:Choice", "curve_carrier_clear:Positive:Choice", TWO_LANES,
    ));
    heat_sink_fins: corpus::heatsink_union::document() => None;
    die_tool: corpus::die_tool::document() => Some((
        "curve_carrier_gap:Positive:Choice", "curve_carrier_clear:Positive:Choice", TWO_LANES,
    ));
    face_sketch: corpus::face_sketch::document() => None;
    part_select: corpus::part_select::document() => None;
    symmetric_plate: corpus::symmetric_plate::document() => None;
    loft_prism: corpus::loft_prism::document() => None;
    die_composed: corpus::die_composed::document() => Some((
        "curve_carrier_gap:Positive:Choice", "curve_carrier_clear:Positive:Choice", TWO_LANES,
    ));
    die_composed_tour: corpus::die_composed_tour::document() => Some((
        "chart_singularity_nearer:Zero:Check", "chart_singularity_at_vertex:Positive:Check",
        TWO_LANES,
    ));
    plate_param: corpus::plate_param::document() => None;
    kiss_carry: corpus::kiss_carry::document() => None;
    tube_ring: corpus::tube_ring::document() => None;
    tube_arc: corpus::tube_arc::document() => None;
    hollow_tube_elbow: corpus::hollow_tube_elbow::document() => None;
    hollow_tube_ring: corpus::hollow_tube_ring::document() => None;
    reshaped_rod: corpus::reshaped_rod::document() => None;
    pin_in_bore: corpus::pin_in_bore::document() => None;
    axis_projection: corpus::axis_projection::document() => Some((
        "census_backstop_depth_toward:Positive:Choice", "census_backstop_depth_across:Zero:Choice",
        TWO_LANES,
    ));
    blocks_on_one_floor: corpus::blocks_on_one_floor::document() => None;
    path_sweeps: corpus::path_sweeps::document() => Some((
        "pcurve_loop_branch:Negative:Choice", "pcurve_cylinder_chart_axial:Zero:Choice",
        TWO_LANES,
    ));
    revolves_on_one_axis: corpus::revolves_on_one_axis::document() => Some((
        "curve_pair_walk_held_end:Zero:Choice", "curve_pair_pose_basin:Positive:Choice",
        TWO_LANES,
    ));
    cup: corpus::cup::document() => Some((
        "offset_chart_motion:Zero:Choice", "session_box_reach:Positive:Choice", CUP,
    ));
    vessel: corpus::vessel::document() => Some((
        "props_sphere_circle_on:Zero:Choice", "session_box_reach:Positive:Choice", TWO_LANES,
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
/// off. Every corpus witness, driven as the tests above drive it. Red
/// where the door opens by anything but a moving parameter in the
/// margin's expression.
#[test]
fn a_zero_width_replay_records_alike_with_the_read_door_open_or_shut() {
    let tol = Tol::witness();
    let mut shut = DriveConfig::default();
    shut.symbolic.rules.read_door = false;
    let mut compared = 0;
    for d in corpus::documents() {
        let doc = driven(&d.doc);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let Ok([_, open]) = lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), tol)
        else {
            continue;
        };
        let [_, closed] = lanes_at_the_nominal(&doc, &analyzed, &shut, tol)
            .unwrap_or_else(|e| panic!("{}: the witness builds: {e:?}", d.name));
        assert!(
            open == closed,
            "{}: the zero-width replay records otherwise with the read door open: {:?}",
            d.name,
            first_difference(&closed, &open)
        );
        compared += 1;
    }
    assert!(compared > 10, "the corpus drives: {compared}");
}
