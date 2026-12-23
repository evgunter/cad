//! **The roster: every predicate name this crate decides carries a
//! door's prefix, or is listed here with the door that decides it.**
//!
//! A topo name says its door in its spelling: `bool_` is the boolean's,
//! `split_` the split's, `offset_` the replace-face offset's, and so on
//! through [`DOORS`]. **The prefix is the convention a new name
//! follows**: name it under a door's prefix, and this row reads it with
//! nothing to add. A name under no prefix, or under another door's,
//! goes in [`EXCEPTIONS`] with the door that decides it, and a prefix
//! that is a prefix of another is a red row rather than a ranking.
//!
//! The reader is `test_utils::source::predicate_census`, the tree's one
//! home for this walk, and the checks every roster makes of it are
//! `test_utils::source::roster_violations`. It reads a name at a
//! `decide*` call, or out of a carrier declared in [`CARRIERS`]: a
//! `const` the name is spelled in, or a call or row struct whose literal
//! arguments are names. **What it cannot read it reports**, and each is
//! a red row here:
//!
//! - a site whose name is a `const` this file does not declare;
//! - any other indirect site not in [`INDIRECT`] — a funnel forwarding
//!   its caller's name, a field of a row struct, keyed by the `fn` it
//!   stands in (`<file>: <fn>: <head>`), and every `read_identity` call,
//!   keyed by its place in its file and its own literals read as names;
//! - a spelling it does not know, a file it does not walk, and a
//!   declared carrier that no longer matches anything.
//!
//! A funnel that hands on the name its caller gives it is spelled so
//! that no other call shares its token — `*_as`, "decided as" the row it
//! is handed — and declared in [`CARRIERS`], so its callers' names are
//! read: a forwarder under a common word (`sign`, `zero`, `read`) would
//! hide them, since a carrier is crate-wide. **Every forwarder is an
//! entry by name**: an indirect site is keyed by its enclosing `fn`, so a
//! new forwarder that reuses a parameter name another already spells
//! (`name`, `predicate`) reds until it is declared, here or as a
//! carrier. A closed type's `predicate()` table is read where the type
//! spells it, as a declared `NameCarrier::Table` (`TangentRow`) or as the
//! `Const` carriers its arms return (`ClearanceBound`); the sites that
//! hand on such a value stay listed ([`CLOSED_TYPE`]). What this row
//! still cannot see is a name chosen by a `match` on something else
//! before it reaches a funnel.
//!
//! **When it runs.** The walk takes seconds, so this row is in the slow
//! set: a PR runs it only when the PR names it, and the nightly runs it
//! every night. A PR that adds a name or a site without touching this
//! file meets it at the nightly, not at its own gate
//! (`work/ciw/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use test_utils::source::{
    FORWARDS, NameCarrier, PredicateCensus, crate_dir, predicate_census, roster_violations,
};

/// A door: the prefixes its names carry, and the error type its
/// escalations are typed on.
struct Door {
    prefixes: &'static [&'static str],
    error: fn() -> &'static str,
}

const BOOLEAN: Door = Door {
    prefixes: &[
        "bool_",
        "carrier_",
        "contact_",
        "junction_",
        "rim_",
        "seam_",
        "section_",
        "side_at_infinity_",
    ],
    error: std::any::type_name::<topo::BooleanError>,
};
const SPLIT: Door = Door {
    prefixes: &["split_"],
    error: std::any::type_name::<topo::SplitError>,
};
const SPLIT_JOIN: Door = Door {
    prefixes: &["chord_"],
    error: std::any::type_name::<topo::JoinError>,
};
const POINT_IN_LOOP: Door = Door {
    prefixes: &["point_in_"],
    error: std::any::type_name::<topo::PointInLoopError>,
};
const REPLACE_FACE: Door = Door {
    prefixes: &["offset_"],
    error: std::any::type_name::<topo::ReplaceFaceError<f64>>,
};
/// The ray trace's reads, typed on `TraceFault`; the trace's callers are
/// the editor and the viewer, not the boolean.
const TRACE: Door = Door {
    prefixes: &["trace_"],
    error: std::any::type_name::<topo::boolean::trace::TraceFault>,
};
const LINK: Door = Door {
    prefixes: &["link_"],
    error: std::any::type_name::<topo::LinkRefusal>,
};
/// The recharts the Euler operators run on an attach, typed on
/// `EulerOpError::RechartBoundaryEscalated`.
const RECHART: Door = Door {
    prefixes: &["rechart_"],
    error: std::any::type_name::<topo::EulerOpError>,
};
const VALIDATION: Door = Door {
    prefixes: &[
        "census_",
        "edge_along_face_",
        "edge_in_corner_",
        "pinch_corner_",
        "pm_census_",
        "ring_outer_",
        "self_intersection_",
        "tied_faces_",
        "tied_vertex_",
    ],
    error: std::any::type_name::<topo::ValidationError>,
};
const CLEARANCE: Door = Door {
    prefixes: &["cell_region_", "clearance_"],
    error: std::any::type_name::<topo::clearance::MinSeparationRefusal>,
};
const CHART_REGION: Door = Door {
    prefixes: &["chart_"],
    error: std::any::type_name::<topo::ChartRegionError>,
};
const SHELL: Door = Door {
    prefixes: &["shell_"],
    error: std::any::type_name::<topo::ShellError<f64>>,
};
const PCURVES: Door = Door {
    prefixes: &["pcurve_"],
    error: std::any::type_name::<topo::PcurveMintError>,
};
/// The ring door's reading of a point against an analytic face's outer
/// loop (`pcurves`' ring rule, `Body::face_lift`).
const RING_PLACE: Door = Door {
    prefixes: &["ring_place_"],
    error: std::any::type_name::<topo::pcurves::RingPlacementError>,
};
/// A unit test's own fixture, decided in `#[cfg(test)]` code under
/// `src`; no door reports it.
const UNIT_TEST: Door = Door {
    prefixes: &["fuzz_", "test_"],
    error: || "no door: a unit test's fixture",
};

/// Every door, each with its prefixes declared once.
const DOORS: &[&Door] = &[
    &BOOLEAN,
    &SPLIT,
    &SPLIT_JOIN,
    &POINT_IN_LOOP,
    &REPLACE_FACE,
    &LINK,
    &TRACE,
    &RECHART,
    &VALIDATION,
    &CLEARANCE,
    &CHART_REGION,
    &SHELL,
    &PCURVES,
    &RING_PLACE,
    &UNIT_TEST,
];

/// The names under no door's prefix, or under another door's, with the
/// door that decides each.
const EXCEPTIONS: &[(&str, &Door)] = &[
    // A unit test's lever in `containment`'s own tests
    // (`2f5ace802a`), named without the fixture prefix.
    ("containment_test_gap", &UNIT_TEST),
    // The joint move's point-onto-point decision (`euler.rs`,
    // `decide_magnitude_reported`), refused as
    // `EulerOpError::PointsUndecided`: the Euler operators' door.
    ("vertices_join", &RECHART),
    // `order_two`'s own tests' site, handed to `depth_within`.
    ("order_two_rows", &UNIT_TEST),
    // The face normal's reads, which the boolean's pierce point takes.
    ("cone_at_apex", &BOOLEAN),
    ("cone_off_axis", &BOOLEAN),
    ("foot_off_locus", &BOOLEAN),
    // Whether a face's cover holds its stored vertices, asked by a wedge
    // reach's reader (`cover::holds_points`); it refuses nothing, and a
    // vertex off its face's surface is tier 3's check 2's to refuse.
    ("cover_holds_point", &VALIDATION),
    // The class reading (`one_record::worst_cell`), which every act that
    // leaves faces on one record mints through; the Boolean's glue is
    // the first door to raise it (`BooleanError::ClassUnheld`), the
    // merge's and the half revolve's carry the same refusal.
    ("class_cell_on_record", &BOOLEAN),
    ("class_description_on_record", &BOOLEAN),
    ("class_description_over_region", &BOOLEAN),
    // The sphere cover the boolean's seam reads stand on.
    ("cover_side", &BOOLEAN),
    ("cover_sphere_seam", &BOOLEAN),
    ("cover_face_nearest_foot", &BOOLEAN),
    // The star's cuts and their order (`topo::star`), which both verbs
    // read; the Boolean's is the first door to raise them.
    ("germ_line", &BOOLEAN),
    ("germ_order", &BOOLEAN),
    ("germ_sense", &BOOLEAN),
    ("germ_side", &BOOLEAN),
    ("join_regular_point", &BOOLEAN),
    // The edge join's far end read past a turn of a periodic carrier
    // (`boolean::edge_join`, ORBIT's `47629acd78`): held to the turn only
    // where the walk came round to the kept edge's start.
    ("edge_join_far_a_turn_on", &BOOLEAN),
    ("edge_join_far_short_of_a_turn", &BOOLEAN),
    // `side_reader`'s record of which side the rays read
    // (`side_reader::SIDE`), the side the boolean's shells sort by.
    ("side_read", &BOOLEAN),
    ("sector_apex_tilt", &BOOLEAN),
    // The apex readings' both-bounds straddles (`sector_shape`'s
    // `decide_at_lever` over the corner's arm), the same doors' rows.
    ("sector_apex_tilt_straddle", &BOOLEAN),
    ("sector_apex_window", &BOOLEAN),
    ("sector_apex_window_straddle", &BOOLEAN),
    ("spline_pair_shared_corner", &BOOLEAN),
    // A point against a spline face's trim (`spline_trim`). Two doors
    // raise them: the boolean's spline arm (`BooleanError`, through
    // `ContainError::Escalated`) and the ring door
    // (`RingPlacementError::Undecided`). The entry holds one door, so it
    // names the boolean's, the first to raise them.
    ("spline_trim_arm", &BOOLEAN),
    ("spline_trim_clear", &BOOLEAN),
    ("spline_trim_side", &BOOLEAN),
    ("stands_across_meeting", &BOOLEAN),
    ("tangent_lump_senses", &BOOLEAN),
    ("vertex_section_side", &BOOLEAN),
    ("vertex_section_sine", &BOOLEAN),
    ("vertex_section_sine_straddle", &BOOLEAN),
    // The sector side the boolean's sectors and the split's rules both
    // read; the boolean's is the first door to raise it.
    ("enters_material", &BOOLEAN),
    ("enters_material_rise", &BOOLEAN),
    ("tangent_sector_order2", &BOOLEAN),
    ("tangent_sector_witness", &BOOLEAN),
    ("tangent_sector_osculation", &SPLIT),
    ("germ_apex", &SPLIT_JOIN),
    ("section_pin_within", &SPLIT_JOIN),
    ("forward_window_row", &REPLACE_FACE),
    ("iso_row_runs_against", &REPLACE_FACE),
    ("keep_turn_row", &REPLACE_FACE),
    ("positive_volume_exact", &VALIDATION),
    ("period_fold_row", &CHART_REGION),
    ("each_branch_row", &PCURVES),
    ("first_within_row", &PCURVES),
    ("loop_windings_joint_room", &PCURVES),
    ("planar_winding_enclosure_refine", &PCURVES),
    ("undecided_mark_row", &PCURVES),
    ("arm", &UNIT_TEST),
    // `splitting::finish`'s `escalation_endings` rows.
    ("finish_straddle", &UNIT_TEST),
    ("probe_oracle", &UNIT_TEST),
    // `test_support_samples`' cause named after geom-brep's arm row.
    ("dihedral_arm", &UNIT_TEST),
    ("param_span_meter", &UNIT_TEST),
    ("walk_slot_a", &UNIT_TEST),
    ("walk_slot_b", &UNIT_TEST),
    ("walk_slot_c", &UNIT_TEST),
    ("walk_slot_d", &UNIT_TEST),
    ("rh_straddle", &UNIT_TEST),
    ("t", &UNIT_TEST),
];

/// The carriers that hand a name to a funnel from somewhere other than
/// the call.
const CARRIERS: &[NameCarrier] = &[
    NameCarrier::Const("NEAR"),
    NameCarrier::Const("FAR"),
    // The tangent rows' closed table (`TangentRow::predicate`).
    NameCarrier::Table("TangentRow"),
    // The consts `ClearanceBound::predicate` returns, per arm.
    NameCarrier::Const("CLEARANCE_MARGIN"),
    NameCarrier::Const("SELF_INTERSECTION_GAP"),
    // `(name, value)` pairs, opened by the census: the pair section's
    // sign batch.
    NameCarrier::Call("signs_as"),
    // `bound_side::first_order_as`'s two rows, picked by a `match` on the
    // support.
    NameCarrier::Const("BOOL_CHORD_SIDE"),
    NameCarrier::Const("BOOL_ENTERS_MATERIAL"),
    // A unit test's slot names, handed to `slots_as`.
    NameCarrier::Const("NAMES"),
    NameCarrier::Call("gate_as"),
    NameCarrier::Call("side_as"),
    NameCarrier::Call("left_as"),
    NameCarrier::Call("slots_as"),
    NameCarrier::Const("SECTION_PIN_RESOLUTION"),
    NameCarrier::Const("CROSS_TURN"),
    NameCarrier::Const("ARM_INF"),
    // `offset_axial::classify`'s two `(name, straddle)` pairs, handed to
    // its sine closure and on to `validate::decide_levered`.
    NameCarrier::Const("ALIGNMENT"),
    // The row `parallel_face::face_alignment` refuses on where a face's
    // two reaches straddle the band.
    NameCarrier::Const("COPLANAR_STRADDLE"),
    NameCarrier::Const("AXIS_PARALLEL"),
    // The `geom_brep::ReachRows` of the readings decided at a wedge's
    // reach (`geom_brep::decide_at_reach`): each a row and its straddle
    // row.
    NameCarrier::Const("TOUCH_SHEETS_PART"),
    NameCarrier::Const("RIDER_WALL_BEND_ACROSS_ROWS"),
    NameCarrier::Const("RIDER_WALL_SIDE_ROWS"),
    NameCarrier::Const("SINGULAR_TURN"),
    // Whether a cover holds a face's stored vertex (`cover::holds_points`).
    NameCarrier::Const("COVER_HOLDS_POINT"),
    // The forwarders a `FORWARDS` line names, declared so their callers'
    // names are read (`roster_violations` holds each line to one).
    NameCarrier::Call("advance_as"),
    // The link's readings of a cone of directions at both bounds of an
    // arm, which hand their callers' names and straddle rows on to
    // `geom_brep::settle_at_bounds` (`link::metric`).
    NameCarrier::Call("settle_at_arm"),
    NameCarrier::Call("settle_charged_at_arm"),
    NameCarrier::Call("settle_at_sides"),
    NameCarrier::Call("rise_sign"),
    // Their straddle rows, each declared once (`link.rs`).
    NameCarrier::Const("LINK_PLANE_STRADDLE"),
    NameCarrier::Const("LINK_WEDGE_STRADDLE"),
    NameCarrier::Const("LINK_AHEAD_STRADDLE"),
    NameCarrier::Const("LINK_ARC_STRADDLE"),
    NameCarrier::Const("LINK_SECOND_ORDER_STRADDLE"),
    NameCarrier::Const("LINK_NAPPE_STRADDLE"),
    NameCarrier::Call("all_as"),
    NameCarrier::Call("apart_as"),
    NameCarrier::Call("arc_leaving_as"),
    NameCarrier::Call("azimuth_turn_as"),
    NameCarrier::Call("before_as"),
    NameCarrier::Call("branches_astride_as"),
    NameCarrier::Call("clears_as"),
    NameCarrier::Call("escalation_as"),
    NameCarrier::Call("first_count_as"),
    NameCarrier::Call("first_order_as"),
    NameCarrier::Call("gap_as"),
    NameCarrier::Call("gap_is_zero_as"),
    NameCarrier::Call("gate_arm_as"),
    NameCarrier::Call("held_zero_as"),
    NameCarrier::Call("lex_cmp_as"),
    NameCarrier::Call("near_as"),
    NameCarrier::Call("net_closes_as"),
    NameCarrier::Call("one_verdict_as"),
    NameCarrier::Call("pair_as"),
    NameCarrier::Call("parallel_same_as"),
    NameCarrier::Call("period_fold_as"),
    NameCarrier::Call("reach_as"),
    NameCarrier::Call("rejected_negative_as"),
    NameCarrier::Call("resolved_as"),
    NameCarrier::Call("ring_outer_contact_about_as"),
    NameCarrier::Call("short_of_as"),
    NameCarrier::Call("side_at_closest_as"),
    NameCarrier::Call("one_side_along"),
    NameCarrier::Call("signed_is_zero_as"),
    NameCarrier::Call("span_clear_as"),
    // The identity data's names ([`IDENTITY`]).
    NameCarrier::Const("BOOL_WRAP_RIM"),
    NameCarrier::Const("POINT_IN_LOOP_PLANE"),
    NameCarrier::Const("POINT_IN_LOOP_QUERY"),
    NameCarrier::Const("RIM_CIRCLE_AXIS_PARALLEL"),
    NameCarrier::Const("RIM_CIRCLE_CENTER"),
    NameCarrier::Const("RIM_CIRCLE_RADIUS"),
    NameCarrier::Const("SEAM_LINE_COLLINEAR"),
    // A name, or a row and its straddle row, spelled in a `const` and
    // handed to a funnel by it.
    NameCarrier::Const("CONTACT_TANGENT_ON_1"),
    NameCarrier::Const("CONTACT_TANGENT_ON_2"),
    // The region doors' order and crossing rows (`Region::SIDE`).
    NameCarrier::Const("SIDE_ROWS"),
    NameCarrier::Const("APERTURE"),
    NameCarrier::Const("APEX"),
    NameCarrier::Const("TORUS_REGION_CORNER"),
    NameCarrier::Const("PIERCE_SECTOR_SIDE_CURVED"),
    NameCarrier::Const("CLEARANCE_SUPPORT_GAP"),
    NameCarrier::Const("CLEARANCE_DEPTH_GAP"),
    NameCarrier::Const("CLEARANCE_RADIAL_GAP"),
    NameCarrier::Const("SELF_INTERSECTION_COLUMN"),
    NameCarrier::Const("COMPONENT"),
    NameCarrier::Const("CONES_SHARE_APEX"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER_DEPARTS"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER_VERTEX"),
    NameCarrier::Const("CROSS_ADVANCE"),
    NameCarrier::Const("CROSS_SIDE"),
    NameCarrier::Const("SELF_INTERSECTION_CUSP"),
    NameCarrier::Const("SELF_INTERSECTION_CUSP_SIDE"),
    NameCarrier::Const("SELF_INTERSECTION_DEPARTURE"),
    NameCarrier::Const("SELF_INTERSECTION_DEPARTURE_SIDE"),
    NameCarrier::Const("SELF_INTERSECTION_SECOND_ORDER"),
    NameCarrier::Const("SELF_INTERSECTION_SPANS"),
    NameCarrier::Const("DEPTH_GAP"),
    NameCarrier::Const("EE_OVERLAP_CHARGED"),
    NameCarrier::Const("END_VERTEX"),
    NameCarrier::Const("FACTORED_PLANE_SIDE"),
    NameCarrier::Const("FACTORED_END_ON_PARTNER"),
    NameCarrier::Const("FACTORED_IN_BISECTOR"),
    NameCarrier::Const("RUN_BOX_APART"),
    NameCarrier::Const("GAP"),
    NameCarrier::Const("KAPPA"),
    NameCarrier::Const("SIDE"),
    NameCarrier::Const("FRAME_ARM"),
    NameCarrier::Const("FRAME_AXIS"),
    NameCarrier::Const("GAP_WITHIN_EPS"),
    NameCarrier::Const("SELF_INTERSECTION_GRAPH"),
    NameCarrier::Const("LINK_AHEAD"),
    NameCarrier::Const("LINK_BALL"),
    NameCarrier::Const("LINK_PIECE_MEET"),
    NameCarrier::Const("LINK_PIECE_REACH"),
    NameCarrier::Const("LINK_ARC"),
    NameCarrier::Const("LINK_ARC_REACH"),
    NameCarrier::Const("LINK_NORMAL"),
    NameCarrier::Const("LINK_PLANE"),
    NameCarrier::Const("LINK_ROUND"),
    NameCarrier::Const("LINK_SECOND_ORDER"),
    NameCarrier::Const("LINK_TANGENT_FRAME"),
    NameCarrier::Const("LINK_TIE"),
    NameCarrier::Const("LINK_WEDGE"),
    NameCarrier::Const("SELF_INTERSECTION_MONOTONE"),
    NameCarrier::Const("SELF_INTERSECTION_POLE_CONCESSION"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_SIDE"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_BEND"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_DEPTH"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_MONOTONE"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_MONOTONE_TWO"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_FOLD"),
    NameCarrier::Const("SELF_INTERSECTION_COLLAPSE_REACH"),
    NameCarrier::Const("SELF_INTERSECTION_TANGENT_BEND"),
    NameCarrier::Const("SELF_INTERSECTION_TANGENT_DEPTH"),
    NameCarrier::Const("SELF_INTERSECTION_TANGENT_RAY"),
    NameCarrier::Const("SELF_INTERSECTION_TANGENT_TIE"),
    // The opposed pair's depth, read in turn through the reader door
    // (`census.rs`, `pm_census_opposed_sink_corner`).
    NameCarrier::Const("OPPOSED_SINK_CORNER"),
    NameCarrier::Const("SELF_INTERSECTION_NAPPE"),
    NameCarrier::Const("NEAREST_FOOT"),
    NameCarrier::Const("SELF_INTERSECTION_ON_SHARED"),
    NameCarrier::Const("PAIR_GAP"),
    NameCarrier::Const("PARTING_ORDER"),
    NameCarrier::Const("PARTING_ONE_POINT"),
    NameCarrier::Const("PARTING_STRADDLE"),
    NameCarrier::Const("PAST_EVERY_REACH"),
    NameCarrier::Const("REGION_ARC_SIDE"),
    NameCarrier::Const("REGION_ON_PLANE"),
    NameCarrier::Const("REGION_SIDE"),
    NameCarrier::Const("REGION_SLOPE"),
    NameCarrier::Const("RIDER_ON_CURVED"),
    NameCarrier::Const("RIDER_WALL_BEND_ACROSS"),
    NameCarrier::Const("ROW"),
    NameCarrier::Const("RULINGS"),
    NameCarrier::Const("SEAM_GERM_ON_PLANE"),
    NameCarrier::Const("SEAM_GERM_SIDE"),
    NameCarrier::Const("SECOND_ORDER"),
    NameCarrier::Const("SECTION_PIN_WITHIN"),
    NameCarrier::Const("SECTOR_APEX_TILT"),
    NameCarrier::Const("SECTOR_APEX_TILT_STRADDLE"),
    NameCarrier::Const("SECTOR_APEX_WINDOW"),
    NameCarrier::Const("SECTOR_APEX_WINDOW_STRADDLE"),
    NameCarrier::Const("CELL_REGION_SINGULAR"),
    NameCarrier::Const("SELF_INTERSECTION_SPAN"),
    NameCarrier::Const("SPAN_ORDER_CHARGED"),
    NameCarrier::Const("SPAN_ROUNDING"),
    NameCarrier::Const("SPHERE_SEAM"),
    NameCarrier::Const("OUTLINE_SLOT"),
    NameCarrier::Const("RING_PLACE_ARM"),
    NameCarrier::Const("RING_PLACE_CLEAR"),
    NameCarrier::Const("RING_PLACE_SIDE"),
    NameCarrier::Const("RING_PLACE_UNREAD"),
    NameCarrier::Const("SPLINE_REGION_CARRIER"),
    NameCarrier::Const("SPLINE_TRIM_ARM"),
    NameCarrier::Const("SPLINE_TRIM_CLEAR"),
    NameCarrier::Const("SPLINE_TRIM_SIDE"),
    NameCarrier::Const("SPLIT_GATE_BOX_SIDE"),
    NameCarrier::Const("TORUS_WITNESS"),
    NameCarrier::Const("TORUS_WITNESS_STRADDLE"),
    NameCarrier::Const("TRACE_CROSSING_SENSE"),
    NameCarrier::Const("TRACE_PLANE_LEAD"),
    NameCarrier::Const("TRACE_PLANE_MISSES"),
    NameCarrier::Const("CELL_REGION_VERTEX"),
    NameCarrier::Const("CELL_REGION_NEAR"),
    NameCarrier::Const("CELL_REGION_APEX_PLANE"),
    NameCarrier::Const("VERTEX_SECTION_SIDE"),
    NameCarrier::Const("VERTEX_SECTION_SINE"),
    NameCarrier::Const("VERTEX_SECTION_SINE_STRADDLE"),
    // The star's germ line and order (`star/cut.rs`, `star/order.rs`).
    NameCarrier::Const("GERM_LINE"),
    NameCarrier::Const("GERM_ORDER"),
    NameCarrier::Const("GERM_SENSE"),
    NameCarrier::Const("GERM_SIDE"),
    NameCarrier::Const("WINDING_PREDICATE"),
    NameCarrier::Const("TANGENT_SECTOR_ORDER2"),
    NameCarrier::Const("TANGENT_SECTOR_WITNESS"),
    // The row structs whose fields are names, read at each literal.
    NameCarrier::Call("Parallelism"),
    NameCarrier::Call("ArcRows"),
    NameCarrier::Call("ParityRows"),
    NameCarrier::Call("RayRows"),
    NameCarrier::Const("AT_INFINITY"),
    NameCarrier::Const("PLUS_V_SIGN"),
    NameCarrier::Call("SegmentRows"),
    NameCarrier::Call("WedgeNames"),
    // `geom_brep`'s `ConicRows::bounded`, a row and its straddle row.
    NameCarrier::Call("bounded"),
    // `geom_core::k_stats::straddle`, which reports under the name it is
    // handed as `decide` does.
    NameCarrier::Call("straddle"),
    // The funnels that hand on the name their caller gives them, each
    // spelled so that no other call shares its token: `*_as` reads
    // "decided as" the row it is handed.
    NameCarrier::Call("charged_cmp"),
    NameCarrier::Call("clear_as"),
    NameCarrier::Call("clear_at_band"),
    NameCarrier::Call("stop_clear"),
    NameCarrier::Call("contains_step"),
    NameCarrier::Call("decided_as"),
    NameCarrier::Call("definite_as"),
    NameCarrier::Call("definitely_positive"),
    NameCarrier::Call("enclosure_reading"),
    NameCarrier::Call("face_placement"),
    NameCarrier::Call("face_placement_charted"),
    NameCarrier::Call("gap_zero_reading"),
    NameCarrier::Call("interval_sign_as"),
    NameCarrier::Call("zero_at"),
    NameCarrier::Call("lever_periods"),
    NameCarrier::Call("magnitude_door"),
    NameCarrier::Call("norm_gate"),
    NameCarrier::Call("on_as"),
    NameCarrier::Call("ray_parity_as"),
    NameCarrier::Call("read_as"),
    NameCarrier::Call("relation_step"),
    NameCarrier::Call("settle_as"),
    NameCarrier::Call("settle_reported"),
    NameCarrier::Call("shift_as"),
    NameCarrier::Call("sign_as"),
    NameCarrier::Call("sign_over"),
    NameCarrier::Call("signed_gate"),
    NameCarrier::Call("signed_zero_reading"),
    NameCarrier::Call("sine"),
    NameCarrier::Call("travel"),
    NameCarrier::Call("vertices_meet"),
    NameCarrier::Call("walk_schedule"),
    NameCarrier::Call("why_as"),
    NameCarrier::Call("zero_as"),
    NameCarrier::Call("turn_as"),
    NameCarrier::Call("zero_refused"),
    // The split join's chord-leave rows, picked by a `match` on the datum.
    NameCarrier::Const("CHORD_LEAVE_GERM"),
    NameCarrier::Const("CHORD_LEAVE_SECTION"),
    // The split order's two axis rows, read in a loop.
    NameCarrier::Const("SPLIT_JOIN_ORDER_U"),
    NameCarrier::Const("SPLIT_JOIN_ORDER_V"),
    // The funnels the tree-wide reference row found their callers'
    // names behind.
    NameCarrier::Call("first_within"),
    NameCarrier::Call("depth_within"),
    NameCarrier::Call("bends_past"),
    NameCarrier::Call("collapse_reach_within"),
    NameCarrier::Call("ahead_of"),
    NameCarrier::Call("on_the_sheet"),
    NameCarrier::Call("enclosure_sign_as"),
    NameCarrier::Const("RIDER_CLOSED_DISC"),
    NameCarrier::Const("SELF_INTERSECTION_PENCIL"),
    NameCarrier::Const("TIED_VERTEX_NORMAL"),
    NameCarrier::Const("MOVED_RADIUS"),
    NameCarrier::Const("SPLIT_SIDE_FACE_REACH"),
    NameCarrier::Const("SPLIT_EDGE_SIDE"),
    NameCarrier::Const("FRAME_RADIUS"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER_BEND"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER_DEPTH"),
    NameCarrier::Const("SELF_INTERSECTION_CORNER_STRAIGHT"),
    NameCarrier::Const("SITE"),
    // The joint move's point-onto-point decision (`euler.rs`), and the
    // refusal fixture that names it.
    NameCarrier::Const("VERTICES_JOIN"),
];

const NOT_FIRST: &str = "a declared carrier's call whose name is not its first argument, named \
                         here by its `fn` and that first argument; its literal names are read";
const ROW_FIELD: &str = "a field of a row struct, whose names are read at the struct's literal";
const ACCESSOR_LIKE_A_DOOR: &str = "a row bundle's accessor sharing a door's name \
     (`names.straddle()`, a `WedgeNames` row; `.turn()`, a `TurnRows` row), read as that door's call with no first argument";
const IDENTITY: &str = "a `read_identity` call over data named by declared consts";
const CLOSED_TYPE: &str = "a closed type's `predicate()`, whose names the census reads where the \
                           type spells them: `TangentRow`'s table, a declared `NameCarrier::Table`, \
                           or the consts `ClearanceBound`'s arms return, declared carriers";
const CLOSED_ENUM: &str = "a variant of one of `geom`'s closed decision enums, whose key `geom` \
                           spells (`geom_core::decision::Decision`)";
const CARRIER_CALL: &str = "a declared carrier's call holding no literal name: the name comes from \
                            its enclosing function's caller or a binding, named here by the call's \
                            first argument";
const DIR_READER: &str = "a cone of directions' reading (`Dir::side`, `Dir::against` in \
                          `link/dir.rs`), handing its caller's pair of `link_` names on to the \
                          declared `settle_at_sides`; its token is too common to declare \
                          crate-wide, and its callers pass the declared consts";
const ARC_ROW: &str = "`ArcReach::name()`, the parity arc's row by its variant (`LINK_ARC` or \
                       `LINK_ARC_REACH`), handed with its straddle row to the declared \
                       `settle_at_sides` as `clears_as` hands it to its own carrier";
const NOT_A_NAME: &str = "another type's `decide*` method, whose first argument is not a name";
const SAME_NAMED: &str = "census.rs's point filter `bounded`, which shares the declared \
                          `ConicRows::bounded` carrier's token and takes no name";
const SAME_NAMED_READINGS: &str = "the crossing search rows' closure `bounded` over a plate, which \
                                   shares the declared `ConicRows::bounded` carrier's token and \
                                   takes no name";
const SAME_NAMED_TRAVEL: &str = "a spline wall piece's `travel()`, its extent from below and \
                                 direction of travel, which shares the declared `travel` carrier's \
                                 token and takes no name";

const ROW_AND_STRADDLE: &str = "a row and its straddle handed to the both-bounds door as a pair of \
                                declared consts, each read where it is declared";
const CLOSURE_FORWARDS: &str = "a closure bound in this `fn` hands on its callers' names, read where \
                                its callers call it (a declared carrier, or a `decide*` spelling); \
                                keyed by its `fn` until the census keys a closure by its binding \
                                (`work/onecopy/the-census-keys-no-closure-forwarder-by-its-binding.md`)";

const SAME_NAMED_SINE: &str = "the revolved notch rows' fixture `sine()`, which shares the declared \
                               `sine` carrier's token and takes no name";
const SAME_NAMED_AHEAD: &str = "link/second_order.rs's closure `ahead_of`, which shares the \
                                declared `ahead_of` carrier's token and takes a horn's index";
const LOCAL_DECIDE: &str = "a closure bound as `decide` over a value and its reach, whose name is \
                            the declared carrier call it wraps";

const ROWS_NAME: &str = "a declared `geom_brep::ReachRows` carrier, read off its own \
                         module's path or its `name` field";

/// The indirect sites whose expression is not a declared `const`, as
/// `<file>: <expr>`, with what carries the name there.
const INDIRECT: &[(&str, &str)] = &[
    (
        "offset_axial.rs: a_moved_rims_frame_escalation_is_the_edges_escalation: \
         geom::SpiricFrame::Basis",
        CLOSED_ENUM,
    ),
    (
        "solid_contain/curved_edges.rs: passes: geom::CarrierRead::Clear",
        CLOSED_ENUM,
    ),
    (
        "pcurves/decision.rs: turn_at_reach: SINGULAR_TURN.name",
        ROWS_NAME,
    ),
    (
        "pcurves/decision.rs: turn_at_reach: SINGULAR_TURN",
        ROWS_NAME,
    ),
    (
        "boolean/reduce.rs: sheets_part: TOUCH_SHEETS_PART",
        ROWS_NAME,
    ),
    (
        "boolean/slit.rs: walls_inside: RIDER_WALL_BEND_ACROSS_ROWS",
        ROWS_NAME,
    ),
    (
        "boolean/slit.rs: walls_inside: RIDER_WALL_SIDE_ROWS",
        ROWS_NAME,
    ),
    (
        "boolean/reduce.rs: touching_sheets_zero_over_a_positive_do_not_part_and_are_served: super::TOUCH_SHEETS_PART",
        ROWS_NAME,
    ),
    (
        "wedge_reach.rs: an_unfinished_reader_reads_no_cover_and_refuses_a_zero: rows",
        ROWS_NAME,
    ),
    (
        "boolean/section_cert.rs: cone_sphere: [(name, b)]",
        CLOSURE_FORWARDS,
    ),
    (
        "boolean/carrier_ladder_rows.rs: the_ladder_reads_two_tori_as_their_pose_does: &surface(ring)",
        NOT_A_NAME,
    ),
    (
        "boolean/contact_verify.rs: a_rim_the_pose_reads_tangent_can_still_escalate_along_the_rim: &first",
        NOT_A_NAME,
    ),
    (
        "boolean/contact_verify.rs: on_surface_at: row.predicate()",
        CLOSED_TYPE,
    ),
    // `geom_brep`'s pose doors (`ConeTorusPose::decide`,
    // `ConeRuledPose::decide*`) take the two surfaces first, not a name.
    ("boolean/join.rs: conic_section_straight_at: sa", NOT_A_NAME),
    (
        "boolean/offer_rows.rs: -: Vec3::new(1.0, 0.0, 0.0)",
        NOT_A_NAME,
    ),
    ("boolean/ops.rs: apply_cut_ins: name", CLOSURE_FORWARDS),
    ("boolean/ops.rs: ledger: &mut pending", NOT_A_NAME),
    ("boolean/ops.rs: vertices_meet: predicate", FORWARDS),
    (
        "boolean/recl.rs: a_flanker_reads_its_side_of_the_other_faces_at_its_reach: band",
        CARRIER_CALL,
    ),
    ("boolean/recl.rs: recl_edges: m.dir", CARRIER_CALL),
    ("boolean/recl.rs: recl_edges: mentions[i].dir", CARRIER_CALL),
    ("boolean/recl.rs: resolve_edge_edge: band", CARRIER_CALL),
    ("boolean/reduce.rs: vf: row", NOT_A_NAME),
    ("boolean/reduce.rs: vv: row", NOT_A_NAME),
    ("region.rs: short_of_end: end.row", ROW_FIELD),
    ("region.rs: clear_of: offset", NOT_FIRST),
    ("region.rs: one_side_along: row", FORWARDS),
    ("region.rs: side_at_closest_as: cross", FORWARDS),
    ("rim_wedge.rs: touch: a", CARRIER_CALL),
    ("rim_wedge.rs: touch: b", CARRIER_CALL),
    ("rim_wedge.rs: reach_as: name", FORWARDS),
    ("rim_wedge.rs: read_identity#1([)", IDENTITY),
    (
        "rim_wedge.rs: read_identity#2([t0, t1].map(|t| {)",
        IDENTITY,
    ),
    // `ConeTorusPose::decide(f, g, band)`: the surfaces first, not a name.
    ("boolean/section_cert.rs: cone_torus: f", NOT_A_NAME),
    ("boolean/section_cert.rs: sign_as: name", FORWARDS),
    (
        "boolean/sectors.rs: a_crescent_answers_past_bounds_parallel_in_band: x",
        CARRIER_CALL,
    ),
    (
        "boolean/sectors.rs: a_zero_direction_refuses_rather_than_reading_parallel_or_apart: -tiny",
        CARRIER_CALL,
    ),
    (
        "boolean/sectors.rs: a_zero_direction_refuses_rather_than_reading_parallel_or_apart: p",
        CARRIER_CALL,
    ),
    (
        "boolean/sectors.rs: a_zero_direction_refuses_rather_than_reading_parallel_or_apart: tiny",
        CARRIER_CALL,
    ),
    ("boolean/sectors.rs: coincident_run: a.dir", CARRIER_CALL),
    ("boolean/sectors.rs: crescent: da", CARRIER_CALL),
    ("boolean/sectors.rs: bounds_overlap: u", CARRIER_CALL),
    (
        "boolean/sectors.rs: parallel_same_as: reading.predicate",
        FORWARDS,
    ),
    (
        "boolean/sectors.rs: parallelism_reads_the_directions_and_not_their_norms: u * 1e3",
        CARRIER_CALL,
    ),
    (
        "boolean/sectors.rs: parallelism_reads_the_directions_and_not_their_norms: u * norm",
        CARRIER_CALL,
    ),
    ("boolean/sectors.rs: runs_into: dir", CARRIER_CALL),
    (
        "solid_contain.rs: a_root_whose_reach_margin_lies_in_band_is_set_aside: SCHEDULE_ROWS.reaches()",
        ROW_FIELD,
    ),
    (
        "solid_contain.rs: an_unread_face_is_passed_over_only_beside_one_of_its_own_sense: SCHEDULE_ROWS.order()",
        ROW_FIELD,
    ),
    (
        "solid_contain.rs: cast_ray: SCHEDULE_ROWS.order()",
        CARRIER_CALL,
    ),
    ("solid_contain.rs: cast_ray: body", CARRIER_CALL),
    (
        "solid_contain.rs: clear_of_carrier: rows.clearance()",
        ROW_FIELD,
    ),
    ("solid_contain.rs: edge_meets: rows.edge()", ROW_FIELD),
    ("solid_contain.rs: edge_meets: rows.edge_span()", ROW_FIELD),
    ("solid_contain.rs: pair_as: order", FORWARDS),
    ("solid_contain.rs: ray_crossings: rows.denom()", ROW_FIELD),
    (
        "solid_contain.rs: ray_crossings: rows.represents()",
        ROW_FIELD,
    ),
    (
        "solid_contain.rs: ray_passes_beside: rows.beside()",
        ROW_FIELD,
    ),
    (
        "solid_contain.rs: reaches_root_in_band: rows.reaches()",
        ROW_FIELD,
    ),
    (
        "solid_contain.rs: sphere_chart_trim: name",
        CLOSURE_FORWARDS,
    ),
    ("solid_contain.rs: vertex: rows.vertex()", ROW_FIELD),
    (
        "solid_contain/curved_edges.rs: nearest: rows.order()",
        ROW_FIELD,
    ),
    (
        "solid_contain/curved_edges.rs: fold: rows.order()",
        ROW_FIELD,
    ),
    (
        "surface_group.rs: read_identity#1(coaxial_margins(self.axis, circle).map(|margin| (BOOL_WRAP_RIM, margin)))",
        IDENTITY,
    ),
    ("boolean/trace.rs: sign_as: name", FORWARDS),
    ("bound_side.rs: first_order_as: predicate", FORWARDS),
    ("bound_side.rs: read: dir", CARRIER_CALL),
    ("bound_side.rs: read_plane_side: dir", CARRIER_CALL),
    ("cell_region.rs: cell_region_lifted: row", CLOSURE_FORWARDS),
    ("cell_region.rs: clear_as: row", FORWARDS),
    ("cell_region.rs: clear_at_band: row", FORWARDS),
    ("cell_region.rs: stop_clear: row", FORWARDS),
    ("cell_region.rs: clear_of_boundary: row", CLOSURE_FORWARDS),
    ("cell_region.rs: clear_of_arc_as: row", CLOSURE_FORWARDS),
    ("census.rs: charged_cmp: name", FORWARDS),
    ("census.rs: enclosure_reading: straddle", FORWARDS),
    ("census.rs: face_holds: body", NOT_FIRST),
    ("census.rs: gap_is_zero_as: name", FORWARDS),
    ("census.rs: gap_zero_reading: name", FORWARDS),
    ("census.rs: magnitude_door: name", FORWARDS),
    (
        "census.rs: meeting_point: a.p0 + a.dir.get() * s",
        SAME_NAMED,
    ),
    (
        "injective/crossing_search_rows.rs: a_notched_plate_over_a_family_ends_at_its_verdict: plate",
        SAME_NAMED_READINGS,
    ),
    (
        "census.rs: meeting_point: e.p0 + e.dir.get() * ((f.origin - e.p0).dot(f.normal) / along)",
        SAME_NAMED,
    ),
    ("census.rs: pierce_inside: body", CARRIER_CALL),
    ("census.rs: signed_is_zero_as: name", FORWARDS),
    ("census.rs: signed_zero_reading: name", FORWARDS),
    ("census.rs: span_clear_as: [T::zero(), reach]", NOT_FIRST),
    ("census.rs: span_clear_as: name", FORWARDS),
    ("census/curved.rs: decided_as: name", FORWARDS),
    (
        "census/pierce_rows.rs: a_rounding_long_spans_clearance_over_a_box_is_decided: pair.body",
        CARRIER_CALL,
    ),
    (
        "census/pierce_rows.rs: a_side_with_no_closed_form_clearance_is_not_read_clear: pair.body",
        CARRIER_CALL,
    ),
    (
        "census/pierce_rows.rs: a_spans_reach_counts_the_band_and_the_slope: pair.body",
        CARRIER_CALL,
    ),
    ("census/pierce_rows.rs: clear: pair.body", CARRIER_CALL),
    (
        "chart_region.rs: cylinder_pair_overlap: name",
        CLOSURE_FORWARDS,
    ),
    (
        "chart_region.rs: cylinder_pair_overlap: window_mid(&uv_a) - window_mid(&uv_b)",
        CARRIER_CALL,
    ),
    ("chart_region.rs: gate_arm_as: name", FORWARDS),
    ("chart_region.rs: period_fold_as: name", FORWARDS),
    ("chart_region.rs: spline_chart_arms: arm_u", CARRIER_CALL),
    ("chart_region.rs: spline_chart_arms: arm_v", CARRIER_CALL),
    (
        "chart_region.rs: spline_chart_arms: inf.inf_u",
        CARRIER_CALL,
    ),
    (
        "chart_region.rs: spline_chart_arms: inf.inf_v",
        CARRIER_CALL,
    ),
    ("chart_region.rs: spline_chart_arms: name", CLOSURE_FORWARDS),
    (
        "chart_region.rs: the_fold_is_its_whole_periods_as_a_theorem_over_a_box: a - b",
        CARRIER_CALL,
    ),
    ("chord_join.rs: arc_leaving_as: name", FORWARDS),
    ("chord_join.rs: bool_planar_chord_spec: face", CARRIER_CALL),
    ("chord_join.rs: chord_spec: face", CARRIER_CALL),
    (
        "chord_join/torus_chord_rows.rs: a_chord_on_an_oval_is_an_arc_on_its_own_parameter: FaceKey::default()",
        CARRIER_CALL,
    ),
    ("clearance.rs: read: self.predicate", CLOSED_TYPE),
    ("clearance.rs: pair: bound.predicate()", CLOSED_TYPE),
    (
        "clearance.rs: reading: self.as_bound().predicate()",
        CLOSED_TYPE,
    ),
    ("injective.rs: definite_as: row", FORWARDS),
    ("injective.rs: interval_sign_as: row", FORWARDS),
    ("injective.rs: zero_as: site", FORWARDS),
    ("injective.rs: collapse_reach_within: site", FORWARDS),
    ("injective.rs: present_plane: x", CLOSURE_FORWARDS),
    ("injective.rs: zero_at: site", FORWARDS),
    (
        "link.rs: a_corner_off_the_point_by_its_tie_reads_nothing_in_band: band",
        CARRIER_CALL,
    ),
    (
        "link.rs: a_segment_of_no_length_clears_by_its_points_distance: iv(p)",
        CARRIER_CALL,
    ),
    (
        "link.rs: a_segment_of_no_length_clears_by_its_points_distance: p",
        CARRIER_CALL,
    ),
    ("link.rs: clears_as: name", FORWARDS),
    ("link.rs: decided_as: name", FORWARDS),
    ("link.rs: escalation_as: name", FORWARDS),
    (
        "link.rs: nearly_opposite_ends_read_the_segments_own_clearance: p",
        CARRIER_CALL,
    ),
    ("link.rs: read_as: name", FORWARDS),
    ("link.rs: settle_as: name", FORWARDS),
    ("link.rs: settle_reported: name", FORWARDS),
    ("link.rs: sign_as: name", FORWARDS),
    ("link.rs: sign_over: name", FORWARDS),
    ("link.rs: touches: name", CLOSURE_FORWARDS),
    ("link.rs: why_as: name", FORWARDS),
    ("link.rs: zero_refused: name", FORWARDS),
    ("link.rs: rise_sign: names", FORWARDS),
    ("link.rs: settle_at_arm: names", FORWARDS),
    ("link.rs: settle_at_sides: names.0", FORWARDS),
    ("link.rs: settle_charged_at_arm: names.0", FORWARDS),
    ("link/picture.rs: clears: p", CARRIER_CALL),
    (
        "link/picture.rs: clears: (name, LINK_ARC_STRADDLE)",
        ARC_ROW,
    ),
    ("link.rs: settle_at_sides: names.1", FORWARDS),
    ("link/dir.rs: side: names", DIR_READER),
    ("link/dir.rs: against: names", DIR_READER),
    (
        "link/rest/apex.rs: rise_sign: (name, super::super::LINK_NAPPE_STRADDLE)",
        FORWARDS,
    ),
    ("offset_axial.rs: azimuth_turn_as: name", FORWARDS),
    ("offset_axial.rs: classify: names", CLOSURE_FORWARDS),
    ("offset_axial.rs: reauthor: name", CLOSURE_FORWARDS),
    ("offset_derive.rs: held_zero_as: name", FORWARDS),
    ("offset_derive.rs: holds_the_move: name", CLOSURE_FORWARDS),
    (
        "offset_derive.rs: normal_in_plane_along: name",
        CLOSURE_FORWARDS,
    ),
    ("offset_derive.rs: translates_along: name", CLOSURE_FORWARDS),
    ("offset_derive.rs: zero_as: name", FORWARDS),
    (
        "pcurves/stretch_meter.rs: a_half_turn_gap_answers_by_the_band_at_every_turn_count: chart(&cone)",
        NOT_A_NAME,
    ),
    (
        "pcurves/net_period_rows.rs: a_long_u_domain_crosses_its_seam_by_one_period: DescribedChart::of(&s)",
        NOT_A_NAME,
    ),
    (
        "pcurves/stretch_meter.rs: a_narrow_cone_loop_joint_clear_of_the_apex_takes_a_lift_of_its_point: chart(surface)",
        NOT_A_NAME,
    ),
    (
        "pcurves/stretch_meter.rs: a_spline_gate_that_is_undecided_refuses_and_writes_nothing: chart(&s)",
        NOT_A_NAME,
    ),
    (
        "pcurves/villarceau_joint_tests.rs: a_whole_turn_decides_one_period_on_each_channel: chart",
        NOT_A_NAME,
    ),
    ("pcurves/decision.rs: branches_astride_as: name", FORWARDS),
    ("pcurves/mint.rs: chart_u_period: payload", CARRIER_CALL),
    ("pcurves/mint.rs: chart_v_period: payload", CARRIER_CALL),
    (
        "pcurves/net_period_rows.rs: joint: DescribedChart::of(&s)",
        NOT_A_NAME,
    ),
    ("pcurves/decision.rs: lever_periods: name", FORWARDS),
    (
        "pcurves/collapsed_side_rows.rs: joint: DescribedChart::of(surface)",
        NOT_A_NAME,
    ),
    (
        "pcurves/collapsed_side_rows.rs: joint_at: DescribedChart::of(surface)",
        NOT_A_NAME,
    ),
    (
        "pcurves/lift_rows.rs: lift: DescribedChart::of(surface)",
        NOT_A_NAME,
    ),
    ("chain_parity.rs: ray_parity_as: name", FORWARDS),
    // `Gap::decide`: one channel's gap from the query to a piece's box,
    // metered by that channel's arm, decided under the name
    // `ray_parity_as` hands it (`g.decide(name, ..)`, the line above), so
    // its names are that funnel's callers'. A refusal leaves the piece
    // not clear; it is halved, and where it cannot be the query reads
    // `Side::Near` with this diagnostic.
    ("chain_parity.rs: decide: name", FORWARDS),
    (
        "pcurves/pole_slit_tests.rs: only_a_net_closed_in_v_decides_a_v_element: super::DescribedChart::of(s)",
        NOT_A_NAME,
    ),
    ("pcurves/decision.rs: decide_plain_joint: chart", NOT_A_NAME),
    // The same door, handed what arrives as an image states it, and the
    // fitted-arm rows that ask it: each hands on the joint's chart.
    (
        "pcurves/decision.rs: decide_plain_joint_from: chart",
        NOT_A_NAME,
    ),
    (
        "pcurves/fitted_arm_rows.rs: joint_gap_reads: chart",
        NOT_A_NAME,
    ),
    (
        "pcurves/fitted_arm_rows.rs: a_fit_arriving_at_a_joint_is_charged_its_allowance: chart",
        NOT_A_NAME,
    ),
    // PR 7325 (`charttail/collapsed-column`): `decide_joint` now makes
    // the element and hands its chart to `decide_joint_by`, which decides
    // the deck; that call's first argument is the joint's chart, not a
    // name, like `decide_plain_joint`'s above.
    ("pcurves/decision.rs: decide_joint: chart", NOT_A_NAME),
    // PR 7325's collapsed-side rows build their joints through
    // `decide_plain_joint`, whose first argument is the face's chart
    // (`DescribedChart::of(surface)`), not a name: the test fixtures
    // `joint` and `joint_at`.
    // The sheet-apex rows build their joints the same way.
    (
        "pcurves/sheet_apex_rows.rs: joint: DescribedChart::of(surface)",
        NOT_A_NAME,
    ),
    ("pcurves/tier3.rs: pcurve_pass: chart", NOT_A_NAME),
    // The pass's closure over one joint of a cycle, by its index.
    ("pcurves/tier3.rs: pcurve_pass: i", NOT_A_NAME),
    ("pcurves/tier3.rs: pcurve_pass: slit", NOT_A_NAME),
    // The split's boxed joint decisions, asked with the rest of the
    // loop or without it.
    ("pcurves/site.rs: split_cache: None", NOT_A_NAME),
    ("pcurves/site.rs: split_cache: Some(rest)", NOT_A_NAME),
    ("pcurves/site.rs: split_cache: chart", NOT_A_NAME),
    ("pcurves/site.rs: turn_element: chart", NOT_A_NAME),
    (
        "pcurves/net_period_rows.rs: u_crossing: DescribedChart::of(&s)",
        NOT_A_NAME,
    ),
    ("pcurves/decision.rs: walk_cycle: chart", NOT_A_NAME),
    (
        "props.rs: a_closed_form_face_refusing_about_its_reference_is_carried_from_the_origin: &faces",
        NOT_A_NAME,
    ),
    (
        "props.rs: a_shell_of_no_quadrature_face_reads_about_its_first_faces_reference_vertex: &faces",
        NOT_A_NAME,
    ),
    ("props.rs: at_round_zero: faces", NOT_A_NAME),
    ("props.rs: decide_faces: items", NOT_A_NAME),
    ("props.rs: mass_properties_one_point: &faces", NOT_A_NAME),
    ("props.rs: one_verdict_as: name", FORWARDS),
    ("props.rs: read_sign: name", CLOSURE_FORWARDS),
    ("props.rs: walked: &faces", NOT_A_NAME),
    ("props.rs: walked_runs: &faces", NOT_A_NAME),
    ("props.rs: drum_runs: &faces", NOT_A_NAME),
    (
        "props.rs: mass_properties_closed_form_of: faces",
        NOT_A_NAME,
    ),
    ("props.rs: refine_batch: &reads", NOT_A_NAME),
    ("props.rs: settle_on: e", NOT_FIRST),
    ("props.rs: slots_as: name", FORWARDS),
    (
        "props.rs: the_enclosure_holds_the_exact_volume_read_through_the_records: &faces",
        NOT_A_NAME,
    ),
    (
        "props.rs: the_parallel_arm_decides_every_face_and_then_drops_the_rest: &items",
        NOT_A_NAME,
    ),
    (
        "props.rs: the_serial_arm_decides_no_face_past_the_first_refusal: &items",
        NOT_A_NAME,
    ),
    ("props.rs: volume_about: &faces", NOT_A_NAME),
    ("props/quad_lane.rs: runs: &faces", NOT_A_NAME),
    ("props/settle.rs: contains_step: e", NOT_FIRST),
    ("props/settle.rs: contains_step: name", FORWARDS),
    ("props/settle.rs: relation_step: name", FORWARDS),
    ("ray_walk.rs: closest: k", CARRIER_CALL),
    ("ray_walk.rs: closest: order", CLOSURE_FORWARDS),
    ("ray_walk.rs: first_count_as: order", FORWARDS),
    ("ray_walk.rs: on_segment_margin: rows.boundary()", ROW_FIELD),
    ("ray_walk.rs: on_segment_margin: rows.segment()", ROW_FIELD),
    ("ray_walk.rs: ray_crossings: rows.advance()", ROW_FIELD),
    ("ray_walk.rs: ray_crossings: rows.side()", ROW_FIELD),
    ("ring_path.rs: path_parity: name", CLOSURE_FORWARDS),
    ("ring_path/spline_wall.rs: paths: ", SAME_NAMED_TRAVEL),
    (
        "ring_path/spline_wall_rows.rs: an_iso_pieces_arm_reaches_across_the_turn_its_chord_does_not: ",
        SAME_NAMED_TRAVEL,
    ),
    ("rows.rs: line: self.line", ROW_FIELD),
    ("rows.rs: names: ", ACCESSOR_LIKE_A_DOOR),
    ("rows.rs: segment_rows: segment: self.segment", ROW_FIELD),
    (
        "side_reader.rs: aimed_ray: AIMED_ROWS.order()",
        CARRIER_CALL,
    ),
    ("side_reader.rs: aimed_ray: body", CARRIER_CALL),
    (
        "containment.rs: old_span_rule: rows.rows().turn()",
        ROW_FIELD,
    ),
    (
        "containment.rs: read_identity#1(data.iter().map(|&(name, m, _)| (name, m)))",
        IDENTITY,
    ),
    (
        "containment.rs: the_span_rule_tags_an_over_wound_margin_and_a_straddle: ",
        ACCESSOR_LIKE_A_DOOR,
    ),
    ("containment.rs: walk_schedule: arm_row", FORWARDS),
    ("splitting/order.rs: lex_cmp_as: name", FORWARDS),
    (
        "splitting/order.rs: one_ulp_apart_orders_strictly: &p",
        CARRIER_CALL,
    ),
    (
        "splitting/order.rs: sort_indices_by_point: &points[b]",
        CARRIER_CALL,
    ),
    ("pieced_arc.rs: contact: rows.end()", ROW_FIELD),
    ("pieced_arc.rs: pieces_contact: rows.clear()", ROW_FIELD),
    ("pieced_arc.rs: pieces_contact: rows.leaf()", ROW_FIELD),
    ("pieced_arc.rs: pieces_contact: rows.on()", ROW_FIELD),
    (
        "splitting/section_loops.rs: outlines_disjoint: body",
        CARRIER_CALL,
    ),
    ("spline_arc.rs: all_as: row", FORWARDS),
    ("spline_arc.rs: short_of_as: row", FORWARDS),
    (
        "spline_arc.rs: short_of_never_reads_the_band_as_short: ROWS.clear()",
        ROW_FIELD,
    ),
    (
        "spline_arc.rs: short_of_reads_the_whole_arc: ROWS.clear()",
        ROW_FIELD,
    ),
    (
        "sector_shape.rs: apex_extrema_inside: (SECTOR_APEX_TILT, SECTOR_APEX_TILT_STRADDLE)",
        ROW_AND_STRADDLE,
    ),
    (
        "sector_shape.rs: ruling_chord: (SECTOR_APEX_WINDOW, SECTOR_APEX_WINDOW_STRADDLE)",
        ROW_AND_STRADDLE,
    ),
    ("star/corner.rs: corner_holds: ", ACCESSOR_LIKE_A_DOOR),
    (
        "star/corner.rs: corner_holds: (name, names.straddle())",
        CLOSURE_FORWARDS,
    ),
    (
        "star/corner.rs: corner_holds: (names.bend(), names.bend_straddle())",
        ROW_FIELD,
    ),
    (
        "test_support_samples.rs: rejected_negative_as: predicate",
        FORWARDS,
    ),
    ("validate.rs: decide: name", FORWARDS),
    ("validate.rs: decide_levered: names", ROW_FIELD),
    ("validate.rs: decide_nonzero: name", FORWARDS),
    ("validate.rs: decide_positive: name", FORWARDS),
    ("validate.rs: decide_reported: name", FORWARDS),
    ("validate.rs: definitely_positive: name", FORWARDS),
    ("validate.rs: resolved_as: name", FORWARDS),
    ("validate.rs: ring_outer_contact: body", CARRIER_CALL),
    ("validate.rs: ring_outer_contact_about_as: $name", FORWARDS),
    ("validate.rs: tier3_local_checks_marked: body", CARRIER_CALL),
    ("validate.rs: wedge_holds_tied: ", ACCESSOR_LIKE_A_DOOR),
    (
        "validate.rs: wedge_holds_tied: names.after_leaving()",
        CARRIER_CALL,
    ),
    (
        "validate.rs: wedge_holds_tied: names.before_arriving()",
        CARRIER_CALL,
    ),
    (
        "vertex_section.rs: posed: (VERTEX_SECTION_SINE, VERTEX_SECTION_SINE_STRADDLE)",
        ROW_AND_STRADDLE,
    ),
    ("vertex_section.rs: decide_vertex_on_plane: name", FORWARDS),
    ("vertex_section.rs: side_as: name", FORWARDS),
    (
        "boolean/ops/interior_cuts.rs: closing_meridians: name",
        CLOSURE_FORWARDS,
    ),
    (
        "boolean/ops/interior_cuts.rs: read_loop_tube: name",
        CLOSURE_FORWARDS,
    ),
    (
        "boolean/plane_torus_carried_rows.rs: the_table_holds_every_pose_through_the_production_path: &sp",
        NOT_A_NAME,
    ),
    ("cell_region.rs: clear_of_arc_as: ARC_ROWS", ROW_FIELD),
    ("cell_region.rs: clear_of_boundary: ARC_ROWS", ROW_FIELD),
    (
        "census.rs: a_point_inside_a_line_edge_reads_each_half_at_its_own_reach: ",
        ACCESSOR_LIKE_A_DOOR,
    ),
    (
        "census.rs: a_point_inside_a_line_edge_reads_each_half_at_its_own_reach: geom_brep::SideLength::from(r)",
        NOT_FIRST,
    ),
    ("contain.rs: face_placement: body", NOT_FIRST),
    ("contain.rs: face_placement_charted: on_plane", FORWARDS),
    ("link/second_order.rs: thorns: j", SAME_NAMED_AHEAD),
    ("solid_contain.rs: ray_crossings: ray", NOT_FIRST),
    ("torus_region.rs: aimed: apex.place - end.place", NOT_FIRST),
    ("injective.rs: enclosure_sign_as: row", FORWARDS),
    ("one_record.rs: read_as: name", FORWARDS),
    ("order_two.rs: depth_within: site", FORWARDS),
    ("order_two.rs: bends_past: sites.0", FORWARDS),
    ("order_two.rs: bends_past: sites.1", FORWARDS),
    ("region.rs: spread: (radius * s).abs()", LOCAL_DECIDE),
    ("region.rs: spread: at", CARRIER_CALL),
    ("region.rs: spread: radius", LOCAL_DECIDE),
    ("region.rs: spread: s", LOCAL_DECIDE),
    (
        "revolved_notch_bodies/rows.rs: a_proved_crossing_outranks_a_refusal_the_asks_hold: ",
        SAME_NAMED_SINE,
    ),
    (
        "revolved_notch_bodies/rows.rs: a_refusal_the_asks_hold_is_never_lifted_by_the_walk: ",
        SAME_NAMED_SINE,
    ),
    ("revolved_notch_bodies/rows.rs: clear: ", SAME_NAMED_SINE),
    (
        "revolved_notch_bodies/rows.rs: every_pose_unfinished: ",
        SAME_NAMED_SINE,
    ),
    ("revolved_notch_bodies/rows.rs: slope: ", SAME_NAMED_SINE),
    (
        "revolved_notch_bodies/rows.rs: the_turned_notch_whose_rim_is_a_thirtieth_of_a_band_over_its_plate_crosses: ",
        SAME_NAMED_SINE,
    ),
    ("solid_contain.rs: ahead_of: site", FORWARDS),
    ("torus_region.rs: on_the_sheet: row", FORWARDS),
    ("validate.rs: decide: (a, b)", NOT_FIRST),
    ("validate.rs: decide: other.origin()", NOT_FIRST),
    ("validate.rs: lines_meet: row", CLOSURE_FORWARDS),
    ("validate.rs: wedge_holds_tied: a", NOT_FIRST),
    ("validate.rs: wedge_holds_tied: x", NOT_FIRST),
];

fn src() -> std::path::PathBuf {
    crate_dir(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// The door whose prefix `name` carries, if one does.
fn door_of(name: &str) -> Vec<&'static Door> {
    DOORS
        .iter()
        .copied()
        .filter(|door| door.prefixes.iter().any(|p| name.starts_with(p)))
        .collect()
}

/// **Every name the crate decides carries one door's prefix or is
/// listed, and the census meets the harness every roster shares**
/// (`test_utils::source::roster_violations`: nothing invisible, no
/// stale carrier, every const site a declared carrier, the indirect
/// sites exactly [`INDIRECT`]). One census, read once: it walks the
/// whole of `src`.
#[test]
fn every_decided_name_has_its_door_and_every_site_is_read() {
    let census = predicate_census(&src(), CARRIERS);
    the_doors_are_well_formed();
    names_have_doors(&census);
    let violations = roster_violations(&src(), &census, CARRIERS, Some(INDIRECT));
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

/// No prefix is another's prefix (a name would carry two doors), and
/// no name is listed twice.
fn the_doors_are_well_formed() {
    let prefixes: Vec<&str> = DOORS
        .iter()
        .flat_map(|door| door.prefixes.iter().copied())
        .collect();
    for a in &prefixes {
        for b in &prefixes {
            assert!(
                a == b || !b.starts_with(a),
                "the prefix `{a}` is a prefix of `{b}`: a name under `{b}` carries two doors"
            );
        }
    }
    let unique: BTreeSet<&str> = prefixes.iter().copied().collect();
    assert_eq!(unique.len(), prefixes.len(), "a prefix is declared twice");
    let listed: BTreeSet<&str> = EXCEPTIONS.iter().map(|(n, _)| *n).collect();
    assert_eq!(listed.len(), EXCEPTIONS.len(), "a name is listed twice");
}

/// Each name carries exactly one door's prefix or is an exception, each
/// exception is decided, and each prefix has a name decided under it —
/// which is also what keeps this row from passing over an empty census.
fn names_have_doors(census: &PredicateCensus) {
    let listed: BTreeSet<&str> = EXCEPTIONS.iter().map(|(n, _)| *n).collect();
    for name in &census.names {
        let doors = door_of(name);
        assert!(
            doors.len() == 1 || listed.contains(name.as_str()),
            "`{name}` is decided in the crate's src under {} — name it under a door's \
             prefix, or list it in EXCEPTIONS with the door that decides it",
            match doors.as_slice() {
                [] => "no door's prefix".to_string(),
                more => more
                    .iter()
                    .map(|door| (door.error)())
                    .collect::<Vec<_>>()
                    .join(" and "),
            }
        );
    }
    for (name, door) in EXCEPTIONS {
        assert!(
            census.names.contains(*name),
            "`{name}` is listed as {}'s, but nothing in the crate's src decides it — a stale \
             entry",
            (door.error)()
        );
    }
    for door in DOORS {
        for prefix in door.prefixes {
            assert!(
                census.names.iter().any(|n| n.starts_with(prefix)),
                "no name is decided under `{prefix}` ({}) — a stale prefix",
                (door.error)()
            );
        }
    }
}
